# PyPI Distribution

Python is a major ecosystem for data science and AI workflows. We provide a thin Python wrapper around the Rust CLI binary for a first-class `pip install` experience.

## Package: `aia-cli`

- **PyPI name:** `aia-cli`
- **Python wrapper:** `aia` module exposing CLI via `subprocess` or `ctypes`
- **Binary bundling:** Ships prebuilt `aia` binaries for Linux, macOS, Windows inside the wheel

## Architecture

```
aia-cli (Python package)
├── aia/
│   ├── __init__.py
│   ├── cli.py          # subprocess wrapper or ctypes binding
│   └── _bin/
│       ├── aia-linux-x64
│       ├── aia-macos-x64
│       ├── aia-macos-arm64
│       └── aia-windows-x64.exe
├── setup.py / pyproject.toml
└── build scripts
```

## `pyproject.toml`

```toml
[build-system]
requires = ["setuptools>=61", "wheel"]
build-backend = "setuptools.build_meta"

[project]
name = "aia-cli"
version = "0.1.0"
description = "Python wrapper for the AIA document format CLI"
readme = "README.md"
license = {text = "MIT"}
requires-python = ">=3.8"
classifiers = [
    "Development Status :: 3 - Alpha",
    "Intended Audience :: Developers",
    "License :: OSI Approved :: MIT License",
    "Programming Language :: Python :: 3",
]

[project.scripts]
aia = "aia.cli:main"
```

## Wrapper Example (`aia/cli.py`)

```python
import os
import subprocess
import sys

ARCH = {
    ("linux", "x86_64"): "aia-linux-x64",
    ("darwin", "x86_64"): "aia-macos-x64",
    ("darwin", "arm64"): "aia-macos-arm64",
    ("win32", "AMD64"): "aia-windows-x64.exe",
}

BIN_DIR = os.path.join(os.path.dirname(__file__), "_bin")

def _binary_path():
    key = (sys.platform, os.uname().machine if hasattr(os, "uname") else "")
    name = ARCH.get(key)
    if not name:
        raise OSError(f"Unsupported platform: {key}")
    return os.path.join(BIN_DIR, name)

def run(args):
    subprocess.run([_binary_path(), *args], check=True)

def main():
    run(sys.argv[1:])

if __name__ == "__main__":
    main()
```

## Build & Publish

```bash
cd python/

# Build platform-specific wheels
python -m build

# Publish to PyPI
twine upload dist/*
```

## Trusted Publishing via GitHub Actions

`.github/workflows/pypi.yml`:

```yaml
name: Publish to PyPI
on:
  release:
    types: [published]
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-python@v5
        with:
          python-version: "3.11"
      - run: pip install build
      - run: python -m build python/
      - uses: actions/upload-artifact@v4
        with:
          name: dist
          path: python/dist/

  publish:
    needs: build
    runs-on: ubuntu-latest
    environment:
      name: pypi
      url: https://pypi.org/p/aia-cli
    permissions:
      id-token: write
    steps:
      - uses: actions/download-artifact@v4
        with:
          name: dist
          path: dist/
      - uses: pypa/gh-action-pypi-publish@release/v1
```

## Notes

- Register `aia-cli` on PyPI early to reserve the name.
- Trusted Publishing is preferred over long-lived API tokens — configure it in the PyPI project settings.
- Consider a pure-Python fallback parser (from `@aia/parser` logic) for environments where binary execution is restricted.
