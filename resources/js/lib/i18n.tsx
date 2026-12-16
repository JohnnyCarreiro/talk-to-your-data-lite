import { createContext, type ReactNode, useContext } from 'react';

const en = {
    title: 'Talk to your data',
    subtitle: 'Contoso retail · 2.3M order lines · 2016–2025',
    placeholder: 'Ask about revenue, stores, products, customers…',
    send: 'Send',
    stop: 'Stop',
    newChat: 'New chat',
    model: 'Model',
    welcome:
        'Ask a business question, or start from a ready-made dashboard. Answers come back as charts, KPIs and tables you can click.',
    loading: 'Running',
    failed: 'This step failed',
    sqlAttempt: 'Attempt',
    sqlGaveUp: 'Gave up after several attempts',
    showSql: 'SQL',
    sqlToggle: 'Show SQL',
    statsToggle: 'Show stats',
    statsToggleHint: 'Show timings and token counts under each answer',
    statsTotal: 'total',
    statsLlm: 'LLM',
    statsSteps: 'steps',
    statsFirstChunk: 'first chunk',
    statsTokens: 'tokens',
    statsTools: 'tools',
    statsCalls: 'calls',
    sqlToggleHint: 'Debug view for dev and support: shows the SQL behind free-query charts',
    rows: 'rows',
    truncated: 'first rows only',
    clickHint: 'Click an item to drill down',
    previous: 'vs previous year',
    drilldownTitle: 'Drill-down',
    topProducts: 'Top products by revenue',
    revenueByYear: 'Revenue by year',
    close: 'Close',
    schema: 'Read the database schema',
    nextSteps: 'Next questions',
    poweredBy: 'Rust · Laravel Rust · DuckDB · GenUI',
};

const pt: typeof en = {
    title: 'Converse com seus dados',
    subtitle: 'Varejo Contoso · 2,3 mi de linhas de pedido · 2016–2025',
    placeholder: 'Pergunte sobre receita, lojas, produtos, clientes…',
    send: 'Enviar',
    stop: 'Parar',
    newChat: 'Nova conversa',
    model: 'Modelo',
    welcome:
        'Faça uma pergunta de negócio ou comece por um dashboard pronto. As respostas vêm em gráficos, KPIs e tabelas clicáveis.',
    loading: 'Executando',
    failed: 'Esta etapa falhou',
    sqlAttempt: 'Tentativa',
    sqlGaveUp: 'Desistiu após várias tentativas',
    showSql: 'SQL',
    sqlToggle: 'Mostrar SQL',
    statsToggle: 'Mostrar stats',
    statsToggleHint: 'Mostra tempos e tokens abaixo de cada resposta',
    statsTotal: 'total',
    statsLlm: 'LLM',
    statsSteps: 'passos',
    statsFirstChunk: '1º chunk',
    statsTokens: 'tokens',
    statsTools: 'ferramentas',
    statsCalls: 'chamadas',
    sqlToggleHint: 'Visão de debug para dev e suporte: mostra o SQL das consultas livres',
    rows: 'linhas',
    truncated: 'apenas as primeiras linhas',
    clickHint: 'Clique em um item para detalhar',
    previous: 'vs ano anterior',
    drilldownTitle: 'Detalhamento',
    topProducts: 'Top produtos por receita',
    revenueByYear: 'Receita por ano',
    close: 'Fechar',
    schema: 'Leu o schema do banco',
    nextSteps: 'Próximas perguntas',
    poweredBy: 'Rust · Laravel Rust · DuckDB · GenUI',
};

export type Messages = typeof en;
const I18n = createContext<{ t: Messages; locale: string }>({ t: en, locale: 'en' });

export function I18nProvider({ locale, children }: { locale: string; children: ReactNode }) {
    return <I18n.Provider value={{ t: locale.startsWith('pt') ? pt : en, locale }}>{children}</I18n.Provider>;
}

export const useI18n = () => useContext(I18n);
