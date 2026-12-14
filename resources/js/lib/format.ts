export type Format = 'currency' | 'number' | 'percent' | 'days';

const compact = (locale: string) => new Intl.NumberFormat(locale, { notation: 'compact', maximumFractionDigits: 1 });

export function formatValue(value: unknown, format: Format | undefined, locale: string, full = false): string {
    const n = typeof value === 'number' ? value : typeof value === 'string' ? Number(value) : NaN;
    if (value === null || value === undefined || Number.isNaN(n)) return '—';
    switch (format) {
        case 'currency':
            if (!full && Math.abs(n) < 10_000) {
                return new Intl.NumberFormat(locale, {
                    style: 'currency',
                    currency: 'USD',
                    maximumFractionDigits: 0,
                }).format(n);
            }
            return full
                ? new Intl.NumberFormat(locale, {
                      style: 'currency',
                      currency: 'USD',
                      maximumFractionDigits: 0,
                  }).format(n)
                : `$${compact(locale).format(n)}`;
        case 'percent':
            return new Intl.NumberFormat(locale, { style: 'percent', maximumFractionDigits: 1 }).format(n);
        case 'days':
            return `${n.toFixed(1)} d`;
        default:
            return full ? new Intl.NumberFormat(locale).format(Math.round(n * 100) / 100) : compact(locale).format(n);
    }
}

export function formatDelta(delta: number | null | undefined, locale: string): string {
    if (delta === null || delta === undefined || Number.isNaN(delta)) return '';
    if (Math.abs(delta) < 0.0005)
        return new Intl.NumberFormat(locale, { style: 'percent', minimumFractionDigits: 1 }).format(0);
    const text = new Intl.NumberFormat(locale, {
        style: 'percent',
        maximumFractionDigits: 1,
        signDisplay: 'always',
    }).format(delta);
    return text;
}

export function cn(...classes: (string | false | null | undefined)[]) {
    return classes.filter(Boolean).join(' ');
}

/** Brand chart palette (ConsoliDados). */
export const PALETTE = ['#01be71', '#4791ff', '#fdac53', '#beb2ef', '#e25b5b', '#5ad1c4', '#f7f8fa'];

/** Display text for any JSON value (objects are serialized, not "[object Object]"). */
export function asText(value: unknown, empty = ''): string {
    if (value === null || value === undefined) return empty;
    if (typeof value === 'string') return value;
    if (typeof value === 'number' || typeof value === 'boolean' || typeof value === 'bigint') return value.toString();
    return JSON.stringify(value);
}
