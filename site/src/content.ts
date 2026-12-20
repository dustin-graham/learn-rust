// Loads every course file at build time and organises it into a navigation tree.
// Paths are normalised to be relative to the repository root, e.g.
// "weeks/week-01-foundations/lessons/01-toolchain-and-cargo.md".

const rawMarkdown = import.meta.glob(
  [
    '../../README.md',
    '../../docs/*.md',
    '../../weeks/**/*.md',
    '../../capstone/**/*.md',
    '!**/node_modules/**',
    '!**/target/**',
  ],
  { query: '?raw', import: 'default', eager: true },
) as Record<string, string>;

const rawSource = import.meta.glob(
  [
    '../../weeks/*/exercises/**/*.rs',
    '../../weeks/*/exercises/Cargo.toml',
    '../../capstone/docker-compose.yml',
    '../../Cargo.toml',
    '!**/target/**',
  ],
  { query: '?raw', import: 'default', eager: true },
) as Record<string, string>;

function normalise(key: string): string {
  return key.replace(/^(\.\.\/)+/, '');
}

export const files: Map<string, string> = new Map();
for (const [k, v] of Object.entries(rawMarkdown)) files.set(normalise(k), v);
export const sources: Map<string, string> = new Map();
for (const [k, v] of Object.entries(rawSource)) sources.set(normalise(k), v);

export interface NavItem {
  path: string;
  title: string;
  /** Counts toward progress with a "mark complete" button. */
  trackable: boolean;
}

export interface Section {
  id: string;
  title: string;
  items: NavItem[];
  /** Weeks show a progress bar. */
  week?: number;
}

/** First markdown heading, without emphasis markers. */
export function titleOf(path: string): string {
  const md = files.get(path) ?? '';
  const m = md.match(/^#\s+(.+)$/m);
  if (!m) return path.split('/').pop()!.replace(/\.md$/, '');
  return m[1].replace(/[*_`]/g, '').trim();
}

/** Shorter label for the sidebar. */
function navLabel(path: string): string {
  const t = titleOf(path);
  const file = path.split('/').pop()!;
  if (file === 'README.md') {
    if (path.includes('/exercises/')) return 'Exercises';
    if (path.includes('/interview-prep/')) return 'Interview prep: overview';
    if (path.startsWith('weeks/')) return 'Overview';
    return t;
  }
  if (file === 'fundamentals.md') return 'Fundamentals: ' + t.replace(/^.*?(—|:|–)\s*/, '');
  if (file === 'challenges.md') return 'Challenges';
  if (file === 'capstone.md') return 'Capstone milestone';
  if (file === 'review.md') return 'Review & interview questions';
  const num = file.match(/^(\d+)-/);
  const clean = t.replace(/^(Lesson\s+)?\d+(\.\d+)?\s*[:.—–-]\s*/i, '');
  return num ? `${Number(num[1])}. ${clean}` : clean;
}

const byName = (a: string, b: string) => a.localeCompare(b, undefined, { numeric: true });

function item(path: string, trackable: boolean): NavItem | null {
  if (!files.has(path)) return null;
  return { path, title: navLabel(path), trackable };
}

function weekSection(dir: string, n: number): Section {
  const base = `weeks/${dir}`;
  const lessons = [...files.keys()].filter((p) => p.startsWith(`${base}/lessons/`)).sort(byName);
  const interview = [...files.keys()]
    .filter((p) => p.startsWith(`${base}/interview-prep/`))
    .sort((a, b) => (a.endsWith('README.md') ? -1 : b.endsWith('README.md') ? 1 : byName(a, b)));
  const items = [
    item(`${base}/README.md`, false),
    ...lessons.map((p) => item(p, true)),
    item(`${base}/fundamentals.md`, true),
    item(`${base}/exercises/README.md`, false),
    item(`${base}/challenges.md`, true),
    item(`${base}/capstone.md`, true),
    item(`${base}/review.md`, true),
    ...interview.map((p) => item(p, true)),
  ].filter((x): x is NavItem => x !== null);
  const title = titleOf(`${base}/README.md`).replace(/^Week\s+\d+\s*[:—–-]\s*/i, '');
  return { id: base, title: `Week ${n}: ${title}`, items, week: n };
}

function buildSections(): Section[] {
  const weekDirs = [
    ...new Set(
      [...files.keys()].filter((p) => p.startsWith('weeks/')).map((p) => p.split('/')[1]),
    ),
  ].sort(byName);

  const docsOrder = ['setup.md', 'study-guide.md', 'glossary.md', 'resources.md', 'blueprint.md'];
  const docs: Section = {
    id: 'docs',
    title: 'Getting started',
    items: docsOrder.map((f) => item(`docs/${f}`, f === 'setup.md' || f === 'study-guide.md')).filter(
      (x): x is NavItem => x !== null,
    ),
  };

  const capDocs = [...files.keys()]
    .filter((p) => p.startsWith('capstone/docs/') && !p.includes('/adr/'))
    .sort(byName);
  const adrs = [...files.keys()].filter((p) => p.startsWith('capstone/docs/adr/')).sort(byName);
  const capstone: Section = {
    id: 'capstone',
    title: 'Capstone: Liftlog',
    items: [item('capstone/README.md', false), ...capDocs.map((p) => item(p, false)), ...adrs.map((p) => item(p, false))].filter(
      (x): x is NavItem => x !== null,
    ),
  };

  return [
    docs,
    ...weekDirs.map((d, i) => weekSection(d, i + 1)),
    capstone,
  ];
}

export const sections: Section[] = buildSections();

/** Flat reading order, used for previous / next links. */
export const readingOrder: NavItem[] = sections.flatMap((s) => s.items);

export function sectionOf(path: string): Section | undefined {
  return sections.find((s) => s.items.some((i) => i.path === path));
}
