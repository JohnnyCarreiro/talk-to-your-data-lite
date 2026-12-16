import { ComposerPrimitive, MessagePrimitive, ThreadPrimitive, useAuiState } from '@assistant-ui/react';
import { MarkdownTextPrimitive } from '@assistant-ui/react-markdown';
import { ArrowDown, ArrowUp, BarChart3, Square } from 'lucide-react';
import remarkGfm from 'remark-gfm';
import { asText } from '@/lib/format';
import showcase from '@/lib/showcase-prompts.json';

import { useTalk } from '@/chat/context';
import type { TurnStats } from '@/chat/types';
import { useI18n } from '@/lib/i18n';
import { ToolRenderer } from '@/tools/toolkit';

export function Thread() {
    return (
        <ThreadPrimitive.Root className="flex h-full flex-col">
            <ThreadPrimitive.Viewport className="scrollbar-thin flex flex-1 flex-col overflow-y-auto px-4">
                <div className="mx-auto w-full max-w-4xl flex-1 pt-6">
                    <ThreadPrimitive.If empty>
                        <Welcome />
                    </ThreadPrimitive.If>
                    <ThreadPrimitive.Messages components={{ UserMessage, AssistantMessage }} />
                </div>
                <ThreadPrimitive.ViewportFooter className="sticky bottom-0 mx-auto w-full max-w-4xl bg-gradient-to-t from-bg via-bg to-transparent pt-6 pb-4">
                    <ThreadPrimitive.ScrollToBottom className="mx-auto mb-2 flex size-8 items-center justify-center rounded-full border border-rule bg-card text-muted hover:text-fg disabled:invisible">
                        <ArrowDown className="size-4" />
                    </ThreadPrimitive.ScrollToBottom>
                    <Composer />
                </ThreadPrimitive.ViewportFooter>
            </ThreadPrimitive.Viewport>
        </ThreadPrimitive.Root>
    );
}

function Welcome() {
    const { t, locale } = useI18n();
    const { send } = useTalk();
    const cards = locale.startsWith('pt') ? showcase['pt-BR'] : showcase.en;
    return (
        <div className="flex flex-col items-center pt-[8vh] text-center">
            <div className="mb-5 flex size-12 items-center justify-center rounded-2xl border border-brand/40 bg-brand/10">
                <BarChart3 className="size-6 text-brand" />
            </div>
            <h1 className="text-3xl font-bold tracking-tight">{t.title}</h1>
            <p className="mt-2 max-w-md text-sm text-muted">{t.welcome}</p>
            <div className="mt-8 grid w-full max-w-3xl gap-2 sm:grid-cols-2 lg:grid-cols-3">
                {cards.map((card) => (
                    <button
                        key={card.title}
                        type="button"
                        title={card.prompt}
                        onClick={() => void send(card.prompt)}
                        className="group rounded-xl border border-rule bg-card px-4 py-3 text-left transition hover:border-brand/50 hover:bg-panel"
                    >
                        <div className="text-sm font-semibold text-fg">{card.title}</div>
                        <div className="mt-0.5 text-xs text-muted group-hover:text-brand">{card.label}</div>
                    </button>
                ))}
            </div>
        </div>
    );
}

function Composer() {
    const { t } = useI18n();
    return (
        <ComposerPrimitive.Root className="flex items-end gap-2 rounded-2xl border border-rule bg-card p-2 shadow-xl shadow-black/40 focus-within:border-brand/50">
            <ComposerPrimitive.Input
                autoFocus
                rows={1}
                placeholder={t.placeholder}
                className="max-h-40 min-h-10 flex-1 resize-none bg-transparent px-3 py-2 text-sm text-fg outline-none placeholder:text-muted"
            />
            <ThreadPrimitive.If running={false}>
                <ComposerPrimitive.Send
                    className="flex size-9 items-center justify-center rounded-xl bg-brand text-bg transition hover:brightness-110 disabled:opacity-40"
                    aria-label={t.send}
                >
                    <ArrowUp className="size-4" />
                </ComposerPrimitive.Send>
            </ThreadPrimitive.If>
            <ThreadPrimitive.If running>
                <ComposerPrimitive.Cancel
                    className="flex size-9 items-center justify-center rounded-xl border border-rule text-fg hover:bg-panel"
                    aria-label={t.stop}
                >
                    <Square className="size-3.5 fill-current" />
                </ComposerPrimitive.Cancel>
            </ThreadPrimitive.If>
        </ComposerPrimitive.Root>
    );
}

function UserMessage() {
    return (
        <MessagePrimitive.Root className="my-4 flex justify-end">
            <div className="max-w-[80%] rounded-2xl rounded-br-sm bg-panel px-4 py-2.5 text-sm text-fg">
                <MessagePrimitive.Parts />
            </div>
        </MessagePrimitive.Root>
    );
}

function Markdown() {
    return (
        <MarkdownTextPrimitive
            remarkPlugins={[[remarkGfm, { singleTilde: false }]]}
            className="prose-chat text-sm leading-relaxed text-fg/90"
        />
    );
}

function AssistantMessage() {
    const model = useAuiState((s) => (s.message.metadata?.custom as { model?: string } | undefined)?.model);
    const stats = useAuiState((s) => (s.message.metadata?.custom as { stats?: TurnStats } | undefined)?.stats);
    const { statsVisible } = useTalk();
    return (
        <MessagePrimitive.Root className="my-4">
            <MessagePrimitive.Parts components={{ Text: Markdown, tools: { Override: ToolRenderer } }} />
            <MessagePrimitive.Error>
                <div className="mt-2 rounded-lg border border-danger/40 bg-danger/10 px-3 py-2 text-xs text-fg">
                    <ErrorText />
                </div>
            </MessagePrimitive.Error>
            {model && <div className="mt-1 font-mono text-[10px] text-muted/70">{model}</div>}
            {statsVisible && stats && <StatsLine stats={stats} />}
        </MessagePrimitive.Root>
    );
}

const secs = (ms: number) => `${(ms / 1000).toFixed(1)}s`;

/** Where the answer's time went: LLM (with first-chunk wait), tools, DuckDB, tokens. */
function StatsLine({ stats }: { stats: TurnStats }) {
    const { t, locale } = useI18n();
    const n = (v: number) => new Intl.NumberFormat(locale).format(v);
    const items: [string, string][] = [
        [t.statsTotal, secs(stats.totalMs)],
        [
            t.statsLlm,
            `${secs(stats.llmMs)} · ${stats.steps} ${t.statsSteps} · ${t.statsFirstChunk} ${secs(stats.llmFirstChunkMs)}`,
        ],
        [
            t.statsTokens,
            stats.promptTokens + stats.completionTokens > 0
                ? `${n(stats.promptTokens)} in · ${n(stats.completionTokens)} out`
                : '—',
        ],
        [t.statsTools, `${secs(stats.toolMs)} · ${stats.toolCalls} ${t.statsCalls}`],
        ['DuckDB', `${n(stats.queryMs)} ms`],
    ];
    return (
        <div className="mt-2 flex flex-wrap gap-x-4 gap-y-1 rounded-lg border border-rule bg-panel/40 px-3 py-2 font-mono text-[10.5px] text-muted">
            {items.map(([label, value]) => (
                <span key={label}>
                    <span className="text-muted/60">{label}</span> <span className="text-fg/80">{value}</span>
                </span>
            ))}
        </div>
    );
}

function ErrorText() {
    const error = useAuiState((s) => {
        const status = s.message.status;
        return status?.type === 'incomplete' ? asText(status.error) : '';
    });
    return <>{error}</>;
}
