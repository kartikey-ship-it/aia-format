# WinGet Distribution

WinGet is the official Windows package manager. We distribute `aia-cli` via the community repository `microsoft/winget-pkgs`.

## Draft Manifest Files

### `aia-format.aia-cli.installer.yaml`

```yaml
PackageIdentifier: aia-format.aia-cli
PackageVersion: 0.1.0
InstallerType: zip
Installers:
  - Architecture: x64
    InstallerUrl: https://github.com/aia-format/aia/releases/download/v0.1.0/aia-cli-windows-x64.zip
    InstallerSha256: PLACEHOLDER_SHA256
    NestedInstallerType: portable
    NestedInstallerFiles:
      - RelativeFilePath: aia.exe
        PortableCommandAlias: aia
ManifestType: installer
ManifestVersion: 1.6.0
```

### `aia-format.aia-cli.locale.en-US.yaml`

```yaml
PackageIdentifier: aia-format.aia-cli
PackageVersion: 0.1.0
PackageLocale: en-US
Publisher: AIA Format
PublisherUrl: https://aia-format.github.io
PackageName: AIA CLI
PackageUrl: https://github.com/aia-format/aia
License: MIT
LicenseUrl: https://github.com/aia-format/aia/blob/main/LICENSE
ShortDescription: CLI for the AIA document format
Moniker: aia
Tags:
  - aia
  - document-format
  - ai
ManifestType: defaultLocale
ManifestVersion: 1.6.0
```

### `aia-format.aia-cli.yaml` (version file)

```yaml
PackageIdentifier: aia-format.aia-cli
PackageVersion: 0.1.0
DefaultLocale: en-US
ManifestType: version
ManifestVersion: 1.6.0
```

## Submission Process

1. **Fork** `microsoft/winget-pkgs`
2. **Create** manifest directory:
   ```
   manifests/a/aia-format/aia-cli/0.1.0/
   ```
3. **Add** the three YAML files above to that directory
4. **Submit PR** to `microsoft/winget-pkgs`
5. **Wait** for Microsoft bot validation and community review

## Automated Submission (Recommended)

Use `winget-create` in CI:

```yaml
# .github/workflows/winget.yml in the main repo
name: Submit to WinGet
on:
  release:
    types: [published]
jobs:
  winget:
    runs-on: windows-latest
    steps:
      - uses: vedantmgoyal9/winget-releaser@v2
        with:
          identifier: aia-format.aia-cli
          installers-regex: 'aia-cli-windows-x64\.zip$'
          token: ${{ secrets.WINGET_TOKEN }}
```

Alternatively, use the official `wingetcreate` CLI:

```powershell
wingetcreate update aia-format.aia-cli -s -v 0.1.0 -u https://github.com/aia-format/aia/releases/download/v0.1.0/aia-cli-windows-x64.zip
```

## Notes

- The installer is a **zip containing a portable `.exe`**. WinGet supports this via `NestedInstallerType: portable`.
- We only submit **x64** initially. ARM64 can be added later as a second installer entry in the same manifest.
- Ensure the release asset `aia-cli-windows-x64.zip` is built and uploaded before triggering WinGet submission.
