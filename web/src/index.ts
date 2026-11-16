import type { Draw } from "./draw";
import type { RecordedRun } from "./recording";
import { Stepper } from "./stepper";
import { flowMap } from "./types/flow-map";
import { timeLanesType } from "./types/time-lanes";

export { day, fonts, night, themePalette, valueColour } from "./colours";
export type { Draw } from "./draw";
export { Stepper } from "./stepper";

/** One manifest entry: the visualization type to draw and the recording that feeds it. */
export interface ManifestEntry {
  type: string;
  recording: string;
}

const types = new Map<string, Draw>([
  ["P26", flowMap],
  ["P03", timeLanesType],
]);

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
