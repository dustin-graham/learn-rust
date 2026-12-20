import 'highlight.js/styles/github.css';
import './style.css';
import { files, sources, sections, readingOrder, sectionOf, titleOf, type Section, type NavItem } from './content';
import { toHtml, sourceToHtml, enhance, tagTrackables, trackablesOf, addCopyButtons } from './render';
import { progress, pageKey } from './progress';
import './game/store'; // registers game state with Export / Import / Reset

const HOME = 'README.md';
const app = document.querySelector<HTMLDivElement>('#app')!;

app.innerHTML = `
  <button class="menu-toggle" aria-label="Toggle navigation">☰</button>
  <aside class="sidebar">
    <a class="brand" href="#/${HOME}"><span class="crab">🦀</span> Learn Rust <small>Six weeks to senior</small></a>
    <div class="overall"></div>
    <a class="play-link" href="#/play"><span>🎮</span> Play <small>practice games</small></a>
    <nav></nav>
    <div class="sidebar-tools">
      <button data-action="export">Export progress</button>
      <button data-action="import">Import</button>
      <button data-action="reset" class="danger">Reset</button>
      <input type="file" accept="application/json" hidden>
    </div>
  </aside>
  <main>
    <article class="content"></article>
    <footer class="pager"></footer>
  </main>
`;

const sidebar = app.querySelector<HTMLElement>('.sidebar')!;
const nav = app.querySelector<HTMLElement>('nav')!;
const overall = app.querySelector<HTMLElement>('.overall')!;
const content = app.querySelector<HTMLElement>('.content')!;
const pager = app.querySelector<HTMLElement>('.pager')!;
const openSections = new Set<string>();
let current = HOME;

// ---------- progress maths -------------------------------------------------------

interface Tally {
  done: number;
  total: number;
}

// trackablesOf caches its array; copy before pushing.
function keysOf(item: NavItem): string[] {
  const keys = [...trackablesOf(item.path)];
  if (item.trackable) keys.push(pageKey(item.path));
  return keys;
}

function itemTally(item: NavItem): Tally {
  const keys = keysOf(item);
  return { done: keys.filter((k) => progress.has(k)).length, total: keys.length };
}

function sectionTally(s: Section): Tally & { pages: Tally; exercises: Tally; checks: Tally } {
  const pages = { done: 0, total: 0 };
  const exercises = { done: 0, total: 0 };
  const checks = { done: 0, total: 0 };
  for (const item of s.items) {
    for (const k of keysOf(item)) {
      const bucket = k.startsWith('page:') ? pages : k.startsWith('ex:') ? exercises : checks;
      bucket.total++;
      if (progress.has(k)) bucket.done++;
    }
  }
  return {
    done: pages.done + exercises.done + checks.done,
    total: pages.total + exercises.total + checks.total,
    pages,
    exercises,
    checks,
  };
}

const pct = (t: Tally) => (t.total ? Math.round((100 * t.done) / t.total) : 0);
const bar = (t: Tally) =>
  `<div class="bar" role="progressbar" aria-valuenow="${pct(t)}" aria-valuemin="0" aria-valuemax="100"><span style="width:${pct(t)}%"></span></div>`;

// ---------- sidebar --------------------------------------------------------------

function renderNav() {
  const weeks = sections.filter((s) => s.week);
  const all = weeks.map(sectionTally).reduce((a, t) => ({ done: a.done + t.done, total: a.total + t.total }), {
    done: 0,
    total: 0,
  });
  overall.innerHTML = `<div class="overall-label">Course progress <b>${pct(all)}%</b></div>${bar(all)}`;

  nav.innerHTML = sections
    .map((s) => {
      const open = openSections.has(s.id);
      const t = s.week ? sectionTally(s) : null;
      const items = s.items
        .map((item) => {
          const tally = itemTally(item);
          const complete = tally.total > 0 && tally.done === tally.total;
          const mark = item.trackable
            ? `<span class="tick ${complete ? 'on' : ''}">${complete ? '✓' : ''}</span>`
            : tally.total
              ? `<span class="count ${complete ? 'on' : ''}">${tally.done}/${tally.total}</span>`
              : `<span class="tick none"></span>`;
          return `<li><a href="#/${item.path}" class="${item.path === current ? 'active' : ''}">${mark}<span>${escapeHtml(item.title)}</span></a></li>`;
        })
        .join('');
      return `
        <section class="${open ? 'open' : ''}" data-id="${s.id}">
          <button class="section-title"><span class="chev">▸</span><span>${escapeHtml(s.title)}</span>${
            t ? `<span class="pct">${pct(t)}%</span>` : ''
          }</button>
          ${t ? bar(t) : ''}
          <ul>${items}</ul>
        </section>`;
    })
    .join('');
}

nav.addEventListener('click', (e) => {
  const btn = (e.target as HTMLElement).closest('.section-title');
  if (!btn) {
    if ((e.target as HTMLElement).closest('a')) sidebar.classList.remove('shown');
    return;
  }
  const id = btn.parentElement!.dataset.id!;
  if (openSections.has(id)) openSections.delete(id);
  else openSections.add(id);
  btn.parentElement!.classList.toggle('open');
});

app.querySelector('.menu-toggle')!.addEventListener('click', () => sidebar.classList.toggle('shown'));

// ---------- tools ------------------------------------------------------------------

const fileInput = sidebar.querySelector<HTMLInputElement>('input[type=file]')!;
sidebar.querySelector('.sidebar-tools')!.addEventListener('click', (e) => {
  const action = (e.target as HTMLElement).dataset.action;
  if (action === 'export') {
    const blob = new Blob([progress.export()], { type: 'application/json' });
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = `learn-rust-progress-${new Date().toISOString().slice(0, 10)}.json`;
    a.click();
    URL.revokeObjectURL(a.href);
  } else if (action === 'import') {
    fileInput.click();
  } else if (action === 'reset') {
    if (confirm('Clear all progress? Export it first if you want a backup.')) progress.reset();
  }
});
fileInput.addEventListener('change', async () => {
  const f = fileInput.files?.[0];
  if (!f) return;
  try {
    progress.import(await f.text());
  } catch (err) {
    alert(`Could not import: ${(err as Error).message}`);
  }
  fileInput.value = '';
});

// ---------- pages -----------------------------------------------------------------

function dashboard(): string {
  const last = progress.lastPage;
  const resume =
    last && last !== HOME && (files.has(last) || sources.has(last))
      ? `<a class="resume" href="#/${last}">Continue where you left off → <b>${escapeHtml(files.has(last) ? titleOf(last) : last)}</b></a>`
      : `<a class="resume" href="#/docs/setup.md">Start here → <b>Set up your machine</b></a>`;
  const cards = sections
    .filter((s) => s.week)
    .map((s) => {
      const t = sectionTally(s);
      const first = s.items.find((i) => i.trackable && !progress.has(pageKey(i.path))) ?? s.items[0];
      return `
        <a class="week-card ${t.total && t.done === t.total ? 'complete' : ''}" href="#/${s.items[0].path}">
          <div class="week-head"><span>Week ${s.week}</span><b>${pct(t)}%</b></div>
          <div class="week-title">${escapeHtml(s.title.replace(/^Week \d+:\s*/, ''))}</div>
          ${bar(t)}
          <dl>
            <dt>Pages</dt><dd>${t.pages.done}/${t.pages.total}</dd>
            <dt>Exercises</dt><dd>${t.exercises.done}/${t.exercises.total}</dd>
            <dt>Checklist</dt><dd>${t.checks.done}/${t.checks.total}</dd>
          </dl>
          <div class="next">Next: ${escapeHtml(first.title)}</div>
        </a>`;
    })
    .join('');
  return `<div class="dashboard">${resume}<div class="week-grid">${cards}</div></div>`;
}

function render(path: string, anchor?: string) {
  if (!files.has(path) && !sources.has(path)) path = HOME;
  current = path;
  progress.lastPage = path;

  const s = sectionOf(path);
  if (s) openSections.add(s.id);

  if (sources.has(path)) {
    content.innerHTML = sourceToHtml(path, sources.get(path)!);
    addCopyButtons(content);
  } else {
    const html = toHtml(files.get(path)!);
    content.innerHTML = path === HOME ? dashboard() + html : html;
    tagTrackables(content, path);
    enhance(content, path);
    syncInputs();
  }
  document.title = `${files.has(path) ? titleOf(path) : path.split('/').pop()} · Learn Rust`;
  renderPager(path);
  renderNav();

  if (anchor) document.getElementById(anchor)?.scrollIntoView();
  else window.scrollTo(0, 0);
  nav.querySelector('a.active')?.scrollIntoView({ block: 'nearest' });
}

function syncInputs() {
  content.querySelectorAll<HTMLInputElement>('input[data-key]').forEach((input) => {
    input.disabled = false;
    input.checked = progress.has(input.dataset.key!);
    input.closest('li, tr')?.classList.toggle('is-done', input.checked);
  });
}

content.addEventListener('change', (e) => {
  const input = e.target as HTMLInputElement;
  if (input.dataset.key) progress.set(input.dataset.key, input.checked);
});

function renderPager(path: string) {
  const i = readingOrder.findIndex((x) => x.path === path);
  const item = readingOrder[i];
  const prev = i > 0 ? readingOrder[i - 1] : null;
  const next = i >= 0 && i < readingOrder.length - 1 ? readingOrder[i + 1] : null;
  const done = item?.trackable && progress.has(pageKey(path));
  pager.innerHTML = `
    ${prev ? `<a class="prev" href="#/${prev.path}">← ${escapeHtml(prev.title)}</a>` : '<span></span>'}
    ${
      item?.trackable
        ? `<button class="complete ${done ? 'on' : ''}" data-path="${path}">${done ? '✓ Completed' : 'Mark complete'}</button>`
        : '<span></span>'
    }
    ${next ? `<a class="next" href="#/${next.path}">${escapeHtml(next.title)} →</a>` : '<span></span>'}
  `;
}

pager.addEventListener('click', (e) => {
  const btn = (e.target as HTMLElement).closest<HTMLButtonElement>('button.complete');
  if (!btn) return;
  const key = pageKey(btn.dataset.path!);
  progress.set(key, !progress.has(key));
});

progress.onChange(() => {
  if (current === HOME) {
    const old = content.querySelector('.dashboard');
    if (old) old.outerHTML = dashboard();
  }
  if (current === 'play') {
    renderNav();
    return;
  }
  syncInputs();
  renderPager(current);
  renderNav();
});

// ---------- routing ----------------------------------------------------------------

async function renderPlayRoute(sub: string) {
  current = 'play';
  document.title = 'Play · Learn Rust';
  pager.innerHTML = '';
  renderNav();
  sidebar.querySelector('.play-link')!.classList.add('active');
  window.scrollTo(0, 0);
  const { renderPlay } = await import('./game/ui');
  if (current === 'play') renderPlay(content, sub);
}

function route() {
  const hash = decodeURIComponent(location.hash.replace(/^#\/?/, ''));
  const [path, anchor] = hash.split('#');
  sidebar.querySelector('.play-link')!.classList.remove('active');
  sidebar.classList.remove('shown');
  if (path === 'play' || path.startsWith('play/')) {
    renderPlayRoute(path.slice(5));
    return;
  }
  render(path || HOME, anchor);
}

window.addEventListener('hashchange', route);
route();

function escapeHtml(s: string): string {
  return s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}
