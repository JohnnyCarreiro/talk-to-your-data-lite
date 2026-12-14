import { createContext, type ReactNode, useContext } from 'react';

const en = {
    title: 'Talk to your data',
    subtitle: 'Contoso retail · 2.3M order lines · 2016–2025',
    placeholder: 'Ask about revenue, stores, products, customers…',
    send: 'Send',
    stop: 'Stop',
    newChat: 'New chat',
    model: 'Model',
    welcome: 'Ask a business question. Answers come back as charts, KPIs and tables you can click.',
    examples: [
        'How did we do in 2024 compared with 2023?',
        'Top 10 stores by revenue',
        'Monthly revenue trend by category since 2022',
        'Which brands sell the most units in Europe?',
    ],
    loading: 'Running',
    failed: 'This step failed',
    sqlAttempt: 'Attempt',
    sqlGaveUp: 'Gave up after several attempts',
    showSql: 'SQL',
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
    welcome: 'Faça uma pergunta de negócio. As respostas vêm em gráficos, KPIs e tabelas clicáveis.',
    examples: [
        'Como foi 2024 comparado com 2023?',
        'Top 10 lojas por receita',
        'Tendência mensal de receita por categoria desde 2022',
        'Quais marcas vendem mais unidades na Europa?',
    ],
    loading: 'Executando',
    failed: 'Esta etapa falhou',
    sqlAttempt: 'Tentativa',
    sqlGaveUp: 'Desistiu após várias tentativas',
    showSql: 'SQL',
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
