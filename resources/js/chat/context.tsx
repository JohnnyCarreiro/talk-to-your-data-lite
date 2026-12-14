import { createContext, useContext } from 'react';

import type { TalkControls } from './use-talk-runtime';

export type DrilldownTarget = {
    dimension: string;
    dimensionLabel?: string;
    value: string;
    filters?: Record<string, unknown>;
};

export type TalkContextValue = TalkControls & { openDrilldown: (target: DrilldownTarget) => void };

export const TalkContext = createContext<TalkContextValue | null>(null);

export function useTalk() {
    const value = useContext(TalkContext);
    if (!value) throw new Error('useTalk must be used inside <TalkContext.Provider>');
    return value;
}
