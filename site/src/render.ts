import { Marked } from 'marked';
import { markedHighlight } from 'marked-highlight';
import hljs from 'highlight.js/lib/core';
import rust from 'highlight.js/lib/languages/rust';
import bash from 'highlight.js/lib/languages/bash';
import json from 'highlight.js/lib/languages/json';
import ini from 'highlight.js/lib/languages/ini';
import sql from 'highlight.js/lib/languages/sql';
import yaml from 'highlight.js/lib/languages/yaml';
import kotlin from 'highlight.js/lib/languages/kotlin';
import swift from 'highlight.js/lib/languages/swift';
import java from 'highlight.js/lib/languages/java';
import dart from 'highlight.js/lib/languages/dart';
import http from 'highlight.js/lib/languages/http';
import plaintext from 'highlight.js/lib/languages/plaintext';
import { files, sources } from './content';
import { checkKey, exKey } from './progress';

hljs.registerLanguage('rust', rust);
hljs.registerLanguage('bash', bash);
hljs.registerLanguage('sh', bash);
hljs.registerLanguage('shell', bash);
hljs.registerLanguage('console', bash);
hljs.registerLanguage('json', json);
hljs.registerLanguage('toml', ini);
hljs.registerLanguage('ini', ini);
hljs.registerLanguage('sql', sql);
hljs.registerLanguage('yaml', yaml);
hljs.registerLanguage('yml', yaml);
hljs.registerLanguage('kotlin', kotlin);
hljs.registerLanguage('swift', swift);
hljs.registerLanguage('java', java);
hljs.registerLanguage('dart', dart);
hljs.registerLanguage('http', http);
hljs.registerLanguage('text', plaintext);

/** "rust,compile_fail" -> "rust" */
const baseLang = (lang: string) => lang.split(/[,\s]/)[0].toLowerCase();

const highlighted = new Marked(
  markedHighlight({
    emptyLangClass: 'hljs',
    langPrefix: 'hljs language-',
    highlight(code, lang) {
      const l = baseLang(lang || '');
      if (l === 'mermaid') return code;
      if (l && hljs.getLanguage(l)) return hljs.highlight(code, { language: l }).value;
      return code;
    },
  }),
  { gfm: true },
);

const plain = new Marked({ gfm: true });

/** Inline markdown (code spans, emphasis, links) without a wrapping paragraph. */
export function inlineHtml(md: string): string {
  return highlighted.parseInline(md, { async: false }) as string;
}

export function toHtml(md: string): string {
  return highlighted.parse(md, { async: false }) as string;
}

const langOfPath = (p: string) =>
  p.endsWith('.rs') ? 'rust' : p.endsWith('.toml') ? 'toml' : p.endsWith('.yml') ? 'yaml' : 'text';

export function sourceToHtml(path: string, code: string): string {
  const lang = langOfPath(path);
  const html = hljs.highlight(code, { language: lang }).value;
  return `<h1><code>${path.split('/').pop()}</code></h1><p class="muted">${path}</p><pre><code class="hljs language-${lang}">${html}</code></pre>`;
}

// ---------- links -----------------------------------------------------------

/** Resolve a relative link found in `from` to a repo path, or null. */
export function resolveLink(from: string, href: string): string | null {
  const url = new URL(href, 'http://repo/' + from);
  if (url.host !== 'repo') return null;
  let p = decodeURIComponent(url.pathname.slice(1)).replace(/\/$/, '');
  if (files.has(p) || sources.has(p)) return p;
  if (files.has(`${p}/README.md`)) return `${p}/README.md`;
  if (p === '' && files.has('README.md')) return 'README.md';
  // A folder without a README: open its first page.
  const inDir = [...files.keys()]
    .filter((f) => f.startsWith(`${p}/`) && !f.slice(p.length + 1).includes('/'))
    .sort((a, b) => a.localeCompare(b, undefined, { numeric: true }));
  return inDir[0] ?? null;
}

export function slugify(text: string): string {
  return text
    .toLowerCase()
    .trim()
    .replace(/[^\p{L}\p{N}\s_-]/gu, '')
    .replace(/\s/g, '-');
}

// ---------- trackable items ---------------------------------------------------

/**
 * Tag every trackable element under `root` with data-key and return the keys.
 * Used both for interactive rendering and (with a detached DOM) for counting.
 */
export function tagTrackables(root: ParentNode, path: string): string[] {
  const keys: string[] = [];

  root.querySelectorAll<HTMLInputElement>('li > input[type="checkbox"], li > p > input[type="checkbox"]').forEach(
    (input, i) => {
      const key = checkKey(path, i);
      input.dataset.key = key;
      input.closest('li')?.classList.add('task');
      keys.push(key);
    },
  );

  if (path.endsWith('/exercises/README.md')) {
    root.querySelectorAll('table').forEach((table) => {
      const heads = [...table.querySelectorAll('thead th')].map((th) => th.textContent?.trim() ?? '');
      const col = heads.findIndex((h) => h === '#' || h.toLowerCase() === 'id');
      if (col < 0) return;
      const doc = table.ownerDocument;
      const th = doc.createElement('th');
      th.textContent = 'Done';
      table.querySelector('thead tr')?.prepend(th);
      table.querySelectorAll('tbody tr').forEach((tr) => {
        const id = tr.children[col]?.textContent?.trim();
        const td = doc.createElement('td');
        if (id) {
          const input = doc.createElement('input');
          input.type = 'checkbox';
          const key = exKey(path, id);
          input.dataset.key = key;
          input.title = `Mark exercise ${id} done`;
          td.append(input);
          keys.push(key);
        }
        tr.prepend(td);
      });
      table.classList.add('exercise-table');
    });
  }
  return keys;
}

const countCache = new Map<string, string[]>();

/** Keys of all checklist items and exercises in a markdown page (cached). */
export function trackablesOf(path: string): string[] {
  let keys = countCache.get(path);
  if (!keys) {
    const md = files.get(path) ?? '';
    const doc = new DOMParser().parseFromString(plain.parse(md, { async: false }) as string, 'text/html');
    keys = tagTrackables(doc.body, path);
    countCache.set(path, keys);
  }
  return keys;
}

// ---------- copy buttons ------------------------------------------------------------

async function copyText(text: string): Promise<void> {
  if (navigator.clipboard && window.isSecureContext) {
    try {
      await navigator.clipboard.writeText(text);
      return;
    } catch {
      // Permission denied (e.g. embedded browsers): fall through.
    }
  }
  // Fallback for non-secure origins (e.g. a LAN IP over http) and denied permission.
  const ta = document.createElement('textarea');
  ta.value = text;
  ta.style.position = 'fixed';
  ta.style.opacity = '0';
  document.body.append(ta);
  ta.select();
  const ok = document.execCommand('copy');
  ta.remove();
  if (!ok) throw new Error('copy failed');
}

/** Add a copy button to every code block under `root`. */
export function addCopyButtons(root: HTMLElement) {
  root.querySelectorAll<HTMLElement>('pre').forEach((pre) => {
    const code = pre.querySelector('code');
    if (!code || pre.querySelector('.copy-btn')) return;
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'copy-btn';
    btn.textContent = 'Copy';
    btn.setAttribute('aria-label', 'Copy code to clipboard');
    btn.addEventListener('click', async () => {
      const text = (code.textContent ?? '').replace(/\n$/, '');
      try {
        await copyText(text);
        btn.textContent = 'Copied ✓';
        btn.classList.add('ok');
      } catch {
        btn.textContent = 'Copy failed';
      }
      setTimeout(() => {
        btn.textContent = 'Copy';
        btn.classList.remove('ok');
      }, 1500);
    });
    // Wrap the <pre> so the button and badge stay put when the code scrolls sideways.
    const wrap = document.createElement('div');
    wrap.className = 'code-wrap';
    pre.replaceWith(wrap);
    wrap.append(pre, btn);
    const badge = pre.querySelector('.code-badge');
    if (badge) wrap.append(badge);
  });
}

// ---------- page enhancement ------------------------------------------------------

export function enhance(root: HTMLElement, path: string) {
  // Heading anchors.
  const seen = new Map<string, number>();
  root.querySelectorAll<HTMLElement>('h1, h2, h3, h4').forEach((h) => {
    let slug = slugify(h.textContent ?? '');
    const n = seen.get(slug) ?? 0;
    seen.set(slug, n + 1);
    if (n) slug = `${slug}-${n}`;
    h.id = slug;
  });

  // Links.
  root.querySelectorAll<HTMLAnchorElement>('a[href]').forEach((a) => {
    const href = a.getAttribute('href')!;
    if (/^[a-z]+:/i.test(href)) {
      a.target = '_blank';
      a.rel = 'noopener';
      return;
    }
    if (href.startsWith('#/')) return; // already an app route
    if (href.startsWith('#')) {
      a.setAttribute('href', `#/${path}${href}`);
      return;
    }
    const [target, anchor] = href.split('#');
    const resolved = resolveLink(path, target);
    if (resolved) a.setAttribute('href', `#/${resolved}${anchor ? '#' + anchor : ''}`);
    else {
      a.classList.add('unresolved');
      a.removeAttribute('href');
      a.title = 'Opens in your editor: ' + target;
    }
  });

  // Code block badges for doctest attributes (compile_fail, ignore, no_run).
  root.querySelectorAll<HTMLElement>('pre > code').forEach((code) => {
    const cls = [...code.classList].find((c) => c.startsWith('language-'));
    const info = cls?.slice('language-'.length) ?? '';
    const flags = info.split(',').slice(1).filter(Boolean);
    if (flags.length) {
      const badge = document.createElement('span');
      badge.className = 'code-badge' + (flags.includes('compile_fail') ? ' fail' : '');
      badge.textContent = flags.join(', ');
      code.parentElement!.classList.add('has-badge');
      code.parentElement!.prepend(badge);
    }
  });

  addCopyButtons(root);

  // Tables scroll horizontally on narrow screens.
  root.querySelectorAll('table').forEach((t) => {
    const wrap = document.createElement('div');
    wrap.className = 'table-wrap';
    t.replaceWith(wrap);
    wrap.append(t);
  });

  // Mermaid diagrams, loaded only when needed.
  const diagrams = [...root.querySelectorAll<HTMLElement>('pre > code.language-mermaid')];
  if (diagrams.length) {
    const nodes = diagrams.map((code) => {
      const div = document.createElement('div');
      div.className = 'mermaid';
      div.textContent = code.textContent ?? '';
      code.parentElement!.replaceWith(div);
      return div;
    });
    import('mermaid').then(({ default: mermaid }) => {
      mermaid.initialize({ startOnLoad: false, theme: 'neutral', securityLevel: 'strict' });
      mermaid.run({ nodes });
    });
  }
}
