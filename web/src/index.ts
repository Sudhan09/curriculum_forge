import type { Draw, ManifestEntry } from "./draw";
import type { RecordedRun } from "./recording";
import { Stepper } from "./stepper";
import { flowMap } from "./types/flow-map";
import { resourceBoxes } from "./types/resource-boxes";
import { stateMap } from "./types/state-map";
import { timeLanesType } from "./types/time-lanes";
import { vectorNeighbours } from "./types/vector-neighbours";

export { day, fonts, night, themePalette, valueColour } from "./colours";
export type { Draw, ManifestEntry } from "./draw";
export { Stepper } from "./stepper";

const types = new Map<string, Draw>([
  ["P26", flowMap],
  ["P03", timeLanesType],
  ["P04", resourceBoxes],
  ["P02", stateMap],
  ["P19", vectorNeighbours],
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
  drawType(container, run, stepper, entry);
  return stepper;
}
