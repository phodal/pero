import { exists, readFile, readdir, rmdir, unlink, writeFile } from 'fs/promises';
import { type LocalPaper, maxLocalPaperBytes, readPaperBytes, sha256, writePaperBytes } from './local-papers';

export type DownloadedPaper = LocalPaper & { id: string };
const digestPattern = /^[0-9a-f]{64}$/;

export async function sharedPaperDownloads(origin: string, account: string, project: string) {
  const hash = (values: string[]) => sha256(new TextEncoder().encode(JSON.stringify(values)));
  const root = '${dataDir}/shared-papers/' + await hash([origin, account, project]);
  const path = async (paper: DownloadedPaper) => `${root}/${await hash([paper.id, paper.digest])}`;
  return {
    async list(): Promise<DownloadedPaper[]> {
      if (!await exists(root)) return [];
      const papers: DownloadedPaper[] = [];
      for (const entry of await readdir(root)) {
        if (!digestPattern.test(entry)) continue;
        const directory = `${root}/${entry}`;
        if (!await exists(`${directory}/paper.json`)) continue;
        const paper = JSON.parse(await readFile(`${directory}/paper.json`, 'utf8'));
        if (typeof paper?.id !== 'string' || !paper.id || typeof paper.title !== 'string' ||
            !digestPattern.test(paper.digest) || !Number.isInteger(paper.size) || paper.size < 5 ||
            paper.size > maxLocalPaperBytes || await path(paper) !== directory) {
          throw new Error('Could not read the saved Paper reference.');
        }
        papers.push(paper);
      }
      return papers.sort((a, b) => a.title.localeCompare(b.title));
    },
    async save(paper: DownloadedPaper, body: Uint8Array) {
      if (body.length > maxLocalPaperBytes) throw new Error('This PDF exceeds the 32 MB device limit.');
      const directory = await path(paper);
      await writePaperBytes(directory, body);
      await writeFile(`${directory}/paper.json`, JSON.stringify(paper));
    },
    async read(paper: DownloadedPaper) {
      return readPaperBytes(await path(paper), paper);
    },
    async remove(paper: DownloadedPaper) {
      const directory = await path(paper);
      if (!await exists(directory)) return;
      if (await exists(`${directory}/paper.json`)) await unlink(`${directory}/paper.json`);
      for (const part of await readdir(directory)) await unlink(`${directory}/${part}`);
      await rmdir(directory);
    },
  };
}
