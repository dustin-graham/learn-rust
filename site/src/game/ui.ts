// The Play screens: a hub, Borrow Court, Error Decoder and Interview Round.
// Every game asks you to predict or explain. None of them writes code for you.

import hljs from 'highlight.js/lib/core';
import './game.css';
import { toHtml, inlineHtml, resolveLink, slugify } from '../render';
import { files } from '../content';
import {
  weeks,
  courtCards,
  interviewCards,
  codeOptions,
  meaningOf,
  shuffle,
  type CourtCard,
  type InterviewCard,
  type StudyLink,
} from './decks';
import {
  grade,
  pickRound,
  isUnlocked,
  unlock,
  chosenWeeks,
  toggleChosen,
  isMastered,
  isDue,
  cardState,
  type Grade,
} from './store';

const ROUND = 10;
const THINK_SECONDS = 60;

type GameId = 'court' | 'decoder' | 'interview';

interface Result {
  title: string;
  grade: Grade;
  href: string;
  where: string;
}

const esc = (s: string) =>
  s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);

const allWeeks = weeks.map((w) => w.n);
const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

// ---------- decks per game ---------------------------------------------------------

const decoderId = (c: CourtCard) => `dec:${c.id}`;
const courtId = (c: CourtCard) => `court:${c.id}`;
const interviewId = (c: InterviewCard) => `iv:${c.id}`;

function pool(game: GameId): { id: string }[] {
  const ws = chosenWeeks(allWeeks);
  if (game === 'court') return courtCards.filter((c) => ws.includes(c.week)).map((c) => ({ ...c, id: courtId(c) }));
  if (game === 'decoder')
    return courtCards
      .filter((c) => ws.includes(c.week) && !c.compiles && c.error && c.error.labels.length)
      .map((c) => ({ ...c, id: decoderId(c) }));
  return interviewCards.filter((c) => ws.includes(c.week)).map((c) => ({ ...c, id: interviewId(c) }));
}

function deckStats(game: GameId) {
  const p = pool(game);
  const now = Date.now();
  return {
    total: p.length,
    mastered: p.filter((c) => isMastered(c.id)).length,
    due: p.filter((c) => isDue(c.id, now)).length,
    fresh: p.filter((c) => !cardState(c.id)).length,
  };
}

/** Borrow Court: about half the cards fail, so "won't compile" is never a safe guess. */
function courtRound(): CourtCard[] {
  const p = pool('court') as CourtCard[];
  const fail = pickRound(p.filter((c) => !c.compiles), Math.ceil(ROUND / 2));
  const pass = pickRound(p.filter((c) => c.compiles), ROUND - fail.length);
  return shuffle([...fail, ...pass]);
}

// ---------- shared pieces ----------------------------------------------------------

function lessonLink(path: string, anchor = ''): string {
  return `#/${path}${anchor ? '#' + anchor : ''}`;
}

/** Render markdown from a course file, with its relative links pointing into the site. */
function md(text: string, from: string, inline = false): string {
  const html = inline ? inlineHtml(text) : toHtml(text);
  if (!html.includes('href=')) return html;
  const tpl = document.createElement('template');
  tpl.innerHTML = html;
  tpl.content.querySelectorAll<HTMLAnchorElement>('a[href]').forEach((a) => {
    const href = a.getAttribute('href')!;
    if (/^[a-z]+:/i.test(href) || href.startsWith('#')) return;
    const [p, anchor] = href.split('#');
    const resolved = resolveLink(from, p || from.split('/').pop()!);
    if (resolved) a.setAttribute('href', lessonLink(resolved, anchor));
  });
  return tpl.innerHTML;
}

function codeLines(code: string, cls = ''): string {
  const lines = code.split('\n');
  return `<div class="g-code ${cls}">${lines
    .map(
      (l, i) =>
        `<div class="g-line" data-line="${i + 1}"><span class="ln">${i + 1}</span><span class="lc">${
          hljs.highlight(l, { language: 'rust' }).value || ' '
        }</span></div>`,
    )
    .join('')}</div>`;
}

function meta(week: number, label: string, i: number, n: number): string {
  return `<div class="g-meta"><span>Week ${week} · ${esc(label)}</span><span>${i + 1}/${n}</span></div>`;
}

function progressDots(results: Result[], n: number): string {
  const dots = Array.from({ length: n }, (_, i) => {
    const r = results[i];
    return `<span class="dot ${r ? r.grade : ''}"></span>`;
  }).join('');
  return `<div class="g-dots">${dots}</div>`;
}

/** Swipe left or right on an element. Calls back with -1 or 1. */
function onSwipe(el: HTMLElement, cb: (dir: -1 | 1) => void) {
  let x0 = 0;
  let y0 = 0;
  let id: number | null = null;
  el.addEventListener('pointerdown', (e) => {
    if ((e.target as HTMLElement).closest('button, a')) return;
    id = e.pointerId;
    x0 = e.clientX;
    y0 = e.clientY;
  });
  el.addEventListener('pointermove', (e) => {
    if (e.pointerId !== id) return;
    const dx = e.clientX - x0;
    if (Math.abs(dx) > Math.abs(e.clientY - y0)) {
      el.style.transform = `translateX(${dx}px) rotate(${dx / 40}deg)`;
      el.classList.toggle('lean-left', dx < -40);
      el.classList.toggle('lean-right', dx > 40);
    }
  });
  const end = (e: PointerEvent) => {
    if (e.pointerId !== id) return;
    id = null;
    const dx = e.clientX - x0;
    el.style.transform = '';
    el.classList.remove('lean-left', 'lean-right');
    if (Math.abs(dx) > 90 && Math.abs(dx) > Math.abs(e.clientY - y0)) cb(dx < 0 ? -1 : 1);
  };
  el.addEventListener('pointerup', end);
  el.addEventListener('pointercancel', end);
}

// ---------- study links ------------------------------------------------------------

// ---------- studying before you answer ----------------------------------------------

/** The markdown of one section of a course file (or the whole file when anchor is empty). */
function sectionMarkdown(path: string, anchor: string): string {
  const md = files.get(path) ?? '';
  if (!anchor) return md;
  const lines = md.split('\n');
  let start = -1;
  let level = 0;
  let fence = false;
  for (let k = 0; k < lines.length; k++) {
    if (/^```/.test(lines[k])) fence = !fence;
    if (fence) continue;
    const h = lines[k].match(/^(#{1,6})\s+(.+)$/);
    if (!h) continue;
    if (start < 0) {
      if (slugify(h[2].replace(/[*`]/g, '')) === anchor) {
        start = k;
        level = h[1].length;
      }
    } else if (h[1].length <= level) {
      return lines.slice(start, k).join('\n');
    }
  }
  return start < 0 ? md : lines.slice(start).join('\n');
}

const normalizeCode = (code: string) => code.replace(/\/\/.*$/gm, '').replace(/\s+/g, '');

/**
 * Hide the card's own snippet (and the rustc output right after it) in study
 * material, so reading the lesson teaches the idea without giving the answer.
 */
function hideSnippet(md: string, code: string): string {
  const target = normalizeCode(code);
  return md.replace(/```rust[^\n]*\n([\s\S]*?)```(\s*```text\n[\s\S]*?```)?/g, (block, body: string) =>
    normalizeCode(body) === target ? '> *This is the snippet on your card. It is hidden here, so you can still answer it.*' : block,
  );
}

/** Show study material in a sheet over the game, so the card stays as it is. */
function openSheet(link: StudyLink, hideCode: string | null) {
  const title = link.section ? `${link.lesson} › ${link.section}` : link.lesson;
  let text = sectionMarkdown(link.path, link.anchor);
  if (hideCode) text = hideSnippet(text, hideCode);
  const back = document.createElement('div');
  back.className = 'g-sheet-back';
  back.innerHTML = `
    <div class="g-sheet" role="dialog" aria-modal="true" aria-label="${esc(title)}">
      <header><b>${esc(title)}</b><button class="g-sheet-close" aria-label="Close">✕</button></header>
      <div class="g-sheet-body content">${md(text, link.path)}</div>
      <footer>
        <button class="g-btn primary g-sheet-done">Back to the card</button>
        <a class="g-btn" href="${lessonLink(link.path, link.anchor)}">Open the full lesson</a>
      </footer>
    </div>`;
  const close = () => {
    back.remove();
    document.body.style.overflow = '';
    document.removeEventListener('keydown', onKey);
  };
  const onKey = (e: KeyboardEvent) => e.key === 'Escape' && close();
  back.addEventListener('click', (e) => {
    const t = e.target as HTMLElement;
    if (t === back || t.closest('.g-sheet-close, .g-sheet-done')) close();
    else if (t.closest('a[href^="#/"]')) close(); // leaving the game for a lesson
  });
  document.addEventListener('keydown', onKey);
  document.body.style.overflow = 'hidden';
  document.body.append(back);
}

/**
 * Two-step help under a card.
 * Step 1, "where to look": study links that do not give the answer away.
 * Step 2, "stumped": the caller reveals the answer.
 */
function helpPanel(
  el: HTMLElement,
  links: StudyLink[],
  hideCode: string | null,
  onHint: () => void,
  onStumped: () => void,
) {
  el.innerHTML = `<button class="g-btn ghost g-dunno" data-hint>Not sure? Show me where to look</button>`;
  el.addEventListener('click', (e) => {
    const t = e.target as HTMLElement;
    if (t.closest('[data-hint]')) {
      onHint();
      el.innerHTML = `
        <div class="g-hintbox">
          <div class="g-why-label">Where to look</div>
          <p>Read this, then come back and answer. The answer stays hidden.</p>
          <ul>${links
            .map(
              (l, k) =>
                `<li><button class="g-studylink" data-k="${k}">${esc(l.section ? `${l.lesson} › ${l.section}` : l.lesson)}</button></li>`,
            )
            .join('')}</ul>
          <button class="g-btn ghost g-dunno" data-stumped>I'm stumped: show me the answer</button>
        </div>`;
    } else if (t.closest('[data-k]')) {
      openSheet(links[Number(t.closest<HTMLElement>('[data-k]')!.dataset.k)], hideCode);
    } else if (t.closest('[data-stumped]')) {
      el.remove();
      onStumped();
    }
  });
}

/** "Study this" links for a snippet card. `missed` makes the block stand out. */
function studyBlock(c: CourtCard, missed: boolean): string {
  const links = c.study
    .map((s) => `<li><a href="${lessonLink(s.path, s.anchor)}">${esc(s.section ? `${s.lesson} › ${s.section}` : s.lesson)}</a></li>`)
    .join('');
  const code = c.error?.code;
  const index =
    code && /^E\d{4}$/.test(code)
      ? `<a class="g-ext" href="https://doc.rust-lang.org/error_codes/${code}.html" target="_blank" rel="noopener">rustc's own explanation of ${code} ↗</a>`
      : '';
  return `<div class="g-study ${missed ? 'missed' : ''}">
    <div class="g-why-label">${missed ? 'Study this, then try again' : 'Study more'}</div>
    <ul>${links}</ul>${index}
  </div>`;
}

// ---------- saved round ------------------------------------------------------------
// Following a study link leaves the game. The round is saved, so coming back
// (Back, or the Play link) picks up at the next card.

const ROUND_KEY = 'learn-rust-round';

interface SavedRound {
  game: GameId;
  ids: string[];
  next: number;
  results: Result[];
}

function savedRound(game: GameId): SavedRound | null {
  try {
    const r = JSON.parse(localStorage.getItem(ROUND_KEY) ?? 'null') as SavedRound | null;
    return r && r.game === game && r.next < r.ids.length ? r : null;
  } catch {
    return null;
  }
}

const saveRound = (r: SavedRound) => localStorage.setItem(ROUND_KEY, JSON.stringify(r));
const clearRound = () => localStorage.removeItem(ROUND_KEY);

/** Resume the saved round for this game if its cards still exist, else deal a new one. */
function deal<T extends { id: string }>(game: GameId, all: T[], fresh: () => T[]) {
  const saved = savedRound(game);
  if (saved) {
    const cards = saved.ids.map((id) => all.find((c) => c.id === id));
    if (cards.every(Boolean)) return { cards: cards as T[], start: saved.next, results: saved.results };
  }
  clearRound();
  return { cards: fresh(), start: 0, results: [] as Result[] };
}

function record<T extends { id: string }>(game: GameId, cards: T[], next: number, results: Result[]) {
  if (next >= cards.length) clearRound();
  else saveRound({ game, ids: cards.map((c) => c.id), next, results });
}

// ---------- hub --------------------------------------------------------------------

const GAMES: { id: GameId; name: string; blurb: string; icon: string }[] = [
  {
    id: 'court',
    name: 'Borrow Court',
    icon: '⚖️',
    blurb: 'Will it compile? Rule on the snippet, point at the line rustc blames, and name the error.',
  },
  {
    id: 'decoder',
    name: 'Error Decoder',
    icon: '🔎',
    blurb: 'Read a real rustc error without its source. Pick the snippet that caused it.',
  },
  {
    id: 'interview',
    name: 'Interview Round',
    icon: '🎤',
    blurb: 'Answer in your head first. Then tick the claims a strong answer contains. Some are traps.',
  },
];

function hub(root: HTMLElement) {
  const chips = weeks
    .map((w) => {
      const open = isUnlocked(w.n);
      const on = open && chosenWeeks(allWeeks).includes(w.n);
      return `<button class="g-chip ${open ? '' : 'locked'} ${on ? 'on' : ''}" data-week="${w.n}" title="${esc(w.title)}">
        ${open ? '' : '🔒 '}Week ${w.n}</button>`;
    })
    .join('');
  const tiles = GAMES.map((g) => {
    const s = deckStats(g.id);
    const pct = s.total ? Math.round((100 * s.mastered) / s.total) : 0;
    return `<div class="g-tile">
      <div class="g-tile-head"><span class="g-icon">${g.icon}</span><h2>${g.name}</h2></div>
      <p>${g.blurb}</p>
      <div class="g-stats">
        <span><b>${s.total}</b> cards</span><span><b>${s.due}</b> due</span><span><b>${s.fresh}</b> new</span><span><b>${pct}%</b> mastered</span>
      </div>
      <div class="bar"><span style="width:${pct}%"></span></div>
      <a class="g-btn primary" href="#/play/${g.id}" ${s.total ? '' : 'aria-disabled="true"'}>${
        savedRound(g.id) ? `Continue round (${savedRound(g.id)!.next + 1}/${savedRound(g.id)!.ids.length})` : 'Play a round'
      }</a>
    </div>`;
  }).join('');
  const chosen = chosenWeeks(allWeeks);
  root.innerHTML = `
    <div class="g-hub">
      <h1>Play</h1>
      <p class="muted">Short rounds of ${ROUND} cards for idle moments. Every card links to the lesson to read when you are stuck.
      Cards you miss come back sooner; cards you know rest longer.</p>
      <div class="g-weeks">
        <div class="g-weeks-label">Weeks in play: <b>${chosen.length ? chosen.map((w) => w).join(', ') : 'none'}</b>
        <span class="muted">· Tap a week to add or remove it. A week opens when you start it in the course.</span></div>
        <div class="g-chips">${chips}</div>
      </div>
      <div class="g-tiles">${tiles}</div>
    </div>`;
  root.querySelector('.g-chips')!.addEventListener('click', (e) => {
    const chip = (e.target as HTMLElement).closest<HTMLButtonElement>('.g-chip');
    if (!chip) return;
    const w = Number(chip.dataset.week);
    if (!isUnlocked(w)) {
      if (!confirm(`You have not started week ${w} in the course yet. Unlock its cards anyway?`)) return;
      unlock(w);
    }
    toggleChosen(w, allWeeks);
    hub(root);
  });
}

// ---------- end of round -----------------------------------------------------------

function summary(root: HTMLElement, game: GameId, results: Result[]) {
  clearRound();
  const right = results.filter((r) => r.grade === 'right').length;
  const review = results.filter((r) => r.grade !== 'right');
  const seen = new Set<string>();
  const reads = review.filter((r) => !seen.has(r.href) && seen.add(r.href));
  const name = GAMES.find((g) => g.id === game)!.name;
  root.innerHTML = `
    <div class="g-summary">
      <h1>${name}: ${right}/${results.length}</h1>
      ${progressDots(results, results.length)}
      ${
        reads.length
          ? `<h2>Read next</h2><ul class="g-reads">${reads
              .map((r) => `<li><a href="${r.href}">${esc(r.where)}</a><span class="muted"> · ${esc(r.title)}</span></li>`)
              .join('')}</ul>`
          : `<p>Clean round. Those cards will rest for a while.</p>`
      }
      <div class="g-row">
        <a class="g-btn primary" href="#/play/${game}" data-again>Play again</a>
        <a class="g-btn" href="#/play">All games</a>
      </div>
    </div>`;
  root.querySelector('[data-again]')!.addEventListener('click', (e) => {
    e.preventDefault();
    start(root, game);
  });
}

// ---------- Borrow Court -----------------------------------------------------------

function court(root: HTMLElement) {
  const { cards, start, results } = deal('court', pool('court') as CourtCard[], courtRound);
  if (!cards.length) return empty(root);

  const show = (i: number) => {
    if (i >= cards.length) return summary(root, 'court', results);
    const c = cards[i];
    const err = c.error;
    const askCode = !!err?.code && /^E\d{4}$/.test(err.code);
    let verdictOk = false;
    let lineOk: boolean | null = null;
    let codeOk: boolean | null = null;
    let pickedLine = 0;
    let pickedCode = '';
    let dunno = false;
    let hinted = false;
    let verdictDone = false;

    root.innerHTML = `
      <div class="g-play">
        ${progressDots(results, cards.length)}
        <div class="g-card" tabindex="-1">
          ${meta(c.week, c.lesson, i, cards.length)}
          ${codeLines(c.code)}
          <div class="g-stage"></div>
          <div class="g-help"></div>
        </div>
      </div>`;
    const card = root.querySelector<HTMLElement>('.g-card')!;
    const stage = root.querySelector<HTMLElement>('.g-stage')!;
    const code = root.querySelector<HTMLElement>('.g-code')!;
    const help = root.querySelector<HTMLElement>('.g-help')!;
    helpPanel(
      help,
      c.study.slice(0, 1),
      c.code,
      () => {
        hinted = true;
        record('court', cards, i, results);
      },
      () => {
        dunno = true;
        code.removeEventListener('click', onPick);
        code.classList.remove('pick');
        reveal();
      },
    );
    let onPick: (e: Event) => void = () => {};

    const verdictStage = () => {
      stage.innerHTML = `
        <p class="g-prompt">Does this compile?</p>
        <div class="g-row g-verdict">
          <button class="g-btn bad" data-v="fail">✗ Won't compile</button>
          <button class="g-btn good" data-v="pass">✓ Compiles</button>
        </div>
        <p class="g-hint muted">Or swipe: left for "won't compile", right for "compiles".</p>`;
      let done = false;
      const decide = (saysFails: boolean) => {
        if (done || dunno) return;
        done = true;
        verdictDone = true;
        verdictOk = saysFails === !c.compiles;
        if (verdictOk && !c.compiles) lineStage();
        else reveal();
      };
      stage.addEventListener('click', function onVerdict(e) {
        const v = (e.target as HTMLElement).closest<HTMLButtonElement>('[data-v]')?.dataset.v;
        if (!v || done) return;
        stage.removeEventListener('click', onVerdict);
        decide(v === 'fail');
      });
      onSwipe(card, (dir) => decide(dir < 0));
    };

    const lineStage = () => {
      stage.innerHTML = `<p class="g-prompt">Right, it fails. Tap the line rustc points at.</p>`;
      code.classList.add('pick');
      onPick = (e: Event) => {
        const line = (e.target as HTMLElement).closest<HTMLElement>('.g-line');
        if (!line) return;
        code.removeEventListener('click', onPick);
        code.classList.remove('pick');
        pickedLine = Number(line.dataset.line);
        lineOk = pickedLine >= err!.line[0] && pickedLine <= err!.line[1];
        line.classList.add('picked');
        if (askCode) codeStage();
        else reveal();
      };
      code.addEventListener('click', onPick);
    };

    const codeStage = () => {
      const opts = codeOptions(err!.code!);
      stage.innerHTML = `
        <p class="g-prompt">Which error is it?</p>
        <div class="g-options">${opts
          .map((o) => `<button class="g-opt" data-code="${o}"><b>${o}</b><span>${esc(meaningOf(o))}</span></button>`)
          .join('')}</div>`;
      stage.querySelector('.g-options')!.addEventListener('click', (e) => {
        const b = (e.target as HTMLElement).closest<HTMLButtonElement>('[data-code]');
        if (!b) return;
        pickedCode = b.dataset.code!;
        codeOk = pickedCode === err!.code;
        reveal();
      });
    };

    const reveal = () => {
      help.remove();
      let g: Grade = !verdictOk ? 'wrong' : dunno || lineOk === false || codeOk === false ? 'partial' : 'right';
      if (hinted && g === 'right') g = 'partial';
      grade(c.id, g);
      const where = c.section ? `${c.lesson} › ${c.section}` : c.lesson;
      const href = lessonLink(c.path, c.anchor);
      results.push({ title: c.compiles ? 'compiles' : err?.code ?? 'error', grade: g, href, where });
      record('court', cards, i + 1, results);

      if (err) {
        for (let l = err.line[0]; l <= err.line[1]; l++) code.querySelector(`[data-line="${l}"]`)?.classList.add('blamed');
      }
      const rows: string[] = dunno && !verdictDone
        ? [
            `<li class="no">Stumped. ${
              c.compiles ? 'It compiles.' : `It does not compile: rustc points at line ${err!.line[0]}${err!.code ? ` with ${err!.code}` : ''}.`
            } This card comes back in 10 minutes.</li>`,
          ]
        : dunno
          ? [
              `<li class="ok">✓ It does not compile.</li>`,
              `<li class="no">Stumped. rustc points at line ${err!.line[0]}${
                err!.code ? `: <b>${err!.code}</b>, ${esc(meaningOf(err!.code, err!.message))}` : ''
              }.</li>`,
            ]
        : [
        `<li class="${verdictOk ? 'ok' : 'no'}">${verdictOk ? '✓' : '✗'} ${cap(
          (verdictOk ? '' : 'Not quite: ') + (c.compiles ? 'it compiles.' : `it does not compile${c.errorCount && c.errorCount > 1 ? ` (${c.errorCount} errors; the first is shown)` : ''}.`
        ))}</li>`,
      ];
      if (hinted && !dunno) rows.push(`<li class="no">You used a hint, so this card comes back in 10 minutes.</li>`);
      if (lineOk !== null)
        rows.push(
          `<li class="${lineOk ? 'ok' : 'no'}">${lineOk ? '✓' : '✗'} rustc points at line ${err!.line[0]}${
            lineOk ? '' : `, not line ${pickedLine}`
          }.</li>`,
        );
      if (codeOk !== null)
        rows.push(
          `<li class="${codeOk ? 'ok' : 'no'}">${codeOk ? '✓' : '✗'} <b>${err!.code}</b>: ${esc(meaningOf(err!.code!, err!.message))}${
            codeOk ? '' : ` (you picked ${pickedCode})`
          }</li>`,
        );
      stage.innerHTML = `
        <ul class="g-verdicts">${rows.join('')}</ul>
        ${err ? `<pre class="g-rustc">${esc(err.rendered)}</pre>` : ''}
        ${c.why ? `<div class="g-why"><div class="g-why-label">From the lesson</div>${md(c.why, c.path)}</div>` : ''}
        ${studyBlock(c, g !== 'right')}
        <div class="g-row g-after">
          <button class="g-btn primary" data-next>Next →</button>
        </div>`;
      stage.querySelector('[data-next]')!.addEventListener('click', () => show(i + 1));
      (stage.querySelector('[data-next]') as HTMLElement).focus({ preventScroll: true });
      stage.querySelector('.g-verdicts')!.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
    };

    verdictStage();
    window.scrollTo(0, 0);
  };
  show(start);
}

// ---------- Error Decoder ----------------------------------------------------------

/** Hide the names in backticks, so you have to read the labels and line numbers. */
const mask = (s: string) => esc(s).replace(/`[^`]*`/g, '<code>…</code>');

function decoder(root: HTMLElement) {
  const all = pool('decoder') as CourtCard[];
  const { cards, start, results } = deal('decoder', all, () => pickRound(all, ROUND));
  if (!cards.length) return empty(root);
  // Distractors may come from any open week's failing snippets.
  const others = courtCards.filter((c) => !c.compiles && c.error);

  const show = (i: number) => {
    if (i >= cards.length) return summary(root, 'decoder', results);
    const c = cards[i];
    const err = c.error!;
    const same = shuffle(others.filter((o) => o.id !== c.id && o.error!.code === err.code));
    const near = shuffle(others.filter((o) => o.id !== c.id && o.error!.code !== err.code && codeOptions(err.code ?? '').includes(o.error!.code ?? '')));
    const rest = shuffle(others.filter((o) => o.id !== c.id));
    const picks: CourtCard[] = [];
    for (const o of [...same, ...near, ...rest]) {
      if (picks.length >= 3) break;
      if (o.code !== c.code && !picks.some((p) => p.code === o.code)) picks.push(o);
    }
    const options = shuffle([c, ...picks]);
    const labels = [...err.labels].sort((a, b) => a.line - b.line);

    root.innerHTML = `
      <div class="g-play">
        ${progressDots(results, cards.length)}
        <div class="g-card">
          ${meta(c.week, 'Error Decoder', i, cards.length)}
          <div class="g-error">
            <div class="g-error-head"><span class="g-err">error${err.code ? `[${err.code}]` : ''}</span>: ${mask(err.message)}</div>
            <ul>${labels
              .map((l) => `<li class="${l.primary ? 'primary' : ''}"><span class="ln">line ${l.line}</span> ${mask(l.text)}</li>`)
              .join('')}</ul>
          </div>
          <p class="g-prompt">Which snippet produced this error?</p>
          <div class="g-snippets">${options
            .map((o, k) => `<button class="g-snippet" data-k="${k}">${codeLines(o.code, 'small')}</button>`)
            .join('')}</div>
          <div class="g-help"></div>
          <div class="g-stage"></div>
        </div>
      </div>`;
    const stage = root.querySelector<HTMLElement>('.g-stage')!;
    const list = root.querySelector<HTMLElement>('.g-snippets')!;
    const help = root.querySelector<HTMLElement>('.g-help')!;
    let hinted = false;
    let answered = false;
    helpPanel(
      help,
      c.study.slice(0, 1),
      c.code,
      () => {
        hinted = true;
        record('decoder', cards, i, results);
      },
      () => answer(null),
    );
    list.addEventListener('click', (e) => {
      const b = (e.target as HTMLElement).closest<HTMLButtonElement>('.g-snippet');
      if (b) answer(b);
    });
    const answer = (b: HTMLButtonElement | null) => {
        if (answered) return;
        answered = true;
        help.remove();
        const dunno = !b;
        const chosen = b ? options[Number(b.dataset.k)] : null;
        const ok = chosen?.id === c.id;
        const g: Grade = ok ? (hinted ? 'partial' : 'right') : 'wrong';
        grade(c.id, g);
        list.querySelectorAll<HTMLButtonElement>('.g-snippet').forEach((el, k) => {
          el.disabled = true;
          if (options[k].id === c.id) el.classList.add('right');
          else if (el === b) el.classList.add('wrong');
          else el.classList.add('dim');
        });
        const right = list.querySelector<HTMLElement>('.g-snippet.right')!;
        for (let l = err.line[0]; l <= err.line[1]; l++) right.querySelector(`[data-line="${l}"]`)?.classList.add('blamed');
        const where = c.section ? `${c.lesson} › ${c.section}` : c.lesson;
        const href = lessonLink(c.path, c.anchor);
        results.push({ title: err.code ?? 'error', grade: g, href, where });
        record('decoder', cards, i + 1, results);
        const verdict = ok
          ? `✓ Right snippet.${hinted ? ' You used a hint, so this card comes back in 10 minutes.' : ''}`
          : dunno
            ? 'Stumped. The highlighted snippet is the culprit. This card comes back in 10 minutes.'
            : '✗ Not that one. The highlighted snippet is the culprit.';
        stage.innerHTML = `
          <ul class="g-verdicts"><li class="${ok ? 'ok' : 'no'}">${verdict}</li></ul>
          <pre class="g-rustc">${esc(err.rendered)}</pre>
          ${c.why ? `<div class="g-why"><div class="g-why-label">From the lesson</div>${md(c.why, c.path)}</div>` : ''}
          ${studyBlock(c, !ok)}
          <div class="g-row g-after">
            <button class="g-btn primary" data-next>Next →</button>
          </div>`;
        stage.querySelector('[data-next]')!.addEventListener('click', () => show(i + 1));
        stage.scrollIntoView({ block: 'start', behavior: 'smooth' });
    };
    window.scrollTo(0, 0);
  };
  show(start);
}

// ---------- Interview Round --------------------------------------------------------

function interview(root: HTMLElement) {
  const all = pool('interview') as InterviewCard[];
  const { cards, start, results } = deal('interview', all, () => pickRound(all, ROUND));
  if (!cards.length) return empty(root);
  let timer = 0;

  const show = (i: number) => {
    clearInterval(timer);
    if (i >= cards.length) return summary(root, 'interview', results);
    const c = cards[i];
    const where = c.study[0].section ? `${c.study[0].lesson} › ${c.study[0].section}` : c.study[0].lesson;
    const href = lessonLink(c.study[0].path, c.study[0].anchor);

    root.innerHTML = `
      <div class="g-play">
        ${progressDots(results, cards.length)}
        <div class="g-card">
          ${meta(c.week, c.part === 'interview' ? 'Interview question' : 'Self-check', i, cards.length)}
          <div class="g-question">${md(c.question, c.refs[0])}</div>
          <div class="g-stage"></div>
        </div>
      </div>`;
    const stage = root.querySelector<HTMLElement>('.g-stage')!;

    // 1. Think first, with a gentle timer.
    let left = THINK_SECONDS;
    stage.innerHTML = `
      <div class="g-think">
        <div class="g-timer"><span style="width:100%"></span></div>
        <p class="g-prompt">Answer out loud or in your head. <span class="g-left">${left}s</span></p>
        <button class="g-btn primary" data-ready>I have my answer</button>
        <div class="g-help"></div>
      </div>`;
    const bar = stage.querySelector<HTMLElement>('.g-timer span')!;
    const label = stage.querySelector<HTMLElement>('.g-left')!;
    timer = window.setInterval(() => {
      left = Math.max(0, left - 1);
      bar.style.width = `${(100 * left) / THINK_SECONDS}%`;
      label.textContent = left ? `${left}s` : 'time';
      if (!left) {
        stage.querySelector('.g-timer')!.classList.add('over');
        clearInterval(timer);
      }
    }, 1000);
    stage.querySelector('[data-ready]')!.addEventListener('click', () => {
      clearInterval(timer);
      if (c.claims.length >= 2) claims();
      else selfGrade();
    });
    let hinted = false;
    helpPanel(
      stage.querySelector<HTMLElement>('.g-help')!,
      c.study,
      null,
      () => {
        hinted = true;
        record('interview', cards, i, results);
      },
      () => {
        clearInterval(timer);
        finish('wrong', `<ul class="g-verdicts"><li class="no">Stumped. Read the answer, then the lesson below. This card comes back in 10 minutes.</li></ul>`);
      },
    );

    const finish = (g0: Grade, body: string) => {
      const g: Grade = hinted && g0 === 'right' ? 'partial' : g0;
      if (hinted && g0 === 'right') body += `<ul class="g-verdicts"><li class="no">You used a hint, so this card comes back in 10 minutes.</li></ul>`;
      grade(c.id, g);
      results.push({ title: c.question.split('\n')[0].slice(0, 80), grade: g, href, where });
      record('interview', cards, i + 1, results);
      stage.innerHTML = `
        ${body}
        <div class="g-answer"><div class="g-why-label">${c.part === 'interview' ? 'What a strong answer contains' : 'Answer'}</div>${md(c.answer, c.refs[0])}</div>
        <div class="g-study ${g === 'right' ? '' : 'missed'}">
          <div class="g-why-label">${g === 'right' ? 'Study more' : 'Study this, then try again'}</div>
          <ul>${c.study
            .map((s) => `<li><a href="${lessonLink(s.path, s.anchor)}">${esc(s.section ? `${s.lesson} › ${s.section}` : s.lesson)}</a></li>`)
            .join('')}</ul>
        </div>
        <div class="g-row g-after">
          <button class="g-btn primary" data-next>Next →</button>
        </div>`;
      stage.querySelector('[data-next]')!.addEventListener('click', () => show(i + 1));
    };

    // 2a. Tick the claims that belong in a strong answer.
    const claims = () => {
      const truths = shuffle(c.claims).slice(0, Math.min(4, c.claims.length));
      const sameWeek = all.length > 1 ? all : interviewCards;
      const foreign = shuffle(
        sameWeek
          .filter((o) => o.id !== c.id && o.week === c.week && o.part === c.part && o.refs.join() !== c.refs.join())
          .flatMap((o) => o.claims),
      ).filter((x) => !c.claims.includes(x));
      const fallback = shuffle(interviewCards.filter((o) => o.id !== c.id).flatMap((o) => o.claims));
      const traps = [...foreign, ...fallback].filter((x, k, a) => a.indexOf(x) === k).slice(0, truths.length >= 3 ? 3 : 2);
      const items = shuffle([...truths.map((t) => ({ t, real: true })), ...traps.map((t) => ({ t, real: false }))]);
      stage.innerHTML = `
        <p class="g-prompt">Tick every claim that belongs in a strong answer to <i>this</i> question. Some come from other questions.</p>
        <div class="g-claims">${items
          .map((it, k) => `<button class="g-claim" data-k="${k}" aria-pressed="false"><span class="box"></span><span>${md(it.t, c.refs[0], true)}</span></button>`)
          .join('')}</div>
        <button class="g-btn primary" data-check>Check</button>`;
      const box = stage.querySelector<HTMLElement>('.g-claims')!;
      box.addEventListener('click', (e) => {
        const b = (e.target as HTMLElement).closest<HTMLButtonElement>('.g-claim');
        if (!b || b.disabled) return;
        b.setAttribute('aria-pressed', b.getAttribute('aria-pressed') === 'true' ? 'false' : 'true');
      });
      stage.querySelector('[data-check]')!.addEventListener('click', () => {
        let mistakes = 0;
        const marked = items.map((it, k) => {
          const on = box.querySelector(`[data-k="${k}"]`)!.getAttribute('aria-pressed') === 'true';
          const ok = on === it.real;
          if (!ok) mistakes++;
          const note = it.real ? (on ? 'belongs' : 'missed: this belongs') : on ? 'trap: from another question' : 'trap, left out';
          return `<li class="${ok ? 'ok' : 'no'}"><span class="mark">${ok ? '✓' : '✗'}</span><span>${md(it.t, c.refs[0], true)}<small>${note}</small></span></li>`;
        });
        const g: Grade = mistakes === 0 ? 'right' : mistakes === 1 ? 'partial' : 'wrong';
        finish(g, `<ul class="g-claims-result">${marked.join('')}</ul>`);
      });
    };

    // 2b. No claims to tick (a prose or code answer): grade yourself honestly.
    const selfGrade = () => {
      stage.innerHTML = `
        <div class="g-answer"><div class="g-why-label">Answer</div>${md(c.answer, c.refs[0])}</div>
        <p class="g-prompt">How did your answer compare?</p>
        <div class="g-row g-self">
          <button class="g-btn bad" data-g="wrong">Missed it</button>
          <button class="g-btn" data-g="partial">Shaky</button>
          <button class="g-btn good" data-g="right">Nailed it</button>
        </div>`;
      stage.querySelector('.g-self')!.addEventListener('click', (e) => {
        const g0 = (e.target as HTMLElement).closest<HTMLButtonElement>('[data-g]')?.dataset.g as Grade | undefined;
        if (!g0) return;
        const g: Grade = hinted && g0 === 'right' ? 'partial' : g0;
        grade(c.id, g);
        results.push({ title: c.question.split('\n')[0].slice(0, 80), grade: g, href, where });
        record('interview', cards, i + 1, results);
        show(i + 1);
      });
    };
    window.scrollTo(0, 0);
  };
  show(start);
}

// ---------- entry ------------------------------------------------------------------

function empty(root: HTMLElement) {
  root.innerHTML = `<div class="g-summary"><h1>No cards yet</h1>
    <p>None of the weeks in play have cards for this game. Choose more weeks on the Play page.</p>
    <a class="g-btn primary" href="#/play">Back to Play</a></div>`;
}

function start(root: HTMLElement, game: GameId) {
  if (game === 'court') court(root);
  else if (game === 'decoder') decoder(root);
  else interview(root);
}

/** Render the play route. `sub` is "", "court", "decoder" or "interview". */
export function renderPlay(root: HTMLElement, sub: string) {
  const game = GAMES.find((g) => g.id === sub);
  if (game) start(root, game.id);
  else hub(root);
}
