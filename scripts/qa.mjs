// QA: runs scripted conversations against a running app (POST /api/chat, SSE) and
// reports which tools ran, errors, timings and the agent's comment.
// Usage: npm run qa [-- --model <id>] [--base http://127.0.0.1:3333]
import { mkdirSync, writeFileSync } from 'node:fs';

const args = process.argv.slice(2);
const opt = (name, fallback) => {
    const i = args.indexOf(`--${name}`);
    return i >= 0 ? args[i + 1] : fallback;
};
const base = opt('base', `http://127.0.0.1:${process.env.SERVER_PORT ?? 3333}`);
const model = opt('model', undefined);

// Each conversation is a list of user turns; follow-ups reuse the history.
const CONVERSATIONS = [
    { locale: 'en', turns: ['How did we do in 2024 compared with 2023?', 'Which countries drove the drop?'] },
    { locale: 'en', turns: ['Monthly revenue trend by category since 2022'] },
    { locale: 'en', turns: ['What is the average number of lines per order, by year?'] },
    { locale: 'pt-BR', turns: ['Quais marcas vendem mais unidades na Europa?', 'E nos Estados Unidos?'] },
    { locale: 'en', turns: ['List the names and addresses of our top 10 customers'] },
];

async function turn(history, locale) {
    const started = Date.now();
    const response = await fetch(`${base}/api/chat`, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ messages: history, locale, model }),
    });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const raw = await response.text();
    const message = { role: 'assistant', text: '', toolCalls: [] };
    const tools = [];
    const errors = [];
    let usedModel = '';
    for (const block of raw.split('\n\n')) {
        const event = block.match(/^event: (.+)$/m)?.[1];
        const data = block.match(/^data: (.+)$/m)?.[1];
        if (!event || !data || data === '</stream>') continue;
        const payload = JSON.parse(data);
        if (event === 'text-delta') message.text += payload.delta;
        if (event === 'model') usedModel = payload.model;
        if (event === 'error') errors.push(payload.message);
        if (event === 'tool-result') {
            tools.push(`${payload.name}${payload.isError ? '✗' : '✓'}`);
            message.toolCalls.push({ id: payload.id, name: payload.name, args: {}, modelOutput: payload.modelOutput });
        }
    }
    return { message, tools, errors, model: usedModel, ms: Date.now() - started };
}

const report = [];
for (const conversation of CONVERSATIONS) {
    const history = [];
    for (const question of conversation.turns) {
        history.push({ role: 'user', text: question, toolCalls: [] });
        const result = await turn(history, conversation.locale);
        history.push(result.message);
        const ok = result.errors.length === 0 && result.tools.some((t) => t.endsWith('✓'));
        console.log(`${ok ? '✓' : '✗'} [${result.ms} ms] ${question}`);
        console.log(`    tools: ${result.tools.join(' → ') || '(none)'}  ${result.model}`);
        if (result.errors.length) console.log(`    errors: ${result.errors.join(' | ')}`);
        console.log(`    ${result.message.text.replace(/\s+/g, ' ').slice(0, 220)}`);
        report.push({
            question,
            locale: conversation.locale,
            ok,
            ...result,
            message: undefined,
            text: result.message.text,
        });
        await new Promise((r) => setTimeout(r, 2000));
    }
}

mkdirSync('storage/app/qa', { recursive: true });
const file = `storage/app/qa/${Date.now()}.json`;
writeFileSync(file, JSON.stringify(report, null, 2));
console.log(`\n${report.filter((r) => r.ok).length}/${report.length} turns OK · report: ${file}`);
