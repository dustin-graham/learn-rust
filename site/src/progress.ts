// Progress is a set of string keys kept in localStorage.
//   page:<path>            a page marked complete
//   check:<path>:<n>       the n-th checklist item on a page
//   ex:<path>:<id>         an exercise row (by its id, e.g. "1.3" or "L2")

const KEY = 'learn-rust-progress-v1';
const LAST_KEY = 'learn-rust-last-page';

type Listener = () => void;

/** Other state (such as the games) that travels with Export, Import and Reset. */
export interface ProgressExtra {
  get(): unknown;
  set(value: unknown): void;
  reset(): void;
}

class Progress {
  private done: Set<string>;
  private listeners: Listener[] = [];
  private extras = new Map<string, ProgressExtra>();

  constructor() {
    this.done = new Set(this.read());
  }

  private read(): string[] {
    try {
      const raw = localStorage.getItem(KEY);
      const parsed = raw ? JSON.parse(raw) : [];
      return Array.isArray(parsed) ? parsed.filter((x) => typeof x === 'string') : [];
    } catch {
      return [];
    }
  }

  private save() {
    localStorage.setItem(KEY, JSON.stringify([...this.done].sort()));
    this.listeners.forEach((l) => l());
  }

  has(key: string): boolean {
    return this.done.has(key);
  }

  set(key: string, value: boolean) {
    if (value === this.done.has(key)) return;
    if (value) this.done.add(key);
    else this.done.delete(key);
    this.save();
  }

  onChange(l: Listener) {
    this.listeners.push(l);
  }

  keys(): string[] {
    return [...this.done];
  }

  registerExtra(name: string, extra: ProgressExtra) {
    this.extras.set(name, extra);
  }

  export(): string {
    const extras = Object.fromEntries([...this.extras].map(([name, e]) => [name, e.get()]));
    return JSON.stringify({ version: 1, done: [...this.done].sort(), ...extras }, null, 2);
  }

  import(json: string) {
    const data = JSON.parse(json);
    const list = Array.isArray(data) ? data : data?.done;
    if (!Array.isArray(list)) throw new Error('Not a progress file');
    this.done = new Set(list.filter((x: unknown) => typeof x === 'string'));
    for (const [name, e] of this.extras) if (data && !Array.isArray(data) && name in data) e.set(data[name]);
    this.save();
  }

  reset() {
    this.done.clear();
    for (const e of this.extras.values()) e.reset();
    this.save();
  }

  get lastPage(): string | null {
    return localStorage.getItem(LAST_KEY);
  }

  set lastPage(path: string | null) {
    if (path) localStorage.setItem(LAST_KEY, path);
  }
}

export const progress = new Progress();

export const pageKey = (path: string) => `page:${path}`;
export const checkKey = (path: string, n: number) => `check:${path}:${n}`;
export const exKey = (path: string, id: string) => `ex:${path}:${id}`;
