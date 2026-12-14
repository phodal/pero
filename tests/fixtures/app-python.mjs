import { execFile } from 'node:child_process';
import { realpath } from 'node:fs/promises';
import { promisify } from 'node:util';

const execute = promisify(execFile);

/** Provision a disposable, dependency-free App Python 3.12 environment. */
export async function prepareAppPython312(environment) {
  const { stdout } = await execute(process.env.PERO_APP_PYTHON || 'python3.12', [
    '-E', '-s', '-c', 'import sys; assert sys.version_info[:2] == (3, 12); print(sys.executable)',
  ], { encoding: 'utf8' });
  // Some installation shims work outside a venv but make its pyvenv.cfg home
  // point at the shim directory, where CPython cannot find encodings under -E.
  const executable = await realpath(stdout.trim());
  await execute(executable, ['-m', 'venv', '--without-pip', environment]);
}
