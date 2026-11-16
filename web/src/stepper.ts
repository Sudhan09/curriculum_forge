import type { RecordedRun, Step } from "./recording";

/** Calls tick every interval until the returned stop is called. */
export type Clock = (milliseconds: number, tick: () => void) => () => void;

const browserClock: Clock = (milliseconds, tick) => {
  const id = setInterval(tick, milliseconds);
  return () => clearInterval(id);
};

/** How long play shows each step. */
export const STEP_MILLISECONDS = 700;

/** Walks a recorded run one step at a time; every position depends only on its step index. */
export class Stepper {
  readonly steps: readonly Step[];
  private index = 0;
  private stop: (() => void) | undefined;
  private readonly clock: Clock;
  private readonly listeners: ((at: number) => void)[] = [];

  constructor(run: RecordedRun, clock: Clock = browserClock) {
    this.steps = run.steps;
    this.clock = clock;
  }

  /** The index of the step shown now. */
  get at(): number {
    return this.index;
  }

  /** The step shown now; undefined only for a run with no steps. */
  get step(): Step | undefined {
    return this.steps[this.index];
  }

  get playing(): boolean {
    return this.stop !== undefined;
  }

  /** Calls the listener with the index after every move, and when play starts or stops. */
  onChange(listener: (at: number) => void): void {
    this.listeners.push(listener);
  }

  private tell(): void {
    for (const listener of this.listeners) {
      listener(this.index);
    }
  }

  /** Shows the step at this index, kept inside the run. */
  seek(index: number): void {
    const last = Math.max(this.steps.length - 1, 0);
    const next = Math.min(Math.max(Math.trunc(index), 0), last);
    if (next !== this.index) {
      this.index = next;
      this.tell();
    }
  }

  /** Moves one step on; false at the last step. */
  next(): boolean {
    const before = this.index;
    this.seek(before + 1);
    return this.index !== before;
  }

  /** Moves one step back; false at the first step. */
  back(): boolean {
    const before = this.index;
    this.seek(before - 1);
    return this.index !== before;
  }

  /** Moves one step each tick and stops by itself at the last step. */
  play(): void {
    if (this.stop !== undefined) {
      return;
    }
    this.stop = this.clock(STEP_MILLISECONDS, () => {
      if (!this.next()) {
        this.pause();
      }
    });
    this.tell();
  }

  pause(): void {
    if (this.stop === undefined) {
      return;
    }
    this.stop();
    this.stop = undefined;
    this.tell();
  }

  /** The values at this step that differ from the last step of the same function, or are new there. */
  changed(): string[] {
    const step = this.step;
    if (step === undefined) {
      return [];
    }
    const earlier = this.steps
      .slice(0, this.index)
      .reverse()
      .find((s) => s.function === step.function);
    return Object.entries(step.values ?? {})
      .filter(([name, value]) => JSON.stringify(earlier?.values?.[name]) !== JSON.stringify(value))
      .map(([name]) => name);
  }
}
