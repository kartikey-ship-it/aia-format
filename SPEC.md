# The .AIA Compiled Document Format Specification

## Version 1.0 — Formal Specification

**Status:** Draft  
**Last Updated:** 2026-05-02

---

## Table of Contents

1. [Abstract](#1-abstract)
2. [Scope & Conformance](#2-scope--conformance)
3. [Format Overview](#3-format-overview)
4. [Native AIA Binary Layout](#4-native-aia-binary-layout)
5. [PDF Polyglot Layout](#5-pdf-polyglot-layout)
6. [Section Entry Format](#6-section-entry-format)
7. [Section Types Registry](#7-section-types-registry)
8. [Header JSON Schema](#8-header-json-schema)
9. [WebBundle Binary Format](#9-webbundle-binary-format)
10. [Signature Format](#10-signature-format)
11. [Verification Procedure](#11-verification-procedure)
12. [Error Codes](#12-error-codes)
13. [Version Upgrade Path](#13-version-upgrade-path)
14. [MIME Type](#14-mime-type)
15. [IANA Considerations (Non-Normative)](#15-iana-considerations-non-normative)

---

## 1. Abstract

The `.AIA` (Application-Integrated Archive) format is a polyglot binary container for compiled interactive documents. A single `.AIA` file may simultaneously be a valid Native AIA binary, a valid PDF 1.4 document readable by legacy PDF viewers, or both. The format encapsulates:

- A JSON document header with metadata and feature flags.
- A WebBundle section containing HTML, CSS, JavaScript, WASM, and related assets that form the interactive layer.
- Optional sections for WASM modules, PDF facades, cryptographic signatures, persistent state data, manifests, and generic assets.

Every section is individually checksummed with SHA-256, and the document may be signed with Ed25519 detached signatures. Readers MUST support both Native AIA and PDF Polyglot modes; writers MUST support at least one.

---

## 2. Scope & Conformance

### 2.1 Conformance Modes

Implementations claiming conformance with this specification MUST support one or both of the following modes:

1. **Native AIA Mode** — The file is read as a raw binary starting with the AIA magic bytes.
2. **PDF Polyglot Mode** — The file is read as a PDF 1.4 document that embeds the AIA section table and data within valid PDF stream objects.

A conforming reader MUST be able to parse a valid document in at least one mode and extract the Header, WebBundle, and any present optional sections. A conforming writer MUST produce files with valid SHA-256 checksums for every section.

### 2.2 Terminology

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "MAY", and "OPTIONAL" in this document are to be interpreted as described in RFC 2119.

---

## 3. Format Overview

An `.AIA` document consists of:

| Component | Purpose |
|-----------|---------|
| **Magic / PDF Header** | Distinguishes Native AIA from PDF Polyglot |
| **Section Count** | Number of sections present (unsigned 16-bit little-endian) |
| **Section Table** | Array of fixed-size section entries defining type, offset, length, and SHA-256 checksum |
| **Section Data** | Raw bytes for each section, located at offsets defined in the section table |
| **Optional Signature Block** | Ed25519 signature embedded with the `%%AIA-SIG%%` marker |

All multi-byte integers are little-endian unless otherwise specified. Offsets are absolute byte positions from the start of the file.

### 3.1 Discovery Rules

A parser MUST inspect the first 5 bytes of the file:

- If bytes `[0..4]` equal `"AIA\x01"` (`0x41 0x49 0x41 0x01`), the document SHALL be parsed as **Native AIA**.
- If bytes `[0..5]` equal `"%PDF-"`, the document SHALL be parsed as **PDF Polyglot**.
- Otherwise, the parser MUST reject the file with error `InvalidFormat`.

If a PDF Polyglot file is ALSO a valid Native AIA (e.g., appended binary), parsers SHOULD prefer Native AIA mode.

---

## 4. Native AIA Binary Layout

A Native AIA file is a contiguous byte sequence with the following exact layout:

| Offset | Size | Field | Description |
|--------|------|-------|-------------|
| 0 | 4 | `magic` | MUST be `"AIA\x01"` (`0x41 0x49 0x41 0x01`) |
| 4 | 2 | `section_count` | Unsigned 16-bit little-endian integer |
| 6 | 49 × `section_count` | `section_table` | Array of section entries (see §6) |
| 6 + 49n | variable | `section_data` | Raw bytes for each section, in any order |

Where `n = section_count`. The total minimum file size is `8` bytes (`4` magic + `4` for at least one section count and the start of one entry, though a valid file requires at least a Header section, bringing the practical minimum to `6 + 49 = 55` bytes plus header data).

### 4.1 Constraints

- All section offsets MUST be within the bounds of the file (`offset + length ≤ file_size`).
- Section data regions MAY overlap in PDF Polyglot mode (when embedded inside PDF stream objects). In Native AIA mode, overlapping sections is NOT RECOMMENDED but is not an error if checksums verify.
- The Header section (type `0x01`) MUST be present. Absence is a fatal error (`MissingHeader`).

---

## 5. PDF Polyglot Layout

A PDF Polyglot is a valid PDF 1.4 document that embeds AIA sections as hidden stream objects. Legacy PDF readers ignore the hidden objects because they are not reachable through the Catalog → Pages → Page chain.

### 5.1 High-Level Structure

```
%PDF-1.4\n                     -- PDF header (9 bytes)
%<binary comment>\n           -- Binary marker comment (6 bytes)

1 0 obj ... endobj            -- Catalog (object 1)
2 0 obj ... endobj            -- Pages (object 2)
3 0 obj ... endobj            -- Page (object 3)
4 0 obj ... endobj            -- Content stream (object 4)
5 0 obj ... endobj            -- Font resource (object 5)
6 0 obj ... endobj            -- AIA Header stream (hidden)
7 0 obj ... endobj            -- AIA WebBundle stream (hidden)
...additional hidden objects...

%%AIA-SECTIONS%%              -- AIA marker (16 bytes)
<section_count: u16 LE>       -- 2 bytes
<section_table>               -- 49 bytes per entry

xref                          -- Cross-reference table
trailer
startxref
<offset>
%%EOF                         -- PDF footer
```

### 5.2 Hidden Stream Objects

AIA data sections are embedded as standard PDF stream objects of the form:

```
<N> 0 obj
<< /Length <L> >>
stream
<DATA>
endstream
endobj
```

Where:
- `N` is the PDF object number.
- `L` is the decimal length of `<DATA>` in bytes.
- `<DATA>` is the raw section payload (e.g., JSON Header or binary WebBundle).

These objects MUST appear in the cross-reference table so the PDF is syntactically valid, but they MUST NOT be referenced from the Catalog, Pages, or Page dictionaries. This ensures legacy PDF readers do not attempt to render or interpret the AIA payload.

### 5.3 AIA Marker Placement

The exact byte sequence `%%AIA-SECTIONS%%` (16 bytes, ASCII) MUST appear in the file anywhere after the last hidden stream object and before the `xref` keyword. Immediately following the marker:

1. A 2-byte unsigned little-endian integer: `section_count`.
2. The section table: `section_count × 49` bytes.

The offsets in the section table MUST point to the raw data bytes inside the corresponding PDF stream objects (i.e., to the position immediately after the `stream\n` newline and before `endstream`).

### 5.4 Extracting the PDF Face

An implementation MAY extract the underlying PDF bytes as-is (from byte 0 up to and including `%%EOF`). No transformation of the PDF structure is required.

---

## 6. Section Entry Format

Each entry in the section table is **exactly 49 bytes**. All numeric fields are unsigned little-endian.

| Byte Range | Size | Field | Description |
|------------|------|-------|-------------|
| 0 | 1 | `section_type` | Type identifier (see §7) |
| 1–8 | 8 | `offset` | Absolute byte offset of section data |
| 9–16 | 8 | `length` | Length of section data in bytes |
| 17–48 | 32 | `checksum` | SHA-256 digest of the section data |

### 6.1 Serialization

To serialize a section entry:

1. Write `section_type` as an unsigned 8-bit integer.
2. Write `offset` as an unsigned 64-bit little-endian integer.
3. Write `length` as an unsigned 64-bit little-endian integer.
4. Write the 32-byte SHA-256 checksum.

Total: `1 + 8 + 8 + 32 = 49` bytes.

### 6.2 Deserialization

To deserialize a section entry from a byte buffer:

1. If fewer than 49 bytes are available, return error `Corrupted`.
2. Read byte 0 as `section_type`.
3. Read bytes 1–8 as `offset` (u64 LE).
4. Read bytes 9–16 as `length` (u64 LE).
5. Read bytes 17–48 as the 32-byte `checksum`.
6. If `section_type` is unrecognized, the entry SHOULD be skipped gracefully (see §13).

---

## 7. Section Types Registry

The following section type identifiers are defined for version 1:

| ID (hex) | Name | Description | Required? |
|----------|------|-------------|-----------|
| `0x01` | **Header** | JSON document header (§8) | REQUIRED |
| `0x02` | **WebBundle** | Binary WebBundle payload (§9) | REQUIRED |
| `0x03` | **WasmModule** | WebAssembly binary module | Optional |
| `0x04` | **PdfFace** | PDF facade bytes | Optional |
| `0x05` | **Signature** | Cryptographic signature block (§10) | Optional |
| `0x06` | **StateData** | Persistent state / session data | Optional |
| `0x07` | **Manifest** | Application manifest (JSON) | Optional |
| `0x10` | **Asset** | Generic binary asset | Optional |

### 7.1 Reserved Range

Type identifiers `0x08` through `0x0F` and `0x11` through `0x7F` are reserved for future standard extensions. Type identifiers `0x80` through `0xFF` are reserved for private use.

A conforming reader encountering an unrecognized section type in the reserved-standard range MUST skip the section gracefully and continue processing. It MUST NOT treat the presence of an unknown reserved type as an error.

---

## 8. Header JSON Schema

The Header section (type `0x01`) contains a single JSON object with the following schema. Field names and structure are normative.

```json
{
  "version": 1,
  "created_at": 1714663200,
  "title": "Example Document",
  "author": "Jane Doe",
  "description": "A compiled interactive document.",
  "content_hash": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "flags": {
    "interactive": true,
    "persistent_state": false,
    "signed": false,
    "executable": true
  }
}
```

### 8.1 Field Definitions

| Field | JSON Type | Required | Description |
|-------|-----------|----------|-------------|
| `version` | Integer | Required | AIA format version. MUST be `1` for files conforming to this specification. |
| `created_at` | Integer | Required | UNIX timestamp (seconds since 1970-01-01T00:00:00Z). |
| `title` | String | Required | Human-readable document title. MUST NOT be empty. |
| `author` | String | Required | Entity that created the document (person, org, agent ID). |
| `description` | String | Required | Short human-readable description. MAY be empty. |
| `content_hash` | String | Required | Hex-encoded SHA-256 hash of the canonical document content. Note: this is metadata; the actual integrity check uses per-section checksums. |
| `flags` | Object | Required | Feature flags (see §8.2). |

### 8.2 Feature Flags (`flags`)

| Flag | JSON Type | Default | Description |
|------|-----------|---------|-------------|
| `interactive` | Boolean | `true` | The document contains an interactive layer (WebBundle/WASM). |
| `persistent_state` | Boolean | `false` | The document supports read/write persistent state (StateData section). |
| `signed` | Boolean | `false` | The document is cryptographically signed. |
| `executable` | Boolean | `true` | The document contains executable code (WASM or scripts). |

All four flags MUST be present in the `flags` object. Parsers MUST NOT assume defaults for absent fields; absence is a schema violation and SHOULD result in error `Corrupted`.

---

## 9. WebBundle Binary Format

The WebBundle section (type `0x02`) carries the interactive content layer (HTML, CSS, JS, WASM, images, etc.) in a compact custom binary format.

### 9.1 Serialization Order

All multi-byte fields are unsigned little-endian.

```
[4 bytes]  asset_count      — number of assets (u32 LE)
[4 bytes]  index_len        — length of index_html in bytes (u32 LE)
[index_len bytes] index_html — UTF-8 encoded index HTML string

// Repeated asset_count times:
[1 byte]   path_len         — length of asset path in bytes (u8)
[path_len bytes] path       — UTF-8 encoded path (e.g., "js/app.js")
[1 byte]   mime_len         — length of MIME type string in bytes (u8)
[mime_len bytes] mime_type  — UTF-8 encoded MIME type (e.g., "application/javascript")
[4 bytes]  data_len         — length of asset data in bytes (u32 LE)
[data_len bytes] data       — raw binary asset data

[4 bytes]  meta_len         — length of metadata JSON in bytes (u32 LE)
[meta_len bytes] metadata   — JSON BundleMetadata object
```

### 9.2 BundleMetadata Schema

```json
{
  "version": "1",
  "entry_point": "/index.html",
  "csp": "default-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'"
}
```

| Field | JSON Type | Required | Description |
|-------|-----------|----------|-------------|
| `version` | String | Required | WebBundle format version. MUST be `"1"`. |
| `entry_point` | String | Required | Absolute path to the entry document (e.g., `"/index.html"`). |
| `csp` | String | Required | Content Security Policy string applied when rendering the WebBundle. |

### 9.3 Deserialization Procedure

Given a byte buffer `data`:

1. If `data.len() < 4`, return `None` (insufficient data).
2. Read bytes `[0..4]` as `asset_count` (u32 LE). Set `pos = 4`.
3. If `data.len() < pos + 4`, return `None`. Read bytes `[pos..pos+4]` as `index_len` (u32 LE). Set `pos += 4`.
4. If `data.len() < pos + index_len`, return `None`. Read `index_html = data[pos..pos+index_len]` as UTF-8. Set `pos += index_len`.
5. For each asset in `0..asset_count`:
   a. Read 1 byte `path_len`. Set `pos += 1`.
   b. Read `path = data[pos..pos+path_len]` as UTF-8. Set `pos += path_len`.
   c. Read 1 byte `mime_len`. Set `pos += 1`.
   d. Read `mime_type = data[pos..pos+mime_len]` as UTF-8. Set `pos += mime_len`.
   e. Read bytes `[pos..pos+4]` as `data_len` (u32 LE). Set `pos += 4`.
   f. Read `asset_data = data[pos..pos+data_len]`. Set `pos += data_len`.
   g. Append to assets list.
6. If `data.len() >= pos + 4`:
   a. Read bytes `[pos..pos+4]` as `meta_len` (u32 LE). Set `pos += 4`.
   b. If `data.len() >= pos + meta_len`, parse `metadata` from JSON at `data[pos..pos+meta_len]`.
   c. Else, use default `BundleMetadata`.
7. Else, use default `BundleMetadata`.

If any UTF-8 decode or JSON parse fails, the entire WebBundle MUST be rejected.

---

## 10. Signature Format

`.AIA` documents MAY carry an Ed25519 cryptographic signature. Signatures provide authentication, integrity, and non-repudiation. The signature is computed over SHA-256 hashed content.

### 10.1 Signature Algorithm

- **Hash Function:** SHA-256 (FIPS 180-4)
- **Signature Scheme:** Ed25519 (RFC 8032)
- **Public Key:** 32 bytes
- **Signature:** 64 bytes
- **Encoded Representation:** Hexadecimal lowercase strings (no `0x` prefix)

### 10.2 AiaSignature Object

When embedded, the signature is serialized as JSON with the following schema:

```json
{
  "public_key": "aabbccdd...",
  "signature": "11223344...",
  "content_hash": "e3b0c44298fc...",
  "signed_at": 1714663200,
  "signer_id": "agent@example.com"
}
```

| Field | Type | Size (decoded) | Description |
|-------|------|----------------|-------------|
| `public_key` | Hex String | 32 bytes | Ed25519 public key |
| `signature` | Hex String | 64 bytes | Ed25519 signature |
| `content_hash` | Hex String | 32 bytes | SHA-256 of the signed content |
| `signed_at` | Integer | — | UNIX timestamp of signing |
| `signer_id` | String | — | Human- or machine-readable signer identity |

### 10.3 Embedded Signature Block Layout

When a signature is embedded into the document file, it is placed using the following exact byte layout:

```
%%AIA-SIG%%          -- 11-byte ASCII marker
[sig_len: u32 LE]    -- 4 bytes, length of the following JSON
[JSON bytes]         -- UTF-8 JSON encoding of AiaSignature
```

The signature block MUST appear after all other document data (after `section_data` in Native AIA, or after the section table / before `xref` in PDF Polyglot). The marker MUST be unique within the file; if multiple markers are present, behavior is undefined.

### 10.4 Detached Signature

A detached signature is a standalone file containing only the `AiaSignature` JSON object, typically distributed alongside the `.AIA` file with the same basename and extension `.aia.sig`. Verification of detached signatures requires the verifier to compute the SHA-256 of the original document and compare it against `content_hash` before Ed25519 verification.

### 10.5 Signable Content

The **signable content** is defined as all bytes of the document EXCEPT the embedded signature block (if present). Formally:

1. Locate the first occurrence of `%%AIA-SIG%%`.
2. Read the 4-byte `sig_len` (u32 LE) immediately following the marker.
3. The total signature block size is `11 + 4 + sig_len` bytes.
4. The signable content is the concatenation of:
   - All bytes before the marker.
   - All bytes after the signature block.

If no `%%AIA-SIG%%` marker exists, the signable content is the entire file.

The signer MUST compute `SHA-256(signable_content)`, then sign that hash with Ed25519. The resulting `AiaSignature` JSON object contains the hex-encoded public key, signature, and content hash.

---

## 11. Verification Procedure

This section defines the normative algorithm for verifying an `.AIA` document.

### 11.1 Document Parsing and Integrity Check

Given input byte stream `D`:

1. **Minimum Size Check.** If `len(D) < 8`, abort with error `TooSmall`.
2. **Format Detection.**
   - If `D[0..4] == "AIA\x01"`, parse as Native AIA (§4).
   - Else if `D[0..5] == "%PDF-"`, search for `%%AIA-SECTIONS%%`. If found, parse as PDF Polyglot (§5). If not found, abort with error `NotAiaPolyglot`.
   - Else, abort with error `InvalidFormat`.
3. **Section Table Parsing.** Read `section_count` (u16 LE). For each `i` in `0..section_count`:
   a. Read 49 bytes as a section entry (§6).
   b. Verify the section type is known or in the reserved range (§7).
   c. Verify `section.offset + section.length ≤ len(D)`. If not, abort with error `Corrupted`.
4. **Header Extraction.** Locate the section with `section_type == 0x01` (Header). If absent, abort with error `MissingHeader`. Extract its bytes and parse as JSON (§8). If JSON parsing fails, abort with error `Corrupted`.
5. **Checksum Verification.** For each section entry:
   a. Extract `data = D[section.offset .. section.offset + section.length]`.
   b. Compute `hash = SHA-256(data)`.
   c. Compare `hash` with `section.checksum`. If any mismatch, abort with error `Corrupted`.

### 11.2 Signature Verification (if `flags.signed == true` or signature block present)

1. Extract the embedded signature block (§10.3) or load the detached `.aia.sig` file.
2. Parse the `AiaSignature` JSON object. Decode `public_key`, `signature`, and `content_hash` from hex.
3. Verify hex decodes succeed and lengths match 32 bytes (public key) and 64 bytes (signature). If not, abort with error corresponding to `InvalidPublicKey` / `InvalidSignature`.
4. Reconstruct the **signable content** (§10.5).
5. Compute `actual_hash = SHA-256(signable_content)`.
6. If `hex(actual_hash) != content_hash`, abort with error indicating content has been modified.
7. Verify the Ed25519 signature over `actual_hash` using the provided public key. If verification fails, abort with error indicating signature verification failed.

### 11.3 Optional Section Access

After successful parsing and integrity verification, implementations MAY expose individual sections by type:

- `0x02` — WebBundle (§9)
- `0x03` — WasmModule
- `0x04` — PdfFace
- `0x05` — Signature
- `0x06` — StateData
- `0x07` — Manifest
- `0x10` — Asset

If a requested section type is absent, return error `MissingSection`.

---

## 12. Error Codes

The following error conditions are normative. Implementations SHOULD expose these codes to callers.

| Error | Condition |
|-------|-----------|
| `TooSmall` | Input is fewer than 8 bytes; insufficient even for magic + section count. |
| `InvalidFormat` | The file does not start with `"AIA\x01"` or `"%PDF-"`; format is unrecognized. |
| `Corrupted` | Structural violation: truncated section table, malformed JSON, checksum mismatch, or bounds violation. |
| `MissingHeader` | No section with type `0x01` (Header) was found in the section table. |
| `MissingSection(type)` | A requested optional section (e.g., WebBundle, WasmModule) is not present. The `type` argument identifies the missing section by name. |
| `NotAiaPolyglot` | File starts with `"%PDF-"` but does not contain the `%%AIA-SECTIONS%%` marker; not a valid AIA polyglot. |

---

## 13. Version Upgrade Path

### 13.1 Version 1

This specification defines **Version 1**. The `version` field in the Header JSON MUST be `1`. There is no explicit version byte in the binary header; version is implicit from the magic `"AIA\x01"`, where the `\x01` byte serves as both format discriminator and version indicator.

### 13.2 Future Versions

A future **Version 2** or higher MUST use a distinct magic suffix (e.g., `"AIA\x02"`) and MAY introduce additional fields after the magic bytes. The recommended layout for v2 is:

```
magic:       "AIA\x02"       (4 bytes)
version:     2               (2 bytes, u16 LE, redundant but explicit)
section_count:               (2 bytes, u16 LE)
...remainder identical to v1...
```

Readers encountering an unknown magic version byte (`> 0x01`) SHOULD attempt to fall back to generic parsing if the remainder of the structure is backward-compatible, but MAY reject the file with `InvalidFormat` if the version is explicitly unsupported.

### 13.3 Unknown Section Types

Readers MUST handle unknown section types (§7.1) by skipping them gracefully. A skipped section MUST still have its bounds and checksum validated as part of the `Corrupted` check. Writers MUST NOT produce section types in the private-use range (`0x80–0xFF`) unless the recipient is known to support them.

---

## 14. MIME Type

### 14.1 Primary Type

Applications SHOULD use the following MIME type when serving or identifying `.AIA` files in Native AIA mode:

```
application/x-aia
```

### 14.2 Polyglot Fallback

Because PDF Polyglot files are valid PDF 1.4 documents, they MAY be served with:

```
application/pdf
```

When a server cannot distinguish between a plain PDF and an AIA PDF Polyglot, `application/pdf` is an acceptable fallback. AIA-aware clients receiving `application/pdf` SHOULD perform polyglot detection (search for `%%AIA-SECTIONS%%`) before treating the file as a plain PDF.

### 14.3 File Extension

The canonical file extension is `.aia` (case-insensitive). Detached signatures use `.aia.sig`.

---

## 15. IANA Considerations (Non-Normative)

This document requests IANA to register the media type `application/x-aia` in the "Media Types" registry under the vendor tree (`application/vnd.aia`) pending community review. Until IANA assignment, the `x-` provisional prefix (`application/x-aia`) SHOULD be used.

The registration template would include:

- **Type name:** application
- **Subtype name:** x-aia (provisional) / vnd.aia (requested)
- **Required parameters:** none
- **Optional parameters:** `version` (positive integer)
- **Encoding considerations:** binary
- **Security considerations:** See Ed25519 signature verification (§10) and CSP enforcement for executable content (§9.2).
- **Interoperability considerations:** Dual-mode readers MUST support both Native AIA and PDF Polyglot layouts.
- **Published specification:** This document.
- **Applications that use this media type:** AIA viewers, compilers, and document toolchains.

---

## Appendix A. Summary of Byte Layouts

### A.1 Native AIA

```
Offset    Contents
─────────────────────────────────────────
0         magic[4] = "AIA\x01"
4         section_count (u16 LE)
6         section_table[section_count] (49 bytes each)
6+49n     section_data (variable, defined by table entries)
EOF       [optional] embedded signature block
```

### A.2 PDF Polyglot

```
Offset    Contents
─────────────────────────────────────────
0         "%PDF-1.4\n"
9         "%\xE2\xE3\xCF\xD3\n"
15        PDF objects (catalog, pages, page, content, font)
          Hidden stream objects (Header, WebBundle, ...)
X         "%%AIA-SECTIONS%%"
X+16      section_count (u16 LE)
X+18      section_table[section_count] (49 bytes each)
Y         "xref\n...trailer...startxref...offset\n%%EOF\n"
EOF       [optional] embedded signature block
```

### A.3 Section Entry (49 bytes)

```
Byte    Contents
─────────────────────────────────────────
0       section_type (u8)
1-8     offset (u64 LE)
9-16    length (u64 LE)
17-48   checksum (SHA-256, 32 bytes)
```

### A.4 Signature Block

```
Byte    Contents
─────────────────────────────────────────
0-10    "%%AIA-SIG%%"
11-14   sig_len (u32 LE)
15...   JSON-encoded AiaSignature
```

---

*End of Specification*
