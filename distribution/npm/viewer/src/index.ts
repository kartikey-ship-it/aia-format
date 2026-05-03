/**
 * AIA Viewer — Embeddable browser component for rendering .AIA files.
 *
 * This module is a thin wrapper around the parser that injects the extracted
 * WebBundle into a sandboxed iframe inside a user-supplied DOM container.
 */

import { parseAia, ParsedAia, AiaHeader, WebBundle } from '@aia/parser';

export interface ViewerOptions {
  /** Additional CSS string applied to the container */
  containerStyles?: string;
  /** Custom sandbox tokens (default: allow-scripts allow-same-origin) */
  sandbox?: string;
  /** If true, disables the floating header bar */
  hideHeader?: boolean;
}

/**
 * Render an AIA file into a DOM container.
 *
 * @param container — target HTMLElement (e.g. a `<div>`)
 * @param file — a File object from a file input or drag-and-drop event
 * @param opts — optional viewer configuration
 */
export async function renderAiaViewer(
  container: HTMLElement,
  file: File,
  opts?: ViewerOptions
): Promise<void> {
  const buffer = await file.arrayBuffer();
  const data = new Uint8Array(buffer);
  renderAiaViewerFromData(container, data, opts);
}

/**
 * Render an AIA document from raw bytes into a DOM container.
 *
 * @param container — target HTMLElement (e.g. a `<div>`)
 * @param data — raw Uint8Array of the .AIA file
 * @param opts — optional viewer configuration
 */
export function renderAiaViewerFromData(
  container: HTMLElement,
  data: Uint8Array,
  opts?: ViewerOptions
): void {
  container.innerHTML = '<div class="aia-loading" style="font-family:sans-serif;padding:1rem;">Parsing document…</div>';

  let doc: ParsedAia;
  try {
    doc = parseAia(data);
  } catch (err) {
    container.innerHTML = `
      <div class="aia-error" style="font-family:sans-serif;padding:1rem;color:#b00020;">
        <h3>Failed to open .AIA file</h3>
        <p>${escapeHtml((err as Error).message)}</p>
      </div>`;
    return;
  }

  renderDocument(container, doc, opts);
}

// ─── Internal rendering ────────────────────────────────────────────────────

function renderDocument(
  container: HTMLElement,
  doc: ParsedAia,
  opts?: ViewerOptions
): void {
  const { header, bundle } = doc;
  const sandbox = opts?.sandbox ?? 'allow-scripts allow-same-origin';

  container.innerHTML = '';
  container.style.cssText = opts?.containerStyles ?? 'position:relative;width:100%;height:100vh;background:#0a0a0a;';

  // Header bar
  if (!opts?.hideHeader) {
    const bar = document.createElement('div');
    bar.className = 'aia-header-bar';
    bar.style.cssText =
      'display:flex;align-items:center;justify-content:space-between;' +
      'padding:0.5rem 1rem;background:#1a1a1a;color:#e0e0e0;' +
      'font-family:sans-serif;font-size:0.875rem;border-bottom:1px solid #333;';
    bar.innerHTML = `
      <div>
        <strong>${escapeHtml(header.title)}</strong>
        <span style="opacity:0.7;margin-left:0.5rem;">
          ${escapeHtml(header.author)} · AIA v${header.version}
        </span>
      </div>
      <div style="opacity:0.6;">${escapeHtml(header.description)}</div>
    `;
    container.appendChild(bar);
  }

  // Sandbox iframe
  const iframe = document.createElement('iframe');
  iframe.className = 'aia-content-frame';
  iframe.style.cssText = 'width:100%;height:100%;border:none;display:block;';
  iframe.sandbox.add(...sandbox.split(/\s+/).filter(Boolean));

  container.appendChild(iframe);

  // Build HTML with asset blob URLs injected
  let html = bundle.index;
  const objectUrls: string[] = [];

  for (const asset of bundle.assets) {
    const blob = new Blob([asset.data as any], { type: asset.mimeType });
    const url = URL.createObjectURL(blob);
    objectUrls.push(url);
    html = html.replace(new RegExp(escapeRegExp(asset.path), 'g'), url);
  }

  // Write into iframe
  const iframeDoc = iframe.contentDocument || iframe.contentWindow?.document;
  if (iframeDoc) {
    iframeDoc.open();
    iframeDoc.write(html);
    iframeDoc.close();
  }

  // Clean up object URLs when iframe is removed from DOM (best-effort)
  const observer = new MutationObserver((mutations) => {
    for (const m of mutations) {
      for (const node of Array.from(m.removedNodes)) {
        if (node === iframe || (node instanceof HTMLElement && node.contains(iframe))) {
          objectUrls.forEach(URL.revokeObjectURL);
          observer.disconnect();
          return;
        }
      }
    }
  });
  if (container.parentNode) {
    observer.observe(container.parentNode, { childList: true, subtree: true });
  }
}

// ─── Utilities ─────────────────────────────────────────────────────────────

function escapeHtml(str: string): string {
  const div = document.createElement('div');
  div.textContent = str;
  return div.innerHTML;
}

function escapeRegExp(str: string): string {
  return str.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

// Re-export parser types for convenience
export { ParsedAia, AiaHeader, WebBundle };
