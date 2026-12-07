/**
 * The fake behind `/host/project-ontology`. It folds a small review log into the JSON the Rust
 * Host returns (`view`, `object`, `review`, `align`, `unlink`), so the real App UI renders it.
 */
import { createServer } from 'node:http';

export const PROJECT_ID = 'proj-gnn-review';
export const DATASET_ID = 'ds-' + '5e1a'.repeat(8);
export const MEASUREMENTS = 'obj-' + 'a1c3'.repeat(8);
export const QM9 = 'obj-' + 'b2d4'.repeat(8);
const MEASUREMENTS_VERSION = '7f3e'.repeat(8);
const QM9_DATASET = 'ds-' + '9c0b'.repeat(8), QM9_VERSION = '41aa'.repeat(8);
const CALIBRATED = 'ds-' + 'c4e2'.repeat(8), CALIBRATED_VERSION = '0d9f'.repeat(8);
/** The browser clock is frozen here so relative times stay stable. */
export const NOW = Date.UTC(2026, 11, 6, 8, 0);
const at = (month, day, hour, minute) => Date.UTC(2026, month - 1, day, hour - 8, minute);

const schema = {
  version: 1,
  classes: ['study', 'method', 'research_domain', 'dataset', 'metric', 'result'],
  relations: [
    {predicate: 'uses', domain: ['study', 'method'], range: ['method', 'dataset', 'metric'], sameType: false},
    {predicate: 'applies_to', domain: ['study', 'method'], range: ['research_domain', 'dataset'], sameType: false},
    {predicate: 'evaluates', domain: ['study', 'method'], range: ['method', 'result', 'metric'], sameType: false},
    {predicate: 'compares_with', domain: ['method', 'dataset', 'metric', 'result'], range: ['method', 'dataset', 'metric', 'result'], sameType: true},
    {predicate: 'reports', domain: ['study'], range: ['result', 'metric'], sameType: false},
  ],
};

const papers = {
  gt: {title: 'Graph Transformers for Molecular Property Prediction', paperId: 'paper-graph-transformer', paperRevision: 'rev-3', documentId: 'pdf-main', fileDigest: '3b'.repeat(32)},
  mpnn: {title: 'Benchmarking Message Passing Networks on Measured Spectra', paperId: 'paper-mpnn-benchmark', paperRevision: 'rev-1', documentId: 'pdf-main', fileDigest: '8e'.repeat(32)},
};
const evidence = (paper, page, startLine, endLine, quote) => {
  const {title, ...source} = papers[paper];
  return {source: {kind: 'paper', ...source, page, startLine, endLine}, title, quote};
};
const triple = (subject, subjectType, predicate, object, objectType) => ({subject, subjectType, predicate, object, objectType});
const STUDY = 'GNN 基准研究 2025', GT = 'Graph Transformer', MPNN = 'Message Passing Neural Network';

function initialState() {
  const assertions = [
    {id: 'as-01', triple: triple(STUDY, 'study', 'uses', GT, 'method'), evidence: evidence('gt', 2, 14, 17, 'We adopt a Graph Transformer backbone with 12 attention layers for all molecular property tasks.')},
    {id: 'as-02', triple: triple(GT, 'method', 'uses', 'Measurements', 'dataset'), evidence: evidence('gt', 5, 3, 8, 'The Graph Transformer is trained on the Measurements dataset collected from 2,431 calibrated spectra.')},
    {id: 'as-03', triple: triple(GT, 'method', 'evaluates', 'MAE', 'metric'), evidence: evidence('gt', 6, 21, 24, 'We report mean absolute error (MAE) on the held-out split for every target property.')},
    {id: 'as-04', triple: triple(MPNN, 'method', 'uses', 'Measurements', 'dataset'), evidence: evidence('mpnn', 3, 9, 12, 'Our message passing baseline uses the Measurements set released with the spectroscopy benchmark.')},
    {id: 'as-05', triple: triple(MPNN, 'method', 'compares_with', GT, 'method'), evidence: evidence('mpnn', 7, 30, 33, 'Compared with attention-based encoders, message passing remains competitive on small molecules.')},
    {id: 'as-06', triple: triple(GT, 'method', 'applies_to', 'QM9', 'dataset'), evidence: evidence('gt', 4, 11, 13, 'We additionally apply the model to QM9 to compare with prior molecular benchmarks.')},
    {id: 'as-07', triple: triple(STUDY, 'study', 'reports', 'MAE', 'metric'), evidence: evidence('gt', 8, 2, 5, 'Across all twelve targets the study reports MAE together with standard deviations over five seeds.')},
    {id: 'as-08', legacyDecision: 'rejected', triple: triple(STUDY, 'study', 'uses', 'Measurements', 'dataset'), evidence: evidence('mpnn', 2, 40, 42, 'Earlier work used raw measurements without calibration, which we do not repeat here.')},
    {id: 'as-09', triple: triple('Random Forest', 'method', 'uses', 'Measurements', 'dataset'), evidence: evidence('mpnn', 9, 5, 7, 'A random forest on hand-crafted descriptors is fitted to the uncalibrated measurements.')},
    {id: 'as-10', legacyDecision: 'accepted', triple: triple(STUDY, 'study', 'applies_to', 'Measurements', 'dataset'), evidence: evidence('gt', 3, 18, 20, 'The study applies every model to the Measurements dataset described in Section 3.')},
    {id: 'as-11', triple: triple('Measurements', 'dataset', 'compares_with', 'QM9', 'dataset'), evidence: evidence('gt', 4, 26, 29, 'Unlike QM9, Measurements contains experimental rather than computed properties.')},
    {id: 'as-12', triple: triple(GT, 'method', 'evaluates', 'MAE 降低 18%', 'result'), evidence: evidence('gt', 9, 7, 9, 'The Graph Transformer lowers MAE by 18% relative to the strongest message passing baseline.')},
    {id: 'as-13', triple: triple(MPNN, 'method', 'evaluates', 'MAE', 'metric'), evidence: evidence('mpnn', 6, 12, 14, 'Message passing models are evaluated by MAE in electronvolts.')},
  ];
  const record = (assertionId, action, time, reason) => ({assertionId, action, actor: {kind: 'local_profile'}, atMs: time, reason});
  const link = (end, objectId, created) => ({kind: 'link', end, objectId, created});
  const history = [
    record('as-06', link('object', QM9, true), at(11, 20, 10, 0), '与数据 App 中的 QM9 冻结版本对应'),
    record('as-06', {kind: 'accept'}, at(11, 20, 10, 5), '原文第 4 页明确写出应用于 QM9'),
    record('as-12', {kind: 'accept'}, at(11, 21, 15, 30), '结果与表 2 一致'),
    record('as-02', link('object', MEASUREMENTS, true), at(11, 28, 9, 12), '新建对象，对应数据 App 中 Measurements 的冻结版本'),
    record('as-09', link('object', MEASUREMENTS, false), at(11, 28, 9, 15), '看起来是同一份测量数据，先合并到已有对象'),
    record('as-01', {kind: 'accept'}, at(11, 28, 10, 0), '方法部分明确使用该骨干网络'),
    record('as-02', {kind: 'accept'}, at(11, 29, 14, 2), '第 5 页给出了数据来源与样本数'),
    record('as-09', {kind: 'reject'}, at(11, 30, 10, 40), '这里引用的是未校准的原始数据'),
    record('as-09', {kind: 'revert'}, at(12, 2, 16, 20), '需要先确认它到底指哪一批测量'),
    record('as-05', {kind: 'reject'}, at(12, 2, 16, 30), '原文只是定性描述，不构成比较结论'),
    record('as-09', {kind: 'unlink', end: 'object', objectId: MEASUREMENTS}, at(12, 3, 11, 5), '该句指的是另一批未校准测量，不是这个数据集'),
    record('as-09', {kind: 'revert'}, at(12, 4, 8, 30), '再次撤回（此记录在 Pero 之外写入）'),
    record('as-10', link('object', MEASUREMENTS, false), at(12, 5, 17, 45), '第 3 节描述的就是这个数据集'),
    record('as-11', link('subject', MEASUREMENTS, false), at(12, 6, 9, 20), '比较对象是同一份 Measurements'),
  ];
  const objects = [
    {id: QM9, conceptType: 'dataset', label: 'QM9', owner: {app: 'data', kind: 'dataset', id: QM9_DATASET, revision: QM9_VERSION}},
    {id: MEASUREMENTS, conceptType: 'dataset', label: 'Measurements', owner: {app: 'data', kind: 'dataset', id: DATASET_ID, revision: MEASUREMENTS_VERSION}},
  ];
  return {assertions, history, objects, created: 0};
}

const project = {id: PROJECT_ID, title: '图神经网络分子性质预测综述', resources: [
  {app: 'data', kind: 'dataset', id: DATASET_ID, revision: MEASUREMENTS_VERSION},
  {app: 'data', kind: 'dataset', id: QM9_DATASET, revision: QM9_VERSION},
  {app: 'data', kind: 'dataset', id: CALIBRATED, revision: CALIBRATED_VERSION},
]};
const catalog = {
  [DATASET_ID]: {name: 'Measurements', archived: false, versions: {[MEASUREMENTS_VERSION]: {sha256: '9a4f'.repeat(16), availability: 'present'}}},
  [QM9_DATASET]: {name: 'QM9', archived: false, versions: {[QM9_VERSION]: {sha256: '17c2'.repeat(16), availability: 'present'}}},
  [CALIBRATED]: {name: 'Measurements（校准后）', archived: false, versions: {[CALIBRATED_VERSION]: {sha256: 'e05d'.repeat(16), availability: 'changed'}}},
};

const NO_DECISION = 'This assertion has no review decision to revert';
const UNAVAILABLE = 'This object belongs to a different Project or is unavailable';
const keyId = key => key.kind === 'object' ? 'object:' + key.id : 'label:' + JSON.stringify([key.conceptType, key.label]);

function fold(state) {
  const states = new Map(state.assertions.map(row => [row.id, {decision: row.legacyDecision ?? null, links: {}}]));
  const invalid = [];
  state.history.forEach((record, index) => {
    const current = states.get(record.assertionId), action = record.action;
    let error = null;
    if (action.kind === 'revert' && !current.decision) error = NO_DECISION;
    else if (action.kind === 'unlink' && current.links[action.end] !== action.objectId) error = 'This reference is not aligned to that object';
    else if (action.kind === 'accept' || action.kind === 'reject') current.decision = action.kind + 'ed';
    else if (action.kind === 'revert') current.decision = null;
    else if (action.kind === 'link') current.links[action.end] = action.objectId;
    else if (action.kind === 'unlink') delete current.links[action.end];
    if (error) invalid.push({index, assertionId: record.assertionId, error});
  });
  return {states, invalid};
}

function views(state, folded) {
  const endpoint = (row, end) => {
    const label = row.triple[end], conceptType = row.triple[end + 'Type'];
    const object = state.objects.find(item => item.id === folded.states.get(row.id).links[end]);
    if (object) return {key: {kind: 'object', id: object.id}, label: object.label, conceptType: object.conceptType, status: 'verified'};
    const candidate = state.objects.some(item => item.conceptType === conceptType && item.label === label);
    return {key: {kind: 'label', conceptType, label}, label, conceptType, status: candidate ? 'candidate' : 'unaligned'};
  };
  return state.assertions.map(row => ({id: row.id, triple: row.triple, evidence: row.evidence,
    decision: folded.states.get(row.id).decision, legacyDecision: row.legacyDecision ?? null,
    subject: endpoint(row, 'subject'), object: endpoint(row, 'object')}));
}

function view(state) {
  const folded = fold(state);
  const assertions = views(state, folded);
  return {project: {id: project.id, title: state.projectTitle ?? project.title}, ontology: schema, assertions, assertionCount: assertions.length,
    objects: state.objects, invalidRecords: folded.invalid, revision: state.history.length, papers: []};
}

function ownerView(reference) {
  const linked = project.resources.find(item => item.app === reference.app && item.kind === reference.kind && item.id === reference.id);
  const owner = {reference, linkedRevision: linked?.revision ?? null, location: null, name: null, sha256: null, availability: null, archived: false, error: null};
  if (!linked) return owner;
  owner.location = `pero-app-location://data/main/dataset/${reference.id}/version/${reference.revision}`;
  const dataset = catalog[reference.id], version = dataset?.versions[reference.revision];
  if (!dataset) return {...owner, error: 'Data no longer lists this dataset'};
  if (!version) return {...owner, name: dataset.name, archived: dataset.archived, error: 'Data no longer lists this dataset version'};
  return {...owner, name: dataset.name, archived: dataset.archived, sha256: version.sha256, availability: version.availability};
}

function summary(rows) {
  const review = {needsReview: 0, accepted: 0, rejected: 0};
  for (const row of rows) review[row.decision === 'accepted' ? 'accepted' : row.decision === 'rejected' ? 'rejected' : 'needsReview'] += 1;
  return review;
}

function relations(references, key, near, far) {
  const groups = [];
  for (const row of references) {
    if (keyId(row[near].key) !== keyId(key)) continue;
    let group = groups.find(item => item.predicate === row.triple.predicate);
    if (!group) groups.push(group = {predicate: row.triple.predicate, neighbors: [], rows: []});
    let neighbor = group.neighbors.find(item => keyId(item.endpoint.key) === keyId(row[far].key));
    if (!neighbor) group.neighbors.push(neighbor = {endpoint: row[far], rows: []});
    neighbor.rows.push(row);
  }
  return groups.map(({predicate, neighbors}) => ({predicate, neighbors: neighbors.map(({endpoint, rows}) =>
    ({endpoint, evidenceCount: rows.length, review: summary(rows)}))}));
}

function page(state, key, titles) {
  const folded = fold(state);
  const id = keyId(key);
  const references = views(state, folded).filter(row => keyId(row.subject.key) === id || keyId(row.object.key) === id);
  const object = key.kind === 'object' ? state.objects.find(item => item.id === key.id) : null;
  if (key.kind === 'object' ? !object : !references.length) throw new Error(UNAVAILABLE);
  const label = object ? titles[object.id] ?? object.label : key.label, conceptType = object?.conceptType ?? key.conceptType;
  const candidates = object ? [] : state.objects.filter(item => item.conceptType === conceptType)
    .map(item => ({object: item, sameName: item.label === key.label})).sort((a, b) => Number(b.sameName) - Number(a.sameName));
  const invalid = new Map(folded.invalid.map(item => [item.index, item.error]));
  const scope = new Set(object ? state.history.filter((record, index) => !invalid.has(index)
    && record.action.kind === 'link' && record.action.objectId === object.id).map(record => record.assertionId) : references.map(row => row.id));
  const concerns = record => {
    if (record.action.kind === 'link' || record.action.kind === 'unlink') return object ? record.action.objectId === object.id
      : references.some(row => row.id === record.assertionId && row.triple[record.action.end] === label && row.triple[record.action.end + 'Type'] === conceptType);
    return scope.has(record.assertionId);
  };
  const history = state.history.flatMap((record, index) => concerns(record)
    ? [invalid.has(index) ? {...record, invalid: invalid.get(index)} : record] : []);
  const choices = object || conceptType !== 'dataset' ? [] : project.resources.filter(item => item.app === 'data' && item.kind === 'dataset');
  return {key, label, conceptType, identity: object ? 'verified' : candidates.some(item => item.sameName) ? 'candidate' : 'unaligned',
    object: object ?? null, review: summary(references), candidates,
    outgoing: relations(references, key, 'subject', 'object'), incoming: relations(references, key, 'object', 'subject'),
    references, history, owner: object?.owner ? ownerView(object.owner) : null, ownerChoices: choices.map(ownerView)};
}

function act(state, assertionId, action, reason, now) {
  if (typeof reason !== 'string' || !reason.trim() || reason.trim().length > 500) throw new Error('Enter a reason of 1–500 characters');
  state.history.push({assertionId, action, actor: {kind: 'local_profile'}, atMs: now, reason: reason.trim()});
}

/**
 * One Project's ontology. `fail(operation, message)` makes the next such request fail with the
 * Host's text; `hold(operation)` keeps the next such request pending until `release()`.
 * `empty` is a Project whose linked papers have not been extracted yet. `assertions` replaces the sample
 * graph, and `projectTitle` names that Project. `titles` gives objects' pages a name of their own (by object
 * id), as a canonical name differs from the name a paper used and the graph shows.
 * `names` renames an entity wherever the papers name it, so a tag can carry a longer name.
 */
export function ontologyHost({ empty = false, repeat = [], titles = {}, names = {}, assertions, projectTitle } = {}) {
  const state = empty || assertions ? {assertions: assertions ?? [], history: [], objects: [], created: 0} : initialState();
  state.projectTitle = projectTitle;
  for (const {triple} of state.assertions) for (const end of ['subject', 'object']) triple[end] = names[triple[end]] ?? triple[end];
  /* `repeat` restates assertions with a second quote a page later, so one relation carries more than one evidence item. */
  for (const id of repeat) {
    const {legacyDecision, ...row} = state.assertions.find(item => item.id === id);
    state.assertions.push({...row, id: id + '-again', evidence: {...row.evidence, quote: 'Restated: ' + row.evidence.quote,
      source: {...row.evidence.source, page: row.evidence.source.page + 1}}});
  }
  const failures = new Map(), holds = new Map(), requests = [];
  let now = NOW - 60_000;
  function answer(request) {
    if (request.projectId !== PROJECT_ID) throw new Error('Select an existing Research Project');
    const folded = () => fold(state).states.get(request.assertionId);
    switch (request.operation) {
      case 'view': return view(state);
      case 'object': return page(state, request.key, titles);
      case 'review': {
        if (!folded()) throw new Error('The record names an assertion this Project does not have');
        if (request.choice === 'revert' && !folded().decision) throw new Error(NO_DECISION);
        act(state, request.assertionId, {kind: request.choice}, request.reason, now += 60_000);
        return view(state);
      }
      case 'unlink': {
        const objectId = folded()?.links[request.end];
        if (!objectId) throw new Error('This reference is not aligned to that object');
        act(state, request.assertionId, {kind: 'unlink', end: request.end, objectId}, request.reason, now += 60_000);
        return view(state);
      }
      case 'align': {
        const {target, ends} = request;
        let objectId = target.objectId, created = false;
        if (target.kind === 'new') {
          const owner = target.owner && project.resources.find(item => item.id === target.owner.id);
          if (owner && state.objects.some(item => item.owner?.id === owner.id)) throw new Error('An object already represents this App object. Merge into it instead.');
          const first = state.assertions.find(row => row.id === ends[0].assertionId);
          objectId = 'obj-' + String(++state.created).padStart(32, '0');
          state.objects.push({id: objectId, conceptType: first.triple[ends[0].end + 'Type'], label: target.label, ...(owner ? {owner} : {})});
          created = true;
        } else if (!state.objects.some(item => item.id === objectId)) throw new Error(UNAVAILABLE);
        for (const end of ends) act(state, end.assertionId, {kind: 'link', end: end.end, objectId, created}, request.reason, now += 60_000);
        return view(state);
      }
      default: throw new Error('Unknown operation');
    }
  }
  return {
    requests,
    fail: (operation, message) => failures.set(operation, message),
    hold(operation) {
      let release;
      const gate = new Promise(resolve => { release = resolve; });
      holds.set(operation, gate);
      return () => release();
    },
    async handle(request) {
      requests.push(request);
      const gate = holds.get(request.operation);
      if (gate) { holds.delete(request.operation); await gate; }
      const failure = failures.get(request.operation);
      if (failure) { failures.delete(request.operation); return {status: 409, body: failure}; }
      try { return {status: 200, body: JSON.stringify(answer(request))}; }
      catch (error) { return {status: 400, body: error.message}; }
    },
  };
}

/** Serves one bundled App page and the Host seam on a loopback port. */
export async function serveOntology({ bundle, css, host }) {
  const server = createServer(async (request, response) => {
    if (request.url === '/host/project-ontology' && request.method === 'POST') {
      let body = '';
      for await (const chunk of request) body += chunk;
      const {status, body: reply} = await host.handle(JSON.parse(body));
      response.writeHead(status, {'Content-Type': status === 200 ? 'application/json' : 'text/plain; charset=utf-8'});
      return response.end(reply);
    }
    if (request.url === '/host/sdk') { response.writeHead(200, {'Content-Type': 'application/json'}); return response.end('{}'); }
    if (request.url === '/app.js') { response.writeHead(200, {'Content-Type': 'text/javascript'}); return response.end(bundle); }
    if (request.url === '/app.css') { response.writeHead(200, {'Content-Type': 'text/css'}); return response.end(css); }
    if (request.url === '/') {
      response.writeHead(200, {'Content-Type': 'text/html'});
      return response.end('<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="/app.css"><div id="app"></div><script type="module" src="/app.js"></script>');
    }
    response.writeHead(404);
    response.end();
  });
  await new Promise((resolve, reject) => { server.once('error', reject); server.listen(0, '127.0.0.1', resolve); });
  return {
    url: `http://127.0.0.1:${server.address().port}/`,
    close: () => { server.closeAllConnections(); return new Promise(resolve => server.close(resolve)); },
  };
}
