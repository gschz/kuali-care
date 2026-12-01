import * as React from 'react'
import { cn } from 'cn'

function Textarea({ className, ...props }: React.ComponentProps<'textarea'>) {
  return (
    <textarea
      data-slot="textarea"
      className={cn(
        'flex field-sizing-content min-h-16 w-full rounded-xl border border-slate-200 bg-slate-50/30 px-2.5 py-2 text-base font-sans text-slate-800 transition-all outline-none placeholder:text-slate-400 focus-visible:border-teal-500 focus-visible:bg-white focus-visible:ring-1 focus-visible:ring-teal-500/20 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-1 aria-invalid:ring-destructive/20 md:text-sm',
        className,
      )}
      {...props}
    />
  )
}

export { Textarea }
