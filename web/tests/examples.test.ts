import { expect, test } from "vitest";
import { examples } from "../src/examples.ts";
import { simulate } from "../src/sim/simulate.ts";
import "./load-core.ts";

function finalAmplitudes(name: keyof typeof examples): Float64Array {
  const { steps } = simulate(examples[name], { shots: 1, seed: 0 });
  return steps[steps.length - 1]?.amplitudes ?? new Float64Array();
}

/** The basis states tied for the highest probability, as bit strings. */
function likeliest(amplitudes: Float64Array): string[] {
  const probabilities = Array.from(
    { length: amplitudes.length / 2 },
    (_, i) => (amplitudes[2 * i] ?? 0) ** 2 + (amplitudes[2 * i + 1] ?? 0) ** 2,
  );
  const highest = Math.max(...probabilities);
  const width = Math.log2(probabilities.length);
  return probabilities.flatMap((p, i) =>
    p > highest - 1e-9 ? [i.toString(2).padStart(width, "0")] : [],
  );
}

test.each([
  { name: "bell", outcomes: ["00", "11"] },
  { name: "ghz", outcomes: ["000", "111"] },
  { name: "grover", outcomes: ["11"] },
  { name: "interference", outcomes: ["1"] },
  // Every assignment that cuts two of the triangle's edges.
  { name: "maxCut", outcomes: ["001", "010", "011", "100", "101", "110"] },
] as const)("the $name example most often measures $outcomes", ({ name, outcomes }) => {
  expect(likeliest(finalAmplitudes(name))).toEqual(outcomes);
});

test("the fourier example turns |101⟩ into evenly spaced phases", () => {
  const amplitudes = finalAmplitudes("fourier");

  for (let k = 0; k < 8; k++) {
    const phase = (2 * Math.PI * 5 * k) / 8;
    expect(amplitudes[2 * k]).toBeCloseTo(Math.cos(phase) / Math.sqrt(8), 12);
    expect(amplitudes[2 * k + 1]).toBeCloseTo(Math.sin(phase) / Math.sqrt(8), 12);
  }
});
