# /// script
# requires-python = "==3.12.*"
# dependencies = ["mlx==0.32.1"]
# ///
"""Fixed Metal matrix multiplication with a result suitable for an offline check."""
import json
from pathlib import Path

import mlx.core as mx


def main():
    device = mx.default_device()
    if mx.__version__ != '0.32.1' or device != mx.gpu:
        raise RuntimeError(f'Expected MLX 0.32.1 with a GPU, observed {mx.__version__} {device}')
    size = 1024
    a = mx.ones((size, size), dtype=mx.float32)
    total = float(mx.sum(a @ a).item())
    Path('result.json').write_text(
        json.dumps({'backend': 'metal', 'device': str(device), 'mlx': mx.__version__,
                    'size': size, 'sum': total}, allow_nan=False) + '\n',
        encoding='utf-8',
    )


if __name__ == '__main__':
    main()
