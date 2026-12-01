#!/usr/bin/env python3
"""Opt-in Slurm acceptance fault injector around authenticated OpenSSH."""
import os
from pathlib import Path
import subprocess
import sys


def main():
    command = ['/usr/bin/ssh', '-F', os.environ['PERO_TEST_SLURM_SSH_CONFIG'], *sys.argv[1:]]
    if not command[-1].startswith("'sbatch' "):
        os.execv(command[0], command)
    hold = Path(os.environ['PERO_TEST_SLURM_HOLD'])
    if hold.exists():
        command[-1] = command[-1].replace("'sbatch' ", "'sbatch' '--hold' ", 1)
        hold.unlink()
    reply = subprocess.run(command, capture_output=True)
    sys.stderr.buffer.write(reply.stderr)
    if reply.returncode == 0:
        with Path(os.environ['PERO_TEST_SLURM_REPLIES']).open('ab') as captured:
            captured.write(reply.stdout)
        drop = Path(os.environ['PERO_TEST_SLURM_DROP'])
        if drop.exists():
            drop.unlink()
            print('Acceptance fault: Slurm committed sbatch before reply loss', file=sys.stderr)
            return 255
    sys.stdout.buffer.write(reply.stdout)
    return reply.returncode


if __name__ == '__main__':
    sys.exit(main())
