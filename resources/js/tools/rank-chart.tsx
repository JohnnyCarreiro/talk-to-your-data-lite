import {
    Bar,
    BarChart,
    CartesianGrid,
    Cell,
    Pie,
    PieChart,
    ResponsiveContainer,
    Tooltip,
    Treemap,
    XAxis,
    YAxis,
} from 'recharts';

import { useTalk } from '@/chat/context';
import { type Format, PALETTE, formatValue } from '@/lib/format';
import { useI18n } from '@/lib/i18n';

import { axisProps, commonPrefix, gridProps, tooltipProps, truncate, useNarrow } from './charts-common';
import { Footer, ToolCard } from './tool-card';

export type RankOutput = {
    sql?: string;
    title: string;
    variant: 'bar' | 'horizontal-bar' | 'pie' | 'treemap';
    dimension: string;
    dimensionLabel: string;
    metricLabel: string;
    format: Format;
    rows: { label: string; value: number }[];
    filters?: Record<string, unknown>;
    elapsedMs?: number;
};

export function RankChart({ output }: { output: RankOutput }) {
    const { t, locale } = useI18n();
    const { openDrilldown } = useTalk();
    const narrow = useNarrow();
    const variant = output.variant === 'bar' && narrow ? 'horizontal-bar' : output.variant;
    const rows = output.rows.map((r) => ({ ...r, value: Number(r.value) }));
    const drill = (label?: string) =>
        label &&
        openDrilldown({
            dimension: output.dimension,
            dimensionLabel: output.dimensionLabel,
            value: label,
            filters: output.filters,
        });
    const fmt = (v: unknown) => formatValue(v, output.format, locale);
    const prefix = commonPrefix(
        rows.filter((r) => r.label !== rows[0]?.label || rows.length < 3).map((r) => String(r.label)),
    );
    const short = (v: unknown, max: number) =>
        truncate(String(v).startsWith(prefix) ? String(v).slice(prefix.length) : v, max);
    const height = variant === 'horizontal-bar' ? Math.max(220, rows.length * 30) : 280;

    return (
        <ToolCard
            title={output.title}
            subtitle={`${output.metricLabel} · ${output.dimensionLabel}`}
            sql={output.sql}
            footer={<Footer elapsedMs={output.elapsedMs} extra={<span>{t.clickHint}</span>} />}
        >
            <div style={{ height }}>
                <ResponsiveContainer width="100%" height="100%">
                    {variant === 'pie' ? (
                        <PieChart>
                            <Pie
                                data={rows}
                                dataKey="value"
                                nameKey="label"
                                innerRadius="55%"
                                outerRadius="85%"
                                paddingAngle={2}
                                onClick={(d) => drill((d as { label?: string }).label)}
                                label={(d) => truncate((d as unknown as { label?: string }).label, 14)}
                            >
                                {rows.map((r, i) => (
                                    <Cell
                                        key={r.label}
                                        fill={PALETTE[i % PALETTE.length]}
                                        stroke="#121820"
                                        className="cursor-pointer"
                                    />
                                ))}
                            </Pie>
                            <Tooltip {...tooltipProps(output.format, locale)} />
                        </PieChart>
                    ) : variant === 'treemap' ? (
                        <Treemap
                            data={rows.map((r, i) => ({
                                name: r.label,
                                size: r.value,
                                fill: PALETTE[i % PALETTE.length],
                            }))}
                            dataKey="size"
                            nameKey="name"
                            stroke="#0c0c0c"
                            onClick={(node) => drill((node as { name?: string }).name)}
                            content={<TreemapCell format={output.format} locale={locale} />}
                        />
                    ) : variant === 'horizontal-bar' ? (
                        <BarChart data={rows} layout="vertical" margin={{ left: 8, right: 24 }}>
                            <CartesianGrid {...gridProps} horizontal={false} vertical />
                            <XAxis type="number" {...axisProps} tickFormatter={fmt} />
                            <YAxis
                                type="category"
                                dataKey="label"
                                width={narrow ? 110 : 150}
                                {...axisProps}
                                tickFormatter={(v) => short(v, narrow ? 16 : 22)}
                            />
                            <Tooltip {...tooltipProps(output.format, locale)} />
                            <Bar
                                dataKey="value"
                                name={output.metricLabel}
                                radius={[0, 4, 4, 0]}
                                className="cursor-pointer"
                                onClick={(d) => drill(d.payload?.label)}
                            >
                                {rows.map((r, i) => (
                                    <Cell key={r.label} fill={i === 0 ? '#01be71' : '#4791ff'} />
                                ))}
                            </Bar>
                        </BarChart>
                    ) : (
                        <BarChart data={rows} margin={{ top: 8, right: 8 }}>
                            <CartesianGrid {...gridProps} />
                            <XAxis dataKey="label" {...axisProps} interval={0} tickFormatter={(v) => short(v, 12)} />
                            <YAxis {...axisProps} tickFormatter={fmt} width={64} />
                            <Tooltip {...tooltipProps(output.format, locale)} />
                            <Bar
                                dataKey="value"
                                name={output.metricLabel}
                                radius={[4, 4, 0, 0]}
                                className="cursor-pointer"
                                onClick={(d) => drill(d.payload?.label)}
                            >
                                {rows.map((r, i) => (
                                    <Cell key={r.label} fill={i === 0 ? '#01be71' : '#4791ff'} />
                                ))}
                            </Bar>
                        </BarChart>
                    )}
                </ResponsiveContainer>
            </div>
        </ToolCard>
    );
}

type CellProps = {
    x?: number;
    y?: number;
    width?: number;
    height?: number;
    name?: string;
    size?: number;
    fill?: string;
    format: Format;
    locale: string;
};

function TreemapCell({ x = 0, y = 0, width = 0, height = 0, name, size, fill, format, locale }: CellProps) {
    return (
        <g className="cursor-pointer">
            <rect
                x={x}
                y={y}
                width={width}
                height={height}
                fill={fill}
                fillOpacity={0.85}
                stroke="#0c0c0c"
                strokeWidth={2}
                rx={4}
            />
            {width > 70 && height > 34 && (
                <>
                    <text x={x + 8} y={y + 18} fill="#0c0c0c" fontSize={12} fontWeight={600}>
                        {truncate(name, Math.floor(width / 8))}
                    </text>
                    <text x={x + 8} y={y + 34} fill="#0c0c0c" fontSize={11}>
                        {formatValue(size, format, locale)}
                    </text>
                </>
            )}
        </g>
    );
}
