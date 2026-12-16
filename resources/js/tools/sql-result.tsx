import { Code2 } from 'lucide-react';
import { useState } from 'react';
import {
    Area,
    AreaChart,
    Bar,
    BarChart,
    CartesianGrid,
    Cell,
    ComposedChart,
    Legend,
    Line,
    LineChart,
    Pie,
    PieChart,
    ResponsiveContainer,
    Scatter,
    ScatterChart,
    Tooltip,
    XAxis,
    YAxis,
} from 'recharts';

import { PALETTE, asText, cn } from '@/lib/format';
import { useTalk } from '@/chat/context';
import { useI18n } from '@/lib/i18n';

import { axisProps, gridProps, truncate } from './charts-common';
import { Footer, ToolCard, ToolError } from './tool-card';

type Chart = { type: string; x: string; y: string[]; series?: string | null };

export type SqlOutput = {
    title: string;
    sql: string;
    attempt: number;
    chart: Chart;
    ok: boolean;
    columns?: string[];
    rows?: unknown[][];
    truncated?: boolean;
    error?: string;
    hint?: string | null;
    gaveUp?: boolean;
    elapsedMs?: number;
};

const num = (v: unknown) => (typeof v === 'number' ? v : Number(v));
const fmtNum = (locale: string) => (v: unknown) =>
    Number.isFinite(num(v))
        ? new Intl.NumberFormat(locale, { notation: 'compact', maximumFractionDigits: 1 }).format(num(v))
        : asText(v);

/** Long format (x, series, y) -> wide rows keyed by series value. */
function pivot(records: Record<string, unknown>[], chart: Chart) {
    if (!chart.series) return { data: records, keys: chart.y };
    const y = chart.y[0];
    const keys: string[] = [];
    const byX = new Map<string, Record<string, unknown>>();
    for (const r of records) {
        const x = String(r[chart.x]);
        const s = String(r[chart.series]);
        if (!keys.includes(s)) keys.push(s);
        const row = byX.get(x) ?? { [chart.x]: r[chart.x] };
        row[s] = r[y];
        byX.set(x, row);
    }
    return { data: [...byX.values()], keys: keys.slice(0, 8) };
}

export function SqlResult({ output }: { output: SqlOutput }) {
    const { t, locale } = useI18n();
    const { sqlVisible } = useTalk();
    const [showSql, setShowSql] = useState(false);

    if (!output.ok) {
        return (
            <div className="my-2">
                <ToolError
                    message={`${output.gaveUp ? t.sqlGaveUp : `${t.sqlAttempt} ${output.attempt}`}: ${output.error ?? ''}`}
                />
                {sqlVisible && <SqlBlock sql={output.sql} />}
            </div>
        );
    }

    const columns = output.columns ?? [];
    const records = (output.rows ?? []).map((r) => Object.fromEntries(columns.map((c, i) => [c, r[i]])));
    const chart = output.chart;
    const valid = columns.includes(chart.x) && chart.y.every((y) => columns.includes(y));
    const kind = valid ? chart.type : 'table';

    return (
        <ToolCard
            title={output.title}
            subtitle={
                sqlVisible && (
                    <button
                        type="button"
                        onClick={() => setShowSql((s) => !s)}
                        className="inline-flex items-center gap-1 rounded px-1.5 py-0.5 hover:bg-panel"
                    >
                        <Code2 className="size-3" /> {t.showSql}
                    </button>
                )
            }
            footer={
                <Footer
                    elapsedMs={output.elapsedMs}
                    extra={
                        <span>
                            {records.length} {t.rows}
                            {output.truncated ? ` · ${t.truncated}` : ''}
                            {output.attempt > 1 ? ` · ${t.sqlAttempt} ${output.attempt}` : ''}
                        </span>
                    }
                />
            }
        >
            {sqlVisible && showSql && <SqlBlock sql={output.sql} />}
            {kind === 'table' ? (
                <DataTable columns={columns} rows={output.rows ?? []} locale={locale} />
            ) : kind === 'kpi' ? (
                <Kpis record={records[0] ?? {}} columns={chart.y} locale={locale} />
            ) : (
                <SqlChart kind={kind} chart={chart} records={records} locale={locale} />
            )}
        </ToolCard>
    );
}

function SqlChart({
    kind,
    chart,
    records,
    locale,
}: {
    kind: string;
    chart: Chart;
    records: Record<string, unknown>[];
    locale: string;
}) {
    const fmt = fmtNum(locale);
    const { data, keys } = pivot(records, chart);
    const tooltip = {
        contentStyle: { background: '#1f2729', border: '1px solid #29292e', borderRadius: 8, fontSize: 12 },
        formatter: fmt,
    };
    const base = (
        <>
            <CartesianGrid {...gridProps} />
            <XAxis dataKey={chart.x} {...axisProps} tickFormatter={(v) => truncate(v, 12)} minTickGap={16} />
            <YAxis {...axisProps} tickFormatter={fmt} width={60} />
            <Tooltip {...tooltip} />
            {keys.length > 1 && <Legend wrapperStyle={{ fontSize: 11 }} />}
        </>
    );
    const body = (() => {
        switch (kind) {
            case 'line':
                return (
                    <LineChart data={data}>
                        {base}
                        {keys.map((k, i) => (
                            <Line
                                key={k}
                                dataKey={k}
                                stroke={PALETTE[i % PALETTE.length]}
                                strokeWidth={2}
                                dot={false}
                                type="monotone"
                            />
                        ))}
                    </LineChart>
                );
            case 'area':
            case 'stacked-area':
                return (
                    <AreaChart data={data}>
                        {base}
                        {keys.map((k, i) => (
                            <Area
                                key={k}
                                dataKey={k}
                                stackId={kind === 'stacked-area' ? 'a' : undefined}
                                stroke={PALETTE[i % PALETTE.length]}
                                fill={PALETTE[i % PALETTE.length]}
                                fillOpacity={0.25}
                                type="monotone"
                            />
                        ))}
                    </AreaChart>
                );
            case 'combo':
                return (
                    <ComposedChart data={data}>
                        <CartesianGrid {...gridProps} />
                        <XAxis dataKey={chart.x} {...axisProps} tickFormatter={(v) => truncate(v, 12)} />
                        <YAxis yAxisId="l" {...axisProps} tickFormatter={fmt} width={60} />
                        <YAxis yAxisId="r" orientation="right" {...axisProps} tickFormatter={fmt} width={60} />
                        <Tooltip {...tooltip} />
                        <Legend wrapperStyle={{ fontSize: 11 }} />
                        {keys.map((k, i) =>
                            i === 0 ? (
                                <Bar key={k} yAxisId="l" dataKey={k} fill={PALETTE[0]} radius={[3, 3, 0, 0]} />
                            ) : (
                                <Line
                                    key={k}
                                    yAxisId="r"
                                    dataKey={k}
                                    stroke={PALETTE[i % PALETTE.length]}
                                    strokeWidth={2}
                                    dot={false}
                                />
                            ),
                        )}
                    </ComposedChart>
                );
            case 'pie':
                return (
                    <PieChart>
                        <Pie
                            data={records.slice(0, 6)}
                            dataKey={chart.y[0]}
                            nameKey={chart.x}
                            innerRadius="55%"
                            outerRadius="85%"
                            paddingAngle={2}
                            label={(d) => truncate((d as unknown as Record<string, unknown>)[chart.x], 14)}
                        >
                            {records.slice(0, 6).map((_, i) => (
                                <Cell key={i} fill={PALETTE[i % PALETTE.length]} stroke="#121820" />
                            ))}
                        </Pie>
                        <Tooltip {...tooltip} />
                    </PieChart>
                );
            case 'scatter':
                return (
                    <ScatterChart>
                        <CartesianGrid {...gridProps} vertical />
                        <XAxis type="number" dataKey={chart.x} {...axisProps} tickFormatter={fmt} />
                        <YAxis type="number" dataKey={chart.y[0]} {...axisProps} tickFormatter={fmt} width={60} />
                        <Tooltip {...tooltip} />
                        <Scatter data={records} fill="#4791ff" />
                    </ScatterChart>
                );
            default: {
                const horizontal = kind === 'horizontal-bar';
                const stacked = kind === 'stacked-bar';
                return (
                    <BarChart data={data} layout={horizontal ? 'vertical' : 'horizontal'}>
                        <CartesianGrid {...gridProps} vertical={horizontal} horizontal={!horizontal} />
                        {horizontal ? (
                            <>
                                <XAxis type="number" {...axisProps} tickFormatter={fmt} />
                                <YAxis
                                    type="category"
                                    dataKey={chart.x}
                                    {...axisProps}
                                    width={140}
                                    tickFormatter={(v) => truncate(v, 20)}
                                />
                            </>
                        ) : (
                            <>
                                <XAxis dataKey={chart.x} {...axisProps} tickFormatter={(v) => truncate(v, 12)} />
                                <YAxis {...axisProps} tickFormatter={fmt} width={60} />
                            </>
                        )}
                        <Tooltip {...tooltip} />
                        {keys.length > 1 && <Legend wrapperStyle={{ fontSize: 11 }} />}
                        {keys.map((k, i) => (
                            <Bar
                                key={k}
                                dataKey={k}
                                stackId={stacked ? 's' : undefined}
                                fill={PALETTE[i % PALETTE.length]}
                                radius={stacked ? 0 : 3}
                            />
                        ))}
                    </BarChart>
                );
            }
        }
    })();
    const height = kind === 'horizontal-bar' ? Math.max(240, data.length * 28) : 288;
    return (
        <div style={{ height }}>
            <ResponsiveContainer width="100%" height="100%">
                {body}
            </ResponsiveContainer>
        </div>
    );
}

function Kpis({ record, columns, locale }: { record: Record<string, unknown>; columns: string[]; locale: string }) {
    return (
        <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
            {columns.map((c) => (
                <div key={c} className="rounded-lg border border-rule bg-panel/60 p-3">
                    <div className="text-[11px] tracking-wide text-muted uppercase">{c.replaceAll('_', ' ')}</div>
                    <div className="mt-1 font-display text-2xl font-bold">{fmtNum(locale)(record[c])}</div>
                </div>
            ))}
        </div>
    );
}

export function DataTable({ columns, rows, locale }: { columns: string[]; rows: unknown[][]; locale: string }) {
    const fmt = fmtNum(locale);
    return (
        <div className="scrollbar-thin max-h-80 overflow-auto rounded-lg border border-rule">
            <table className="w-full text-left text-xs">
                <thead className="sticky top-0 bg-panel text-muted">
                    <tr>
                        {columns.map((c) => (
                            <th key={c} className="px-3 py-2 font-medium whitespace-nowrap">
                                {c}
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody>
                    {rows.slice(0, 200).map((row, i) => (
                        <tr key={i} className={cn('border-t border-rule', i % 2 === 1 && 'bg-white/[0.02]')}>
                            {row.map((v, j) => (
                                <td
                                    key={j}
                                    className={cn(
                                        'px-3 py-1.5 whitespace-nowrap',
                                        typeof v === 'number' && 'text-right font-mono',
                                    )}
                                >
                                    {typeof v === 'number' ? fmt(v) : asText(v, '—')}
                                </td>
                            ))}
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}

function SqlBlock({ sql }: { sql: string }) {
    return (
        <pre className="scrollbar-thin mb-3 max-h-48 overflow-auto rounded-lg border border-rule bg-bg p-3 font-mono text-[11px] leading-relaxed text-lilac">
            {sql}
        </pre>
    );
}
