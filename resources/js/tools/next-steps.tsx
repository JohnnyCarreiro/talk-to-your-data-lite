import { ArrowUpRight } from 'lucide-react';

import { useTalk } from '@/chat/context';
import { useI18n } from '@/lib/i18n';

export function NextSteps({ output }: { output: { suggestions: string[] } }) {
    const { send, isRunning } = useTalk();
    const { t } = useI18n();
    if (!output.suggestions?.length) return null;
    return (
        <div className="mt-3">
            <div className="mb-2 text-[11px] font-medium tracking-wide text-muted uppercase">{t.nextSteps}</div>
            <div className="flex flex-wrap gap-2">
                {output.suggestions.map((s) => (
                    <button
                        key={s}
                        type="button"
                        disabled={isRunning}
                        onClick={() => void send(s)}
                        className="inline-flex items-center gap-1 rounded-full border border-brand/40 bg-brand/10 px-3 py-1.5 text-xs text-fg transition hover:bg-brand/20 disabled:opacity-50"
                    >
                        {s}
                        <ArrowUpRight className="size-3 text-brand" />
                    </button>
                ))}
            </div>
        </div>
    );
}
