import { useEffect, useId } from 'react'

// Diálogo de confirmación propio de la app. Existe porque los confirms
// disponibles no sirven aquí: el nativo de window no bloquea el webview de
// Tauri v2 (WebKitGTK) y el del plugin-dialog se ve off-brand (doble título
// en GTK, botones Cancel/OK en inglés). Este componente mantiene la
// identidad visual y el control del flujo (Escape y clic en el backdrop
// cierran, salvo mientras hay una acción en curso).
interface ConfirmDialogProps {
  open: boolean
  title: string
  description: string
  confirmLabel?: string // default 'Confirmar'
  cancelLabel?: string // default 'Cancelar'
  destructive?: boolean // default false → confirm teal-600; true → red-600
  isBusy?: boolean // default false: deshabilita botones y bloquea cierre
  onConfirm: () => void
  onCancel: () => void
}

export function ConfirmDialog({
  open,
  title,
  description,
  confirmLabel = 'Confirmar',
  cancelLabel = 'Cancelar',
  destructive = false,
  isBusy = false,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  const id = useId()
  const descriptionId = `${id}-desc`

  // Escape cierra la confirmación (salvo mientras hay una acción en curso).
  useEffect(() => {
    if (!open || isBusy) return

    function onKeyDown(event: KeyboardEvent) {
      if (event.key === 'Escape') onCancel()
    }

    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [open, isBusy, onCancel])

  if (!open) return null

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby={id}
      aria-describedby={descriptionId}
      onClick={() => !isBusy && onCancel()}
    >
      <div
        className="bg-white rounded-2xl border border-slate-100 shadow-lg p-6 max-w-sm w-full"
        onClick={(e) => e.stopPropagation()}
      >
        <h2 id={id} className="text-lg font-bold text-slate-800 mb-2">
          {title}
        </h2>
        <p
          id={descriptionId}
          // whitespace-pre-line: algunas descripciones traen saltos de línea
          // (avisos multi-línea heredados del confirm nativo).
          className="text-sm text-slate-500 mb-5 whitespace-pre-line"
        >
          {description}
        </p>
        <div className="flex justify-end gap-3">
          <button
            type="button"
            onClick={onCancel}
            disabled={isBusy}
            className="px-4 py-2 rounded-xl text-sm font-semibold text-slate-600 bg-white border border-slate-200 hover:border-slate-300 transition-colors cursor-pointer disabled:opacity-60"
          >
            {cancelLabel}
          </button>
          <button
            type="button"
            onClick={onConfirm}
            disabled={isBusy}
            className={`px-4 py-2 rounded-xl text-sm font-semibold text-white transition-colors cursor-pointer disabled:opacity-60 ${
              destructive
                ? 'bg-red-600 hover:bg-red-700'
                : 'bg-teal-600 hover:bg-teal-700'
            }`}
          >
            {confirmLabel}
          </button>
        </div>
      </div>
    </div>
  )
}
