import type { RecordedRun } from "./recording";
import { Stepper } from "./stepper";

export { day, fonts, night, valueColour } from "./colours";
export { Stepper } from "./stepper";

/** One visualization type: draws a recorded run into a container and redraws as its stepper moves. */
export type Draw = (container: HTMLElement, run: RecordedRun, stepper: Stepper) => void;

/** One manifest entry: the visualization type to draw and the recording that feeds it. */
export interface ManifestEntry {
  type: string;
  recording: string;
}

const types = new Map<string, Draw>();

/** Draws a manifest entry from its recording and returns the stepper the page's controls drive. */
export function draw(
  entry: ManifestEntry,
  container: HTMLElement,
  recordings: ReadonlyMap<string, RecordedRun>,
): Stepper {
  const run = recordings.get(entry.recording);
  if (run === undefined) {
    throw new Error(`No recording ${entry.recording} for ${entry.type}`);
  }
  const drawType = types.get(entry.type);
  if (drawType === undefined) {
    throw new Error(`Unknown visualization type: ${entry.type}`);
  }
  const stepper = new Stepper(run);
  drawType(container, run, stepper);
  return stepper;
}
