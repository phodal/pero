import type { Artifact, ArtifactFile } from '../../../../protocol/generated/remote.ts';

export type RunArtifactLocation = {
  origin: string;
  project: string;
  run: string;
  generation: number;
  artifact: string;
  file: string;
  bytes: number;
  sha256: string;
  manifest: string;
};

const digest = /^[0-9a-f]{64}$/;
const segment = /^[A-Za-z0-9_][A-Za-z0-9_.-]*$/;

function location(pin: RunArtifactLocation): string {
  const fragment = new URLSearchParams({
    project: pin.project, generation: String(pin.generation), bytes: String(pin.bytes), sha256: pin.sha256,
  });
  if (pin.manifest) fragment.set('manifest', pin.manifest);
  return `${pin.origin}/api/client/v1/runs/${pin.run}/artifacts/${pin.artifact}/files/${pin.file}#${fragment}`;
}

/** The fragment pins the existing authenticated file route. It confers no access. */
export function runArtifactLocation(origin: string, project: string, artifact: Artifact, file: ArtifactFile): string {
  return location({
    origin, project, run: artifact.run_id, generation: artifact.generation, artifact: artifact.id, file: file.id,
    bytes: file.bytes, sha256: file.sha256.replace(/^sha256:/, ''), manifest: (artifact.manifest_digest ?? '').replace(/^sha256:/, ''),
  });
}

/** Match a locator against the current committed export from its authorized owner. */
export function matchRunArtifactLocation(locator: string, pin: RunArtifactLocation, artifacts: readonly Artifact[]): ArtifactFile {
  const artifact = artifacts.find(item =>
    item.run_id === pin.run && item.generation === pin.generation && item.id === pin.artifact && item.phase === 'committed');
  const file = artifact?.files.find(item => item.id === pin.file);
  if (!artifact || !file || runArtifactLocation(pin.origin, pin.project, artifact, file) !== locator) {
    throw new Error('The published artifact no longer matches this reference.');
  }
  return file;
}

export function parseRunArtifactLocation(input: unknown): RunArtifactLocation {
  const invalid = () => new Error('Use the reference copied from a Run artifact.');
  if (typeof input !== 'string' || input.length > 1024) throw invalid();
  let url: URL;
  try { url = new URL(input); } catch { throw invalid(); }
  if ((url.protocol !== 'https:' && !(url.protocol === 'http:' && ['localhost', '127.0.0.1', '[::1]'].includes(url.hostname)))) throw invalid();
  const path = /^\/api\/client\/v1\/runs\/([^/]+)\/artifacts\/([^/]+)\/files\/([^/]+)$/.exec(url.pathname);
  if (!path || !path.slice(1).every(value => value.length <= 128 && segment.test(value))) throw invalid();
  const fragment = new URLSearchParams(url.hash.slice(1));
  const pin = {
    origin: url.origin, project: fragment.get('project') ?? '', run: path[1], artifact: path[2], file: path[3],
    generation: Number(fragment.get('generation')), bytes: Number(fragment.get('bytes')), sha256: fragment.get('sha256') ?? '',
    manifest: fragment.get('manifest') ?? '',
  };
  if (!pin.project.trim() || pin.project.length > 128 || /[\/\\\u0000-\u001f\u007f]/.test(pin.project) || pin.project.includes('..') ||
      !Number.isSafeInteger(pin.generation) || pin.generation < 1 || !Number.isSafeInteger(pin.bytes) || pin.bytes < 0 ||
      !digest.test(pin.sha256) || (pin.manifest && !digest.test(pin.manifest)) || location(pin) !== input) throw invalid();
  return pin;
}
