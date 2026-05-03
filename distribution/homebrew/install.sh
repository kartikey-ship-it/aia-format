#!/bin/bash
set -e

echo "Installing AIA via Homebrew..."

# Check if Homebrew is installed
if ! command -v brew &> /dev/null; then
    echo "Homebrew is not installed. Please install it first:"
    echo "    /bin/bash -c \"\$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)\""
    exit 1
fi

# Tap the repository
echo "Tapping kartikey-ship-it/aia..."
brew tap kartikey-ship-it/aia

# Install the formula
echo "Installing aia..."
brew install aia

# Verify installation
echo "Verifying installation..."
aia --version

echo "AIA installed successfully!"
