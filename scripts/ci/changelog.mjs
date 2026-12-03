// One release changelog: conventional commit subjects in a range, grouped by
// type. A merge sync is not a change. The caller supplies the log and the base.
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const sections = Object.freeze([
  ['breaking', 'Breaking changes'],
  ['feat', 'Features'],
  ['fix', 'Fixes'],
  ['perf', 'Performance'],
  ['refactor', 'Refactoring'],
  ['docs', 'Documentation'],
  ['test', 'Tests'],
  ['build', 'Build'],
  ['ci', 'Continuous integration'],
  ['chore', 'Chores'],
  ['style', 'Style'],
  ['revert', 'Reverts'],
  ['other', 'Other'],
]);

const knownTypes = new Set(sections.map(([type]) => type).filter(type => type !== 'breaking' && type !== 'other'));
const conventional = /^([a-z]+)(?:\(([^)]*)\))?(!)?: (.+)$/;
const mergeSync = /^merge\b/i;

export function renderChangelog(logText, since) {
  if (typeof since !== 'string' || since.length === 0) throw new Error('changelog needs the previous release tag');
  const groups = new Map(sections.map(([type]) => [type, []]));
  for (const commit of parseLog(logText)) {
    if (mergeSync.test(commit.subject)) continue;
    const match = conventional.exec(commit.subject);
    if (!match || !knownTypes.has(match[1])) {
      groups.get('other').push(entry(commit.hash, commit.subject));
      continue;
    }
    const [, type, scope, breaking, summary] = match;
    const text = scope ? `**${scope}:** ${summary}` : summary;
    groups.get(breaking ? 'breaking' : type).push(entry(commit.hash, text));
  }

  const lines = [`Changes since ${since}:`, ''];
  let listed = false;
  for (const [type, title] of sections) {
    const items = groups.get(type);
    if (items.length === 0) continue;
    listed = true;
    lines.push(`### ${title}`, '', ...items, '');
  }
  if (!listed) lines.push('No listed changes.', '');
  return lines.join('\n');
}

function parseLog(logText) {
  if (typeof logText !== 'string') throw new Error('changelog log must be text');
  const commits = [];
  for (const line of logText.split('\n')) {
    if (line.trim().length === 0) continue;
    const tab = line.indexOf('\t');
    if (tab <= 0) throw new Error(`changelog line is missing a hash and a tab: ${line}`);
    const hash = line.slice(0, tab).trim();
    const subject = line.slice(tab + 1).trim();
    if (!/^[0-9a-f]+$/i.test(hash) || subject.length === 0) {
      throw new Error(`changelog line is missing a hash or a subject: ${line}`);
    }
    commits.push({ hash, subject });
  }
  return commits;
}

function entry(hash, text) {
  return `- ${text} (\`${hash}\`)`;
}

async function main() {
  const sinceFlag = process.argv.indexOf('--since');
  const since = sinceFlag === -1 ? '' : process.argv[sinceFlag + 1] || '';
  if (since.length === 0 || since.startsWith('--')) {
    console.error("usage: git log --format='%h%x09%s' <base>..<sha> | node scripts/ci/changelog.mjs --since <base>");
    process.exit(1);
  }
  if (process.stdin.isTTY) {
    console.error('changelog reads git log lines on stdin');
    process.exit(1);
  }
  process.stdin.setEncoding('utf8');
  let log = '';
  for await (const chunk of process.stdin) log += chunk;
  process.stdout.write(renderChangelog(log, since));
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
