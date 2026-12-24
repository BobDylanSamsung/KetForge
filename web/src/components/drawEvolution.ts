import type { Disc, EvolutionLayout, Ribbon } from "./evolutionLayout.ts";
import { discRadius, gapX, rowY } from "./layout.ts";
import { phaseColour } from "./phase.ts";

const MIN_DISC_RADIUS = 2;
const MIN_RADIUS_WITH_HAND = 4.5;
const FADED = 0.3;

export interface Theme {
  dark: boolean;
  line: string;
  background: string;
}

/** Draws every step, fading what lies after the one being shown. */
export function drawEvolution(
  context: CanvasRenderingContext2D,
  layout: EvolutionLayout,
  view: { nQubits: number; stepCount: number; step: number; theme: Theme },
): void {
  const { nQubits, stepCount, step, theme } = view;
  for (const ribbon of layout.ribbons) {
    context.globalAlpha = 0.6 * (ribbon.step < step ? 1 : FADED);
    drawRibbon(context, ribbon, theme);
  }

  context.fillStyle = theme.line;
  context.globalAlpha = 1;
  for (let column = 0; column < stepCount; column++) {
    for (let state = 0; state < 2 ** nQubits; state++) {
      fillCircle(context, gapX(column), rowY(state, nQubits), 1.8);
    }
  }

  for (const disc of layout.discs) {
    context.globalAlpha = disc.step <= step ? 1 : FADED;
    drawDisc(context, disc, discRadius(nQubits), theme);
  }
  context.globalAlpha = 1;
}

function drawRibbon(context: CanvasRenderingContext2D, ribbon: Ribbon, { dark }: Theme): void {
  const { startX, startY, endX, endY, width, phase } = ribbon;
  const middle = (startX + endX) / 2;
  context.beginPath();
  context.moveTo(startX, startY);
  context.bezierCurveTo(middle, startY, middle, endY, endX, endY);
  context.lineWidth = Math.max(1, width);
  context.strokeStyle = phaseColour(phase, dark);
  context.stroke();
}

function drawDisc(
  context: CanvasRenderingContext2D,
  { x, y, radius, phase }: Disc,
  fullRadius: number,
  theme: Theme,
): void {
  context.fillStyle = theme.background;
  fillCircle(context, x, y, fullRadius);
  context.strokeStyle = theme.line;
  context.lineWidth = 1;
  context.stroke();

  context.fillStyle = phaseColour(phase, theme.dark);
  fillCircle(context, x, y, Math.max(MIN_DISC_RADIUS, radius));
  if (radius < MIN_RADIUS_WITH_HAND) return;
  // Phase turns anticlockwise, but canvas y points down.
  const length = 0.82 * radius;
  context.beginPath();
  context.moveTo(x, y);
  context.lineTo(x + length * Math.cos(phase), y - length * Math.sin(phase));
  context.strokeStyle = theme.background;
  context.lineWidth = 2;
  context.lineCap = "round";
  context.stroke();
  context.lineCap = "butt";
}

function fillCircle(context: CanvasRenderingContext2D, x: number, y: number, radius: number): void {
  context.beginPath();
  context.arc(x, y, radius, 0, 2 * Math.PI);
  context.fill();
}
