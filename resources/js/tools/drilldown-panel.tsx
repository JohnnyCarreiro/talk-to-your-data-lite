import { Loader2, X } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Bar, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts';

import type { DrilldownTarget } from '@/chat/context';
import { type Format, formatValue } from '@/lib/format';
import { useI18n } from '@/lib/i18n';

import { axisProps, gridProps, tooltipProps, truncate } from './charts-common';

type Drilldown = {
    dimensionLabel: string;
    value: string;
    cards: { metric: string; label: string; format: Format; value: number | null }[];
    trend: { period: string; value: number }[];
    topProducts: { label: string; value: number }[];
};

// Chart click = fast path: straight to /api/drilldown, no LLM involved.
export function DrilldownPanel({ target, onClose }: { target: DrilldownTarget | null; onClose: () => void }) {
    const { t, locale } = useI18n();
    const [data, setData] = useState<Drilldown | null>(null);
    const [error, setError] = useState<string | null>(null);

    useEffect(() => {
        if (!target) return;
        const controller = new AbortController();
        setData(null);
        setError(null);
        fetch('/api/drilldown', {
            method: 'POST',
            headers: { 'content-type': 'application/json' },
            body: JSON.stringify({ dimension: target.dimension, value: target.value, filters: target.filters ?? {} }),
            signal: controller.signal,
        })
            .then(async (r) => {
                const body = await r.json();
                if (!r.ok) throw new Error(body.error ?? `HTTP ${r.status}`);
                setData(body);
            })
            .catch((e) => !controller.signal.aborted && setError(String(e.message ?? e)));
        return () => controller.abort();
    }, [target]);

    if (!target) return null;

    return (
        <aside className="fixed inset-y-0 right-0 z-40 flex w-full max-w-md flex-col border-l border-rule bg-card shadow-2xl shadow-black/60">
            <header className="flex items-start justify-between border-b border-rule p-4">
                <div>
                    <div className="text-[11px] tracking-wide text-muted uppercase">
                        {t.drilldownTitle} · {target.dimensionLabel ?? target.dimension}
                    </div>
                    <h2 className="mt-1 text-lg font-bold">{target.value}</h2>
                </div>
                <button
                    type="button"
                    onClick={onClose}
                    aria-label={t.close}
                    className="rounded p-1 text-muted hover:bg-panel hover:text-fg"
                >
                    <X className="size-4" />
                </button>
            </header>
            <div className="scrollbar-thin flex-1 space-y-5 overflow-y-auto p-4">
                {error && <p className="text-sm text-danger">{error}</p>}
                {!data && !error && <Loader2 className="mx-auto mt-10 size-5 animate-spin text-brand" />}
                {data && (
                    <>
                        <div className="grid grid-cols-2 gap-2">
                            {data.cards.map((c) => (
                                <div key={c.metric} className="rounded-lg border border-rule bg-panel/60 p-3">
                                    <div className="text-[10px] tracking-wide text-muted uppercase">{c.label}</div>
                                    <div className="mt-1 font-display text-xl font-bold">
                                        {formatValue(c.value, c.format, locale)}
                                    </div>
                                </div>
                            ))}
                        </div>
                        <section>
                            <h3 className="mb-2 text-xs font-semibold text-muted">{t.revenueByYear}</h3>
                            <div className="h-40">
                                <ResponsiveContainer width="100%" height="100%">
                                    <BarChart data={data.trend.map((d) => ({ ...d, value: Number(d.value) }))}>
                                        <CartesianGrid {...gridProps} />
                                        <XAxis dataKey="period" {...axisProps} />
                                        <YAxis
                                            {...axisProps}
                                            width={52}
                                            tickFormatter={(v) => formatValue(v, 'currency', locale)}
                                        />
                                        <Tooltip {...tooltipProps('currency', locale)} />
                                        <Bar dataKey="value" fill="#01be71" radius={[3, 3, 0, 0]} />
                                    </BarChart>
                                </ResponsiveContainer>
                            </div>
                        </section>
                        <section>
                            <h3 className="mb-2 text-xs font-semibold text-muted">{t.topProducts}</h3>
                            <ol className="space-y-1.5 text-xs">
                                {data.topProducts.map((p, i) => (
                                    <li
                                        key={p.label}
                                        className="flex items-center justify-between gap-3 rounded border border-rule bg-panel/40 px-2.5 py-1.5"
                                    >
                                        <span className="truncate" title={p.label}>
                                            <span className="mr-2 text-muted">{i + 1}.</span>
                                            {truncate(p.label, 44)}
                                        </span>
                                        <span className="font-mono text-brand">
                                            {formatValue(p.value, 'currency', locale)}
                                        </span>
                                    </li>
                                ))}
                            </ol>
                        </section>
                    </>
                )}
            </div>
        </aside>
    );
}
