import { controlPlaneOrigin, type AppHost, type Detail } from './app-host.ts';

type Location = { origin: string; project: string };
type PaperLink = Location & { kind: 'paper'; id: string; revision: string };
type RunLink = Location & { kind: 'run'; task: string; id: string; generation: number };

export type ResearchLink = PaperLink | RunLink;
export type OpenResearchLink =
  | { kind: 'paper'; project: string; id: string; revision: string; source: Awaited<ReturnType<AppHost['readPaper']>> }
  | { kind: 'run'; project: string; detail: Detail };

export function researchLinkURL(link: ResearchLink): string {
  const parts = [link.origin, link.project, ...(link.kind === 'paper'
    ? [link.id, link.revision] : [link.task, link.id, String(link.generation)])];
  return 'pero-research://open/' + link.kind + '/' + parts.map(encodeURIComponent).join('/');
}

export function parseResearchLink(raw: string): ResearchLink {
  const invalid = () => new Error('This research link is invalid.');
  const prefix = 'pero-research://open/';
  if (!raw.startsWith(prefix) || raw.length > 4096 || /[?#]/.test(raw)) throw invalid();
  let values: string[];
  try { values = raw.slice(prefix.length).split('/').map(decodeURIComponent); }
  catch { throw invalid(); }
  const [kind, service, project, first, second, generation] = values;
  const identifier = (value: string) => !!value && value.length <= 256 && !/[\u0000-\u001f\u007f/\\]/.test(value);
  if (!identifier(project) || !identifier(first) || !service) throw invalid();
  const origin = controlPlaneOrigin(service);
  if (kind === 'paper' && values.length === 5 && /^[a-f0-9]{64}$/.test(second)) {
    return { kind, origin, project, id: first, revision: second };
  }
  if (kind === 'run' && values.length === 6 && identifier(second) && /^[1-9]\d*$/.test(generation) && Number.isSafeInteger(Number(generation))) {
    return { kind, origin, project, task: first, id: second, generation: Number(generation) };
  }
  throw invalid();
}

export async function openResearchLink(host: Pick<AppHost, 'origin' | 'projects' | 'task' | 'readPaper'>, link: ResearchLink): Promise<OpenResearchLink> {
  if (host.origin !== link.origin) throw new Error('This link belongs to a different server.');
  if (!host.projects.includes(link.project)) throw new Error('This account cannot open this project.');
  const project = link.project;
  if (link.kind === 'paper') {
    const source = await host.readPaper(project, link.id, link.revision);
    return { kind: 'paper', project, id: link.id, revision: link.revision, source };
  }
  const detail = await host.task(link.task);
  if (detail.task.id !== link.task || detail.task.project_id !== project || detail.run?.id !== link.id ||
      detail.run.task_id !== link.task || detail.run.generation !== link.generation) {
    throw new Error('This run generation is unavailable in this project.');
  }
  return { kind: 'run', project, detail };
}
