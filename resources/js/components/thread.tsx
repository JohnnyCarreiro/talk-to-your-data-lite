import { ComposerPrimitive, MessagePrimitive, ThreadPrimitive, useAuiState } from '@assistant-ui/react';
import { MarkdownTextPrimitive } from '@assistant-ui/react-markdown';
import { ArrowDown, ArrowUp, BarChart3, Square } from 'lucide-react';
import remarkGfm from 'remark-gfm';
import { asText } from '@/lib/format';

import { useTalk } from '@/chat/context';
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
    const { t } = useI18n();
    const { send } = useTalk();
    return (
        <div className="flex flex-col items-center pt-[12vh] text-center">
            <div className="mb-5 flex size-12 items-center justify-center rounded-2xl border border-brand/40 bg-brand/10">
                <BarChart3 className="size-6 text-brand" />
            </div>
            <h1 className="text-3xl font-bold tracking-tight">{t.title}</h1>
            <p className="mt-2 max-w-md text-sm text-muted">{t.welcome}</p>
            <div className="mt-8 grid w-full max-w-2xl gap-2 sm:grid-cols-2">
                {t.examples.map((q) => (
                    <button
                        key={q}
                        type="button"
                        onClick={() => void send(q)}
                        className="rounded-xl border border-rule bg-card px-4 py-3 text-left text-sm text-fg transition hover:border-brand/50 hover:bg-panel"
                    >
                        {q}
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
        <MarkdownTextPrimitive remarkPlugins={[remarkGfm]} className="prose-chat text-sm leading-relaxed text-fg/90" />
    );
}

function AssistantMessage() {
    const model = useAuiState((s) => (s.message.metadata?.custom as { model?: string } | undefined)?.model);
    return (
        <MessagePrimitive.Root className="my-4">
            <MessagePrimitive.Parts components={{ Text: Markdown, tools: { Override: ToolRenderer } }} />
            <MessagePrimitive.Error>
                <div className="mt-2 rounded-lg border border-danger/40 bg-danger/10 px-3 py-2 text-xs text-fg">
                    <ErrorText />
                </div>
            </MessagePrimitive.Error>
            {model && <div className="mt-1 font-mono text-[10px] text-muted/70">{model}</div>}
        </MessagePrimitive.Root>
    );
}

function ErrorText() {
    const error = useAuiState((s) => {
        const status = s.message.status;
        return status?.type === 'incomplete' ? asText(status.error) : '';
    });
    return <>{error}</>;
}
