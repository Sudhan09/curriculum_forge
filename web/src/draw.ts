import type { RecordedRun } from "./recording";
import type { Stepper } from "./stepper";

/** One manifest entry: the visualization type, the recording that feeds it, and the recorded values it reads. */
export interface ManifestEntry {
  type: string;
  recording: string;
  values?: Record<string, string>;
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
