import { useEffect, useRef, useState } from 'react'
import {
  MessageSquare,
  Stethoscope,
  User,
  // Volume2,
} from 'lucide-react'
import { resolveConfidence } from '~/utils'
import { PageHeader } from '~/components/PageHeader'
import { logError } from '~/lib/logger'
import { useActiveLanguage } from '~/hooks/useActiveLanguage'
import { getOrCreateFingerprint } from '~/services/identity'
import { saveConsultationRecord } from '~/services/history'
import { translateText } from '~/services/translation'
import type { LanguageMeta, NewConsultationRecord } from '~/types/consultation'

type Direction = { sourceLang: string; targetLang: string }

// Tiempo de inactividad antes de guardar la consulta en el historial.
const AUTOSAVE_SETTLE_MS = 2500

function getDirectionConfig(
  direction: Direction,
  languages: Array<LanguageMeta>,
) {
  const isSpanishSource = direction.sourceLang === 'es'
  const activeCode = isSpanishSource
    ? direction.targetLang
    : direction.sourceLang
  const currentLangName =
    languages.find((language) => language.code === activeCode)?.name ??
    activeCode

  return {
    sourceLabel: isSpanishSource ? 'Español' : currentLangName,
    targetLabel: isSpanishSource ? currentLangName : 'Español',
    sourceRole: isSpanishSource ? 'Médico' : 'Paciente',
    targetRole: isSpanishSource ? 'Paciente' : 'Médico',
  }
}

export function Consultation() {
  const [inputText, setInputText] = useState('')
  const [translatedText, setTranslatedText] = useState('')
  const [translationStatus, setTranslationStatus] = useState<
    'idle' | 'complete' | 'partial' | 'low_confidence' | 'error'
  >('idle')
  // D-R3 + batch C: la lengua activa se elige en Configuración; esta vista
  // solo la lee (persistida, default 'hch' — wixárika de facto).
  const { activeLang, languages } = useActiveLanguage({
    context: 'consultation',
  })
  const [direction, setDirection] = useState<Direction>({
    sourceLang: 'es',
    targetLang: activeLang,
  })
  useEffect(() => {
    getOrCreateFingerprint()
      .then((fingerprint) => {
        localStorage.setItem('kuali_fingerprint', fingerprint)
      })
      .catch((e) => logError('consultation.get_or_create_fingerprint', e))
  }, [])

  // Dirección inicial de la lengua activa: es→X si existe; si no, la primera
  // declarada por el backend.
  useEffect(() => {
    const lang = languages.find((item) => item.code === activeLang)
    const initial =
      lang?.directions.find((d) => d.from === 'es') ?? lang?.directions[0]
    if (initial)
      setDirection({ sourceLang: initial.from, targetLang: initial.to })
  }, [activeLang, languages])

  const { sourceLabel, targetLabel, sourceRole, targetRole } =
    getDirectionConfig(direction, languages)

  const activeLangMeta = languages.find((lang) => lang.code === activeLang)
  const activeLangName = activeLangMeta?.name ?? activeLang
  const swappedDirection: Direction = {
    sourceLang: direction.targetLang,
    targetLang: direction.sourceLang,
  }
  const canToggle = (activeLangMeta?.directions ?? []).some(
    (d) =>
      d.from === swappedDirection.sourceLang &&
      d.to === swappedDirection.targetLang,
  )

  // Último resultado traducido con éxito (fuente de verdad para persistir).
  const lastResultRef = useRef<{
    text: string
    translated: string
    confidence: string
    direction: Direction
  } | null>(null)
  const lastPersistedSourceRef = useRef('')
  // Guarda contra carreras: descarta respuestas de textos/direcciones previos.
  const currentRequestRef = useRef('')

  const persistConsultation = async (
    result: NonNullable<typeof lastResultRef.current>,
  ) => {
    const autoSave = localStorage.getItem('auto_save_consultations') !== 'false'
    if (!autoSave) return

    if (
      result.confidence === 'low_confidence' ||
      result.confidence === 'error'
    ) {
      return
    }

    // Solo persistir si el texto cambió respecto al último guardado.
    if (lastPersistedSourceRef.current === result.text) return
    lastPersistedSourceRef.current = result.text

    const payload: NewConsultationRecord = {
      source_lang: result.direction.sourceLang,
      target_lang: result.direction.targetLang,
      direction: `${result.direction.sourceLang}-${result.direction.targetLang}`,
      source_text: result.text,
      translated_text: result.translated.trim(),
      confidence: result.confidence,
    }

    try {
      await saveConsultationRecord(payload)
    } catch (saveError) {
      logError('consultation.save_consultation_record', saveError)
    }
  }

  // Traducción automática con debounce (400 ms tras la última tecla). La
  // persistencia usa un settle más largo (1500 ms) para no guardar cada
  // traducción intermedia.
  useEffect(() => {
    const text = inputText.trim()
    if (!text) {
      setTranslatedText('')
      setTranslationStatus('idle')
      lastPersistedSourceRef.current = ''
      return
    }

    const requestKey = `${direction.sourceLang}|${direction.targetLang}|${text}`
    currentRequestRef.current = requestKey

    const translateTimer = setTimeout(() => {
      void (async () => {
        try {
          setTranslationStatus('idle')
          const result = await translateText({
            text,
            targetLang: direction.targetLang,
            sourceLang: direction.sourceLang,
          })
          if (currentRequestRef.current !== requestKey) return
          setTranslatedText(result)
          const confidence = resolveConfidence(text, result)
          setTranslationStatus(confidence)
          lastResultRef.current = {
            text,
            translated: result,
            confidence,
            direction,
          }
        } catch (e) {
          if (currentRequestRef.current !== requestKey) return
          logError('consultation.translate_text', e)
          setTranslatedText(`Error de traducción: ${e}`)
          setTranslationStatus('error')
        }
      })()
    }, 400)

    const persistTimer = setTimeout(() => {
      const result = lastResultRef.current
      if (result) void persistConsultation(result)
    }, AUTOSAVE_SETTLE_MS)

    return () => {
      clearTimeout(translateTimer)
      clearTimeout(persistTimer)
    }
  }, [inputText, direction.sourceLang, direction.targetLang])

  // Al desmontar, guarda una vez el último resultado aún no persistido.
  useEffect(() => {
    return () => {
      const result = lastResultRef.current
      if (result) void persistConsultation(result)
    }
  }, [])

  return (
    <div className="min-h-screen flex flex-col bg-slate-50/50">
      <PageHeader
        title="Nueva Consulta"
        icon={MessageSquare}
        backTo="/"
        subtitle="Traducción clínica asistida para interacción médico-paciente"
        actions={
          <button
            type="button"
            onClick={() => {
              setDirection(swappedDirection)
              setTranslatedText('')
              setInputText('')
            }}
            disabled={!canToggle}
            className="px-4 py-1.5 rounded-lg text-sm font-semibold cursor-pointer bg-white border border-slate-200 text-slate-600 hover:text-slate-800 hover:border-slate-300 shadow-sm shadow-slate-100/50 disabled:cursor-not-allowed disabled:opacity-50"
            title="Cambiar dirección de traducción"
            aria-label="Cambiar dirección de traducción"
          >
            {direction.sourceLang === 'es'
              ? `ES → ${activeLang.toUpperCase()}`
              : `${activeLang.toUpperCase()} → ES`}
          </button>
        }
      />

      <main className="flex-1 p-8 flex flex-col gap-6 max-w-4xl mx-auto w-full">
        <div className="flex-1 min-h-0 bg-white border border-slate-100 rounded-3xl p-6 flex flex-col border-t-4 border-t-blue-500 shadow-sm shadow-slate-100/50 relative overflow-hidden group">
          <div className="absolute -top-4 -right-4 p-4 opacity-[0.04] group-hover:opacity-[0.05] transition-opacity pointer-events-none">
            <Stethoscope size={160} />
          </div>
          <h3 className="text-xs font-bold uppercase tracking-wider text-blue-600 mb-4 flex items-center gap-2">
            <Stethoscope size={15} /> {sourceRole} ({sourceLabel})
          </h3>
          <textarea
            value={inputText}
            onChange={(e) => setInputText(e.target.value)}
            className="flex-1 min-h-0 w-full bg-transparent resize-none outline-none text-2xl md:text-3xl font-display font-medium text-slate-800 leading-relaxed placeholder-slate-300"
            placeholder={
              direction.sourceLang === 'es'
                ? '¿Qué le duele? Escribe para traducir...'
                : `Escribe en ${activeLangName} para traducir...`
            }
          />
        </div>

        <div className="flex-1 min-h-0 bg-white border border-slate-100 rounded-3xl p-6 flex flex-col border-t-4 border-t-teal-500 shadow-sm shadow-slate-100/50 relative overflow-hidden group">
          <div className="absolute -bottom-4 -left-4 p-4 opacity-[0.04] group-hover:opacity-[0.05] transition-opacity pointer-events-none">
            <User size={160} />
          </div>
          <h3 className="text-sm font-bold uppercase tracking-wider text-teal-600 mb-4 flex items-center gap-2">
            <User size={15} /> {targetRole} ({targetLabel})
          </h3>
          <div className="flex-1 min-h-0 overflow-y-auto flex flex-col justify-center">
            {translatedText ? (
              <div>
                <p className="text-3xl font-display font-bold leading-snug text-slate-800 md:text-4xl">
                  {translatedText}
                </p>
              </div>
            ) : (
              <p className="text-xl font-display text-slate-350 italic text-center opacity-70">
                La traducción aparecerá aquí
              </p>
            )}
          </div>
          {/* Fila de estado siempre renderizada: altura reservada para que el
          intercambio placeholder → traducción no redistribuya las cards. */}
          <div className="mt-3 flex justify-between items-center text-xs text-slate-500 border-t border-slate-100 pt-3 h-10">
            {translationStatus !== 'idle' && (
              <>
                <span>
                  {translationStatus === 'complete' && (
                    <span className="inline-flex items-center gap-1 px-2 py-1 rounded-full bg-emerald-50 text-emerald-700 border border-emerald-100">
                      <span className="w-1.5 h-1.5 rounded-full bg-emerald-500" />
                      Traducción considerada completa
                    </span>
                  )}
                  {translationStatus === 'partial' && (
                    <span className="inline-flex items-center gap-1 px-2 py-1 rounded-full bg-amber-50 text-amber-700 border border-amber-100">
                      <span className="w-1.5 h-1.5 rounded-full bg-amber-500" />
                      Traducción parcial – confirmar con intérprete
                    </span>
                  )}
                  {translationStatus === 'low_confidence' && (
                    <span className="inline-flex items-center gap-1 px-2 py-1 rounded-full bg-red-50 text-red-700 border border-red-100">
                      <span className="w-1.5 h-1.5 rounded-full bg-red-500" />
                      Baja confianza – usar solo como apoyo, no como diagnóstico
                    </span>
                  )}
                  {translationStatus === 'error' && (
                    <span className="inline-flex items-center gap-1 px-2 py-1 rounded-full bg-red-50 text-red-700 border border-red-100">
                      Error al traducir – revise la conexión con el motor local
                    </span>
                  )}
                </span>
                <span className="text-[10px] text-slate-400">
                  El sistema nunca inventa palabras fuera del diccionario.
                </span>
              </>
            )}
          </div>
          {/* <div className="flex justify-end mt-4 border-t border-slate-50 pt-4">
            <button
              className={`p-4 rounded-full transition-all shadow-sm hover-lift cursor-pointer ${translatedText ? 'bg-teal-50 text-teal-600 hover:bg-teal-100 border border-teal-100' : 'bg-slate-50 text-slate-300 border border-transparent cursor-not-allowed'}`}
              disabled={!translatedText}
            >
              <Volume2 size={20} />
            </button>
          </div> */}
        </div>
      </main>
    </div>
  )
}
