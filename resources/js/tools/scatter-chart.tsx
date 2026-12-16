import {
    CartesianGrid,
    ResponsiveContainer,
    Scatter,
    ScatterChart as RScatter,
    Tooltip,
    XAxis,
    YAxis,
    ZAxis,
} from 'recharts';

import { useTalk } from '@/chat/context';
import { type Format, formatValue } from '@/lib/format';
import { useI18n } from '@/lib/i18n';

import { axisProps, gridProps } from './charts-common';
import { Footer, ToolCard } from './tool-card';

type Axis = { key: string; label: string; format: Format };

export type ScatterOutput = {
    sql?: string;
    title: string;
    variant: 'scatter' | 'bubble';
    dimension: string;
    dimensionLabel: string;
    x: Axis;
    y: Axis;
    size?: Axis | null;
    points: { label: string; x: number; y: number; size?: number | null }[];
    filters?: Record<string, unknown>;
    elapsedMs?: number;
};

export function ScatterChart({ output }: { output: ScatterOutput }) {
    const { t, locale } = useI18n();
    const { openDrilldown } = useTalk();
    const points = output.points.map((p) => ({ ...p, x: Number(p.x), y: Number(p.y), size: Number(p.size ?? 1) }));

    return (
        <ToolCard
            title={output.title}
            subtitle={`${output.x.label} × ${output.y.label}`}
            sql={output.sql}
            footer={<Footer elapsedMs={output.elapsedMs} extra={<span>{t.clickHint}</span>} />}
        >
            <div className="h-80">
                <ResponsiveContainer width="100%" height="100%">
                    <RScatter margin={{ top: 8, right: 16, bottom: 8 }}>
                        <CartesianGrid {...gridProps} vertical />
                        <XAxis
                            type="number"
                            dataKey="x"
                            name={output.x.label}
                            {...axisProps}
                            tickFormatter={(v) => formatValue(v, output.x.format, locale)}
                        />
                        <YAxis
                            type="number"
                            dataKey="y"
                            name={output.y.label}
                            {...axisProps}
                            width={64}
                            tickFormatter={(v) => formatValue(v, output.y.format, locale)}
                            domain={['auto', 'auto']}
                        />
                        <ZAxis type="number" dataKey="size" range={output.size ? [40, 600] : [70, 70]} />
                        <Tooltip
                            cursor={{ strokeDasharray: '3 3' }}
                            content={({ payload }) => {
                                const p = payload?.[0]?.payload as (typeof points)[number] | undefined;
                                if (!p) return null;
                                return (
                                    <div className="rounded-lg border border-rule bg-panel px-3 py-2 text-xs">
                                        <div className="mb-1 font-semibold text-fg">{p.label}</div>
                                        <div className="text-muted">
                                            {output.x.label}: {formatValue(p.x, output.x.format, locale, true)}
                                        </div>
                                        <div className="text-muted">
                                            {output.y.label}: {formatValue(p.y, output.y.format, locale, true)}
                                        </div>
                                        {output.size && (
                                            <div className="text-muted">
                                                {output.size.label}:{' '}
                                                {formatValue(p.size, output.size.format, locale, true)}
                                            </div>
                                        )}
                                    </div>
                                );
                            }}
                        />
                        <Scatter
                            data={points}
                            fill="#4791ff"
                            fillOpacity={0.75}
                            stroke="#01be71"
                            className="cursor-pointer"
                            onClick={(p) =>
                                openDrilldown({
                                    dimension: output.dimension,
                                    dimensionLabel: output.dimensionLabel,
                                    value: (p as unknown as { label: string }).label,
                                    filters: output.filters,
                                })
                            }
                        />
                    </RScatter>
                </ResponsiveContainer>
            </div>
        </ToolCard>
    );
}
