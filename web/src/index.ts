import { boot } from "./page";

export { day, fonts, night, themePalette, valueColour } from "./colours";
export { draw } from "./dispatch";
export type { Draw, ManifestEntry } from "./draw";
export { boot } from "./page";
export { Stepper } from "./stepper";

if (typeof document !== "undefined") {
  boot(document);
}
