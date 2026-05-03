/// <reference types="node" />

/**
 * AIA Parser — Pure TypeScript implementation of the AIA format parser.
 *
 * Supports both Native AIA and PDF polyglot documents. Runs in any
 * environment that provides Uint8Array (Node.js, browser, Deno, Bun).
 *
 * @see https://github.com/aia-format/spec/blob/main/SPEC.md
 */

// ─── Type Definitions ──────────────────────────────────────────────────────

export interface AiaFlags {
  interactive: boolean;
  persistent_state: boolean;
  signed: boolean;
  executable: boolean;
}

export interface AiaHeader {
  version: number;
  created_at: number;
  title: string;
  author: string;
  description: string;
  content_hash: string;
  flags: AiaFlags;
}

export interface AiaSection {
  type: number;
  offset: number;
  length: number;
  checksum: Uint8Array;
}

export interface AiaAsset {
  path: string;
  mimeType: string;
  data: Uint8Array;
}

export interface BundleMetadata {
  version: string;
  entry_point: string;
  csp: string;
}

export interface WebBundle {
  index: string;
  assets: AiaAsset[];
  metadata: BundleMetadata;
}

export interface AiaSignatureBlock {
  public_key: string;
  signature: string;
  content_hash: string;
  signed_at: number;
  signer_id: string;
}

export interface ParsedAia {
  header: AiaHeader;
  bundle: WebBundle;
  signature: AiaSignatureBlock | null;
  /** Format variant detected during parsing */
  format: 'native' | 'pdf-polyglot';
  /** All parsed sections, including optional ones */
  sections: AiaSection[];
  /** Raw data blob for advanced consumers */
  raw: Uint8Array;
}

export interface VerificationResult {
  /** Was a signature block found or expected? */
  signed: boolean;
  /** Did every integrity check pass? */
  valid: boolean;
  /** Did the content hash differ from the signed hash? */
  tampered: boolean;
  /** Human-readable error message if valid === false */
  error?: string;
  /** Signer identity if available */
  signer?: string;
}

// ─── Constants ─────────────────────────────────────────────────────────────

export const SECTION_TYPES: Record<number, string> = {
  0x01: 'Header',
  0x02: 'WebBundle',
  0x03: 'WasmModule',
  0x04: 'PdfFace',
  0x05: 'Signature',
  0x06: 'StateData',
  0x07: 'Manifest',
  0x10: 'Asset',
};

const MAGIC_NATIVE = new Uint8Array([0x41, 0x49, 0x41, 0x01]); // "AIA\x01"
const MAGIC_PDF = new TextEncoder().encode('%PDF-');
const MARKER_SECTIONS = new TextEncoder().encode('%%AIA-SECTIONS%%');
const MARKER_SIG = new TextEncoder().encode('%%AIA-SIG%%');

// ─── Main API ──────────────────────────────────────────────────────────────

/**
 * Given a raw byte array, try to parse it as an AIA document
 * (native binary or PDF polyglot).
 *
 * @param data — the raw file bytes
 * @returns structured AIA document
 * @throws if the file is not a valid AIA document
 */
export function parseAia(data: Uint8Array): ParsedAia {
  if (data.length < 8) {
    throw new Error('Input too small to be a valid AIA file');
  }

  const isNative = startsWithBytes(data, MAGIC_NATIVE);
  const isPdf = startsWithStr(data, '%PDF-');

  if (isNative) {
    return parseNative(data);
  } else if (isPdf) {
    return parsePolyglot(data);
  }

  throw new Error('Invalid format: not a native AIA or PDF polyglot file');
}

/**
 * Verify document integrity and, if present, cryptographic signature.
 *
 * **Note:** Signature verification requires a compiled Ed25519 implementation.
 * This function performs SHA-256 integrity checks natively and returns
 * detailed status so that callers can optionally verify Ed25519 via
 * `@noble/ed25519` or `tweetnacl` in environments where they are available.
 *
 * @param doc — a document previously returned by `parseAia()`
 * @returns verification summary
 */
export async function verifyDocument(doc: ParsedAia): Promise<VerificationResult> {
  // 1. Section-level SHA-256 integrity checks
  for (const sec of doc.sections) {
    const slice = doc.raw.slice(sec.offset, sec.offset + sec.length);
    const hash = await sha256(slice);
    if (!equalBytes(hash, sec.checksum)) {
      return {
        signed: !!doc.signature,
        valid: false,
        tampered: true,
        error: `Checksum mismatch in section 0x${sec.type.toString(16).padStart(2, '0')}`,
      };
    }
  }

  // 2. Signature checks (if present)
  if (!doc.signature) {
    return {
      signed: false,
      valid: true,
      tampered: false,
    };
  }

  const sig = doc.signature;

  // Reconstruct signable content (file bytes excluding embedded signature block)
  const signable = extractSignableContent(doc.raw);
  const actualHash = await sha256(signable);
  const actualHashHex = bytesToHex(actualHash);

  if (actualHashHex !== sig.content_hash) {
    return {
      signed: true,
      valid: false,
      tampered: true,
      error: 'Content hash does not match signed hash (document modified)',
      signer: sig.signer_id,
    };
  }

  // Ed25519 verification is environment-dependent; perform it if SubtleCrypto
  // exposes the algorithm (Node 18+ experimental, or manual polyfill).
  let cryptoValid = false;
  try {
    cryptoValid = await verifyEd25519(sig.public_key, sig.signature, actualHashHex);
  } catch (_e) {
    return {
      signed: true,
      valid: false,
      tampered: false,
      error: 'Ed25519 verification skipped — no compatible crypto provider available',
      signer: sig.signer_id,
    };
  }

  if (!cryptoValid) {
    return {
      signed: true,
      valid: false,
      tampered: false,
      error: 'Ed25519 signature verification failed',
      signer: sig.signer_id,
    };
  }

  return {
    signed: true,
    valid: true,
    tampered: false,
    signer: sig.signer_id,
  };
}

/**
 * Quick format probe — returns `true` if the byte array looks like an AIA
 * file (native or PDF polyglot).
 */
export function isAiaFile(data: Uint8Array): boolean {
  if (data.length < 8) return false;
  return startsWithBytes(data, MAGIC_NATIVE) || startsWithStr(data, '%PDF-');
}

// ─── Parsers ───────────────────────────────────────────────────────────────

function parseNative(data: Uint8Array): ParsedAia {
  const sectionCount = data[4] | (data[5] << 8);
  const sections = readSectionTable(data, 6 /* tableStart */, sectionCount);
  return buildDocument(data, sections, 'native');
}

function parsePolyglot(data: Uint8Array): ParsedAia {
  const markerPos = indexOfBytes(data, MARKER_SECTIONS);
  if (markerPos === -1) {
    throw new Error('PDF file does not contain AIA section marker');
  }
  const tableStart = markerPos + MARKER_SECTIONS.length;
  const sectionCount = data[tableStart] | (data[tableStart + 1] << 8);
  const sections = readSectionTable(data, tableStart + 2, sectionCount);
  return buildDocument(data, sections, 'pdf-polyglot');
}

function readSectionTable(
  data: Uint8Array,
  tableStart: number,
  sectionCount: number
): AiaSection[] {
  const sections: AiaSection[] = [];
  for (let i = 0; i < sectionCount; i++) {
    const offset = tableStart + i * 49;
    if (offset + 49 > data.length) {
      throw new Error('Truncated section table');
    }
    const secOffset = Number(readU64(data, offset + 1));
    const secLength = Number(readU64(data, offset + 9));
    if (secOffset + secLength > data.length) {
      throw new Error(
        `Section ${i} (type 0x${data[offset].toString(16)}) exceeds file bounds`
      );
    }
    sections.push({
      type: data[offset],
      offset: secOffset,
      length: secLength,
      checksum: data.slice(offset + 17, offset + 49),
    });
  }
  return sections;
}

function buildDocument(
  data: Uint8Array,
  sections: AiaSection[],
  format: 'native' | 'pdf-polyglot'
): ParsedAia {
  const headerSection = sections.find((s) => s.type === 0x01);
  const wbSection = sections.find((s) => s.type === 0x02);

  if (!headerSection) throw new Error('Missing required Header section (0x01)');
  if (!wbSection) throw new Error('Missing required WebBundle section (0x02)');

  const headerJson = new TextDecoder().decode(
    data.slice(headerSection.offset, headerSection.offset + headerSection.length)
  );
  const header: AiaHeader = JSON.parse(headerJson);

  const wbData = data.slice(wbSection.offset, wbSection.offset + wbSection.length);
  const bundle = parseWebBundle(wbData);

  const signature = extractEmbeddedSignature(data);

  return {
    header,
    bundle,
    signature,
    format,
    sections,
    raw: data,
  };
}

function parseWebBundle(data: Uint8Array): WebBundle {
  if (data.length < 8) throw new Error('WebBundle data too short');

  let pos = 0;
  const assetCount = readU32(data, pos); pos += 4;
  const indexLen = readU32(data, pos); pos += 4;
  if (pos + indexLen > data.length) throw new Error('WebBundle index truncated');
  const index = new TextDecoder().decode(data.slice(pos, pos + indexLen)); pos += indexLen;

  const assets: AiaAsset[] = [];
  for (let i = 0; i < assetCount; i++) {
    if (pos >= data.length) throw new Error('WebBundle asset metadata truncated');
    const pathLen = data[pos]; pos += 1;
    const path = new TextDecoder().decode(data.slice(pos, pos + pathLen)); pos += pathLen;

    const mimeLen = data[pos]; pos += 1;
    const mimeType = new TextDecoder().decode(data.slice(pos, pos + mimeLen)); pos += mimeLen;

    const dataLen = readU32(data, pos); pos += 4;
    if (pos + dataLen > data.length) throw new Error('WebBundle asset data truncated');
    const assetData = data.slice(pos, pos + dataLen); pos += dataLen;

    assets.push({ path, mimeType, data: assetData });
  }

  // Metadata (optional-ish in practice, but spec says it follows)
  let metadata: BundleMetadata = {
    version: '1',
    entry_point: '/index.html',
    csp: "default-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'",
  };
  if (pos + 4 <= data.length) {
    const metaLen = readU32(data, pos); pos += 4;
    if (pos + metaLen <= data.length) {
      const metaJson = new TextDecoder().decode(data.slice(pos, pos + metaLen));
      metadata = JSON.parse(metaJson);
    }
  }

  return { index, assets, metadata };
}

function extractEmbeddedSignature(data: Uint8Array): AiaSignatureBlock | null {
  const markerPos = indexOfBytes(data, MARKER_SIG);
  if (markerPos === -1) return null;

  const lenPos = markerPos + MARKER_SIG.length;
  if (lenPos + 4 > data.length) return null;

  const sigLen = readU32(data, lenPos);
  const jsonPos = lenPos + 4;
  if (jsonPos + sigLen > data.length) return null;

  const json = new TextDecoder().decode(data.slice(jsonPos, jsonPos + sigLen));
  try {
    return JSON.parse(json) as AiaSignatureBlock;
  } catch {
    return null;
  }
}

/** Reconstruct signable content: all bytes except the embedded signature block. */
function extractSignableContent(data: Uint8Array): Uint8Array {
  const markerPos = indexOfBytes(data, MARKER_SIG);
  if (markerPos === -1) return data;

  const lenPos = markerPos + MARKER_SIG.length;
  const sigLen = readU32(data, lenPos);
  const blockEnd = lenPos + 4 + sigLen;

  const before = data.slice(0, markerPos);
  const after = data.slice(blockEnd);

  const out = new Uint8Array(before.length + after.length);
  out.set(before, 0);
  out.set(after, before.length);
  return out;
}

// ─── Low-level helpers ─────────────────────────────────────────────────────

function startsWithBytes(data: Uint8Array, prefix: Uint8Array): boolean {
  if (data.length < prefix.length) return false;
  for (let i = 0; i < prefix.length; i++) {
    if (data[i] !== prefix[i]) return false;
  }
  return true;
}

function startsWithStr(data: Uint8Array, str: string): boolean {
  return startsWithBytes(data, new TextEncoder().encode(str));
}

function indexOfBytes(haystack: Uint8Array, needle: Uint8Array): number {
  if (needle.length === 0) return 0;
  for (let i = 0; i <= haystack.length - needle.length; i++) {
    let found = true;
    for (let j = 0; j < needle.length; j++) {
      if (haystack[i + j] !== needle[j]) {
        found = false;
        break;
      }
    }
    if (found) return i;
  }
  return -1;
}

function readU32(data: Uint8Array, offset: number): number {
  return (
    data[offset] |
    (data[offset + 1] << 8) |
    (data[offset + 2] << 16) |
    (data[offset + 3] << 24)
  );
}

function readU64(data: Uint8Array, offset: number): bigint {
  const lo = BigInt(readU32(data, offset));
  const hi = BigInt(readU32(data, offset + 4));
  return lo | (hi << 32n);
}

function equalBytes(a: Uint8Array, b: Uint8Array): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

function bytesToHex(buf: Uint8Array): string {
  const hex: string[] = [];
  for (let i = 0; i < buf.length; i++) {
    hex.push(buf[i].toString(16).padStart(2, '0'));
  }
  return hex.join('');
}

// ─── Crypto helpers (environment-agnostic) ─────────────────────────────────

/** SHA-256 via Web Crypto API (works in modern browsers, Node 18+, Deno, Bun). */
async function sha256(data: Uint8Array): Promise<Uint8Array> {
  const subtle = (globalThis as any).crypto?.subtle as SubtleCrypto | undefined;
  if (subtle) {
    const buf = await subtle.digest('SHA-256', data as any);
    return new Uint8Array(buf);
  }
  // Node.js fallback for environments without global subtle
  try {
    const nodeCrypto = await import('node:crypto');
    return nodeCrypto.createHash('sha256').update(data).digest();
  } catch {
    throw new Error('SHA-256 not available in this environment');
  }
}

/**
 * Attempt Ed25519 verification via SubtleCrypto (Chromium 105+, Node 20+
 * experimental) or fallback. Returns false on failure.
 */
async function verifyEd25519(
  publicKeyHex: string,
  signatureHex: string,
  messageHex: string
): Promise<boolean> {
  const subtle = (globalThis as any).crypto?.subtle as SubtleCrypto | undefined;
  if (!subtle) return false;

  const pk = hexToBytes(publicKeyHex);
  const sig = hexToBytes(signatureHex);
  const msg = hexToBytes(messageHex);

  if (pk.length !== 32 || sig.length !== 64) return false;

  try {
    const key = await subtle.importKey(
      'raw',
      pk as any,
      { name: 'Ed25519' },
      false,
      ['verify']
    );
    return await subtle.verify('Ed25519', key, sig as any, msg as any);
  } catch {
    return false;
  }
}

function hexToBytes(hex: string): Uint8Array {
  const len = hex.length;
  const out = new Uint8Array(len / 2);
  for (let i = 0; i < len; i += 2) {
    out[i / 2] = parseInt(hex.slice(i, i + 2), 16);
  }
  return out;
}
