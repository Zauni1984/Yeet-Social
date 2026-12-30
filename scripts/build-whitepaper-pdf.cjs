#!/usr/bin/env node
// Renders the whitepaper draft (docs/mica/02-whitepaper-entwurf-yeet.md) to
// backend/src/static_assets/whitepaper.pdf with headless Chromium (Playwright).
// The backend bakes that file in and serves it at /api/v1/whitepaper.pdf.
//
//   node scripts/build-whitepaper-pdf.cjs
//
// The Markdown subset the draft uses (headings, rules, quotes, tables, nested
// lists, bold, code, links) is converted here, so no extra package is needed.
const fs = require('fs');
const path = require('path');
const { chromium } = require('playwright');

const root = path.resolve(__dirname, '..');
const src = path.join(root, 'docs', 'mica', '02-whitepaper-entwurf-yeet.md');
const out = path.join(root, 'backend', 'src', 'static_assets', 'whitepaper.pdf');

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

function inline(text) {
  const codes = [];
  let s = esc(text).replace(/`([^`]+)`/g, (_, c) => { codes.push(c); return `\u0000${codes.length - 1}\u0000`; });
  s = s.replace(/\[([^\]]+)\]\(([^)]+)\)/g, (_, label, href) =>
    /^https?:/.test(href) ? `<a href="${href}">${label}</a>` : label);
  s = s.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
  s = s.replace(/⟦/g, '<span class="open">⟦').replace(/⟧/g, '⟧</span>');
  return s.replace(/\u0000(\d+)\u0000/g, (_, i) => `<code>${codes[+i]}</code>`);
}

const isItem = (l) => /^(-|\d+\.) /.test(l);
const isTable = (ls, i) => /^\|/.test(ls[i]) && /^\|[\s:|-]+\|$/.test(ls[i + 1] || '');
const cells = (l) => l.trim().replace(/^\||\|$/g, '').split('|').map((c) => c.trim());

function blocks(ls) {
  let html = '';
  let i = 0;
  while (i < ls.length) {
    const l = ls[i];
    if (!l.trim()) { i++; continue; }
    const h = /^(#{1,4}) (.*)$/.exec(l);
    if (h) { html += `<h${h[1].length}>${inline(h[2])}</h${h[1].length}>`; i++; continue; }
    if (/^---+$/.test(l)) { html += '<hr>'; i++; continue; }
    if (/^>/.test(l)) {
      const q = [];
      while (i < ls.length && /^>/.test(ls[i])) q.push(ls[i++].replace(/^> ?/, ''));
      html += `<blockquote>${blocks(q)}</blockquote>`;
      continue;
    }
    if (isTable(ls, i)) {
      const head = cells(ls[i]);
      i += 2;
      let rows = '';
      while (i < ls.length && /^\|/.test(ls[i])) {
        rows += `<tr>${cells(ls[i++]).map((c) => `<td>${inline(c)}</td>`).join('')}</tr>`;
      }
      html += `<table><thead><tr>${head.map((c) => `<th>${inline(c)}</th>`).join('')}</tr></thead><tbody>${rows}</tbody></table>`;
      continue;
    }
    if (isItem(l)) {
      const ordered = /^\d/.test(l);
      let items = '';
      while (i < ls.length && isItem(ls[i]) && /^\d/.test(ls[i]) === ordered) {
        const width = /^(-|\d+\.) /.exec(ls[i])[0].length;
        const body = [ls[i++].slice(width)];
        while (i < ls.length) {
          if (/^ {2,}\S/.test(ls[i])) { body.push(ls[i++].replace(new RegExp(`^ {1,${width}}`), '')); continue; }
          if (!ls[i].trim() && /^ {2,}\S/.test(ls[i + 1] || '')) { body.push(''); i++; continue; }
          break;
        }
        items += `<li>${blocks(body)}</li>`;
      }
      html += ordered ? `<ol>${items}</ol>` : `<ul>${items}</ul>`;
      continue;
    }
    const p = [];
    while (i < ls.length && ls[i].trim() && !/^(#{1,4} |>|---+$)/.test(ls[i]) && !isItem(ls[i]) && !isTable(ls, i)) p.push(ls[i++].trim());
    html += `<p>${inline(p.join(' '))}</p>`;
  }
  return html;
}

const css = `
@page { size: A4; margin: 18mm 16mm 20mm; }
body { font-family: "Liberation Sans", "DejaVu Sans", Arial, sans-serif; font-size: 9.5pt; line-height: 1.45; color: #16181d; }
.banner { border: 1.5pt solid #b45309; background: #fff7ed; padding: 7pt 9pt; font-size: 8.5pt; margin-bottom: 14pt; }
h1 { font-size: 19pt; margin: 0 0 8pt; }
h2 { font-size: 13.5pt; margin: 18pt 0 6pt; padding-bottom: 3pt; border-bottom: 0.75pt solid #c9ccd3; break-after: avoid; }
h3 { font-size: 11pt; margin: 13pt 0 5pt; break-after: avoid; }
p { margin: 0 0 6pt; }
li > p { margin-bottom: 3pt; }
ul, ol { margin: 0 0 6pt; padding-left: 15pt; }
blockquote { margin: 0 0 7pt; padding: 5pt 9pt; border-left: 2.5pt solid #6b7280; background: #f3f4f6; }
blockquote p:last-child { margin-bottom: 0; }
table { border-collapse: collapse; width: 100%; margin: 4pt 0 9pt; font-size: 8.5pt; }
th, td { border: 0.5pt solid #c9ccd3; padding: 3pt 5pt; text-align: left; vertical-align: top; overflow-wrap: break-word; }
th { background: #eef0f3; }
tr { break-inside: avoid; }
code { font-family: "Liberation Mono", "DejaVu Sans Mono", monospace; font-size: 8.5pt; background: #eef0f3; padding: 0 2pt; overflow-wrap: anywhere; }
.open { background: #fef3c7; }
a { color: #1d4ed8; text-decoration: none; }
hr { border: 0; border-top: 0.75pt solid #c9ccd3; margin: 10pt 0; }
`;

(async () => {
  const md = fs.readFileSync(src, 'utf8').replace(/^# 02 — /, '# ');
  const version = (/\*\*Version:\*\* ([^\s(]+)/.exec(md) || [])[1] || '';
  const banner = 'ENTWURF — noch nicht nach MiCA notifiziert und keine gebilligte Fassung. Dieses Dokument dient der '
    + 'Transparenz und Vorbereitung. Es ist kein Angebot und keine Anlageberatung. Gelb markierte Stellen ⟦…⟧ sind noch offen.';
  const html = `<!doctype html><html lang="de"><head><meta charset="utf-8"><title>YEET Whitepaper (Entwurf)</title>`
    + `<style>${css}</style></head><body><div class="banner">${banner}</div>${blocks(md.split('\n'))}</body></html>`;
  const browser = await chromium.launch();
  const page = await browser.newPage();
  await page.setContent(html, { waitUntil: 'load' });
  const small = 'font-family:Liberation Sans,DejaVu Sans,Arial,sans-serif;font-size:7.5pt;color:#555;width:100%;padding:0 16mm;';
  await page.pdf({
    path: out,
    format: 'A4',
    printBackground: true,
    preferCSSPageSize: true,
    displayHeaderFooter: true,
    headerTemplate: '<span></span>',
    footerTemplate: `<div style="${small}display:flex;justify-content:space-between;"><span>YEET Whitepaper · ${version} · justyeet.it</span><span>Seite <span class="pageNumber"></span> / <span class="totalPages"></span></span></div>`,
  });
  await browser.close();
  console.log('written', path.relative(root, out));
})().catch((e) => { console.error(e); process.exit(1); });
