/** One theme's colours, from leetcode-claude's Pastel split tokens. */
export interface Palette {
  bg: string;
  hi: string;
  surface: string;
  ink: string;
  muted: string;
  accent: string;
  accentInk: string;
  lamp: string;
  stop: string;
}

export const day: Palette = {
  bg: "#c3d7e5",
  hi: "#e6f0f6",
  surface: "#d0e0eb",
  ink: "#141414",
  muted: "#445063",
  accent: "#0f5257",
  accentInk: "#ffffff",
  lamp: "#ffab3d",
  stop: "#a3341c",
};

export const night: Palette = {
  bg: "#0f1922",
  hi: "#1d2f3f",
  surface: "#172430",
  ink: "#e8eef3",
  muted: "#93a3b3",
  accent: "#72d2c8",
  accentInk: "#06211f",
  lamp: "#8cc4ff",
  stop: "#ff8b6b",
};

/** The site's fonts: words in Reddit Sans, values and code in JetBrains Mono. */
export const fonts = {
  text: '"Reddit Sans", system-ui, sans-serif',
  mono: '"JetBrains Mono", ui-monospace, monospace',
};

/** The colour a value is drawn in: grey while unchanged, bright on the step it changes. */
export function valueColour(palette: Palette, changed: boolean): string {
  return changed ? palette.accent : palette.muted;
}

/** The palette the page shows now: night when the page or the system asks for dark. */
export function themePalette(): Palette {
  const asked = globalThis.document?.documentElement?.dataset?.theme;
  if (asked === "dark" || asked === "light") {
    return asked === "dark" ? night : day;
  }
  return globalThis.matchMedia?.("(prefers-color-scheme: dark)").matches ? night : day;
}
