/** The colour that stands for a phase; opposite phases have opposite hues. */
export function phaseColour(phase: number, dark: boolean): string {
  const hue = (264 + (phase * 180) / Math.PI + 360) % 360;
  return dark ? `oklch(0.74 0.15 ${hue})` : `oklch(0.58 0.19 ${hue})`;
}
