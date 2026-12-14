import { type Format, asText, formatValue } from '@/lib/format';

export const axisProps = {
    stroke: '#a8a8b3',
    tick: { fill: '#a8a8b3', fontSize: 11 },
    tickLine: false,
    axisLine: { stroke: '#29292e' },
};

export const gridProps = { stroke: '#29292e', strokeDasharray: '3 3', vertical: false };

export function tooltipProps(format: Format | undefined, locale: string) {
    return {
        contentStyle: { background: '#1f2729', border: '1px solid #29292e', borderRadius: 8, fontSize: 12 },
        labelStyle: { color: '#f7f8fa', fontWeight: 600 },
        itemStyle: { color: '#f7f8fa' },
        cursor: { fill: 'rgba(255,255,255,0.04)' },
        formatter: (value: unknown) => formatValue(value, format, locale, true),
    };
}

export const truncate = (text: unknown, max = 18) => {
    const s = asText(text);
    return s.length > max ? `${s.slice(0, max - 1)}…` : s;
};

/** Word prefix shared by every label ("Contoso Store "), hidden on axes to save space. */
export function commonPrefix(labels: string[]): string {
    if (labels.length < 3) return '';
    let prefix = labels[0];
    for (const label of labels) {
        while (prefix && !label.startsWith(prefix)) prefix = prefix.slice(0, -1);
    }
    const cut = prefix.lastIndexOf(' ');
    prefix = cut > 0 ? prefix.slice(0, cut + 1) : '';
    return prefix.length >= 4 ? prefix : '';
}
