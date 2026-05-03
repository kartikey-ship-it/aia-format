# Homebrew Tap for AIA

A Homebrew tap for installing the AIA (Artificial Intelligence Archive) CLI tool.

## Quick Install

Run the one-liner install script:

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/kartikey-ship-it/homebrew-aia/main/install.sh)"
```

## Manual Install

If you prefer to install manually:

```bash
# Tap this repository
brew tap kartikey-ship-it/aia

# Install the formula
brew install aia

# Verify the installation
aia --version
```

## Updating

To update to the latest version:

```bash
brew update
brew upgrade aia
```

## Supported Platforms

- macOS (Intel & Apple Silicon)
- Linux (x86_64)

## About AIA

AIA is a file format and CLI tool for packaging AI workflows, prompts, configurations, and metadata into a single portable archive.

Learn more at: https://github.com/kartikey-ship-it/aia-format
