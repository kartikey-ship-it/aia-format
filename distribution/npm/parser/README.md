# @aia/parser

Pure TypeScript parser for the **AIA (Application-Integrated Archive)** format.

- Zero dependencies — works in any JS environment (Node.js, browser, Deno, Bun)
- Supports **Native AIA** and **PDF polyglot** documents
- Full TypeScript typings included

## Install

```bash
npm install @aia/parser
```

## Quick Start

```typescript
import { parseAia, isAiaFile, verifyDocument } from '@aia/parser';
import { readFileSync } from 'fs';

// Load a .aia file
const data = new Uint8Array(readFileSync('./document.aia'));

// Quick probe
if (!isAiaFile(data)) {
  throw new Error('Not an AIA file');
}

// Parse
const doc = parseAia(data);
console.log(doc.header.title);   // "My Document"
console.log(doc.format);          // "native" | "pdf-polyglot"

// Verify integrity + signature (async)
const result = await verifyDocument(doc);
console.log(result.valid);    // true | false
console.log(result.signed);   // true | false
console.log(result.signer);   // "agent@example.com"
```

## API

### `parseAia(data: Uint8Array): ParsedAia`

Parses a native AIA or PDF-polyglot byte array and returns a structured document.

**Returns:**
- `header` — parsed JSON header
- `bundle` — extracted WebBundle (index HTML + assets)
- `signature` — embedded Ed25519 signature block (or `null`)
- `format` — `'native'` or `'pdf-polyglot'`
- `sections` — all parsed section entries
- `raw` — original byte array

### `verifyDocument(doc: ParsedAia): Promise<VerificationResult>`

Verifies SHA-256 section checksums and, if present, the Ed25519 signature.

**Returns:** `{ signed, valid, tampered, error?, signer? }`

### `isAiaFile(data: Uint8Array): boolean`

Fast probe — checks magic bytes without full parsing.

## Types

All major types are exported:

```typescript
export interface AiaHeader { /* … */ }
export interface AiaSection { /* … */ }
export interface WebBundle { /* … */ }
export interface AiaSignatureBlock { /* … */ }
export interface ParsedAia { /* … */ }
export interface VerificationResult { /* … */ }
```

## Build

```bash
npm install
tsc
```

Output is written to `dist/` with `.js`, `.d.ts`, and `.d.ts.map` files.
