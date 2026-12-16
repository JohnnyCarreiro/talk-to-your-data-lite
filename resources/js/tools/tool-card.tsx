import { AlertTriangle, Code2, Loader2 } from 'lucide-react';
import { type ReactNode, useState } from 'react';

import { useTalk } from '@/chat/context';
import { cn } from '@/lib/format';
import { useI18n } from '@/lib/i18n';

export function ToolCard({
    title,
    subtitle,
    children,
    footer,
    className,
    sql,
}: {
    title?: string;
    subtitle?: ReactNode;
    children: ReactNode;
    footer?: ReactNode;
    className?: string;
    /** The SQL behind the card; shown only with the "Show SQL" debug switch on. */
    sql?: string;
}) {
    const { t } = useI18n();
    const { sqlVisible } = useTalk();
    const [open, setOpen] = useState(false);
    const canShow = sqlVisible && !!sql;
    return (
        <section className={cn('my-3 rounded-xl border border-rule bg-card p-4 shadow-lg shadow-black/30', className)}>
            {title && (
                <header className="mb-3 flex items-baseline justify-between gap-3">
                    <h3 className="text-sm font-semibold tracking-tight text-fg">{title}</h3>
                    <span className="flex items-center gap-2 text-xs text-muted">
                        {subtitle && <span>{subtitle}</span>}
                        {canShow && (
                            <button
                                type="button"
                                onClick={() => setOpen((o) => !o)}
                                className={cn(
                                    'inline-flex items-center gap-1 rounded border border-rule px-1.5 py-0.5 hover:bg-panel',
                                    open && 'text-lilac',
                                )}
                            >
                                <Code2 className="size-3" /> {t.showSql}
                            </button>
                        )}
                    </span>
                </header>
            )}
            {canShow && open && <SqlBlock sql={sql} />}
            {children}
            {footer && <footer className="mt-3 border-t border-rule pt-2 text-[11px] text-muted">{footer}</footer>}
        </section>
    );
}

export function SqlBlock({ sql }: { sql: string }) {
    return (
        <pre className="scrollbar-thin mb-3 max-h-56 overflow-auto rounded-lg border border-rule bg-bg p-3 font-mono text-[11px] leading-relaxed whitespace-pre-wrap text-lilac">
            {sql}
        </pre>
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
