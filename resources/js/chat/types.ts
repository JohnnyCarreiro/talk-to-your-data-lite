// Wire contract with the Rust agent (src/agent/mod.rs).

export type ToolCallState = {
    id: string;
    name: string;
    args: Record<string, unknown>;
    result?: unknown;
    isError?: boolean;
    /** What the model saw for this call; sent back with the history. */
    modelOutput?: string;
};

export type ChatMessage = {
    id: string;
    role: 'user' | 'assistant';
    text: string;
    toolCalls: ToolCallState[];
    /** Text and tool calls in the order they arrived, for rendering. */
    order: ({ kind: 'text'; index: number } | { kind: 'tool'; id: string })[];
    status: 'running' | 'done' | 'error' | 'cancelled';
    error?: string;
    model?: string;
};

export type UiClick = { label: string; detail?: string };

export type ServerEvent =
    | { event: 'text-delta'; data: { delta: string } }
    | { event: 'tool-call'; data: { id: string; name: string; args: Record<string, unknown> } }
    | {
          event: 'tool-result';
          data: { id: string; name: string; result: unknown; isError: boolean; modelOutput: string };
      }
    | { event: 'model'; data: { model: string } }
    | { event: 'error'; data: { message: string } }
    | { event: 'finish'; data: Record<string, never> };
