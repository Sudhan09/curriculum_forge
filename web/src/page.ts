import { draw } from "./dispatch";
import type { ManifestEntry } from "./draw";
import type { RecordedRun } from "./recording";
import type { Stepper } from "./stepper";

/** The data forge embeds in the page: each figure's manifest entry, by position, and the runs they name. */
interface PageData {
  entries: (ManifestEntry | null)[];
  runs: Record<string, RecordedRun>;
}

function button(doc: Document, label: string): HTMLButtonElement {
  const made = doc.createElement("button");
  made.type = "button";
  made.textContent = label;
  return made;
}

/** Back, play or pause, next and a slider over the steps, each driving the figure's stepper. */
function controls(doc: Document, figure: HTMLElement, stepper: Stepper): void {
  const bar = doc.createElement("div");
  bar.className = "controls";
  const back = button(doc, "◀ Back");
  const play = button(doc, "Play");
  const next = button(doc, "Next ▶");
  const slider = doc.createElement("input");
  slider.type = "range";
  slider.min = "0";
  slider.max = String(Math.max(0, stepper.steps.length - 1));
  slider.setAttribute("aria-label", "Step");
  const where = doc.createElement("span");
  const update = (): void => {
    slider.value = String(stepper.at);
    where.textContent = `step ${stepper.at + 1} of ${Math.max(1, stepper.steps.length)}`;
    play.textContent = stepper.playing ? "Pause" : "Play";
  };
  back.addEventListener("click", () => {
    stepper.pause();
    stepper.back();
    update();
  });
  next.addEventListener("click", () => {
    stepper.pause();
    stepper.next();
    update();
  });
  play.addEventListener("click", () => {
    if (stepper.playing) {
      stepper.pause();
    } else {
      stepper.play();
    }
    update();
  });
  slider.addEventListener("input", () => {
    stepper.pause();
    stepper.seek(Number(slider.value));
    update();
  });
  stepper.onChange(update);
  update();
  bar.append(back, play, next, slider, where);
  figure.append(bar);
}

/** Draws every figure the page holds from forge's embedded data; a figure that can't be drawn says why. */
export function boot(doc: Document): void {
  const text = doc.getElementById("forge-data")?.textContent;
  if (text === undefined || text === null) {
    return;
  }
  const data = JSON.parse(text) as PageData;
  const runs = new Map(Object.entries(data.runs));
  for (const figure of doc.querySelectorAll<HTMLElement>("figure.visualization")) {
    const entry = data.entries[Number(figure.dataset.entry)];
    const canvas = doc.createElement("div");
    figure.append(canvas);
    try {
      if (entry === undefined || entry === null) {
        throw new Error("the page holds no entry for it");
      }
      controls(doc, figure, draw(entry, canvas, runs));
    } catch (error) {
      canvas.textContent = `This picture could not be drawn: ${error instanceof Error ? error.message : String(error)}`;
    }
  }
}
