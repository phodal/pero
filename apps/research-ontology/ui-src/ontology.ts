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
  schemaSummary: { en: 'Schema v{version}: {classes} classes, {relations} relation types', zh: '本体 v{version}：{classes} 个概念类，{relations} 种关系' },
  schemaDetails: { en: 'Definition', zh: '定义' },
  schemaHint: { en: 'Choose a class or relation type to see its definition.', zh: '选择概念类或关系类型查看定义。' },
  identifier: { en: 'Identifier', zh: '标识' },
  constraint: { en: 'Constraint', zh: '约束' },
  usageCount: { en: 'Assertions in this Project: {count}', zh: '项目中 {count} 条断言' },
  classInstances: { en: 'Project instances', zh: '项目实例' },
  noClassInstances: { en: 'No instances of this class in this Project.', zh: '此项目中暂无该类型的实例。' },
  stableInstance: { en: 'Stable object', zh: '稳定对象' },
  candidateInstance: { en: 'Unaligned candidate', zh: '未对齐候选' },
  entityCount: { en: 'Entities in this Project: {count}', zh: '项目中 {count} 个实体' },
  asDomain: { en: 'As domain', zh: '作为定义域' },
  asRange: { en: 'As range', zh: '作为值域' },
  domain: { en: 'Domain', zh: '定义域' },
  range: { en: 'Range', zh: '值域' },
  property: { en: 'Relation', zh: '关系' },
  relationships: { en: 'Relationships', zh: '关系' },
  graphEdgeLabel: { en: '{predicate} ({count})', zh: '{predicate}（{count}）' },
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
  legendNodes: { en: 'Entity identity', zh: '实体身份' },
  legendEdges: { en: 'Relationship review', zh: '关系审核' },
  legendReviewed: { en: 'Accepted or pending', zh: '已接受或待审核' },
  openObjectOf: { en: 'Open the object page of {name}', zh: '打开 {name} 的对象页' },
  relationEnds: { en: 'Relationship ends', zh: '关系两端' },
  empty: { en: 'Ask the Project Agent to extract from a linked paper, then refresh.', zh: '让项目 Agent 从关联论文抽取关系，然后刷新。' },
  filterEmpty: { en: 'No matching relationships', zh: '没有匹配的关系' },
  loading: { en: 'Loading ontology…', zh: '正在加载本体…' },
  retry: { en: 'Retry', zh: '重试' },
  loadFailed: { en: 'Could not load the Project ontology', zh: '无法加载项目本体' },
  refreshFailed: { en: 'Refresh failed. Showing the last loaded ontology. {error}', zh: '刷新失败，仍显示上次加载的本体。{error}' },
  sourceFailed: { en: 'Could not open the source: {error}', zh: '无法打开原文：{error}' },
  emptyHeading: { en: 'No relationships yet', zh: '还没有关系' },
  filterEmptyHint: { en: 'Change the search or filters to see more relationships.', zh: '调整搜索或筛选条件以查看更多关系。' },
  clearFilters: { en: 'Clear filters', zh: '清除筛选' },
  schemaEmpty: { en: 'This Project ontology has no classes yet.', zh: '此项目本体还没有类型。' },
  noObjectOpen: { en: 'No object open', zh: '未打开对象' },
  openGraph: { en: 'Open Graph', zh: '打开关系图' },
  source: { en: 'p. {page}, lines {start}–{end}', zh: '第 {page} 页，{start}–{end} 行' },
  evidence: { en: 'Evidence', zh: '原文证据' },
  evidenceCount: { en: 'Evidence items: {count}', zh: '{count} 条证据' },
  chooseEvidence: { en: 'Choose evidence', zh: '选择证据' },
  evidenceIndex: { en: 'Evidence {index}/{count}', zh: '证据 {index}/{count}' },
  evidenceHint: { en: '{status}: {source}', zh: '{status}：{source}' },
  fit: { en: 'Fit graph', zh: '适应画布' },
  zoomIn: { en: 'Zoom in', zh: '放大' },
  zoomOut: { en: 'Zoom out', zh: '缩小' },
  zoomReading: { en: 'Zoom {percent}%', zh: '缩放 {percent}%' },
  focusReading: { en: '{name}: relationships {relations}, evidence items {evidence}', zh: '{name}：{relations} 条关系，{evidence} 条证据' },
  relationsReading: { en: 'relationships', zh: '关系' },
  evidenceReading: { en: 'evidence', zh: '证据' },
  backToGraph: { en: 'Back to graph', zh: '返回关系图' },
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
  object: { en: 'Object', zh: '对象' },
  objectPage: { en: 'Object page', zh: '对象页' },
  openObject: { en: 'Open object page', zh: '打开对象页' },
  objects: { en: 'Project objects', zh: '项目对象' },
  searchObjects: { en: 'Search objects', zh: '搜索对象' },
  noMatchingObjects: { en: 'No matching objects', zh: '没有匹配的对象' },
  noProjectObjects: { en: 'No objects in this project yet', zh: '项目中还没有对象' },
  chooseObject: { en: 'Select an object or explore the relationship graph.', zh: '选择一个对象，或浏览关系图。' },
  chooseRelation: { en: 'Choose relationship', zh: '选择关系' },
  fullGraph: { en: 'Full graph', zh: '完整图谱' },
  localGraph: { en: 'Local graph', zh: '局部图谱' },
  readOriginal: { en: 'Open source', zh: '查看原文' },
  pendingEdgeLabel: { en: '{predicate} · Needs review', zh: '{predicate} · 待审核' },
  closeEvidence: { en: 'Close evidence', zh: '关闭证据' },
  inspectEvidence: { en: 'Inspect evidence', zh: '查看证据' },
  noReviewedRelationships: { en: 'No reviewed relationships yet.', zh: '还没有审核过的关系。' },
  datasetUnaligned: { en: 'No ontology object is aligned with this dataset yet.', zh: '还没有本体对象与此数据集对齐。' },
  objectLoading: { en: 'Loading object…', zh: '正在加载对象…' },
  objectRefreshFailed: { en: 'Refresh failed. Showing the last loaded object. {error}', zh: '刷新失败，仍显示上次加载的对象。{error}' },
  objectLoadFailed: { en: 'Could not load this object', zh: '无法加载此对象' },
  verified: { en: 'Verified identity', zh: '已核实身份' },
  candidate: { en: 'Same-name candidate', zh: '同名候选' },
  unaligned: { en: 'Unaligned', zh: '未对齐' },
  candidateTag: { en: '{name} (same name)', zh: '{name}（同名）' },
  unalignedTag: { en: '{name} (unaligned)', zh: '{name}（未对齐）' },
  keyProperties: { en: 'Key properties', zh: '关键属性' },
  assertions: { en: 'Assertions', zh: '断言' },
  papers: { en: 'Papers', zh: '论文' },
  identifiers: { en: 'Identifiers', zh: '标识符' },
  datasetId: { en: 'Dataset ID', zh: '数据集 ID' },
  referenceCount: { en: 'Assertions: {count}', zh: '{count} 条断言' },
  noReferences: { en: 'No references', zh: '暂无引用' },
  reviewCount: { en: '{status}: {count}', zh: '{status}：{count}' },
  objectId: { en: 'Object ID', zh: '对象 ID' },
  identity: { en: 'Identity', zh: '身份' },
  unresolvedLabel: { en: 'Unresolved name from v1 assertions', zh: '来自 v1 断言的未解析名称' },
  owner: { en: 'Owner', zh: '来源 App' },
  noOwner: { en: 'Project concept', zh: '项目概念' },
  ownerUnlinked: { en: 'No longer linked to this Project', zh: '已不再关联到此项目' },
  datasetName: { en: 'Dataset', zh: '数据集' },
  alignedVersion: { en: 'Aligned version', zh: '对齐版本' },
  linkedVersion: { en: 'Project now links', zh: '项目当前关联' },
  sha256: { en: 'SHA-256', zh: 'SHA-256' },
  availability: { en: 'File', zh: '文件' },
  present: { en: 'Stored', zh: '已保存' },
  missing: { en: 'Missing', zh: '缺失' },
  changed: { en: 'Changed on disk', zh: '磁盘上已变化' },
  archivedDataset: { en: 'Archived', zh: '已归档' },
  openInData: { en: 'Open in Data', zh: '在数据中打开' },
  datasetVersion: { en: 'Dataset version {version}', zh: '数据集版本 {version}' },
  evidenceAndReferences: { en: 'Evidence and references', zh: '证据与引用' },
  evidenceEmpty: { en: 'No assertion references this object any more.', zh: '目前没有断言引用此对象。' },
  reviewHistory: { en: 'Review history', zh: '审核历史' },
  historyList: { en: 'Review history, newest first', zh: '审核历史，最新在前' },
  historyEmpty: { en: 'No review actions yet. Accepting, rejecting or aligning a reference records who acted, when and why.', zh: '暂无审核记录。接受、拒绝或对齐引用后，这里会记录操作人、时间与理由。' },
  outgoingEmpty: { en: 'No outgoing relationships', zh: '暂无出向关系' },
  incomingEmpty: { en: 'No incoming relationships', zh: '暂无入向关系' },
  actorLocalProfile: { en: 'You (this profile)', zh: '你（本机资料）' },
  eventAccept: { en: 'Accepted', zh: '接受' },
  eventReject: { en: 'Rejected', zh: '拒绝' },
  eventRevert: { en: 'Reverted the decision', zh: '撤回决定' },
  eventCreate: { en: 'Created this object from the {end} end', zh: '以{end}新建此对象' },
  eventMerge: { en: 'Merged the {end} end into this object', zh: '将{end}合并到此对象' },
  eventCreateName: { en: 'Created an object from the {end} end', zh: '以{end}新建对象' },
  eventMergeName: { en: 'Merged the {end} end into an object', zh: '将{end}合并到已有对象' },
  eventUnlink: { en: 'Unlinked the {end} end', zh: '解除{end}的对齐' },
  eventLegacy: { en: 'Earlier decision: {decision}', zh: '早期决定：{decision}' },
  legacyUnrecorded: { en: 'Made before review records were kept; actor, time and reason were not recorded', zh: '在保留审核记录之前做出，未记录操作人、时间与理由' },
  notApplied: { en: 'Not applied', zh: '未生效' },
  invalidAlreadyDecided: { en: 'This assertion already had a decision, so it was not decided again', zh: '此断言已有审核决定，不能再次决定' },
  invalidNoDecision: { en: 'This assertion had no decision to revert', zh: '此断言没有可撤回的审核决定' },
  invalidAlreadyAligned: { en: 'This reference was already aligned to another object', zh: '此引用已对齐到其他对象' },
  invalidNotAligned: { en: 'This reference was not aligned to that object', zh: '此引用并未对齐到该对象' },
  invalidUnknownAssertion: { en: 'The record names an assertion this Project does not have', zh: '记录指向的断言不在此项目中' },
  invalidUnknownObject: { en: 'The record links an object this Project does not have', zh: '记录关联的对象不在此项目中' },
  invalidTypeMismatch: { en: 'The object’s type does not match this reference', zh: '对象类型与此引用不符' },
  invalidDuplicateAssertion: { en: 'Several saved assertions share this ID', zh: '多条已保存的断言使用了同一 ID' },
  invalidUnknown: { en: 'This record does not fit the Project’s review log', zh: '此记录与项目的审核记录不符' },
  invalidRecordsChip: { en: 'Records not applied: {count}', zh: '{count} 条记录未生效' },
  invalidRecords: {
    en: '{count} saved review records do not fit this Project’s log and were not applied. The file may have been edited outside Pero.',
    zh: '有 {count} 条已保存的审核记录与此项目的记录不符，未生效。该文件可能在 Pero 之外被修改。',
  },
  subject: { en: 'subject', zh: '主语' },
  objectEnd: { en: 'object', zh: '宾语' },
  otherAssertion: { en: 'assertion {id}', zh: '断言 {id}' },
  revert: { en: 'Revert', zh: '撤回' },
  reason: { en: 'Reason', zh: '理由' },
  reasonHint: { en: 'Why are you making this decision?', zh: '为什么做出这个决定？' },
  confirm: { en: 'Confirm', zh: '确认' },
  cancel: { en: 'Cancel', zh: '取消' },
  close: { en: 'Close', zh: '关闭' },
  acceptTitle: { en: 'Accept assertion', zh: '接受断言' },
  rejectTitle: { en: 'Reject assertion', zh: '拒绝断言' },
  revertTitle: { en: 'Revert review decision', zh: '撤回审核决定' },
  unlinkEnd: { en: 'Unlink {end}', zh: '解除{end}对齐' },
  unlinkEndLabel: { en: 'Unlink {end}: {assertion}', zh: '解除{end}对齐：{assertion}' },
  referenceEnd: { en: '{assertion} (as {end})', zh: '{assertion}（作为{end}）' },
  unlinkTitle: { en: 'Unlink from this object', zh: '解除与此对象的对齐' },
  align: { en: 'Align identity', zh: '对齐身份' },
  identityReview: { en: 'Identity review', zh: '身份对齐' },
  alignRule: { en: 'Choose an existing object or create a new one, then give a reason. Nothing merges by name.', zh: '选择已有对象或另建对象，再写明理由。不会按名称自动合并。' },
  unresolvedName: { en: 'Unresolved name', zh: '未解析名称' },
  existingObjects: { en: 'Existing objects of this type', zh: '同类型的已有对象' },
  noCandidates: { en: 'No object of this type exists yet. Create one to give this name a stable identity.', zh: '还没有此类型的对象。另建对象后，此名称才有稳定身份。' },
  moreEvidence: { en: 'Other evidence items: {count}', zh: '另有 {count} 条证据' },
  candidateOwner: { en: '{name}, version {version}', zh: '{name}，版本 {version}' },
  mergeSelected: { en: 'Merge into selected object', zh: '合并到所选对象' },
  alignReferences: { en: 'References to align', zh: '要对齐的引用' },
  mergeExisting: { en: 'Merge into an existing object', zh: '合并到已有对象' },
  createNew: { en: 'Create a new object', zh: '另建对象' },
  targetObject: { en: 'Object', zh: '对象' },
  sameName: { en: 'Same name', zh: '同名' },
  objectName: { en: 'Name', zh: '名称' },
  ownerChoice: { en: 'Linked dataset', zh: '关联的数据集' },
  noOwnerChoice: { en: 'No App owner', zh: '不关联 App 对象' },
  datasetVersionTaken: { en: 'Dataset version {version}, already an object', zh: '数据集版本 {version}，已有对象' },
  targetHint: { en: '{owner}, object ID {id}', zh: '{owner}，对象 ID {id}' },
  targetHintSameName: { en: 'Same name. {owner}, object ID {id}', zh: '同名。{owner}，对象 ID {id}' },
};

export type Translate = (key: string, values?: Record<string, string | number>) => string;
export type Decision = 'accepted' | 'rejected';
export type ReviewStatus = 'needs_review' | Decision;
export type ReviewChoice = 'accept' | 'reject' | 'revert';
export type End = 'subject' | 'object';
export type Triple = { subject: string; subjectType: string; predicate: string; object: string; objectType: string };
type PaperSource = { kind?: 'paper'; paperId: string; paperRevision: string; documentId: string; fileDigest: string; page: number; startLine: number; endLine: number };
export type EvidenceSource = PaperSource | { kind: 'material'; id: string; sha256: string; url: string; startByte: number; endByte: number };
export type ObjectKey = { kind: 'object'; id: string } | { kind: 'label'; conceptType: string; label: string };
export type IdentityStatus = 'verified' | 'candidate' | 'unaligned';
export type Endpoint = { key: ObjectKey; label: string; conceptType: string; status: IdentityStatus };
export type Assertion = {
  id: string;
  triple: Triple;
  evidence: { source: EvidenceSource; title: string; quote: string };
  decision?: Decision | null;
  legacyDecision?: Decision | null;
  subject: Endpoint;
  object: Endpoint;
};
export type OwnerRef = { app: string; kind: string; id: string; revision: string };
export type OntologyObject = { id: string; conceptType: string; label: string; owner?: OwnerRef };
export type Relation = { predicate: string; domain: string[]; range: string[]; sameType: boolean };
export type Ontology = { version: number; classes: string[]; relations: Relation[] };
/** A saved log record the Host fold could not apply; it changed nothing. */
export type InvalidRecord = { index: number; assertionId: string; error: string };
export type Knowledge = {
  project: { id: string; title: string }; assertions: Assertion[]; ontology: Ontology;
  objects: OntologyObject[]; invalidRecords: InvalidRecord[]; revision: number;
};
export type ReviewSummary = { needsReview: number; accepted: number; rejected: number };
export type Neighbor = { endpoint: Endpoint; evidenceCount: number; review: ReviewSummary };
export type PredicateGroup = { predicate: string; neighbors: Neighbor[] };
export type ReviewAction =
  | { kind: 'accept' | 'reject' | 'revert' }
  | { kind: 'link'; end: End; objectId: string; created: boolean }
  | { kind: 'unlink'; end: End; objectId: string };
export type ReviewRecord = { assertionId: string; action: ReviewAction; actor: { kind: 'local_profile' }; atMs: number; reason: string };
export type HistoryEntry = ReviewRecord & { invalid?: string };
export type OwnerView = {
  reference: OwnerRef; linkedRevision: string | null; location: string | null; name: string | null;
  sha256: string | null; availability: 'present' | 'missing' | 'changed' | null; archived: boolean; error: string | null;
};
export type ObjectPage = {
  key: ObjectKey; label: string; conceptType: string; identity: IdentityStatus; object: OntologyObject | null;
  review: ReviewSummary; candidates: { object: OntologyObject; sameName: boolean }[];
  outgoing: PredicateGroup[]; incoming: PredicateGroup[]; references: Assertion[]; history: HistoryEntry[];
  owner: OwnerView | null; ownerChoices: OwnerView[];
};
export type AlignTarget = { kind: 'existing'; objectId: string } | { kind: 'new'; label: string; owner: { app: string; kind: string; id: string } | null };

export const reviewStatus = (row: Assertion): ReviewStatus => row.decision ?? 'needs_review';

/** One stable node ID per aligned object or unresolved v1 name. A name is the Host key's exact type and label, never a normalized form. */
export const keyId = (key: ObjectKey) => key.kind === 'object' ? 'object:' + key.id : 'label:' + JSON.stringify([key.conceptType, key.label]);

export const assertionText = (row: Assertion, t: Translate) => `${row.subject.label} ${t(row.triple.predicate)} ${row.object.label}`;
export const endName = (end: End, t: Translate) => t(end === 'subject' ? 'subject' : 'objectEnd');
/** Names one end of one assertion, so both ends of a self-relation stay distinguishable. */
export const referenceEndText = (row: Assertion, end: End, t: Translate) =>
  t('referenceEnd', {assertion: assertionText(row, t), end: endName(end, t)});
export const unlinkEndLabel = (row: Assertion, end: End, t: Translate) =>
  t('unlinkEndLabel', {assertion: assertionText(row, t), end: endName(end, t)});

/** The Host accepts at most this many references in one alignment. */
export const MAX_ALIGNED_ENDS = 32;

/** The ends of each assertion that currently resolve to `key`. */
export function referenceEnds(references: Assertion[], key: ObjectKey): { assertionId: string; end: End }[] {
  const id = keyId(key);
  return references.flatMap(row => (['subject', 'object'] as const)
    .filter(end => keyId(row[end].key) === id).map(end => ({ assertionId: row.id, end })));
}

/**
 * The page the Object tab shows: the object or name the person chose, else the object aligned
 * with the dataset the App was opened for. It follows every snapshot, so a dataset aligned later
 * by an action or a refresh appears without reopening the App.
 */
export function objectPageKey(chosen: ObjectKey | null, objects: OntologyObject[], dataset?: string): ObjectKey | null {
  if (chosen) return chosen;
  const object = dataset && objects.find(item => item.owner?.app === 'data' && item.owner.kind === 'dataset' && item.owner.id === dataset);
  return object ? {kind: 'object', id: object.id} : null;
}

/**
 * The object page to open after an alignment. A failed alignment (`null`) opens nothing, so the
 * dialog, the selected references and the entered reason stay where the person left them.
 * An alignment that finishes after the App location changed opens nothing either, so the new
 * location keeps its own object page.
 */
export function alignedObjectKey(
  target: AlignTarget, before: OntologyObject[], result: Knowledge | null, startSequence: number, currentSequence: number,
): ObjectKey | null {
  if (!result || startSequence !== currentSequence) return null;
  const known = new Set(before.map(object => object.id));
  const id = target.kind === 'existing' ? target.objectId : result.objects.find(object => !known.has(object.id))?.id;
  return id ? {kind: 'object', id} : null;
}

/** An alignment the Host has verified: the key it moved names `from`, which had `identity`, into the object `into`. */
export type VerifiedAlignment = { from: string; into: string; identity: IdentityStatus; sequence: number };

/**
 * Whether the Host's snapshot after an alignment shows every aligned end resolving to `key` as a verified identity.
 * Only then does a ring settle from dashed to solid: the motion follows the domain, not the request returning.
 */
export function alignmentVerified(result: Knowledge, ends: { assertionId: string; end: End }[], key: ObjectKey): boolean {
  const id = keyId(key);
  return ends.length > 0 && ends.every(({assertionId, end}) => {
    const endpoint = result.assertions.find(row => row.id === assertionId)?.[end];
    return endpoint?.status === 'verified' && keyId(endpoint.key) === id;
  });
}

/** Decisions on the assertions that resolve to `key` at either end. */
export function keyReview(assertions: Assertion[], key: ObjectKey): ReviewSummary {
  const id = keyId(key);
  const summary: ReviewSummary = {needsReview: 0, accepted: 0, rejected: 0};
  for (const row of assertions) {
    if (keyId(row.subject.key) !== id && keyId(row.object.key) !== id) continue;
    const status = reviewStatus(row);
    summary[status === 'needs_review' ? 'needsReview' : status] += 1;
  }
  return summary;
}

export type HistoryKind = 'accept' | 'reject' | 'revert' | 'create' | 'merge' | 'unlink' | 'invalid';

/** How the timeline marks a saved record. A record the fold did not apply is marked as such, whatever it tried. */
export function historyKind(entry: HistoryEntry): HistoryKind {
  if (entry.invalid) return 'invalid';
  const action = entry.action;
  return action.kind === 'link' ? (action.created ? 'create' : 'merge') : action.kind;
}

/** The Host fold's reasons for refusing a saved record (`project_ontology/review.rs`), by their exact wording. */
const invalidReasons: Record<string, string> = {
  'This assertion already has a review decision. Revert it before deciding again.': 'invalidAlreadyDecided',
  'This assertion has no review decision to revert': 'invalidNoDecision',
  'This reference is already aligned. Unlink it before choosing another object.': 'invalidAlreadyAligned',
  'This reference is not aligned to that object': 'invalidNotAligned',
  'The record names an assertion this Project does not have': 'invalidUnknownAssertion',
  'The record links an object this Project does not have': 'invalidUnknownObject',
  'The object type does not match this reference': 'invalidTypeMismatch',
  'Several saved assertions share this ID. Fix the Project ontology file before acting on it.': 'invalidDuplicateAssertion',
};

/** The message key for why a saved record was not applied; a reason the App does not know is `invalidUnknown`. */
export const invalidReason = (error: string) => invalidReasons[error] ?? 'invalidUnknown';

const timeUnits: [Intl.RelativeTimeFormatUnit, number][] = [
  ['year', 365 * 86_400_000], ['month', 30 * 86_400_000], ['week', 7 * 86_400_000], ['day', 86_400_000], ['hour', 3_600_000], ['minute', 60_000],
];

/** `atMs` relative to `nowMs` in the largest whole unit, e.g. "3 days ago"; under a minute reads as now. */
export function relativeTime(atMs: number, nowMs: number, locale: string): string {
  const format = new Intl.RelativeTimeFormat(locale, {numeric: 'auto'});
  const difference = atMs - nowMs;
  const unit = timeUnits.find(([, size]) => Math.abs(difference) >= size);
  return unit ? format.format(Math.trunc(difference / unit[1]), unit[0]) : format.format(0, 'second');
}

/** The Host only appends, so a smaller revision is an older snapshot. */
export function newerKnowledge(previous: Knowledge | null, loaded: Knowledge): Knowledge {
  return previous?.project.id === loaded.project.id && previous.revision > loaded.revision ? previous : loaded;
}
