import { AlertTriangle, Loader2 } from 'lucide-react';
import type { ReactNode } from 'react';

import { cn } from '@/lib/format';

export function ToolCard({
    title,
    subtitle,
    children,
    footer,
    className,
}: {
    title?: string;
    subtitle?: ReactNode;
    children: ReactNode;
    footer?: ReactNode;
    className?: string;
}) {
    return (
        <section className={cn('my-3 rounded-xl border border-rule bg-card p-4 shadow-lg shadow-black/30', className)}>
            {title && (
                <header className="mb-3 flex items-baseline justify-between gap-3">
                    <h3 className="text-sm font-semibold tracking-tight text-fg">{title}</h3>
                    {subtitle && <span className="text-xs text-muted">{subtitle}</span>}
                </header>
            )}
            {children}
            {footer && <footer className="mt-3 border-t border-rule pt-2 text-[11px] text-muted">{footer}</footer>}
        </section>
    );
}

export function ToolLoading({ label }: { label: string }) {
    return (
        <div className="my-3 flex items-center gap-2 rounded-xl border border-dashed border-rule bg-card/60 px-4 py-3 text-xs text-muted">
            <Loader2 className="size-3.5 animate-spin text-brand" />
            {label}
        </div>
    );
}

export function ToolError({ message }: { message: string }) {
    return (
        <div className="my-3 flex items-start gap-2 rounded-xl border border-danger/40 bg-danger/10 px-4 py-3 text-xs text-fg">
            <AlertTriangle className="mt-0.5 size-3.5 shrink-0 text-danger" />
            <span>{message}</span>
        </div>
    );
}

export function Footer({ elapsedMs, extra }: { elapsedMs?: number; extra?: ReactNode }) {
    return (
        <span className="flex flex-wrap items-center gap-x-3">
            {extra}
            {elapsedMs !== undefined && <span className="font-mono">DuckDB · {elapsedMs} ms</span>}
        </span>
    );
}
