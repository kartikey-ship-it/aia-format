# Homebrew Distribution

## Draft Formula

Create `aia-cli.rb` in your tap repo (`homebrew/homebrew-tap` or your own org tap):

```ruby
class AiaCli < Formula
  desc "CLI for the AIA document format"
  homepage "https://aia-format.github.io"
  url "https://github.com/aia-format/aia/archive/refs/tags/v0.1.0.tar.gz"
  sha256 "PLACEHOLDER_SHA256"
  license "MIT"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args(path: "crates/aia-cli")
  end

  test do
    system "#{bin}/aia", "--version"
  end
end
```

## Setting Up a Custom Tap

1. Create a new public repo: `aia-format/homebrew-tap`
2. Add the formula file to the repo root (`aia-cli.rb`)
3. Users install via:
   ```bash
   brew tap aia-format/tap
   brew install aia-cli
   ```

## `brew create` Instructions

```bash
# Generate a starter formula from a release tarball
brew create https://github.com/aia-format/aia/archive/refs/tags/v0.1.0.tar.gz

# Move the generated file into your tap
mv $(brew --repo)/Library/Taps/homebrew/homebrew-core/Formula/a/aia-cli.rb \
   $(brew --repo aia-format/tap)/Formula/aia-cli.rb
```

## macOS Universal Binary Build

```bash
# Build for Apple Silicon
rustup target add aarch64-apple-darwin
cargo build --release --target aarch64-apple-darwin

# Build for Intel
rustup target add x86_64-apple-darwin
cargo build --release --target x86_64-apple-darwin

# Create universal binary
lipo -create \
  target/aarch64-apple-darwin/release/aia \
  target/x86_64-apple-darwin/release/aia \
  -output target/universal-apple-darwin/release/aia

codesign -s - target/universal-apple-darwin/release/aia
```

Alternatively, use the GitHub release binary directly in the formula with platform-specific URLs.

## GitHub Actions — Auto-Update Tap on Release

`.github/workflows/update-tap.yml` in the `homebrew-tap` repo:

```yaml
name: Update Tap Formula
on:
  repository_dispatch:
    types: [release-published]
  workflow_dispatch:
    inputs:
      version:
        required: true
jobs:
  update:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Update formula
        run: |
          VERSION="${{ github.event.inputs.version }}"
          URL="https://github.com/aia-format/aia/archive/refs/tags/${VERSION}.tar.gz"
          SHA=$(curl -sL "$URL" | sha256sum | cut -d' ' -f1)
          sed -i "s|url .*|url \"$URL\"|" Formula/aia-cli.rb
          sed -i "s|sha256 .*|sha256 \"$SHA\"|" Formula/aia-cli.rb
      - name: Commit and push
        run: |
          git config user.name "github-actions[bot]"
          git config user.email "github-actions[bot]@users.noreply.github.com"
          git add Formula/aia-cli.rb
          git commit -m "chore: update aia-cli to ${{ github.event.inputs.version }}"
          git push
```

Trigger this workflow from the main repo's release workflow using `repository_dispatch`.
