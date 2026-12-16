import { AssistantRuntimeProvider } from '@assistant-ui/react';
import { Head } from '@inertiajs/react';
import { RotateCcw } from 'lucide-react';
import { useMemo, useState } from 'react';

import { type DrilldownTarget, TalkContext } from '@/chat/context';
import { useTalkRuntime } from '@/chat/use-talk-runtime';
import { Thread } from '@/components/thread';
import { I18nProvider, useI18n } from '@/lib/i18n';
import { DrilldownPanel } from '@/tools/drilldown-panel';

export default function Chat({ models }: { models: string[] }) {
    const { runtime, controls } = useTalkRuntime({ models });
    const [drilldown, setDrilldown] = useState<DrilldownTarget | null>(null);

    const context = useMemo(
        () => ({
            ...controls,
            openDrilldown: (target: DrilldownTarget) => {
                setDrilldown(target);
                controls.remember({ label: `${target.dimensionLabel ?? target.dimension}: ${target.value}` });
            },
        }),
        [controls],
    );

    return (
        <I18nProvider locale={controls.locale}>
            <TalkContext.Provider value={context}>
                <AssistantRuntimeProvider runtime={runtime}>
                    <Head title="Talk to your data" />
                    <div className="flex h-dvh flex-col bg-bg text-fg">
                        <TopBar />
                        <main className="min-h-0 flex-1">
                            <Thread />
                        </main>
                    </div>
                    <DrilldownPanel target={drilldown} onClose={() => setDrilldown(null)} />
                </AssistantRuntimeProvider>
            </TalkContext.Provider>
        </I18nProvider>
    );
}

function TopBar() {
    const { t } = useI18n();
    return (
        <TalkContext.Consumer>
            {(talk) =>
                talk && (
                    <header className="flex items-center justify-between gap-4 border-b border-rule px-4 py-3 sm:px-5">
                        <div className="flex items-center gap-3">
                            <span className="font-display text-sm font-bold tracking-tight">
                                Consoli<span className="text-brand">Dados</span>
                            </span>
                            <span className="hidden h-4 w-px bg-rule sm:block" />
                            <span className="hidden text-xs text-muted sm:block">{t.subtitle}</span>
                        </div>
                        <div className="flex items-center gap-2 text-xs">
                            <select
                                aria-label={t.model}
                                value={talk.model}
                                onChange={(e) => talk.setModel(e.target.value)}
                                className="hidden max-w-56 rounded-lg border border-rule bg-card px-2 py-1.5 text-fg outline-none md:block"
                            >
                                {talk.models.map((m) => (
                                    <option key={m} value={m}>
                                        {m.replace(':free', '')}
                                    </option>
                                ))}
                            </select>
                            <select
                                aria-label="Language"
                                value={talk.locale}
                                onChange={(e) => talk.setLocale(e.target.value)}
                                className="rounded-lg border border-rule bg-card px-2 py-1.5 text-fg outline-none"
                            >
                                <option value="en">EN</option>
                                <option value="pt-BR">PT</option>
                            </select>
                            <label
                                title={t.sqlToggleHint}
                                className="hidden cursor-pointer items-center gap-1.5 rounded-lg md:inline-flex border border-rule px-2 py-1.5 text-muted select-none hover:text-fg"
                            >
                                <input
                                    type="checkbox"
                                    checked={talk.sqlVisible}
                                    onChange={(e) => talk.setSqlVisible(e.target.checked)}
                                    className="accent-brand"
                                />
                                {t.sqlToggle}
                            </label>
                            <label
                                title={t.statsToggleHint}
                                className="hidden cursor-pointer items-center gap-1.5 rounded-lg md:inline-flex border border-rule px-2 py-1.5 text-muted select-none hover:text-fg"
                            >
                                <input
                                    type="checkbox"
                                    checked={talk.statsVisible}
                                    onChange={(e) => talk.setStatsVisible(e.target.checked)}
                                    className="accent-brand"
                                />
                                {t.statsToggle}
                            </label>
                            <button
                                type="button"
                                onClick={talk.reset}
                                disabled={talk.isRunning}
                                aria-label={t.newChat}
                                className="inline-flex items-center gap-1 rounded-lg border border-rule px-2 py-1.5 text-muted hover:text-fg disabled:opacity-40"
                            >
                                <RotateCcw className="size-3" /> <span className="hidden sm:inline">{t.newChat}</span>
                            </button>
                        </div>
                    </header>
                )
            }
        </TalkContext.Consumer>
    );
}
