// Game decks, built from the course markdown by scripts/build-decks.mjs.
import raw from '../../.generated/decks.json?raw';

export interface RustcLabel {
  line: number;
  text: string;
  primary: boolean;
}

export interface RustcError {
  code: string | null;
  message: string;
  line: [number, number];
  labels: RustcLabel[];
  rendered: string;
}

export interface StudyLink {
  path: string;
  anchor: string;
  lesson: string;
  section: string;
}

export interface CourtCard {
  id: string;
  /** Where to read: the card's own lesson section first, then related ones. */
  study: StudyLink[];
  week: number;
  path: string;
  lesson: string;
  section: string;
  anchor: string;
  code: string;
  why: string;
  compiles: boolean;
  error?: RustcError;
  errorCount?: number;
  rustc: string;
}

export interface InterviewCard {
  id: string;
  week: number;
  part: 'self' | 'interview';
  question: string;
  answer: string;
  claims: string[];
  refs: string[];
  /** Lesson sections to study (never the review page, which holds the answer). */
  study: StudyLink[];
}

export interface WeekInfo {
  n: number;
  dir: string;
  title: string;
}

const decks = JSON.parse(raw) as { weeks: WeekInfo[]; court: CourtCard[]; interview: InterviewCard[] };

export const weeks = decks.weeks;
export const courtCards = decks.court;
export const interviewCards = decks.interview;

/** One-line meanings for the error codes the game asks about. */
export const codeMeaning: Record<string, string> = {
  E0004: 'match is not exhaustive',
  E0038: 'trait is not dyn compatible',
  E0053: 'method signature does not match the trait',
  E0061: 'wrong number of function arguments',
  E0072: 'recursive type has infinite size',
  E0106: 'missing lifetime specifier',
  E0107: 'wrong number of generic arguments',
  E0117: 'orphan rule: foreign trait for foreign type',
  E0119: 'conflicting trait implementations',
  E0133: 'unsafe operation outside an unsafe block',
  E0204: 'type cannot implement Copy',
  E0207: 'unconstrained type parameter in impl',
  E0277: 'trait bound not satisfied',
  E0282: 'type annotations needed',
  E0308: 'mismatched types',
  E0310: 'type may not live long enough (needs \'static)',
  E0369: 'binary operator not supported for this type',
  E0373: 'closure may outlive the borrowed value (needs move)',
  E0381: 'use of a possibly uninitialized variable',
  E0382: 'use of a moved value',
  E0384: 'assign twice to an immutable variable',
  E0425: 'name not found in this scope',
  E0499: 'two mutable borrows at the same time',
  E0502: 'mutable borrow while a shared borrow is alive',
  E0503: 'use of a value while it is mutably borrowed',
  E0505: 'move out of a value while it is borrowed',
  E0506: 'assign to a value while it is borrowed',
  E0507: 'move out of borrowed content',
  E0515: 'return a reference to a local value',
  E0521: 'borrowed data escapes the function',
  E0594: 'assign through a shared reference',
  E0596: 'mutable borrow of a non-mut binding',
  E0597: 'borrowed value does not live long enough',
  E0599: 'no method found for this type',
  E0603: 'item is private',
  E0614: 'type cannot be dereferenced',
  E0616: 'field is private',
  E0716: 'temporary value dropped while borrowed',
};

/** Codes that are easy to confuse with each other. Distractors come from here first. */
const confusable: string[][] = [
  ['E0502', 'E0499', 'E0506', 'E0503', 'E0596'],
  ['E0382', 'E0505', 'E0507', 'E0373'],
  ['E0597', 'E0515', 'E0716', 'E0106', 'E0521', 'E0310'],
  ['E0277', 'E0599', 'E0308', 'E0369', 'E0038'],
  ['E0603', 'E0616', 'E0117', 'E0119'],
  ['E0072', 'E0277', 'E0038'],
  ['E0384', 'E0596', 'E0594'],
  ['E0133', 'E0499', 'E0594'],
];

export function meaningOf(code: string, fallback = ''): string {
  return codeMeaning[code] ?? fallback;
}

/** The right code plus two plausible wrong ones, shuffled. */
export function codeOptions(code: string): string[] {
  const near = confusable.filter((g) => g.includes(code)).flat().filter((c) => c !== code);
  const pool = [...new Set(near)];
  const others = Object.keys(codeMeaning).filter((c) => c !== code && !pool.includes(c));
  const picks = shuffle(pool).slice(0, 2);
  while (picks.length < 2) picks.push(shuffle(others).find((c) => !picks.includes(c))!);
  return shuffle([code, ...picks]);
}

export function shuffle<T>(xs: T[]): T[] {
  const a = [...xs];
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
}
