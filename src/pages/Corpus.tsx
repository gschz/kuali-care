import { useCallback, useEffect, useState } from 'react'
import { open } from '@tauri-apps/plugin-dialog'
import { AlertTriangle, Loader2, Package, Upload } from 'lucide-react'
import { PageHeader } from '~/components/PageHeader'
import { FeedbackBanner, LoadingState } from '~/components/feedback'
import { ConfirmDialog } from '~/components/ui/confirm-dialog'
import { StatusBadge } from '~/components/ui/status-badge'
import {
  GlobalResourceCard,
  LocalContributionsSection,
  ResourceBlock,
} from '~/components/corpus'
import {
  countsSummary,
  groupByLanguage,
  resourceKey,
  resourceLabel,
} from '~/components/corpus/utils'
import { logError } from '~/lib/logger'
import {
  getCorpusStatus,
  importCorpusPackage,
  peekCorpusPackage,
  removeCorpusPackage,
} from '~/services/packages'
import { useLanguages } from '~/hooks/useLanguages'
import type { CorpusResourceStatus } from '~/components/corpus/types'

// A4: aviso honesto para lenguas sin adaptador de traducción. Se usa en el
// aviso del confirm de reemplazo y en el banner posterior al import.
const UNSUPPORTED_WARN_TEXT =
  'Esta lengua no tiene motor de traducción: el corpus se guardará pero no se podrá traducir.'

export function Corpus() {
  const [statuses, setStatuses] = useState<Array<CorpusResourceStatus> | null>(
    null,
  )
  const [isLoading, setIsLoading] = useState(true)
  const [loadError, setLoadError] = useState('')
  const [isImporting, setIsImporting] = useState(false)
  const [busyKey, setBusyKey] = useState<string | null>(null)
  const [confirmReplace, setConfirmReplace] = useState<null | {
    path: string
    unsupported: boolean
    title: string
    description: string
  }>(null)
  const [confirmRevert, setConfirmRevert] =
    useState<CorpusResourceStatus | null>(null)
  const [feedback, setFeedback] = useState<{
    level: 'ok' | 'warn' | 'error'
    text: string
  } | null>(null)
  // A4: lenguas con motor de traducción (adaptadores compilados), una carga
  // al montar — base del aviso en el confirm y del banner tras el import.
  const { languages: supportedLangs } = useLanguages('corpus')

  const load = useCallback(async () => {
    setIsLoading(true)
    setLoadError('')
    try {
      setStatuses(await getCorpusStatus())
    } catch (err) {
      logError('corpus.status.load', err)
      setLoadError('No se pudo cargar el estado del corpus local.')
    } finally {
      setIsLoading(false)
    }
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  const runImport = async (path: string, unsupported: boolean) => {
    setIsImporting(true)
    try {
      const message = await importCorpusPackage(path)
      setFeedback(
        unsupported
          ? { level: 'warn', text: `${message} ${UNSUPPORTED_WARN_TEXT}` }
          : { level: 'ok', text: message },
      )
    } catch (err) {
      const detail = err instanceof Error ? err.message : String(err)
      logError('corpus.import', err)
      setFeedback({
        level: 'error',
        text: `No se pudo importar el paquete: ${detail}`,
      })
    } finally {
      setIsImporting(false)
      await load()
    }
  }

  const handleImport = async () => {
    setFeedback(null)
    let path: string | null = null
    try {
      path = await open({
        multiple: false,
        filters: [{ name: 'Paquete de corpus (JSON)', extensions: ['json'] }],
      })
    } catch (err) {
      logError('corpus.import.open_dialog', err)
      setFeedback({
        level: 'error',
        text: 'No se pudo abrir el selector de archivos.',
      })
      return
    }
    if (!path) return

    try {
      // Confirmación previa al reemplazo (§4.2 del plan): versión nueva vs
      // instalada. Solo aplica si el recurso ya tiene un paquete activo.
      const header = await peekCorpusPackage(path)
      // A4: aviso honesto para lenguas sin adaptador de traducción. Si la
      // lista de lenguas no llegó a cargar, no se avisa en falso.
      const unsupported =
        header.languageCode != null &&
        !supportedLangs.some((lang) => lang.code === header.languageCode)
      const target = statuses?.find(
        (s) => s.kind === header.kind && s.languageCode === header.languageCode,
      )
      if (target?.origin === 'package' && target.packageVersion) {
        // El import continúa en handleReplaceConfirm, solo si el usuario
        // confirma el reemplazo en el diálogo propio de la app.
        setConfirmReplace({
          path,
          unsupported,
          title: `"${resourceLabel(target)}" ya tiene el paquete v${target.packageVersion} activo.`,
          description: `¿Reemplazarlo por la versión v${header.packageVersion} (${countsSummary(header.counts)})?${unsupported ? `\n\n⚠ ${UNSUPPORTED_WARN_TEXT}` : ''}`,
        })
        return
      }
      await runImport(path, unsupported)
    } catch (err) {
      const detail = err instanceof Error ? err.message : String(err)
      logError('corpus.import', err)
      setFeedback({
        level: 'error',
        text: `No se pudo importar el paquete: ${detail}`,
      })
    }
  }

  const handleReplaceConfirm = () => {
    if (!confirmReplace) return
    const pending = confirmReplace
    setConfirmReplace(null)
    void runImport(pending.path, pending.unsupported)
  }

  const runRevert = async (status: CorpusResourceStatus) => {
    // D3/D2: acción honesta — solo hay base embebida a la que revertir si
    // `hasEmbedded`; si no, quitar el paquete deja la lengua sin corpus.
    const hasBase = status.hasEmbedded
    setFeedback(null)
    setBusyKey(resourceKey(status))
    try {
      await removeCorpusPackage(status.kind, status.languageCode)
      setFeedback({
        level: 'ok',
        text: hasBase
          ? `"${resourceLabel(status)}" volvió a la base embebida.`
          : `"${resourceLabel(status)}" se quitó. La lengua quedó sin corpus en este equipo.`,
      })
    } catch (err) {
      const detail = err instanceof Error ? err.message : String(err)
      logError('corpus.revert', err)
      setFeedback({
        level: 'error',
        text: `No se pudo revertir el paquete: ${detail}`,
      })
    } finally {
      setBusyKey(null)
      await load()
    }
  }

  const groups = statuses ? groupByLanguage(statuses) : []
  const esRules = statuses?.find((s) => s.kind === 'es-rules')

  return (
    <div className="min-h-screen flex flex-col bg-slate-50/50">
      <PageHeader
        title="Corpus"
        icon={Package}
        backTo="/"
        subtitle="Paquetes de corpus y contribuciones locales"
        actions={
          <button
            type="button"
            onClick={() => void handleImport()}
            disabled={isImporting}
            className="inline-flex items-center gap-2 px-4 py-2 rounded-xl text-sm font-semibold bg-teal-500 text-white hover:bg-teal-600 shadow-sm shadow-teal-500/10 transition-colors disabled:opacity-60 cursor-pointer"
          >
            {isImporting ? (
              <Loader2 size={16} className="animate-spin" />
            ) : (
              <Upload size={16} />
            )}
            {isImporting ? 'Importando…' : 'Importar paquete…'}
          </button>
        }
      />

      <main className="flex-1 p-8 max-w-7xl mx-auto w-full flex flex-col gap-4">
        {feedback && (
          <FeedbackBanner
            level={
              feedback.level === 'ok'
                ? 'success'
                : feedback.level === 'warn'
                  ? 'warning'
                  : 'error'
            }
          >
            {feedback.text}
          </FeedbackBanner>
        )}

        {loadError && (
          <div className="p-4 bg-red-50 border border-red-100 text-red-700 text-sm rounded-xl flex items-center justify-between gap-2">
            <span className="flex items-center gap-2">
              <AlertTriangle size={16} />
              {loadError}
            </span>
            <button
              type="button"
              onClick={() => void load()}
              className="text-xs font-bold uppercase tracking-wider px-3 py-1.5 rounded-lg bg-white border border-red-100 hover:bg-red-100 transition-colors cursor-pointer"
            >
              Reintentar
            </button>
          </div>
        )}

        {isLoading && !statuses ? (
          <LoadingState label="Cargando estado del corpus…" />
        ) : (
          <>
            {statuses?.some((status) => status.kind === 'clinical') && (
              <FeedbackBanner level="warning">
                <p>
                  El contexto clínico es material documental y sus equivalencias
                  wixárika–español aún requieren revisión nativa. No debe
                  interpretarse como traducción lingüísticamente verificada.
                </p>
              </FeedbackBanner>
            )}
            {groups.map((group) => (
              <section
                key={group.code}
                className="rounded-3xl border border-slate-100 bg-white p-4 shadow-sm shadow-slate-100/50"
              >
                <div className="mb-3 flex items-center gap-2">
                  <h3 className="text-lg font-display font-bold text-slate-800">
                    {group.name}
                  </h3>
                  <StatusBadge>{group.code}</StatusBadge>
                </div>
                <div
                  className={`grid gap-2 ${
                    group.resources.length > 1 ? 'md:grid-cols-2' : ''
                  }`}
                >
                  {group.resources.map((status) => (
                    <ResourceBlock
                      key={resourceKey(status)}
                      status={status}
                      busy={busyKey === resourceKey(status)}
                      onRevert={setConfirmRevert}
                    />
                  ))}
                </div>
              </section>
            ))}

            {esRules && (
              <GlobalResourceCard
                status={esRules}
                busy={busyKey === resourceKey(esRules)}
                onRevert={setConfirmRevert}
              />
            )}

            <LocalContributionsSection
              languages={groups.map((group) => ({
                code: group.code,
                name: group.name,
              }))}
            />
          </>
        )}
      </main>

      {confirmReplace && (
        <ConfirmDialog
          open
          destructive
          title={confirmReplace.title}
          description={confirmReplace.description}
          confirmLabel="Aceptar"
          onConfirm={handleReplaceConfirm}
          onCancel={() => setConfirmReplace(null)}
        />
      )}

      {confirmRevert && (
        <ConfirmDialog
          open
          destructive
          title={
            confirmRevert.hasEmbedded
              ? `¿Revertir "${resourceLabel(confirmRevert)}" a la base embebida?`
              : `¿Quitar el paquete "${resourceLabel(confirmRevert)}" v${confirmRevert.packageVersion}?`
          }
          description={
            confirmRevert.hasEmbedded
              ? `El paquete v${confirmRevert.packageVersion} se eliminará de este equipo.`
              : 'La lengua quedará sin corpus en este equipo.'
          }
          confirmLabel="Aceptar"
          onConfirm={() => {
            const status = confirmRevert
            setConfirmRevert(null)
            void runRevert(status)
          }}
          onCancel={() => setConfirmRevert(null)}
        />
      )}
    </div>
  )
}
