import { Minus, TrendingDown, TrendingUp } from 'lucide-react';

import { type Format, cn, formatDelta, formatValue } from '@/lib/format';
import { useI18n } from '@/lib/i18n';

import { Footer, ToolCard } from './tool-card';

export type KpiOutput = {
    sql?: string;
    title: string;
    year?: number | null;
    cards: {
        metric: string;
        label: string;
        format: Format;
        value: number | null;
        previous?: number | null;
        delta?: number | null;
    }[];
    elapsedMs?: number;
};

export function KpiCards({ output }: { output: KpiOutput }) {
    const { t, locale } = useI18n();
    return (
        <ToolCard
            title={output.title}
            subtitle={output.year ?? undefined}
            sql={output.sql}
            footer={<Footer elapsedMs={output.elapsedMs} />}
        >
            <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
                {output.cards.map((card) => {
                    const flat = Math.abs(card.delta ?? 0) < 0.0005;
                    const up = (card.delta ?? 0) >= 0;
                    return (
                        <div key={card.metric} className="rounded-lg border border-rule bg-panel/60 p-3">
                            <div className="text-[11px] font-medium tracking-wide text-muted uppercase">
                                {card.label}
                            </div>
                            <div
                                className="mt-1 font-display text-2xl font-bold text-fg"
                                title={formatValue(card.value, card.format, locale, true)}
                            >
                                {formatValue(card.value, card.format, locale)}
                            </div>
                            {card.delta !== null && card.delta !== undefined && (
                                <div
                                    className={cn(
                                        'mt-1 flex items-center gap-1 text-xs',
                                        up ? 'text-brand' : 'text-danger',
                                    )}
                                >
                                    {flat ? (
                                        <Minus className="size-3" />
                                    ) : up ? (
                                        <TrendingUp className="size-3" />
                                    ) : (
                                        <TrendingDown className="size-3" />
                                    )}
                                    {formatDelta(card.delta, locale)}
                                    <span className="text-muted">{t.previous}</span>
                                </div>
                            )}
                        </div>
                    );
                })}
            </div>
        </ToolCard>
    );
}
