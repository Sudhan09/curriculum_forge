import type { RecordedRun, Step } from "./recording";
import type { Stepper } from "./stepper";

/** One manifest entry: the type, the recording that feeds it, the map topic it serves, and the values it reads from one call. */
export interface ManifestEntry {
  type: string;
  recording: string;
  topic?: string;
  function?: string;
  values?: Record<string, string>;
}

/** Whether a step belongs to the one call a picture reads: the entry's function's, else the first that records the main value. */
export function oneCall(run: RecordedRun, main: string, named?: string): (step: Step) => boolean {
  const first = run.steps.find(
    (s) => (named === undefined || s.function === named) && s.values !== undefined && Object.hasOwn(s.values, main),
  );
  if (first === undefined) {
    return () => false;
  }
  return (step) =>
    step.file === first.file &&
    step.function === first.function &&
    (step.call ?? undefined) === (first.call ?? undefined);
}

/** One visualization type: draws a recorded run into a container and redraws as its stepper moves. */
export type Draw = (container: HTMLElement, run: RecordedRun, stepper: Stepper, entry: ManifestEntry) => void;

/** Text made safe to place inside markup. */
export function escapeMarkup(text: string): string {
  return text
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

/** A recorded value as short text: its JSON, cut to a length a card can hold. */
export function shown(value: unknown, most = 36): string {
  const text = value === undefined ? "None" : (JSON.stringify(value) ?? String(value));
  return text.length > most ? `${text.slice(0, most - 1)}…` : text;
}
