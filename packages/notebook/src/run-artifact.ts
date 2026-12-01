import type { Artifact } from '../../../protocol/generated/remote.ts';
import { runArtifactLocation, type RunArtifactLocation } from '../../app-sdk/src/run-artifact.ts';
import type { ScientificReference } from './document.ts';

/** Match the copied version against the owner's current committed manifest. */
export function resolveRunArtifact(locator: string, pin: RunArtifactLocation, artifacts: Artifact[]): { label: string; reference: ScientificReference } {
  const artifact = artifacts.find(item => item.run_id === pin.run && item.generation === pin.generation && item.id === pin.artifact && item.phase === 'committed');
  const file = artifact?.files.find(item => item.id === pin.file);
  if (!artifact || !file || runArtifactLocation(pin.origin, pin.project, artifact, file) !== locator) {
    throw new Error('The published artifact no longer matches this reference.');
  }
  return {
    label: (file.path.split('/').pop() || file.id).slice(0, 200),
    reference: { app: 'control-plane', kind: 'run-artifact-file', id: [pin.run, pin.artifact, pin.file].join('/'), version: pin.sha256, locator },
  };
}
