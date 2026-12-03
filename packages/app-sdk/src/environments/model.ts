import type { ScientificMethod } from './view.ts';

export interface Method { readonly id: ScientificMethod; readonly name: string; readonly app: string; readonly software: string; readonly icon: string; readonly tone: 'neutral' | 'blue' | 'apricot' }

export type Requirement = {kind:'profile';digest:string} | {kind:'python';major:number;minor:number;patch:number|null} | {kind:'package';name:string;version:string|null} | {kind:'native';name:string;sha256:string|null} | {kind:'platform';system:string;machine:string};

export interface EnvironmentObservation {
 schema:string;method:ScientificMethod;scope:'configured-interpreter';evidence:'metadata_only';observed_at_ms:number;matched:boolean;missing:Requirement[];
 profile:{id:string;observation:{name:string;python:{major:number;minor:number;patch:number};system:string;machine:string;interpreter_sha256:string|null;packages:Record<string,string|null>;native:Record<string,{status:'observed'|'missing'|'probe_failed'|'unsupported';version:string|null;sha256:string|null}>}};
 requirements:{method:ScientificMethod;required:Requirement[];preferred:Requirement[]};
}

export interface InspectionRecord { state:'loading'|'observed'|'error';report?:EnvironmentObservation;error?:string }

/** Presentation of Host observations. Scientific matching remains in Rust. */
export const METHODS: readonly Method[] = Object.freeze([
  Object.freeze({ id: 'paper-agent.pcgym', name: 'PC-Gym', icon: 'skill', tone: 'blue', app: 'Paper', software: 'PC-Gym, SB3, CasADi' }),
  Object.freeze({ id: 'control-lab.python-control', name: 'Control', icon: 'activity', tone: 'neutral', app: 'Control Lab', software: 'python-control, SciPy' }),
  Object.freeze({ id: 'control-lab.ngspice', name: 'Circuit', icon: 'circuit', tone: 'apricot', app: 'Control Lab', software: 'ngspice' }),
  Object.freeze({ id: 'virtual-cell.comparison', name: 'Virtual Cell', icon: 'dna', tone: 'apricot', app: 'Virtual Cell', software: 'Python standard library (CPU)' }),
  Object.freeze({ id: 'lcms2yield.inference', name: 'LCMS2Yield', icon: 'flask-conical', tone: 'blue', app: 'LCMS2Yield', software: 'PyTorch 2.3, PyG, RDKit' }),
]);
const METHOD_APP = Object.freeze({
  'paper-agent.pcgym': 'paper-agent',
  'control-lab.python-control': 'control-lab',
  'control-lab.ngspice': 'control-lab',
  'lcms2yield.inference': 'lcms2yield',
  'virtual-cell.comparison': 'virtual-cell',
});
export const METHOD_IDS: readonly ScientificMethod[] = Object.freeze(METHODS.map(method => method.id));
export const OBSERVATION_MAX_AGE_MS: number = 300_000;
const object = (value: unknown): value is Record<string, unknown> => value !== null && typeof value === 'object' && !Array.isArray(value);
const text = (value: unknown): value is string => typeof value === 'string' && value.length <= 4096;
const integer = (value: unknown): value is number => typeof value === 'number' && Number.isSafeInteger(value) && value >= 0;
const digest = (value: unknown): value is string => typeof value === 'string' && /^[a-f0-9]{64}$/.test(value);
const version = (value: unknown): value is EnvironmentObservation["profile"]["observation"]["python"] => object(value) && ['major', 'minor', 'patch'].every(key => integer(value[key]));
const optionalText = (value: unknown): value is string | null => value === null || text(value);
const optionalDigest = (value: unknown): value is string | null => value === null || digest(value);
function requirement(value: unknown): value is Requirement {
  if (!object(value)) return false;
  switch (value.kind) {
    case 'profile': return digest(value.digest);
    case 'python': return integer(value.major) && integer(value.minor) && (value.patch === null || integer(value.patch));
    case 'package': return text(value.name) && optionalText(value.version);
    case 'native': return text(value.name) && optionalDigest(value.sha256);
    case 'platform': return text(value.system) && text(value.machine);
    default: return false;
  }
}

/** Validate once at the HTTP boundary; never infer a missing field as a pass. */
export function readInspection(value: unknown, expectedMethod: ScientificMethod): EnvironmentObservation {
  if (!object(value)) throw new Error('Invalid environment observation');
  const { profile: rawProfile, requirements: rawRequirements } = value;
  const observed = object(rawProfile) ? rawProfile.observation : undefined;
  const valid = value.schema === 'pero.environment.inspection.v1'
    && METHOD_IDS.includes(expectedMethod) && value.method === expectedMethod
    && value.scope === 'configured-interpreter' && value.evidence === 'metadata_only'
    && integer(value.observed_at_ms) && typeof value.matched === 'boolean'
    && Array.isArray(value.missing) && value.missing.length <= 64 && value.missing.every(requirement)
    && (value.matched ? value.missing.length === 0 : value.missing.length > 0)
    && object(rawProfile) && digest(rawProfile.id) && object(observed)
    && observed.name === METHOD_APP[expectedMethod]
    && version(observed.python) && text(observed.system) && text(observed.machine)
    && optionalDigest(observed.interpreter_sha256)
    && object(observed.packages) && Object.keys(observed.packages).length <= 128
    && Object.entries(observed.packages).every(([name, v]) => text(name) && optionalText(v))
    && object(observed.native) && Object.keys(observed.native).length <= 64
    && Object.values(observed.native).every(v => object(v) && ['observed', 'missing', 'probe_failed', 'unsupported'].some(status => status === v.status) && optionalText(v.version) && optionalDigest(v.sha256))
    && object(rawRequirements) && rawRequirements.method === expectedMethod
    && Array.isArray(rawRequirements.required) && rawRequirements.required.length > 0 && rawRequirements.required.length <= 64
    && rawRequirements.required.every(requirement)
    && Array.isArray(rawRequirements.preferred) && rawRequirements.preferred.length <= 64 && rawRequirements.preferred.every(requirement);
  if (!valid) throw new Error('Invalid environment observation');
  // Reconstruct from the validated observation to strip unknown transport fields.
  const observation = value as unknown as EnvironmentObservation;
  const { profile, requirements } = observation;
  const { name, python, system, machine, interpreter_sha256, packages, native } = profile.observation;
  return {
    schema: observation.schema, method: expectedMethod, scope: observation.scope, evidence: observation.evidence,
    observed_at_ms: observation.observed_at_ms, matched: observation.matched, missing: observation.missing,
    profile: { id: profile.id, observation: { name, python, system, machine, interpreter_sha256, packages, native } },
    requirements: { method: expectedMethod, required: requirements.required, preferred: requirements.preferred },
  };
}

export function observationState(report: EnvironmentObservation|undefined|null, now: number): 'unchecked'|'stale'|'matched'|'blocked' {
  if (!report) return 'unchecked';
  if (now < report.observed_at_ms || now - report.observed_at_ms > OBSERVATION_MAX_AGE_MS) return 'stale';
  return report.matched ? 'matched' : 'blocked';
}

export function requirementText(rule: Requirement): string {
  switch (rule.kind) {
    case 'python': return `Python ${rule.major}.${rule.minor}${rule.patch === null ? '' : `.${rule.patch}`}`;
    case 'package': return rule.version === null ? rule.name : `${rule.name} == ${rule.version}`;
    case 'native': return rule.sha256 ? `${rule.name} (${rule.sha256.slice(0, 12)})` : rule.name;
    case 'platform': return `${rule.system} / ${rule.machine}`;
    case 'profile': return `Profile ${rule.digest.slice(0, 12)}`;
    default: throw new Error('Unknown environment requirement');
  }
}

export function filterMethods(targets: readonly ScientificMethod[], query: string, filter: string, records: Record<string,InspectionRecord>, now: number): Method[] {
  const needle = query.trim().toLowerCase();
  return METHODS.filter(method => targets.includes(method.id))
    .filter(method => `${method.name} ${method.app} ${method.software}`.toLowerCase().includes(needle))
    .filter(method => filter === 'all' || (records[method.id]?.state === 'error' ? 'error' : observationState(records[method.id]?.report, now)) === filter);
}
