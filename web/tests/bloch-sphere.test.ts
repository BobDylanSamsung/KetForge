import { expect, test } from "vitest";
import { arrowTip } from "../src/components/blochSphere.ts";

test.each([
  { state: "|0⟩", vector: [0, 0, 1], direction: "up", right: 0, down: -1 },
  { state: "|+i⟩", vector: [0, 1, 0], direction: "right", right: 1, down: 0 },
  { state: "|+⟩", vector: [1, 0, 0], direction: "towards the viewer", right: -1, down: 1 },
] as const)("the arrow for $state points $direction", ({ vector, right, down }) => {
  const tip = arrowTip(vector);

  expect([Math.sign(tip.right), Math.sign(tip.down)]).toEqual([right, down]);
});
