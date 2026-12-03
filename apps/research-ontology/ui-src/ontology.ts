export const messages = {
  ontology: { en: 'Project ontology', zh: '项目本体' },
  selectProject: { en: 'Open Ontology from Research Project → Materials.', zh: '请从研究项目的「资料 → 本体」打开。' },
  refresh: { en: 'Refresh Project ontology', zh: '刷新项目本体' },
  graph: { en: 'Graph', zh: '关系图' },
  canvas: { en: 'Relationship graph', zh: '关系图画布' },
  schema: { en: 'Schema', zh: '本体结构' },
  schemaCanvas: { en: 'Ontology graph', zh: '本体结构图' },
  schemaView: { en: 'Schema view', zh: '结构视图' },
  schemaGraph: { en: 'Class graph', zh: '类关系图' },
  table: { en: 'Table', zh: '表格' },
  version: { en: 'Schema v{version}', zh: '本体 v{version}' },
  classes: { en: 'Classes', zh: '概念类' },
  allClasses: { en: 'All classes', zh: '全部概念类' },
  propertyTypes: { en: 'Relation types', zh: '关系类型' },
  sameType: { en: 'Same type at both ends', zh: '两端类型须相同' },
  domain: { en: 'Domain', zh: '定义域' },
  range: { en: 'Range', zh: '值域' },
  property: { en: 'Relation', zh: '关系' },
  relationships: { en: 'Relationships', zh: '关系' },
  graphEdgeLabel: { en: '{predicate} · {count}', zh: '{predicate} · {count}' },
  clearFocus: { en: 'Clear focus', zh: '取消聚焦' },
  focusEntity: { en: 'Focus on {name}', zh: '聚焦 {name}' },
  neighbors: { en: 'Connected entities', zh: '相邻实体' },
  incoming: { en: 'Incoming', zh: '入向关系' },
  outgoing: { en: 'Outgoing', zh: '出向关系' },
  selfRelations: { en: 'Links to itself', zh: '关联自身' },
  search: { en: 'Find relationships', zh: '搜索关系' },
  searchHint: { en: 'Search', zh: '搜索' },
  type: { en: 'Type', zh: '类型' },
  status: { en: 'Status', zh: '状态' },
  filterType: { en: 'Concept type', zh: '概念类型' },
  filterReview: { en: 'Review status', zh: '审核状态' },
  allTypes: { en: 'All types', zh: '全部类型' },
  allStatuses: { en: 'All statuses', zh: '全部状态' },
  legend: { en: 'Graph legend', zh: '图例' },
  empty: { en: 'Ask the Project Agent to extract from a linked paper, then refresh.', zh: '让项目 Agent 从关联论文抽取关系，然后刷新。' },
  filterEmpty: { en: 'No matching relationships', zh: '没有匹配的关系' },
  loading: { en: 'Loading ontology…', zh: '正在加载本体…' },
  retry: { en: 'Retry', zh: '重试' },
  source: { en: 'p. {page} · lines {start}–{end}', zh: '第 {page} 页 · {start}–{end} 行' },
  evidence: { en: 'Evidence', zh: '原文证据' },
  evidenceCount: { en: 'Evidence items: {count}', zh: '{count} 条证据' },
  chooseEvidence: { en: 'Choose evidence', zh: '选择证据' },
  evidenceIndex: { en: 'Evidence {index}/{count}', zh: '证据 {index}/{count}' },
  fit: { en: 'Fit graph', zh: '适应画布' },
  zoomIn: { en: 'Zoom in', zh: '放大' },
  zoomOut: { en: 'Zoom out', zh: '缩小' },
  needs_review: { en: 'Needs review', zh: '待审核' },
  accepted: { en: 'Accepted', zh: '已接受' },
  rejected: { en: 'Rejected', zh: '已拒绝' },
  mixed: { en: 'Mixed review decisions', zh: '证据审核状态不一致' },
  accept: { en: 'Accept', zh: '接受' },
  reject: { en: 'Reject', zh: '拒绝' },
  study: { en: 'Study', zh: '研究' },
  method: { en: 'Method', zh: '方法' },
  research_domain: { en: 'Research domain', zh: '研究领域' },
  dataset: { en: 'Dataset', zh: '数据集' },
  metric: { en: 'Metric', zh: '指标' },
  result: { en: 'Result', zh: '结果' },
  uses: { en: 'uses', zh: '使用' },
  applies_to: { en: 'applies to', zh: '应用于' },
  evaluates: { en: 'evaluates', zh: '评估' },
  compares_with: { en: 'compares with', zh: '比较' },
  reports: { en: 'reports', zh: '报告' },
};

export type Translate = (key: string, values?: Record<string, string | number>) => string;
export type Decision = 'accepted' | 'rejected';
export type ReviewStatus = 'needs_review' | Decision;
export type Triple = { subject: string; subjectType: string; predicate: string; object: string; objectType: string };
export type PaperSource = { paperId: string; paperRevision: string; documentId: string; fileDigest: string; page: number; startLine: number; endLine: number };
export type Assertion = {
  id: string;
  triple: Triple;
  evidence: { source: PaperSource; title: string; quote: string };
  decision?: Decision | null;
};
export type Relation = { predicate: string; domain: string[]; range: string[]; sameType: boolean };
export type Ontology = { version: number; classes: string[]; relations: Relation[] };
export type Knowledge = { project: { id: string; title: string }; assertions: Assertion[]; ontology: Ontology };

export const reviewStatus = (row: Assertion): ReviewStatus => row.decision ?? 'needs_review';

export function retainDecisions(previous: Knowledge | null, loaded: Knowledge): Knowledge {
  if (previous?.project.id !== loaded.project.id) return loaded;
  const decisions = new Map(previous.assertions.map(row => [row.id, row.decision]));
  return { ...loaded, assertions: loaded.assertions.map(row => {
    const decision = decisions.get(row.id);
    return !row.decision && decision ? { ...row, decision } : row;
  })};
}
