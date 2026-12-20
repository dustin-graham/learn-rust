#!/usr/bin/env node
// Builds the game decks from the course markdown.
//
//   Borrow Court:    Rust snippets from the lessons. Every snippet is checked with a
//                    real `rustc` (Docker image rust:1). The phone never compiles.
//   Interview Round: questions and answers from each week's review.md.
//
// Output: site/.generated/decks.json (imported by the site).
// Cache:  site/.generated/rustc-cache.json, keyed by a hash of the snippet, so only
//         new or changed snippets go through Docker.
//
// Usage: node scripts/build-decks.mjs [--no-docker]
//   --no-docker  use cached results only; skip snippets that are not cached.

import { readFileSync, writeFileSync, mkdirSync, readdirSync, existsSync, rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';

const SITE = join(dirname(fileURLToPath(import.meta.url)), '..');
const ROOT = join(SITE, '..');
const OUT = join(SITE, '.generated');
const CACHE_FILE = join(OUT, 'rustc-cache.json');
const RUST_IMAGE = 'rust:1';
const noDocker = process.argv.includes('--no-docker');

// Setup and toolchain material is not about learning Rust, so the game skips it.
const SKIP_LESSONS = new Set(['weeks/week-01-foundations/lessons/01-toolchain-and-cargo.md']);

// Errors that mean "this snippet is a fragment" (missing crate or item), not a lesson.
const FRAGMENT_CODES = new Set(['E0432', 'E0433', 'E0463', 'E0412', 'E0425', 'E0405', 'E0422', 'E0423', 'E0531', 'E0574', 'E0601', 'E0583', 'E0603']);

const hash = (s) => createHash('sha256').update(s).digest('hex').slice(0, 12);
const byName = (a, b) => a.localeCompare(b, undefined, { numeric: true });
const read = (p) => readFileSync(join(ROOT, p), 'utf8');

/** Same rule as the site's slugify, so lesson anchors match. */
function slugify(text) {
  return text
    .replace(/[*`]/g, '')
    .toLowerCase()
    .trim()
    .replace(/[^\p{L}\p{N}\s_-]/gu, '')
    .replace(/\s/g, '-');
}

function titleOf(md, path) {
  const m = md.match(/^#\s+(.+)$/m);
  return m ? m[1].replace(/[*_`]/g, '').trim() : path;
}

// ---------- weeks ------------------------------------------------------------------

const weekDirs = readdirSync(join(ROOT, 'weeks')).filter((d) => d.startsWith('week-')).sort(byName);
const weeks = weekDirs.map((dir, i) => ({ n: i + 1, dir, base: `weeks/${dir}` }));

function lessonsOf(week) {
  const dir = join(ROOT, week.base, 'lessons');
  return readdirSync(dir)
    .filter((f) => f.endsWith('.md'))
    .sort(byName)
    .map((f) => `${week.base}/lessons/${f}`)
    .filter((p) => !SKIP_LESSONS.has(p));
}

// ---------- snippets ---------------------------------------------------------------

/** Remove `//` comments (they often give the answer away). Keeps line structure simple. */
function stripComments(code) {
  const out = [];
  for (const line of code.split('\n')) {
    let inStr = false;
    let cut = -1;
    for (let i = 0; i < line.length; i++) {
      const c = line[i];
      if (c === '\\' && inStr) { i++; continue; }
      if (c === '"') inStr = !inStr;
      if (!inStr && c === '/' && line[i + 1] === '/') { cut = i; break; }
    }
    if (cut < 0) { out.push(line.replace(/\s+$/, '')); continue; }
    const kept = line.slice(0, cut).replace(/\s+$/, '');
    if (kept.trim() === '') continue; // a comment-only line
    out.push(kept);
  }
  // Collapse runs of blank lines and trim the ends.
  return out.join('\n').replace(/\n{3,}/g, '\n\n').trim();
}

/** First prose paragraph after `end` (skipping an error-output block). */
function whyAfter(md, end) {
  let rest = md.slice(end);
  const textBlock = rest.match(/^\s*```text\n[\s\S]*?\n```\n?/);
  let expected = '';
  if (textBlock) {
    expected = textBlock[0];
    rest = rest.slice(textBlock[0].length);
  }
  const paras = rest.split(/\n\s*\n/).map((p) => p.trim()).filter(Boolean);
  // The first prose paragraph: not code, a heading, a table, a callout or a short lead-in ("Convert explicitly:").
  let why = '';
  for (const p of paras.slice(0, 4)) {
    if (/^(#|<)/.test(p)) break;
    if (/^(```|\||>)/.test(p)) continue;
    if (p.endsWith(':') && p.length < 100) continue;
    why = p;
    break;
  }
  return { why: why.length > 600 ? why.slice(0, 597).replace(/\s\S*$/, '') + '…' : why, expected };
}

function extractSnippets() {
  const snippets = [];
  for (const week of weeks) {
    for (const path of lessonsOf(week)) {
      const md = read(path);
      const title = titleOf(md, path);
      const headings = [...md.matchAll(/^#{2,3}\s+(.+)$/gm)].map((m) => ({ at: m.index, text: m[1] }));
      for (const m of md.matchAll(/^```(rust[^\n]*)\n([\s\S]*?)^```/gm)) {
        const info = m[1];
        const failing = info.includes('compile_fail');
        if (!failing && info.trim() !== 'rust') continue;
        const code = stripComments(m[2]);
        const lines = code.split('\n').length;
        if (lines < 3 || lines > 26) continue;
        if (!failing && !/\bfn main\b/.test(code)) continue;
        // Passing snippets are only worth a card when they exercise ownership, borrowing or types.
        if (!failing && (lines < 5 || !/&|\bmove\b|\.clone\(\)|\bmut\b|'[a-z]\b|\bdyn\b|\bimpl\b|\bBox<|\bRc<|\bArc<|\bRefCell<|\bCell<|\?;/.test(code))) continue;
        if (/\.\.\.|…|todo!\(|unimplemented!\(/.test(code)) continue;
        if (/^\s*(use|extern crate)\s+(tokio|serde|anyhow|thiserror|axum|sqlx|tracing|kurrentdb|rayon|crossbeam|futures|clap|proptest|chrono|uuid|criterion|tower)/m.test(code)) continue;
        const heading = headings.filter((h) => h.at < m.index).pop();
        const { why, expected } = whyAfter(md, m.index + m[0].length);
        snippets.push({
          id: hash(path + '\n' + code),
          week: week.n,
          path,
          lesson: title,
          section: heading ? heading.text.replace(/[*`]/g, '') : '',
          anchor: heading ? slugify(heading.text) : '',
          code,
          markedFail: failing,
          expectedCodes: [...expected.matchAll(/error\[(E\d{4})\]/g)].map((x) => x[1]),
          why,
          crateType: /\bfn main\b/.test(code) ? 'bin' : 'lib',
        });
      }
    }
  }
  return snippets;
}

// ---------- rustc in Docker --------------------------------------------------------

function loadCache() {
  try {
    return JSON.parse(readFileSync(CACHE_FILE, 'utf8'));
  } catch {
    return {};
  }
}

function compileMissing(snippets, cache) {
  const todo = snippets.filter((s) => !(s.id in cache));
  if (!todo.length) return;
  if (noDocker) {
    console.warn(`build-decks: ${todo.length} snippets not cached; skipped (--no-docker).`);
    return;
  }
  const dir = join(OUT, 'snips');
  rmSync(dir, { recursive: true, force: true });
  for (const s of todo) {
    mkdirSync(join(dir, s.id, 'src'), { recursive: true });
    writeFileSync(join(dir, s.id, 'src', 'main.rs'), s.code + '\n');
    writeFileSync(join(dir, s.id, 'type'), s.crateType);
  }
  const script = [
    'rustc --version > /s/VERSION',
    'for d in /s/*/; do',
    '  cd "$d"',
    '  rustc --edition 2024 --crate-type "$(cat type)" --crate-name snippet --emit=metadata -o /tmp/out.rmeta -A warnings --error-format=json src/main.rs 2> out.json || true',
    'done',
  ].join('\n');
  console.log(`build-decks: checking ${todo.length} snippets with rustc (${RUST_IMAGE})…`);
  try {
    execFileSync('docker', ['run', '--rm', '-v', `${dir}:/s`, RUST_IMAGE, 'bash', '-c', script], { stdio: 'inherit' });
  } catch (err) {
    if (process.env.DECKS_STRICT) throw new Error(`Docker rustc step failed: ${err.message}`);
    // Keep dev and build working without Docker: cached snippets still make cards.
    console.warn(`build-decks: WARNING: the Docker rustc step failed (${err.message}). Is Docker running?`);
    console.warn(`build-decks: ${todo.length} new or changed snippets are left out of the decks this time.`);
    rmSync(dir, { recursive: true, force: true });
    return;
  }
  const version = readFileSync(join(dir, 'VERSION'), 'utf8').trim();
  for (const s of todo) {
    const raw = readFileSync(join(dir, s.id, 'out.json'), 'utf8');
    const diags = raw
      .split('\n')
      .filter((l) => l.startsWith('{'))
      .map((l) => JSON.parse(l))
      .filter((d) => d.level === 'error' && d.spans?.length);
    cache[s.id] = {
      rustc: version,
      errors: diags.map((d) => {
        const primary = d.spans.find((sp) => sp.is_primary) ?? d.spans[0];
        return {
          code: d.code?.code ?? null,
          message: d.message,
          line: [primary.line_start, primary.line_end],
          labels: d.spans
            .filter((sp) => sp.label)
            .map((sp) => ({ line: sp.line_start, text: sp.label, primary: sp.is_primary })),
          rendered: (d.rendered ?? '').replace(/\n+$/, ''),
        };
      }),
    };
  }
  rmSync(dir, { recursive: true, force: true });
}

function courtCards(snippets, cache) {
  const cards = [];
  const seenCode = new Set();
  for (const s of snippets) {
    // The same snippet can appear in two lessons: keep the first.
    if (seenCode.has(s.code)) continue;
    seenCode.add(s.code);
    const result = cache[s.id];
    if (!result) continue;
    const errors = result.errors;
    const { markedFail, expectedCodes, crateType, ...card } = s;
    if (!errors.length) {
      // A block the lesson marks compile_fail but that compiles alone needs context we lack.
      if (markedFail) {
        console.warn(`build-decks: marked compile_fail but compiles: ${s.path} (${s.section})`);
        continue;
      }
      cards.push({ ...card, compiles: true, rustc: result.rustc });
      continue;
    }
    const first = errors[0];
    // Pseudo-code or a fragment that needs more context: not a fair puzzle.
    if (!first.code && /^(expected|unexpected|unknown start|this file contains an unclosed)/.test(first.message)) continue;
    const legit = first.code && expectedCodes.includes(first.code);
    if (!legit && errors.some((e) => e.code && FRAGMENT_CODES.has(e.code))) continue;
    if (!markedFail) continue; // a "plain" lesson block that fails needs more context
    cards.push({ ...card, compiles: false, error: first, errorCount: errors.length, rustc: result.rustc });
  }
  return cards;
}

// ---------- interview cards --------------------------------------------------------

/** "(Lesson 02)", "(Lessons 03 and 05)", "(Lesson 4, fundamentals)" -> lesson numbers. */
function lessonRefs(text) {
  const nums = [];
  for (const m of text.matchAll(/\(Lessons?\s+([^)]*)\)/g)) {
    for (const n of m[1].matchAll(/\d+/g)) nums.push(Number(n[0]));
  }
  return nums;
}

const cleanRefs = (s) => s.replace(/\s*\((Lessons?|Fundamentals)[^)]*\)/g, '').trim();

function splitClaims(answer) {
  const bullets = answer.split('\n').filter((l) => /^\s*[-*]\s+/.test(l));
  if (bullets.length >= 2) return bullets.map((l) => cleanRefs(l.replace(/^\s*[-*]\s+/, '')));
  // Prose: split into sentences, but not inside code spans or code blocks.
  if (answer.includes('```')) return [];
  const prose = cleanRefs(answer.replace(/\s+/g, ' '));
  const parts = [];
  let buf = '';
  let tick = false;
  for (let i = 0; i < prose.length; i++) {
    const c = prose[i];
    buf += c;
    if (c === '`') tick = !tick;
    if (!tick && /[.!?]/.test(c) && prose[i + 1] === ' ' && /[A-Z`(]/.test(prose[i + 2] ?? '')) {
      parts.push(buf.trim());
      buf = '';
    }
  }
  if (buf.trim()) parts.push(buf.trim());
  return parts.filter((p) => p.length >= 20);
}

function interviewCards() {
  const cards = [];
  for (const week of weeks) {
    const path = `${week.base}/review.md`;
    const md = read(path);
    const part2 = md.search(/^## Part 2/m);
    const lessonFiles = existsSync(join(ROOT, week.base, 'lessons')) ? lessonsOf(week) : [];
    const allLessons = readdirSync(join(ROOT, week.base, 'lessons')).sort(byName);
    let prevEnd = 0;
    for (const m of md.matchAll(/<details>\s*<summary>[^<]*<\/summary>([\s\S]*?)<\/details>/g)) {
      const chunk = md.slice(prevEnd, m.index);
      prevEnd = m.index + m[0].length;
      const starts = [...chunk.matchAll(/^(\*\*\d+\.|\d+\.\s|###\s)/gm)];
      if (!starts.length) continue;
      const marker = starts[starts.length - 1];
      let question = chunk.slice(marker.index).trim();
      // Questions written as list items ("1. ...") indent their code blocks by three spaces.
      const listItem = /^\d+\.\s/.test(marker[0]);
      question = question
        .replace(/^\*\*(\d+)\.\*\*\s*/, '')
        .replace(/^\*\*\d+\.\s*([\s\S]*?)\*\*\s*$/, '$1')
        .replace(/^\d+\.\s+/, '')
        .replace(/^###\s+/, '')
        .replace(/^\*\*"?([\s\S]*?)"?\*\*$/, '$1')
        .replace(/^ {3}/gm, (m) => (listItem ? '' : m))
        .trim();
      const answer = m[1]
        .split('\n')
        .map((l) => l.replace(/^ {3}/, ''))
        .join('\n')
        .trim();
      const refs = lessonRefs(answer);
      const refPaths = [...new Set(refs)]
        .map((n) => allLessons.find((f) => Number(f.split('-')[0]) === n))
        .filter(Boolean)
        .map((f) => `${week.base}/lessons/${f}`);
      // Skip setup questions: those that only point at skipped lessons.
      if (refPaths.length && refPaths.every((p) => SKIP_LESSONS.has(p))) continue;
      if (/\bcargo (check|build|clippy)\b|Cargo\.lock|rustup/.test(question)) continue;
      const claims = splitClaims(answer);
      cards.push({
        id: hash(path + '\n' + question),
        week: week.n,
        part: m.index > part2 && part2 >= 0 ? 'interview' : 'self',
        question,
        answer,
        claims,
        refs: refPaths.filter((p) => !SKIP_LESSONS.has(p)).length ? refPaths.filter((p) => !SKIP_LESSONS.has(p)) : [path],
        lessonFiles: lessonFiles.length,
      });
    }
  }
  return cards.map(({ lessonFiles, ...c }) => c);
}

// ---------- main -------------------------------------------------------------------

mkdirSync(OUT, { recursive: true });
const snippets = extractSnippets();
const cache = loadCache();
compileMissing(snippets, cache);
writeFileSync(CACHE_FILE, JSON.stringify(cache));

// ---------- study links ------------------------------------------------------------

/** Every `##`/`###` section of every lesson, with its text, for "where to study" links. */
function lessonSections() {
  const out = [];
  for (const week of weeks) {
    const fundamentals = `${week.base}/fundamentals.md`;
    const paths = [...lessonsOf(week), ...(existsSync(join(ROOT, fundamentals)) ? [fundamentals] : [])];
    for (const path of paths) {
      const md = read(path);
      const lesson = titleOf(md, path);
      const heads = [...md.matchAll(/^#{2,3}\s+(.+)$/gm)];
      heads.forEach((h, k) => {
        const end = k + 1 < heads.length ? heads[k + 1].index : md.length;
        out.push({
          week: week.n,
          path,
          lesson,
          section: h[1].replace(/[*`]/g, ''),
          anchor: slugify(h[1]),
          text: md.slice(h.index, end),
        });
      });
    }
  }
  return out;
}

/**
 * Where to study for a card: its own lesson section first, then other sections
 * (from the same week or earlier, so no spoilers) that discuss the same error code.
 */
function addStudy(cards) {
  const sections = lessonSections();
  for (const c of cards) {
    const study = [{ path: c.path, anchor: c.anchor, lesson: c.lesson, section: c.section }];
    const code = c.error?.code;
    if (code && /^E\d{4}$/.test(code)) {
      const related = sections
        .filter((x) => x.week <= c.week && x.text.includes(code) && !(x.path === c.path && x.anchor === c.anchor))
        .sort((a, b) => b.text.split(code).length - a.text.split(code).length || b.week - a.week)
        .slice(0, 3);
      for (const x of related) study.push({ path: x.path, anchor: x.anchor, lesson: x.lesson, section: x.section });
    }
    c.study = study;
  }
  return cards;
}

const STOP = new Set('about after again also because before being between could does doing during every first other should their there these thing those through under until where which while would your yours with without what when this that from have into more most only same some such than then them they very will make makes made using used'.split(' '));

/** Terms that identify a question's topic: code spans count most, then long words. */
function topicTerms(text) {
  const terms = new Map();
  for (const m of text.matchAll(/`([^`]{2,40})`/g)) terms.set(m[1].toLowerCase(), 3);
  for (const w of text.toLowerCase().replace(/`[^`]*`/g, ' ').match(/[a-z][a-z_]{4,}/g) ?? []) {
    if (!STOP.has(w) && !terms.has(w)) terms.set(w, 1);
  }
  return terms;
}

function score(section, terms) {
  const text = section.text.toLowerCase();
  let total = 0;
  for (const [t, w] of terms) if (text.includes(t)) total += w;
  // Summaries repeat every topic; prefer the section that teaches it.
  if (/^(key points|what you will learn|exercises?|further reading)/i.test(section.section)) total *= 0.4;
  return total;
}

/**
 * Where to study for an interview card, without the review page (it holds the answer).
 * With lesson references: the best-matching section of each referenced lesson.
 * Without: the best-matching sections of this week's lessons (or earlier weeks).
 */
function addInterviewStudy(cards) {
  const sections = lessonSections();
  const link = (x) => ({ path: x.path, anchor: x.anchor, lesson: x.lesson, section: x.section });
  for (const c of cards) {
    const terms = topicTerms(`${c.question}\n${c.answer}`);
    const lessonRefs = c.refs.filter((p) => !p.endsWith('/review.md'));
    let study = [];
    if (lessonRefs.length) {
      for (const p of lessonRefs) {
        const best = sections.filter((x) => x.path === p).map((x) => [score(x, terms), x]).sort((a, b) => b[0] - a[0])[0];
        const lesson = sections.find((x) => x.path === p);
        study.push(best && best[0] > 0 ? link(best[1]) : { path: p, anchor: '', lesson: lesson?.lesson ?? p, section: '' });
      }
    } else {
      const ranked = sections
        .filter((x) => x.week <= c.week)
        .map((x) => [score(x, terms) * (x.week === c.week ? 1.5 : 1), x])
        .filter(([sc]) => sc > 0)
        .sort((a, b) => b[0] - a[0]);
      const seen = new Set();
      for (const [, x] of ranked) {
        if (seen.has(x.path)) continue; // one section per lesson
        seen.add(x.path);
        study.push(link(x));
        if (study.length >= 2) break;
      }
      if (!study.length) {
        const w = weeks[c.week - 1];
        study.push({ path: `${w.base}/README.md`, anchor: '', lesson: `Week ${w.n} overview`, section: '' });
      }
    }
    c.study = study;
  }
  return cards;
}

const court = addStudy(courtCards(snippets, cache));
const interview = addInterviewStudy(interviewCards());
const weekTitles = weeks.map((w) => titleOf(read(`${w.base}/README.md`), w.base).replace(/^Week\s+\d+\s*[:—–-]\s*/i, ''));
writeFileSync(
  join(OUT, 'decks.json'),
  JSON.stringify({ weeks: weeks.map((w, i) => ({ n: w.n, dir: w.base, title: weekTitles[i] })), court, interview }),
);

const per = (cards) => weeks.map((w) => cards.filter((c) => c.week === w.n).length).join('/');
console.log(
  `build-decks: court ${court.length} (fail ${court.filter((c) => !c.compiles).length}, pass ${court.filter((c) => c.compiles).length}; by week ${per(court)}), ` +
    `interview ${interview.length} (by week ${per(interview)})`,
);
