/** One visualization type: draws its marks for one recorded run into a container. */
export type Draw = (container: HTMLElement, recording: unknown) => void;

const types: Record<string, Draw> = {};

/** Draws a recorded run with the visualization type it names. */
export function draw(type: string, container: HTMLElement, recording: unknown): void {
  const drawType = types[type];
  if (drawType === undefined) {
    throw new Error(`Unknown visualization type: ${type}`);
  }
  drawType(container, recording);
}
