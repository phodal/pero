import { exists, mkdir, readFile, readdir, writeFile } from 'fs/promises';

const library = '${dataDir}/paper-library';
const digestPattern = /^[a-f0-9]{64}$/;
// NSH writes at most 8 MiB per call. The manifest is written after all parts.
const partSize = 8 * 1024 * 1024;
export const maxLocalPaperBytes = 4 * partSize;

export type LocalPaper = { title: string; digest: string; size: number };

export async function sha256(body: Uint8Array) {
  const hash = await crypto.subtle.digest('SHA-256', body);
  return Array.from(new Uint8Array(hash), byte => byte.toString(16).padStart(2, '0')).join('');
}

async function readManifest(digest: string): Promise<LocalPaper | undefined> {
  const path = `${library}/${digest}/paper.json`;
  if (!await exists(path)) return;
  const value: Partial<LocalPaper> | null = JSON.parse(await readFile(path, 'utf8'));
  if (typeof value?.title !== 'string' || !value.title || typeof value.size !== 'number' ||
      !Number.isInteger(value.size) || value.size < 5 || value.size > maxLocalPaperBytes) {
    throw new Error('The local paper record could not be read.');
  }
  return { title: value.title, digest, size: value.size };
}

export async function listLocalPapers() {
  if (!await exists(library)) return [];
  const papers: LocalPaper[] = [];
  for (const digest of await readdir(library)) {
    if (!digestPattern.test(digest)) continue;
    const paper = await readManifest(digest);
    if (paper) papers.push(paper);
  }
  return papers.sort((a, b) => a.title.localeCompare(b.title));
}

export async function saveLocalPaper(name: string, body: Uint8Array): Promise<LocalPaper> {
  if (body.length > maxLocalPaperBytes) throw new Error('Choose a PDF under 32 MB.');
  if (new TextDecoder().decode(body.subarray(0, 5)) !== '%PDF-') throw new Error('Choose a PDF file.');
  const digest = await sha256(body);
  const existing = await readManifest(digest);
  if (existing && await readLocalPaper(existing).then(() => true, () => false)) return existing;

  const paper = { digest, title: existing?.title ?? (name.replace(/\.pdf$/i, '').trim() || 'Paper'), size: body.length };
  const directory = `${library}/${digest}`;
  await writePaperBytes(directory, body);
  await writeFile(`${directory}/paper.json`, JSON.stringify({ title: paper.title, size: paper.size }));
  return paper;
}

export async function writePaperBytes(directory: string, body: Uint8Array) {
  await mkdir(directory, { recursive: true });
  for (let offset = 0; offset < body.length; offset += partSize) {
    await writeFile(`${directory}/${offset / partSize}`, body.subarray(offset, offset + partSize));
  }
}

export function readLocalPaper(paper: LocalPaper) {
  return readPaperBytes(`${library}/${paper.digest}`, paper);
}

export async function readPaperBytes(directory: string, paper: LocalPaper) {
  const body = new Uint8Array(paper.size);
  for (let offset = 0; offset < body.length; offset += partSize) {
    body.set(await readFile(`${directory}/${offset / partSize}`), offset);
  }
  if (await sha256(body) !== paper.digest) throw new Error('This copy changed. Import the PDF again.');
  return body;
}
