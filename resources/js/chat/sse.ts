// Reads a text/event-stream body from fetch (POST, so EventSource can't be used).

export type RawEvent = { event: string; data: string };

export async function* readEvents(body: ReadableStream<Uint8Array>): AsyncGenerator<RawEvent> {
    const reader = body.getReader();
    const decoder = new TextDecoder();
    let buffer = '';
    for (;;) {
        const { value, done } = await reader.read();
        if (done) break;
        buffer += decoder.decode(value, { stream: true }).replaceAll('\r\n', '\n');
        let boundary = buffer.indexOf('\n\n');
        while (boundary !== -1) {
            const block = buffer.slice(0, boundary);
            buffer = buffer.slice(boundary + 2);
            const parsed = parseBlock(block);
            if (parsed) yield parsed;
            boundary = buffer.indexOf('\n\n');
        }
    }
}

export function parseBlock(block: string): RawEvent | null {
    let event = 'update';
    const data: string[] = [];
    for (const line of block.split('\n')) {
        if (line.startsWith(':')) continue; // keep-alive comment
        if (line.startsWith('event:')) event = line.slice(6).trim();
        else if (line.startsWith('data:')) data.push(line.slice(5).replace(/^ /, ''));
    }
    return data.length ? { event, data: data.join('\n') } : null;
}
