import { expect, test } from "vitest";
import { layoutEvolution } from "../src/components/evolutionLayout.ts";
import { gapX, rowY } from "../src/components/layout.ts";
import type { Operation } from "../src/model/circuit.ts";
import { simulate } from "../src/sim/simulate.ts";
import "./load-core.ts";

const layoutOf = (...operations: Operation[]) =>
  layoutEvolution(simulate({ nQubits: 1, operations }, { shots: 1, seed: 0 }), 1);

const x: Operation = { name: "x", target: 0, controls: [] };
const h: Operation = { name: "h", target: 0, controls: [] };
const s: Operation = { name: "s", target: 0, controls: [] };

test("a disc shows the size and phase of an amplitude, in the gap after its gate", () => {
  const { discs } = layoutOf(x, h, s);

  const full = discs.find((disc) => disc.step === 0);
  const final = discs.filter((disc) => disc.step === 3);
  const radius = expect.closeTo((full?.radius ?? 0) * Math.SQRT1_2);
  expect(final).toEqual([
    { step: 3, state: 0, x: gapX(3), y: rowY(0, 1), radius, phase: expect.closeTo(0) },
    { step: 3, state: 1, x: gapX(3), y: rowY(1, 1), radius, phase: expect.closeTo(-Math.PI / 2) },
  ]);
});

test("amplitudes that cancel arrive as equally wide ribbons of opposite phase", () => {
  const { ribbons } = layoutOf(x, h, h);

  const cancelling = ribbons.filter(({ step, to }) => step === 2 && to === 0);

  expect(cancelling.map(({ from }) => from)).toEqual([0, 1]);
  expect(cancelling.map(({ phase }) => Math.abs(phase))).toEqual([
    expect.closeTo(0),
    expect.closeTo(Math.PI),
  ]);
  expect(cancelling[0]?.width).toBeCloseTo(cancelling[1]?.width ?? 0);
});

test("rounding-sized flows and amplitudes are not drawn", () => {
  const { discs, ribbons } = layoutOf({ name: "rx", target: 0, controls: [], angle: 1 });

  expect(ribbons).toHaveLength(1);
  expect(discs.filter((disc) => disc.step === 1)).toHaveLength(1);
});
