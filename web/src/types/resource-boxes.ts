import { fonts, type Palette, themePalette } from "../colours";
import type { Draw } from "../draw";
import { escapeMarkup, oneCall } from "../draw";
import type { RecordedRun } from "../recording";

/** Which recorded values a resource box reads: its capacity (a value name or a number), its used or free units, and whose call. */
export interface ResourceValues {
  capacity: string;
  used?: string;
  free?: string;
  function?: string;
}

/** The box after one step; unknown until every value it reads has been recorded. */
export interface Units {
  capacity: number | undefined;
  used: number | undefined;
  event: string | undefined;
}

/** Works out the box after each step from the latest values one call recorded; a value that stops being a number clears. */
export function resourceModel(run: RecordedRun, values: ResourceValues): Units[] {
  const fixed = Number(values.capacity);
  const counted = [Number.isFinite(fixed) ? undefined : values.capacity, values.used, values.free];
  const names = counted.filter((n): n is string => n !== undefined);
  const inCall = oneCall(run, names[0] ?? "", values.function);
  const latest = new Map<string, number>();
  const frames: Units[] = [];
  let before: Units = { capacity: undefined, used: undefined, event: undefined };
  for (const step of run.steps) {
    for (const [name, value] of inCall(step) ? Object.entries(step.values ?? {}) : []) {
      if (names.includes(name) && typeof value === "number") {
        latest.set(name, value);
      } else if (names.includes(name)) {
        latest.delete(name);
      }
    }
    const capacity = Number.isFinite(fixed) ? fixed : latest.get(values.capacity);
    const free = values.free === undefined ? undefined : latest.get(values.free);
    let used = values.used === undefined ? undefined : latest.get(values.used);
    if (used === undefined && free !== undefined && capacity !== undefined) {
      used = capacity - free;
    }
    let event: string | undefined;
    if (used !== undefined && before.used !== undefined && used !== before.used) {
      const moved = Math.abs(used - before.used);
      if (values.used === undefined) {
        event = used > before.used ? `take ${moved}` : `refill +${moved}`;
      } else {
        event = used > before.used ? `reserve ${moved}` : `release ${moved}`;
      }
    }
    const frame = { capacity, used, event };
    frames.push(frame);
    before = frame;
  }
  return frames;
}

const UNIT = 34;
const GAP = 8;
const PAD = 16;
const MOST_BOXES = 40;

function label(x: number, y: number, fill: string, size: number, body: string): string {
  return `<text x="${x}" y="${y}" fill="${fill}" font-family="${escapeMarkup(fonts.mono)}" font-size="${size}">${escapeMarkup(body)}</text>`;
}

/** The box's SVG markup at one step: a square per unit, used ones filled; past forty units, one bar. */
export function resourceMarkup(frames: Units[], at: number, p: Palette): string {
  const frame = frames[at];
  const most = Math.max(1, ...frames.map((f) => f.capacity ?? 0));
  const boxes = most <= MOST_BOXES;
  const width = PAD * 2 + (boxes ? most * (UNIT + GAP) : 480);
  const height = PAD * 2 + UNIT + 56;
  const parts = [
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="Resource boxes">`,
    `<rect width="${width}" height="${height}" fill="${p.bg}"/>`,
  ];
  if (frame?.capacity === undefined || frame.used === undefined) {
    parts.push(label(PAD, PAD + 20, p.muted, 13, "no recorded value yet"), "</svg>");
    return parts.join("");
  }
  const { capacity, used } = frame;
  if (boxes) {
    for (let n = 0; n < capacity; n++) {
      const taken = n < used;
      parts.push(
        `<rect class="unit ${taken ? "used" : "free"}" x="${PAD + n * (UNIT + GAP)}" y="${PAD}" width="${UNIT}" height="${UNIT}" rx="4" fill="${taken ? p.accent : p.surface}" stroke="${taken ? p.accent : p.muted}" stroke-width="2"/>`,
      );
    }
  } else {
    const share = capacity > 0 ? Math.min(1, Math.max(0, used / capacity)) : 0;
    parts.push(
      `<rect class="bar free" x="${PAD}" y="${PAD}" width="480" height="${UNIT}" fill="${p.surface}" stroke="${p.muted}"/>`,
      `<rect class="bar used" x="${PAD}" y="${PAD}" width="${480 * share}" height="${UNIT}" fill="${p.accent}"/>`,
    );
  }
  const full = used >= capacity ? " · full: work waits" : "";
  parts.push(label(PAD, PAD + UNIT + 22, p.ink, 13, `used ${used} of ${capacity} · free ${capacity - used}${full}`));
  if (frame.event !== undefined) {
    parts.push(label(PAD, PAD + UNIT + 44, p.accent, 13, frame.event));
  }
  parts.push("</svg>");
  return parts.join("");
}

/** P04: used and free units with each reservation, release and refill, read from the recorded values. */
export const resourceBoxes: Draw = (container, run, stepper, entry) => {
  const frames = resourceModel(run, {
    capacity: entry.values?.capacity ?? "capacity",
    ...(entry.values?.used === undefined ? {} : { used: entry.values.used }),
    ...(entry.values?.free === undefined ? {} : { free: entry.values.free }),
    ...(entry.function === undefined ? {} : { function: entry.function }),
  });
  const show = (): void => {
    container.innerHTML = resourceMarkup(frames, stepper.at, themePalette());
  };
  stepper.onChange(show);
  show();
};
