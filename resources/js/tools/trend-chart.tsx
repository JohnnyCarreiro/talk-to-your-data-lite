import {
    Area,
    AreaChart,
    Bar,
    BarChart,
    CartesianGrid,
    Legend,
    Line,
    LineChart,
    ResponsiveContainer,
    Tooltip,
    XAxis,
    YAxis,
} from 'recharts';

import { type Format, PALETTE, formatValue } from '@/lib/format';
import { useI18n } from '@/lib/i18n';

import { axisProps, gridProps, tooltipProps } from './charts-common';
import { Footer, ToolCard } from './tool-card';

export type TrendOutput = {
    sql?: string;
    title: string;
    variant: 'line' | 'area' | 'stacked-area' | 'bar';
    grain: string;
    metricLabel: string;
    format: Format;
    seriesLabel?: string | null;
    series: string[];
    points: Record<string, string | number | null>[];
    elapsedMs?: number;
};

export function TrendChart({ output }: { output: TrendOutput }) {
    const { locale } = useI18n();
    const fmt = (v: unknown) => formatValue(v, output.format, locale);
    const name = (s: string) => (s === 'total' ? output.metricLabel : s);
    const common = { data: output.points, margin: { top: 8, right: 12 } };
    const axes = (
        <>
            <CartesianGrid {...gridProps} />
            <XAxis dataKey="period" {...axisProps} minTickGap={24} />
            <YAxis {...axisProps} tickFormatter={fmt} width={64} />
            <Tooltip {...tooltipProps(output.format, locale)} />
            {output.series.length > 1 && <Legend wrapperStyle={{ fontSize: 11, color: '#a8a8b3' }} />}
        </>
    );

    return (
        <ToolCard
            title={output.title}
            subtitle={[output.metricLabel, output.seriesLabel].filter(Boolean).join(' · ')}
            sql={output.sql}
            footer={<Footer elapsedMs={output.elapsedMs} />}
        >
            <div className="h-72">
                <ResponsiveContainer width="100%" height="100%">
                    {output.variant === 'bar' ? (
                        <BarChart {...common}>
                            {axes}
                            {output.series.map((s, i) => (
                                <Bar
                                    key={s}
                                    dataKey={s}
                                    name={name(s)}
                                    fill={PALETTE[i % PALETTE.length]}
                                    radius={[3, 3, 0, 0]}
                                />
                            ))}
                        </BarChart>
                    ) : output.variant === 'line' ? (
                        <LineChart {...common}>
                            {axes}
                            {output.series.map((s, i) => (
                                <Line
                                    key={s}
                                    type="monotone"
                                    dataKey={s}
                                    name={name(s)}
                                    stroke={PALETTE[i % PALETTE.length]}
                                    strokeWidth={2}
                                    dot={false}
                                />
                            ))}
                        </LineChart>
                    ) : (
                        <AreaChart {...common}>
                            <defs>
                                {output.series.map((s, i) => (
                                    <linearGradient key={s} id={`g-${i}`} x1="0" y1="0" x2="0" y2="1">
                                        <stop offset="0%" stopColor={PALETTE[i % PALETTE.length]} stopOpacity={0.5} />
                                        <stop
                                            offset="100%"
                                            stopColor={PALETTE[i % PALETTE.length]}
                                            stopOpacity={0.02}
                                        />
                                    </linearGradient>
                                ))}
                            </defs>
                            {axes}
                            {output.series.map((s, i) => (
                                <Area
                                    key={s}
                                    type="monotone"
                                    dataKey={s}
                                    name={name(s)}
                                    stackId={output.variant === 'stacked-area' ? 'a' : undefined}
                                    stroke={PALETTE[i % PALETTE.length]}
                                    fill={`url(#g-${i})`}
                                    strokeWidth={2}
                                />
                            ))}
                        </AreaChart>
                    )}
                </ResponsiveContainer>
            </div>
        </ToolCard>
    );
}
