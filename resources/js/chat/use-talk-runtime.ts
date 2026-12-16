// Our chat engine: message state, POST /api/chat, SSE parsing, cancel.
// assistant-ui only renders it (useExternalStoreRuntime); the protocol is ours.
import { type AppendMessage, type ThreadMessageLike, useExternalStoreRuntime } from '@assistant-ui/react';
import { useCallback, useMemo, useRef, useState } from 'react';

import { readEvents } from './sse';
import type { ChatMessage, ServerEvent, UiClick } from './types';

const newId = () => crypto.randomUUID();

// text segments (before/after tool calls) are stored in `text` split by this separator
const SEP = '\u0000';
const splitText = (m: ChatMessage) => m.text.split(SEP);

const jsonHeaders = (): Record<string, string> => ({
    'content-type': 'application/json',
    accept: 'text/event-stream',
});

/** The history the server rebuilds for the model: text + tool summaries, never rows. */
const toWire = (messages: ChatMessage[]) =>
    messages.map((m) => ({
        role: m.role,
        text: m.text.replaceAll(SEP, '\n\n'),
        toolCalls: m.toolCalls.map(({ id, name, args, modelOutput }) => ({ id, name, args, modelOutput })),
    }));

export const toThreadMessage = (message: ChatMessage): ThreadMessageLike => {
    if (message.role === 'user') {
        return { id: message.id, role: 'user', content: [{ type: 'text', text: message.text }] };
    }
    const texts = splitText(message);
    // the model sometimes suggests next steps twice in one answer: keep only the last
    const lastSuggest = message.toolCalls.findLast((c) => c.name === 'suggest_next_steps')?.id;
    const order = message.order.filter((part) => {
        if (part.kind !== 'tool') return true;
        const call = message.toolCalls.find((c) => c.id === part.id);
        return call?.name !== 'suggest_next_steps' || call.id === lastSuggest;
    });
    const content = order.map((part) => {
        if (part.kind === 'text') return { type: 'text' as const, text: texts[part.index] ?? '' };
        const call = message.toolCalls.find((c) => c.id === part.id)!;
        return {
            type: 'tool-call' as const,
            toolCallId: call.id,
            toolName: call.name,
            args: call.args as never,
            result: call.result,
            isError: call.isError,
        };
    });
    const status =
        message.status === 'running'
            ? ({ type: 'running' } as const)
            : message.status === 'error'
              ? ({ type: 'incomplete', reason: 'error', error: message.error } as const)
              : message.status === 'cancelled'
                ? ({ type: 'incomplete', reason: 'cancelled' } as const)
                : ({ type: 'complete', reason: 'stop' } as const);
    return {
        id: message.id,
        role: 'assistant',
        content,
        status,
        metadata: { custom: { model: message.model, stats: message.stats } },
    };
};

export function useTalkRuntime({ models }: { models: string[] }) {
    const [messages, setMessages] = useState<ChatMessage[]>([]);
    const [isRunning, setRunning] = useState(false);
    const [model, setModel] = useState<string>(models[0] ?? '');
    const [locale, setLocale] = useState<string>(() =>
        typeof navigator !== 'undefined' && navigator.language.startsWith('pt') ? 'pt-BR' : 'en',
    );
    // the SQL behind free-query charts: a debug/support view, off unless someone turns it on
    const [sqlVisible, setSqlVisibleState] = useState<boolean>(
        () => typeof localStorage !== 'undefined' && localStorage.getItem('talk:show-sql') === '1',
    );
    const setSqlVisible = useCallback((on: boolean) => {
        setSqlVisibleState(on);
        localStorage.setItem('talk:show-sql', on ? '1' : '0');
    }, []);
    const [statsVisible, setStatsVisibleState] = useState<boolean>(
        () => typeof localStorage !== 'undefined' && localStorage.getItem('talk:show-stats') === '1',
    );
    const setStatsVisible = useCallback((on: boolean) => {
        setStatsVisibleState(on);
        localStorage.setItem('talk:show-stats', on ? '1' : '0');
    }, []);
    const clicks = useRef<UiClick[]>([]);
    const abort = useRef<AbortController | null>(null);

    const update = (id: string, change: (m: ChatMessage) => ChatMessage) =>
        setMessages((all) => all.map((m) => (m.id === id ? change(m) : m)));

    const send = useCallback(
        async (text: string) => {
            const question = text.trim();
            if (!question || abort.current) return;
            const user: ChatMessage = {
                id: newId(),
                role: 'user',
                text: question,
                toolCalls: [],
                order: [],
                status: 'done',
            };
            const assistant: ChatMessage = {
                id: newId(),
                role: 'assistant',
                text: '',
                toolCalls: [],
                order: [],
                status: 'running',
            };
            const history = [...messages, user];
            setMessages([...history, assistant]);
            setRunning(true);

            const controller = new AbortController();
            abort.current = controller;
            const uiContext = clicks.current;
            clicks.current = [];

            try {
                const response = await fetch('/api/chat', {
                    method: 'POST',
                    headers: jsonHeaders(),
                    body: JSON.stringify({ messages: toWire(history), locale, model, uiContext }),
                    signal: controller.signal,
                });
                if (!response.ok || !response.body) throw new Error(`HTTP ${response.status}`);

                for await (const raw of readEvents(response.body)) {
                    if (raw.data === '</stream>') break;
                    let event: ServerEvent;
                    try {
                        event = { event: raw.event, data: JSON.parse(raw.data) } as ServerEvent;
                    } catch {
                        continue;
                    }
                    applyEvent(assistant.id, event, update);
                }
                update(assistant.id, (m) => (m.status === 'running' ? { ...m, status: 'done' } : m));
            } catch (error) {
                const cancelled = controller.signal.aborted;
                update(assistant.id, (m) => ({
                    ...m,
                    status: cancelled ? 'cancelled' : 'error',
                    error: cancelled ? undefined : String(error),
                }));
            } finally {
                abort.current = null;
                setRunning(false);
            }
        },
        [messages, locale, model],
    );

    const onNew = useCallback(
        async (message: AppendMessage) => {
            const text = message.content
                .filter((p) => p.type === 'text')
                .map((p) => (p as { text: string }).text)
                .join('\n');
            await send(text);
        },
        [send],
    );

    const runtime = useExternalStoreRuntime({
        messages,
        isRunning,
        convertMessage: toThreadMessage,
        onNew,
        onCancel: async () => abort.current?.abort(),
    });

    const controls = useMemo(
        () => ({
            send,
            model,
            setModel,
            models,
            locale,
            setLocale,
            isRunning,
            sqlVisible,
            setSqlVisible,
            statsVisible,
            setStatsVisible,
            reset: () => setMessages([]),
            remember: (click: UiClick) => {
                clicks.current = [...clicks.current, click].slice(-5);
            },
        }),
        [send, model, models, locale, isRunning, sqlVisible, setSqlVisible, statsVisible, setStatsVisible],
    );

    return { runtime, controls };
}

export function applyEvent(
    id: string,
    event: ServerEvent,
    update: (id: string, change: (m: ChatMessage) => ChatMessage) => void,
) {
    switch (event.event) {
        case 'text-delta':
            update(id, (m) => {
                const last = m.order.at(-1);
                if (last?.kind === 'text') return { ...m, text: m.text + event.data.delta };
                const parts = m.text ? splitText(m).length : 0;
                return {
                    ...m,
                    text: (m.text ? m.text + SEP : '') + event.data.delta,
                    order: [...m.order, { kind: 'text', index: parts }],
                };
            });
            break;
        case 'tool-call':
            update(id, (m) => ({
                ...m,
                toolCalls: [...m.toolCalls, { id: event.data.id, name: event.data.name, args: event.data.args }],
                order: [...m.order, { kind: 'tool', id: event.data.id }],
            }));
            break;
        case 'tool-result':
            update(id, (m) => ({
                ...m,
                toolCalls: m.toolCalls.map((c) =>
                    c.id === event.data.id
                        ? {
                              ...c,
                              result: event.data.result,
                              isError: event.data.isError,
                              modelOutput: event.data.modelOutput,
                          }
                        : c,
                ),
            }));
            break;
        case 'model':
            update(id, (m) => ({ ...m, model: event.data.model }));
            break;
        case 'stats':
            update(id, (m) => ({ ...m, stats: event.data }));
            break;
        case 'error':
            update(id, (m) => ({ ...m, status: 'error', error: event.data.message }));
            break;
        case 'finish':
            update(id, (m) => (m.status === 'running' ? { ...m, status: 'done' } : m));
            break;
    }
}

export type TalkControls = ReturnType<typeof useTalkRuntime>['controls'];
