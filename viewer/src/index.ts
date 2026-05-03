/**
 * AIA Viewer — opens .AIA files as interactive documents in the browser
 *
 * Architecture:
 * 1. User drops/selects a .AIA file
 * 2. We parse it (native AIA or PDF polyglot)
 * 3. Extract the WebBundle (interactive HTML + assets)
 * 4. Render it inside a sandboxed iframe
 * 5. If WASM modules are present, load and execute them
 */

interface AiaHeader {
  version: number;
  created_at: number;
  title: string;
  author: string;
  description: string;
  content_hash: string;
  flags: {
    interactive: boolean;
    persistent_state: boolean;
    signed: boolean;
    executable: boolean;
  };
}

interface AiaSection {
  type: number;
  offset: number;
  length: number;
  checksum: Uint8Array;
}

interface WebBundle {
  index: string;
  assets: Array<{ path: string; mimeType: string; data: Uint8Array }>;
  metadata: { version: string; entryPoint: string; csp: string };
}

const SECTION_TYPES: Record<number, string> = {
  0x01: 'Header',
  0x02: 'WebBundle',
  0x03: 'WasmModule',
  0x04: 'PdfFace',
  0x05: 'Signature',
  0x06: 'StateData',
  0x07: 'Manifest',
  0x10: 'Asset',
};

export class AiaViewer {
  private container: HTMLElement;
  private iframe: HTMLIFrameElement | null = null;

  constructor(containerId: string) {
    const el = document.getElementById(containerId);
    if (!el) throw new Error(`Container #${containerId} not found`);
    this.container = el;
  }

  async loadFile(file: File): Promise<void> {
    const buffer = await file.arrayBuffer();
    const data = new Uint8Array(buffer);

    this.container.innerHTML = '<div class="aia-loading">Parsing document...</div>';

    try {
      const doc = this.parseAia(data);
      this.render(doc);
    } catch (err) {
      this.container.innerHTML = `
        <div class="aia-error">
          <h3>Failed to open .AIA file</h3>
          <p>${(err as Error).message}</p>
        </div>`;
    }
  }

  private parseAia(data: Uint8Array): { header: AiaHeader; webbundle: WebBundle } {
    // Check if it's a PDF polyglot
    const isPdf = this.startsWith(data, '%PDF-');
    const isNative = this.startsWithBytes(data, new Uint8Array([0x41, 0x49, 0x41, 0x01]));

    if (isNative) {
      return this.parseNative(data);
    } else if (isPdf) {
      return this.parsePolyglot(data);
    }

    throw new Error('Not a valid AIA file');
  }

  private parseNative(data: Uint8Array): { header: AiaHeader; webbundle: WebBundle } {
    const sectionCount = (data[4] | (data[5] << 8));
    const tableStart = 6;
    const sections: AiaSection[] = [];

    for (let i = 0; i < sectionCount; i++) {
      const offset = tableStart + i * 49;
      sections.push({
        type: data[offset],
        offset: Number(this.readU64(data, offset + 1)),
        length: Number(this.readU64(data, offset + 9)),
        checksum: data.slice(offset + 17, offset + 49),
      });
    }

    const headerSection = sections.find(s => s.type === 0x01);
    const wbSection = sections.find(s => s.type === 0x02);

    if (!headerSection || !wbSection) {
      throw new Error('Missing required sections');
    }

    const headerJson = new TextDecoder().decode(
      data.slice(headerSection.offset, headerSection.offset + Number(headerSection.length))
    );
    const header: AiaHeader = JSON.parse(headerJson);

    const wbData = data.slice(wbSection.offset, wbSection.offset + Number(wbSection.length));
    const webbundle = this.parseWebBundle(wbData);

    return { header, webbundle };
  }

  private parsePolyglot(data: Uint8Array): { header: AiaHeader; webbundle: WebBundle } {
    const marker = new TextEncoder().encode('%%AIA-SECTIONS%%');
    let markerPos = -1;

    for (let i = 0; i < data.length - marker.length; i++) {
      let found = true;
      for (let j = 0; j < marker.length; j++) {
        if (data[i + j] !== marker[j]) { found = false; break; }
      }
      if (found) { markerPos = i; break; }
    }

    if (markerPos === -1) throw new Error('No AIA sections found in PDF');

    const tableStart = markerPos + marker.length;
    const sectionCount = (data[tableStart] | (data[tableStart + 1] << 8));
    const sections: AiaSection[] = [];

    for (let i = 0; i < sectionCount; i++) {
      const offset = tableStart + 2 + i * 49;
      sections.push({
        type: data[offset],
        offset: Number(this.readU64(data, offset + 1)),
        length: Number(this.readU64(data, offset + 9)),
        checksum: data.slice(offset + 17, offset + 49),
      });
    }

    const headerSection = sections.find(s => s.type === 0x01);
    const wbSection = sections.find(s => s.type === 0x02);

    if (!headerSection || !wbSection) throw new Error('Missing required sections');

    const headerJson = new TextDecoder().decode(
      data.slice(headerSection.offset, headerSection.offset + Number(headerSection.length))
    );
    const header: AiaHeader = JSON.parse(headerJson);

    const wbData = data.slice(wbSection.offset, wbSection.offset + Number(wbSection.length));
    const webbundle = this.parseWebBundle(wbData);

    return { header, webbundle };
  }

  private parseWebBundle(data: Uint8Array): WebBundle {
    let pos = 0;

    const assetCount = this.readU32(data, pos); pos += 4;
    const indexLen = this.readU32(data, pos); pos += 4;
    const index = new TextDecoder().decode(data.slice(pos, pos + indexLen)); pos += indexLen;

    const assets: WebBundle['assets'] = [];
    for (let i = 0; i < assetCount; i++) {
      const pathLen = data[pos]; pos += 1;
      const path = new TextDecoder().decode(data.slice(pos, pos + pathLen)); pos += pathLen;
      const mimeLen = data[pos]; pos += 1;
      const mimeType = new TextDecoder().decode(data.slice(pos, pos + mimeLen)); pos += mimeLen;
      const dataLen = this.readU32(data, pos); pos += 4;
      const assetData = data.slice(pos, pos + dataLen); pos += dataLen;
      assets.push({ path, mimeType, data: assetData });
    }

    // Metadata
    const metadataLen = this.readU32(data, pos); pos += 4;
    const metaJson = new TextDecoder().decode(data.slice(pos, pos + metadataLen));
    const metadata = JSON.parse(metaJson);

    return { index, assets, metadata };
  }

  private render(doc: { header: AiaHeader; webbundle: WebBundle }): void {
    const { header, webbundle } = doc;

    // Create iframe for the interactive content
    this.iframe = document.createElement('iframe');
    this.iframe.sandbox.add('allow-scripts', 'allow-same-origin');
    this.iframe.style.cssText = 'width:100%;height:100vh;border:none;background:#0a0a0a;';

    // Inject assets as data URLs
    let html = webbundle.index;
    for (const asset of webbundle.assets) {
      const blob = new Blob([asset.data], { type: asset.mimeType });
      const url = URL.createObjectURL(blob);
      html = html.replace(new RegExp(asset.path, 'g'), url);
    }

    // Write to iframe
    this.container.innerHTML = '';
    this.container.appendChild(this.iframe);

    const iframeDoc = this.iframe.contentDocument || this.iframe.contentWindow?.document;
    if (iframeDoc) {
      iframeDoc.open();
      iframeDoc.write(html);
      iframeDoc.close();
    }

    // Add header bar
    const headerBar = document.createElement('div');
    headerBar.className = 'aia-header-bar';
    headerBar.innerHTML = `
      <div class="aia-header-info">
        <strong>${this.escapeHtml(header.title)}</strong>
        <span class="aia-meta">${this.escapeHtml(header.author)} · AIA v${header.version}</span>
      </div>
    `;
    this.container.insertBefore(headerBar, this.iframe);
  }

  private startsWith(data: Uint8Array, str: string): boolean {
    const bytes = new TextEncoder().encode(str);
    if (data.length < bytes.length) return false;
    for (let i = 0; i < bytes.length; i++) {
      if (data[i] !== bytes[i]) return false;
    }
    return true;
  }

  private startsWithBytes(data: Uint8Array, bytes: Uint8Array): boolean {
    if (data.length < bytes.length) return false;
    for (let i = 0; i < bytes.length; i++) {
      if (data[i] !== bytes[i]) return false;
    }
    return true;
  }

  private readU32(data: Uint8Array, offset: number): number {
    return data[offset] | (data[offset + 1] << 8) | (data[offset + 2] << 16) | (data[offset + 3] << 24);
  }

  private readU64(data: Uint8Array, offset: number): bigint {
    const lo = BigInt(this.readU32(data, offset));
    const hi = BigInt(this.readU32(data, offset + 4));
    return lo | (hi << 32n);
  }

  private escapeHtml(str: string): string {
    const div = document.createElement('div');
    div.textContent = str;
    return div.innerHTML;
  }
}

// Auto-initialize if DOM is ready
if (typeof document !== 'undefined') {
  document.addEventListener('DOMContentLoaded', () => {
    const viewer = new AiaViewer('aia-container');

    // File input handler
    const fileInput = document.getElementById('aia-file-input') as HTMLInputElement;
    if (fileInput) {
      fileInput.addEventListener('change', async (e) => {
        const file = (e.target as HTMLInputElement).files?.[0];
        if (file) await viewer.loadFile(file);
      });
    }

    // Drag and drop
    const dropZone = document.getElementById('aia-drop-zone');
    if (dropZone) {
      dropZone.addEventListener('dragover', (e) => {
        e.preventDefault();
        dropZone.classList.add('drag-over');
      });
      dropZone.addEventListener('dragleave', () => {
        dropZone.classList.remove('drag-over');
      });
      dropZone.addEventListener('drop', async (e) => {
        e.preventDefault();
        dropZone.classList.remove('drag-over');
        const file = e.dataTransfer?.files[0];
        if (file) await viewer.loadFile(file);
      });
    }

    (window as any).__aiaViewer = viewer;
  });
}
