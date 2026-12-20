// Game state: a Leitner box per card, week unlocks and the chosen weeks.
// Kept in localStorage under its own key, and carried by Export / Import / Reset.

import { progress } from '../progress';
import { sections } from '../content';

const KEY = 'learn-rust-game-v1';
const MIN = 60_000;
const DAY = 24 * 60 * MIN;
/** How long a card rests after reaching each box. Box 4 and up counts as mastered. */
const REST = [0, 10 * MIN, DAY, 3 * DAY, 7 * DAY, 21 * DAY];
export const MASTERED_BOX = 4;

export type Grade = 'right' | 'partial' | 'wrong';

export interface CardState {
  box: number;
  due: number;
  seen: number;
  right: number;
  last: number;
}

interface GameState {
  cards: Record<string, CardState>;
  /** Weeks unlocked by hand, before the course progress unlocks them. */
  unlocked: number[];
  /** Weeks to play. Empty means "all unlocked weeks". */
  chosen: number[];
}

const empty = (): GameState => ({ cards: {}, unlocked: [], chosen: [] });

function load(): GameState {
  try {
    const s = JSON.parse(localStorage.getItem(KEY) ?? 'null');
    if (s && typeof s === 'object' && s.cards) return { ...empty(), ...s };
  } catch {
    /* fall through */
  }
  return empty();
}

let state = load();
const save = () => localStorage.setItem(KEY, JSON.stringify(state));

progress.registerExtra('game', {
  get: () => state,
  set: (v) => {
    state = v && typeof v === 'object' && 'cards' in v ? { ...empty(), ...(v as GameState) } : empty();
    save();
  },
  reset: () => {
    state = empty();
    save();
  },
});

// ---------- weeks ------------------------------------------------------------------

const weekSections = sections.filter((s) => s.week);

/** A week is open when you have started it in the course (or unlocked it by hand). */
export function isUnlocked(week: number): boolean {
  if (week === 1 || state.unlocked.includes(week)) return true;
  const s = weekSections.find((x) => x.week === week);
  if (!s) return false;
  const prefix = `${s.id}/`;
  return progress.keys().some((k) => k.includes(prefix));
}

export function unlock(week: number) {
  if (!state.unlocked.includes(week)) state.unlocked.push(week);
  save();
}

export function chosenWeeks(all: number[]): number[] {
  const open = all.filter(isUnlocked);
  const chosen = state.chosen.filter((w) => open.includes(w));
  return chosen.length ? chosen : open;
}

/** Add or remove a week from the weeks in play. */
export function toggleChosen(week: number, all: number[]) {
  const now = chosenWeeks(all);
  state.chosen = now.includes(week) ? now.filter((w) => w !== week) : [...now, week];
  save();
}

// ---------- cards ------------------------------------------------------------------

export function cardState(id: string): CardState | undefined {
  return state.cards[id];
}

export function isMastered(id: string): boolean {
  return (state.cards[id]?.box ?? 0) >= MASTERED_BOX;
}

export function isDue(id: string, now = Date.now()): boolean {
  const c = state.cards[id];
  return !!c && c.due <= now && c.box < REST.length;
}

export function grade(id: string, g: Grade) {
  const now = Date.now();
  const c = state.cards[id] ?? { box: 0, due: 0, seen: 0, right: 0, last: 0 };
  c.seen++;
  c.last = now;
  if (g === 'right') {
    c.right++;
    c.box = Math.min(c.box + 1, REST.length - 1);
    c.due = now + REST[c.box];
  } else if (g === 'partial') {
    c.box = Math.max(1, Math.min(c.box, 2));
    c.due = now + REST[1];
  } else {
    c.box = 1;
    c.due = now + REST[1];
  }
  state.cards[id] = c;
  save();
}

/**
 * Pick a round: due cards first (oldest first), then new cards, then the
 * least recently seen cards that are not yet mastered, then anything.
 */
export function pickRound<T extends { id: string }>(pool: T[], n: number): T[] {
  const now = Date.now();
  const rand = () => Math.random() - 0.5;
  const due = pool.filter((c) => isDue(c.id, now)).sort((a, b) => state.cards[a.id].due - state.cards[b.id].due);
  const fresh = pool.filter((c) => !state.cards[c.id]).sort(rand);
  const learning = pool
    .filter((c) => state.cards[c.id] && !isDue(c.id, now) && !isMastered(c.id))
    .sort((a, b) => state.cards[a.id].last - state.cards[b.id].last);
  const rest = pool.filter((c) => isMastered(c.id) && !isDue(c.id, now)).sort(rand);
  const out: T[] = [];
  for (const c of [...due, ...fresh, ...learning, ...rest]) {
    if (out.length >= n) break;
    if (!out.includes(c)) out.push(c);
  }
  return out.sort(rand);
}
