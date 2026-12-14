// Generative UI: each server tool (src/tools) has a component with the SAME name.
// Tools run on the backend; here we only say how to render their output.
import type { ToolCallMessagePartProps } from '@assistant-ui/react';
import { Database } from 'lucide-react';

import { useI18n } from '@/lib/i18n';

import { KpiCards, type KpiOutput } from './kpi-cards';
import { NextSteps } from './next-steps';
import { RankChart, type RankOutput } from './rank-chart';
import { ScatterChart, type ScatterOutput } from './scatter-chart';
import { SqlResult, type SqlOutput } from './sql-result';
import { ToolError, ToolLoading } from './tool-card';
import { TrendChart, type TrendOutput } from './trend-chart';

const LABELS: Record<string, string> = {
    kpi_summary: 'kpi_summary',
    rank_by: 'rank_by',
    trend_over_time: 'trend_over_time',
    compare_scatter: 'compare_scatter',
    describe_schema: 'describe_schema',
    run_query: 'run_query',
    suggest_next_steps: 'suggest_next_steps',
};

export function ToolRenderer({ toolName, result, isError, status }: ToolCallMessagePartProps) {
    const { t } = useI18n();
    const running = result === undefined && status.type === 'running';
    if (running) return <ToolLoading label={`${t.loading} ${LABELS[toolName] ?? toolName}…`} />;
    if (result === undefined) return null;

    // run_query renders its own error (attempt counter + SQL) so the self-correction shows
    if (toolName === 'run_query') return <SqlResult output={result as SqlOutput} />;
    if (isError) return <ToolError message={`${t.failed}: ${String((result as { error?: string }).error ?? '')}`} />;

    switch (toolName) {
        case 'kpi_summary':
            return <KpiCards output={result as KpiOutput} />;
        case 'rank_by':
            return <RankChart output={result as RankOutput} />;
        case 'trend_over_time':
            return <TrendChart output={result as TrendOutput} />;
        case 'compare_scatter':
            return <ScatterChart output={result as ScatterOutput} />;
        case 'suggest_next_steps':
            return <NextSteps output={result as { suggestions: string[] }} />;
        case 'describe_schema':
            return (
                <div className="my-2 inline-flex items-center gap-1.5 rounded-full border border-rule px-2.5 py-1 text-[11px] text-muted">
                    <Database className="size-3 text-lilac" /> {t.schema}
                </div>
            );
        default:
            return null;
    }
}
