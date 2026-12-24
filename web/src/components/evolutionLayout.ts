import type { Simulation } from "../sim/simulate.ts";
import { discRadius, gapX, rowY } from "./layout.ts";

/** Smaller amplitudes are rounding error. */
const VISIBLE = 1e-6;
const RIBBON_WIDTH = 7;

export interface Disc {
  step: number;
  state: number;
  x: number;
  y: number;
  radius: number;
  phase: number;
}

/** The amplitude that the operation after `step` carries from one basis state to another. */
export interface Ribbon {
  step: number;
  from: number;
  to: number;
  startX: number;
  startY: number;
  endX: number;
  endY: number;
  width: number;
  phase: number;
}

export interface EvolutionLayout {
  discs: Disc[];
  ribbons: Ribbon[];
}

/** Places a disc for each amplitude and a ribbon for each flow, leaving out those too small to see. */
export function layoutEvolution({ steps, flows }: Simulation, nQubits: number): EvolutionLayout {
  const fullRadius = discRadius(nQubits);
  const discs = steps.flatMap(({ amplitudes }, step) =>
    groups(amplitudes, 2).flatMap(([re = 0, im = 0], state): Disc[] => {
      const size = Math.hypot(re, im);
      if (size < VISIBLE) return [];
      return [
        {
          step,
          state,
          x: gapX(step),
          y: rowY(state, nQubits),
          radius: fullRadius * size,
          phase: Math.atan2(im, re),
        },
      ];
    }),
  );
  const ribbons = flows.flatMap((flow, step) =>
    groups(flow, 4).flatMap(([from = 0, to = 0, re = 0, im = 0]): Ribbon[] => {
      const size = Math.hypot(re, im);
      if (size < VISIBLE) return [];
      return [
        {
          step,
          from,
          to,
          startX: gapX(step),
          startY: rowY(from, nQubits),
          endX: gapX(step + 1),
          endY: rowY(to, nQubits),
          width: RIBBON_WIDTH * size,
          phase: Math.atan2(im, re),
        },
      ];
    }),
  );
  return { discs, ribbons };
}

function groups(values: Float64Array, size: number): Float64Array[] {
  return Array.from({ length: values.length / size }, (_, i) =>
    values.subarray(i * size, (i + 1) * size),
  );
}
