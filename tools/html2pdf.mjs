#!/usr/bin/env node
// html2pdf.mjs — Renders HTML to a multi-page PDF using headless Chrome
//
// Features:
// - Auto-paginates long content
// - Converts <canvas> to static images before PDF generation
// - Supports <template data-aia-pdf> for PDF-only content
// - Supports @media aia-pdf CSS for PDF-specific styling
//
// Usage: node html2pdf.mjs <input.html> <output.pdf>

import puppeteer from 'puppeteer';
import { readFileSync, writeFileSync } from 'fs';
import { resolve } from 'path';

const [,, inputPath, outputPath] = process.argv;

if (!inputPath || !outputPath) {
  console.error('Usage: node html2pdf.mjs <input.html> <output.pdf>');
  process.exit(1);
}

const html = readFileSync(resolve(inputPath), 'utf-8');

const browser = await puppeteer.launch({
  headless: true,
  args: ['--no-sandbox', '--disable-setuid-sandbox'],
});

const page = await browser.newPage();

await page.setContent(html, { waitUntil: 'networkidle0' });
await page.setViewport({ width: 1280, height: 900 });

// Wait for any dynamic rendering (charts, etc.)
await new Promise(r => setTimeout(r, 800));

// Inject PDF preparation script before generating PDF
await page.evaluate(() => {
  // 1. Convert all <canvas> elements to static images
  document.querySelectorAll('canvas').forEach(canvas => {
    try {
      const img = document.createElement('img');
      img.src = canvas.toDataURL('image/png');
      img.style.width = '100%';
      img.style.maxWidth = canvas.width + 'px';
      img.style.display = 'block';
      img.style.margin = '1rem auto';
      canvas.parentNode.replaceChild(img, canvas);
    } catch(e) {
      // Canvas tainted or not rendered — replace with placeholder
      const div = document.createElement('div');
      div.style.cssText = 'background:#f0f0f0;padding:2rem;text-align:center;color:#999;border:1px dashed #ccc;margin:1rem 0;';
      div.textContent = '[Chart — view in AIA Viewer for interactive version]';
      canvas.parentNode.replaceChild(div, canvas);
    }
  });

  // 2. Expand <details> elements
  document.querySelectorAll('details').forEach(d => d.open = true);

  // 3. Show PDF-specific templates (hidden in interactive view)
  document.querySelectorAll('template[data-aia-pdf]').forEach(tpl => {
    const content = tpl.content.cloneNode(true);
    tpl.parentNode.replaceChild(content, tpl);
  });

  // 4. Replace interactive controls with static equivalents
  // Buttons → styled labels
  document.querySelectorAll('button').forEach(btn => {
    const span = document.createElement('span');
    span.textContent = btn.textContent;
    span.style.cssText = 'display:inline-block;padding:0.35rem 0.85rem;background:#eee;border:1px solid #ccc;border-radius:4px;font-size:0.85rem;color:#333;';
    btn.parentNode.replaceChild(span, btn);
  });

  // Inputs → static text
  document.querySelectorAll('input, select, textarea').forEach(el => {
    const span = document.createElement('span');
    span.textContent = el.value || el.placeholder || '';
    span.style.cssText = 'display:inline-block;padding:0.25rem 0.5rem;background:#f9f9f9;border-bottom:1px solid #ccc;min-width:100px;';
    el.parentNode.replaceChild(span, el);
  });

  // 5. Hide elements marked as interactive-only
  document.querySelectorAll('[data-aia-interactive]').forEach(el => el.remove());

  // 6. Force background colors to print
  const style = document.createElement('style');
  style.textContent = `
    @page { margin: 0; }
    * { -webkit-print-color-adjust: exact !important; print-color-adjust: exact !important; }
  `;
  document.head.appendChild(style);
});

// Generate multi-page PDF
const pdf = await page.pdf({
  format: 'A4',
  printBackground: true,
  margin: { top: '20mm', bottom: '20mm', left: '15mm', right: '15mm' },
  displayHeaderFooter: true,
  headerTemplate: '<span></span>',
  footerTemplate: `
    <div style="width:100%;text-align:center;font-size:9px;color:#999;padding:0 15mm;">
      <span class="pageNumber"></span> / <span class="totalPages"></span>
    </div>
  `,
});

await browser.close();

writeFileSync(resolve(outputPath), pdf);
console.log(`PDF written: ${outputPath} (${pdf.length} bytes)`);
