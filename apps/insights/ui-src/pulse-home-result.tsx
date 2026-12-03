import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { openAppSession, useAppChat, useAppObject } from '@pero/app-sdk';
import { Disclosure, Badge, Button, Card, CardHeader, ContentPane, ContentSection, EmptyIllustration, EmptyState, InspectorHeader, ListRow, Split, SplitPane, contentLayout } from '@pero/app-sdk/ui';
import { cardKind, projectBrief } from './work-recap-model.mjs';
import { InsightsError } from './feedback';
import { RichText } from './rich-text';
import './pulse-home-result.css';

const copy = {
  zh: {
    engineering: '工程进展', research: '研究进展', title: 'Insights', summary: 'AI 工作摘要', findings: '关键结论', attention: '需要你决定', discussion: '继续讨论',
    openSession: '打开会话', ahead: '接下来', generatedAt: '生成于 {time}', personalEmpty: '暂无新的个人工作更新。', projectEmpty: '这次简报暂无需要关注的工作更新。',
    legacy: '这份历史简报尚无综合摘要，已有发现与来源仍可查看。',
    summaryNote: '关键结论可沿来源回查；会话完成不代表成果已验收。',
    discuss: '讨论这份简报', continueQuestion: '哪些工作可以继续？', verifyQuestion: '哪些结论还需要核对？',
    discussHint: '带上这份简报和原始来源，继续同一条讨论。',
    original: '原始简报', originalNote: '以下是保存的模型内容，不表示已重新核验当前状态。',
    generating: '正在更新简报，当前内容继续保留。',
    evidence: '依据', why: '为什么给你看', sources: '来源', handled: 'Agent 报告已完成', more: '查看依据',
    needs_you: '需要你', risk: '风险', change: '变化', done: '已完成', watch: '待复核', filtered: '已过滤',
    sessionSource: '会话', webSource: '网页', verify: '待验证事项', nothingToVerify: '这份简报未列出待验证事项。', unreviewed: '尚未整理。',
  },
  en: {
    engineering: 'Engineering', research: 'Research', title: 'Insights', summary: 'AI work summary', findings: 'Key findings', attention: 'Needs your decision', discussion: 'Continue the conversation',
    openSession: 'Open session', ahead: 'Ahead', generatedAt: 'Generated at {time}', personalEmpty: 'No new personal work updates.', projectEmpty: 'No project updates to highlight in this brief.',
    legacy: 'A summary is not available for this saved brief. Its findings and sources remain available.',
    summaryNote: 'Follow the sources to review each conclusion; a completed conversation is not result acceptance.',
    discuss: 'Discuss this brief', continueQuestion: 'Which work can continue?', verifyQuestion: 'Which conclusions still need checking?',
    discussHint: 'Continue with this brief and its original sources as context.',
    original: 'Original brief', originalNote: 'This is saved model content, not a fresh verification of the current state.',
    generating: 'Updating your brief. The current edition is kept.',
    evidence: 'Evidence', why: 'Why you are seeing this', sources: 'Sources', handled: 'Agent reported this done', more: 'View evidence',
    needs_you: 'Needs you', risk: 'Risk', change: 'Change', done: 'Done', watch: 'To review', filtered: 'Filtered',
    sessionSource: 'Session', webSource: 'Web source', verify: 'Items to verify', nothingToVerify: 'This brief lists no items to verify.', unreviewed: 'No review summary yet.',
  },
};

export type ResultCard = {
  id: string; topic?: string; topicType?: 'engineering' | 'research' | 'general'; kind?: string; title: string; conclusion?: string; body?: string; why?: string; impact?: string; handled?: boolean;
  entity?: { type?: string; id?: string; label: string; sessionId?: string } | null;
  action?: { label: string; sessionId?: string; prompt?: string } | null;
  sources?: { label: string; url?: string; sessionId?: string }[];
};
export type ResultBrief = {
  summary?: string; cards: ResultCard[]; tomorrow?: string;
};

function when(value: string | undefined, locale: 'zh' | 'en') {
  if (!value) return '';
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return '';
  return new Date().toDateString() === date.toDateString()
    ? date.toLocaleTimeString(locale === 'zh' ? 'zh-CN' : 'en-US', { hour: '2-digit', minute: '2-digit' })
    : date.toLocaleString(locale === 'zh' ? 'zh-CN' : 'en-US', { month: 'numeric', day: 'numeric', hour: '2-digit', minute: '2-digit' });
}

function Post({ card, t, locale }: { card: ResultCard; t: typeof copy.zh; locale: 'zh' | 'en' }) {
  const [open, setOpen] = useState(false), [busy, setBusy] = useState(false), [error, setError] = useState('');
  const detailId = useId(), chat = useAppChat();
  const kind = cardKind(card);
  const hasDetails = (!!card.conclusion && !!card.body) || !!card.why || card.handled;
  const objectNames: Record<string, string> = locale === 'zh'
    ? { session: '会话', pr: 'PR', issue: '问题', commit: '提交', file: '文件', meeting: '会议', automation: '自动化', branch: '分支', project: '项目' }
    : { session: 'Session', pr: 'PR', issue: 'Issue', commit: 'Commit', file: 'File', meeting: 'Meeting', automation: 'Automation', branch: 'Branch', project: 'Project' };
  const objectLabel = card.entity?.label === card.entity?.type ? objectNames[card.entity?.label ?? ''] : card.entity?.label;
  const act = (operation: () => Promise<unknown>) => {
    if (busy) return;
    setBusy(true); setError('');
    void operation().catch(reason => setError(String(reason))).finally(() => setBusy(false));
  };
  const action = card.action;
  const showMeta = !!card.sources?.length || hasDetails;
  return <article className="point-pulse-post" data-kind={kind}>
    <header className="point-pulse-post-head">
      <div className="point-pulse-post-title">
        <h3>{card.title}</h3>
        {objectLabel && <p className="point-pulse-object">{objectLabel}</p>}
      </div>
      <Badge tone={kind === 'needs_you' || kind === 'risk' ? 'warning' : kind === 'change' ? 'info' : 'neutral'}>{t[kind as keyof typeof t] || kind}</Badge>
    </header>
    {card.conclusion && <p className="point-pulse-body">{card.conclusion}</p>}
    {!card.conclusion && card.body && <RichText text={card.body} />}
    <div className="point-pulse-actions">
      {action && (action.sessionId || action.prompt) && <Button variant="link" disabled={busy} onClick={() => act(() => action.sessionId ? openAppSession(action.sessionId) : chat.compose(action.prompt!))}>{action.label}</Button>}
      {card.entity?.sessionId && card.entity.sessionId !== action?.sessionId && <Button variant="link" disabled={busy} onClick={() => act(() => openAppSession(card.entity!.sessionId!))}>{t.openSession}</Button>}
    </div>
    {showMeta && <div className="point-pulse-meta">
      {!!card.sources?.length && <div className="point-pulse-sources"><span>{t.sources}</span><ul>
        {card.sources.map((source, index) => <li key={index}>{source.sessionId
          ? <Button variant="link" disabled={busy} title={source.sessionId} onClick={() => act(() => openAppSession(source.sessionId!))}>{source.label === source.sessionId ? `${t.sessionSource} ${index + 1}` : source.label}</Button>
          : /^https?:\/\//i.test(source.url ?? '') ? <a href={source.url} title={source.url} target="_blank" rel="noopener noreferrer">{source.label === source.url ? `${t.webSource} ${index + 1}` : source.label}</a> : <span>{source.label}</span>}</li>)}
      </ul></div>}
      {hasDetails && <Button variant="ghost" aria-expanded={open} aria-controls={detailId} onClick={() => setOpen(!open)}>{t.more}</Button>}
    </div>}
    {error && <InsightsError error={error} locale={locale} context="action" />}
    {hasDetails && <div id={detailId} hidden={!open} className="point-pulse-detail">
      {card.conclusion && card.body && <section><h4>{t.evidence}</h4><RichText text={card.body} /></section>}
      {card.why && <section><h4>{t.why}</h4><RichText text={card.why} /></section>}
      {card.handled && <p>{t.handled}</p>}
    </div>}
  </article>;
}

function RegisterBrief({ brief, title }: { brief: ResultBrief; title: string }) {
  useAppObject({ id: 'insights-brief', kind: 'work-brief', label: title, state: brief });
  return null;
}

export function PulseHomeResult({ brief, createdAt, running, locale, notice, onDiscuss, header, supplement, fallback, embedded, projectProgress }: {
  brief: ResultBrief | null; createdAt?: string; running?: boolean; locale: 'zh' | 'en'; notice?: ReactNode;
  onDiscuss?: (action: { discuss: (question: string) => void; discussing: boolean; label: string } | null) => void;
  header?: ReactNode; supplement?: ReactNode; fallback?: ReactNode; embedded?: boolean; projectProgress?: string;
}) {
  const t = copy[locale], chat = useAppChat(), id = useId();
  const briefTitle = locale === 'zh' ? '工作简报' : 'Work brief';
  const [discussing, setDiscussing] = useState(false), [discussionError, setDiscussionError] = useState('');
  const [originalOpen, setOriginalOpen] = useState(false);
  const edition = projectBrief(brief ?? { cards: [] });
  const stamp = when(createdAt, locale);
  const summary = brief?.summary?.trim() ?? '';
  const populated = !!brief && (!!brief.cards.length || !!brief.tomorrow || !!summary);
  const discuss = (question: string) => {
    if (discussing) return;
    setDiscussing(true); setDiscussionError('');
    void chat.compose(question, { attachments: [chat.objectReference('insights-brief')] })
      .catch(reason => setDiscussionError(reason instanceof Error ? reason.message : String(reason)))
      .finally(() => setDiscussing(false));
  };
  const onDiscussRef = useRef(onDiscuss);
  onDiscussRef.current = onDiscuss;
  useEffect(() => {
    if (!brief) { onDiscussRef.current?.(null); return; }
    onDiscussRef.current?.({ discuss, discussing, label: t.discuss });
  }, [brief, discussing, t.discuss]);
  useEffect(() => () => onDiscussRef.current?.(null), []);
  const reading = !brief ? fallback : !populated
    ? <section className="point-insights-empty-result" aria-label={t.title}>
      {notice}
      <EmptyState icon={<EmptyIllustration kind="brief"/>} description={t.personalEmpty}/>
      {running && <p className="point-pulse-muted" role="status">{t.generating}</p>}
      {createdAt && <p className="point-pulse-generated">{t.generatedAt.replace('{time}', stamp)}</p>}
    </section>
    : <>
        {running && <p className="point-pulse-muted" role="status">{t.generating}</p>}
        <div className="point-brief-layout">
          <div className="point-brief-primary">
            <section className="point-brief-summary">
              <ContentSection id={`${id}-summary`} title={t.summary} actions={createdAt ? <p className="point-pulse-generated">{t.generatedAt.replace('{time}', stamp)}</p> : undefined}>
              {summary ? <><div className="point-brief-summary-text"><RichText text={summary} /></div><p className="point-brief-summary-note">{t.summaryNote}</p></>
                : <p className="point-brief-legacy-note">{t.legacy}</p>}
              </ContentSection>
            </section>
            {!!edition.needCards.length && <Card asChild tone="apricot" variant="soft" className="point-brief-attention"><aside aria-label={t.attention}>
              <ContentSection id={`${id}-attention`} title={t.attention}>
              {edition.needCards.map((card: ResultCard) => <Post key={card.id} card={card} t={t} locale={locale} />)}
              </ContentSection>
            </aside></Card>}
            {!!edition.cards.length && <section className="point-brief-findings">
              <ContentSection id={`${id}-findings`} title={t.findings}>
              <div className="point-brief-topics">{edition.topics.map(topic => {
                const key = `${topic.type}:${topic.label}`;
                const label = topic.type === 'general' ? topic.label || undefined : t[topic.type];
                const posts = <div className="point-pulse-feed">{topic.cards.map((card: ResultCard) => <Post key={card.id} card={card} t={t} locale={locale} />)}</div>;
                return <Card asChild key={key} className="point-brief-topic"><section aria-label={label}>
                  <CardHeader tone={topic.type === 'engineering' ? 'blue' : topic.type === 'research' ? 'apricot' : 'neutral'}>
                    <h2 className="point-brief-topic-title">{label || t.findings}</h2>
                  </CardHeader>
                  {posts}
                </section></Card>;
              })}</div>
              </ContentSection>
            </section>}
          </div>
        </div>
      </>;
  const registeredBrief = brief ? <RegisterBrief brief={brief} title={briefTitle} /> : null;
  const discussion = <section className="point-brief-discussion" aria-label={t.discussion}>
    {!embedded && <p>{t.discussHint}</p>}
    <div className="point-brief-questions">{[t.continueQuestion, t.verifyQuestion].map(question => <ListRow key={question} title={question} onOpen={discussing ? undefined : () => discuss(question)} />)}</div>
    {discussionError && <InsightsError error={discussionError} locale={locale} context="action" />}
    {brief?.tomorrow && <div className="point-pulse-ahead"><ContentSection id={`${id}-ahead`} title={t.ahead}><ul>{brief.tomorrow.split(/\n+/).filter(line => line.trim()).map((line, index) => <li key={index}>{line}</li>)}</ul></ContentSection></div>}
    <Disclosure variant="inline" className="point-insights-diagnostics" onOpenChange={setOriginalOpen} summary={<>{t.original}</>}>
      {originalOpen && <><p>{t.originalNote}</p><pre>{JSON.stringify(brief, null, 2)}</pre></>}
    </Disclosure>
  </section>;
  if (embedded) {
    const progress = edition.cards.filter((card: ResultCard) => ['change', 'done'].includes(cardKind(card)));
    const pending = [...edition.needCards, ...edition.cards.filter((card: ResultCard) => ['risk', 'watch'].includes(cardKind(card)))];
    const hasProgress = !!summary || progress.length > 0;
    return <>
      {registeredBrief}
      {notice}
      {projectProgress && <p className="point-insights-start-copy">{projectProgress}</p>}
      {running && brief && <p className="point-pulse-muted" role="status">{t.generating}</p>}
      {!brief ? fallback : !hasProgress ? <p className="point-insights-start-copy">{t.projectEmpty}</p> : <>
        {summary && <div className="point-brief-summary-text"><RichText text={summary} /></div>}
        {!!progress.length && <div className="point-pulse-feed">{progress.map((card: ResultCard) => <Post key={card.id} card={card} t={t} locale={locale} />)}</div>}
      </>}
      {brief && createdAt && <p className="point-pulse-generated">{t.generatedAt.replace('{time}', stamp)}</p>}
      <div className="point-project-verification">
        <ContentSection id={`${id}-verification`} title={t.verify}>
          {pending.length ? <div className="point-pulse-feed">{pending.map((card: ResultCard) =>
            <Post key={card.id} card={card} t={t} locale={locale} />)}</div>
            : <p className="point-insights-start-copy">{brief ? t.nothingToVerify : t.unreviewed}</p>}
        </ContentSection>
      </div>
      {populated && <div className="point-embedded-brief-discussion">
        <ContentSection id={`${id}-discussion`} title={t.discussion}>{discussion}</ContentSection>
      </div>}
    </>;
  }

  return <>
    {registeredBrief}
    <Split key="insights-brief-shell" className="point-insights-split" storageKey="pero.insights.brief-inspector" collapseBelow={contentLayout.collapseBelow}>
    <SplitPane id="insights-brief-read" min={contentLayout.mainMin} as="section">
      <ContentPane id="insights-brief" label={briefTitle} as="div" surface="workspace" inset="compact" scroll="pane" header={header}>
        {reading}
        {supplement}
      </ContentPane>
    </SplitPane>
    <SplitPane hidden={!populated} id="insights-brief-inspector" as="aside" aria-label={t.discussion} size={contentLayout.inspectorWidth} min={contentLayout.inspectorMin} resizeLabel={locale === 'zh' ? '调整讨论栏宽度' : 'Resize discussion'}>
      <ContentPane id="insights-brief-context" label={t.discussion} as="div" surface="reading" inset="compact" scroll="pane"
        header={<InspectorHeader identity={briefTitle} title={t.discussion} />}>
        <div className="point-brief-inspector">
          {notice}
          {discussion}
        </div>
      </ContentPane>
    </SplitPane>
    </Split>
  </>;
}
