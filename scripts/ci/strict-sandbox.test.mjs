import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import YAML from 'yaml';

const job = YAML.parse(readFileSync('.github/workflows/ci.yml', 'utf8')).jobs['strict-sandbox'];
const install = job.steps.find(step => step.name === 'Install supported sandbox backend');
const jammy = 'bubblewrap_0.6.1-1ubuntu0.3_amd64.deb';
const noble = 'bubblewrap_0.9.0-1ubuntu0.3_amd64.deb';

test('strict sandbox installation is bounded and must reach positive isolation', async t => {
  assert.equal(install['timeout-minutes'], 4);
  assert.equal(job.env.PERO_REQUIRE_STRICT_SANDBOX, '1');
  assert.match(job.steps.at(-1).run, /go test.*TestNativeRuntime/);

  const cases = [
    { name: 'existing bwrap needs no installation', existing: true, downloads: [] },
    { name: 'unsupported distro fails before download', distro: 'unsupported', status: 1, error: /Unsupported sandbox host/, downloads: [] },
    { name: 'unsupported architecture fails before download', arch: 'arm64', status: 1, error: /Unsupported sandbox host/, downloads: [] },
    { name: 'Jammy uses the primary mirror', distro: 'jammy', package: jammy, downloads: ['archive'] },
    { name: 'Noble falls back to the security mirror', primaryFails: true, package: noble, downloads: ['archive', 'security'] },
    { name: 'both downloads failing prevents installation', primaryFails: true, mirrorFails: true, status: 1, error: /package download failed/, downloads: ['archive', 'security'] },
    { name: 'dpkg failure is not ignored', installStatus: 42, status: 42, package: noble, downloads: ['archive'] },
    { name: 'successful dpkg without an executable fails', missingBinary: true, status: 1, package: noble, downloads: ['archive'] },
  ];
  for (const c of cases) {
    await t.test(c.name, () => {
      const dir = mkdtempSync(join(tmpdir(), 'sandbox-install-'));
      const put = (name, text) => writeFileSync(join(dir, name), `#!/bin/bash\n${text}\n`, { mode: 0o755 });
      try {
        // Run the unchanged workflow in a fake PATH. Redirect only its absolute
        // executable probe to the sandbox, without creating anything in /usr/bin.
        put('bash-env', `test() {
  if [[ "$#" == 2 && "$1" == -x && "$2" == /usr/bin/bwrap ]]; then
    builtin test -x "$RUNNER_TEMP/bwrap"
  else
    builtin test "$@"
  fi
}`);
        put('lsb_release', `echo ${c.distro ?? 'noble'}`);
        put('dpkg', `[[ "$#" == 1 && "$1" == --print-architecture ]] || exit 99
echo ${c.arch ?? 'amd64'}`);
        put('curl', `printf '%s\\n' "$*" >> "$RUNNER_TEMP/downloads"
output=""
while [[ "$#" -gt 1 ]]; do
  if [[ "$1" == --output ]]; then output="$2"; shift; fi
  shift
done
[[ -n "$output" && "$output" == "$RUNNER_TEMP/\${1##*/}" ]] || exit 99
case "$1" in
  https://archive.ubuntu.com/*) ${c.primaryFails ? 'exit 1' : ':'} ;;
  https://security.ubuntu.com/*) ${c.mirrorFails ? 'exit 1' : ':'} ;;
  *) exit 99 ;;
esac
printf 'fake deb' > "$output"`);
        put('sudo', `printf '%s\\n' "$*" >> "$RUNNER_TEMP/installs"
[[ "$#" == 3 && "$1" == dpkg && "$2" == --install && -f "$3" ]] || exit 99
${c.missingBinary || c.installStatus ? '' : `printf '#!/bin/bash\\necho installed-bwrap\\n' > "$RUNNER_TEMP/bwrap"
/bin/chmod +x "$RUNNER_TEMP/bwrap"`}
exit ${c.installStatus ?? 0}`);
        if (c.existing) put('bwrap', 'echo installed-bwrap');
        for (const log of ['downloads', 'installs']) writeFileSync(join(dir, log), '');
        const run = spawnSync('/bin/bash', ['-e', '-c', 'source "$RUNNER_TEMP/bash-env"\n' + install.run], {
          env: { PATH: dir, RUNNER_TEMP: dir }, encoding: 'utf8',
        });
        assert.equal(run.status, c.status ?? 0, run.stderr);
        if (c.error) assert.match(run.stderr, c.error);
        if (!c.status) assert.match(run.stdout, /installed-bwrap/);
        const urls = c.downloads.map(mirror => {
          const name = c.package ?? noble;
          return `--fail --location --retry 3 --retry-all-errors --retry-delay 2 --connect-timeout 15 --max-time 60 --output ${join(dir, name)} https://${mirror}.ubuntu.com/ubuntu/pool/main/b/bubblewrap/${name}\n`;
        });
        assert.equal(readFileSync(join(dir, 'downloads'), 'utf8'), urls.join(''));
        assert.equal(readFileSync(join(dir, 'installs'), 'utf8'), c.package ? `dpkg --install ${join(dir, c.package)}\n` : '');
      } finally { rmSync(dir, { recursive: true, force: true }); }
    });
  }
});
