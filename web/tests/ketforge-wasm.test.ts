import { readFileSync } from "node:fs";
import { beforeAll, expect, test } from "vitest";
import { Circuit, initSync } from "../src/wasm/ketforge_wasm.js";

const NONE = Uint32Array.of();

beforeAll(() => {
  const path = new URL("../src/wasm/ketforge_wasm_bg.wasm", import.meta.url);
  initSync({ module: readFileSync(path) });
});

function expectClose(actual: Float64Array, expected: number[]) {
  expect(actual).toHaveLength(expected.length);
  for (const [i, value] of expected.entries()) {
    expect(actual[i]).toBeCloseTo(value, 12);
  }
}

test("a Bell circuit with a phase gives amplitudes as real and imaginary pairs", () => {
  const circuit = new Circuit(2);
  circuit.gate("h", 0, NONE);
  circuit.gate("s", 0, NONE);
  circuit.gate("x", 1, Uint32Array.of(0));

  const amplitudes = circuit.runSteps().amplitudes(3);

  expectClose(amplitudes, [Math.SQRT1_2, 0, 0, 0, 0, 0, 0, Math.SQRT1_2]);
});

test("bloch vectors are listed qubit by qubit for the requested step", () => {
  const circuit = new Circuit(2);
  circuit.gate("h", 0, NONE);
  circuit.gate("x", 1, NONE);

  const bloch = circuit.runSteps().bloch(1);

  expectClose(bloch, [1, 0, 0, 0, 0, 1]);
});

test("amplitude flows of a step start from the state before that operation", () => {
  const circuit = new Circuit(2);
  circuit.gate("x", 0, NONE);
  circuit.swap(0, 1);

  const flows = circuit.runSteps().amplitudeFlows(1);

  const [from, to, re, im] = [1, 2, 1, 0];
  expectClose(flows, [from, to, re, im]);
});

test.each([
  {
    mistake: "a qubit the core rejects",
    call: () => new Circuit(2).gate("h", 2, NONE),
    message: "qubit 2 is out of range for 2 qubits",
  },
  {
    mistake: "an unknown gate",
    call: () => new Circuit(1).gate("sqrtx", 0, NONE),
    message: "unknown gate 'sqrtx'",
  },
  {
    mistake: "a rotation without an angle",
    call: () => new Circuit(1).gate("rx", 0, NONE),
    message: "gate 'rx' needs an angle",
  },
  {
    mistake: "a step past the end",
    call: () => new Circuit(1).runSteps().amplitudeFlows(0),
    message: "step 0 is out of range",
  },
])("$mistake throws an Error with a readable message", ({ call, message }) => {
  expect(call).toThrow(new Error(message));
});
