import { expect, test } from "vitest";
import { factoredForm, formatAngle, formatKet } from "../src/format/format.ts";
import { pythonCode } from "../src/format/python.ts";
import type { Circuit, Operation } from "../src/model/circuit.ts";

test.each([
  { angle: 0, text: "0" },
  { angle: -1 / 4, text: "-π/4" },
  { angle: 5 / 12, text: "5π/12" },
  { angle: 0.195, text: "0.613" },
])("an angle of $angle half-turns is written $text", ({ angle, text }) => {
  expect(formatAngle(angle)).toBe(text);
});

test.each([
  {
    amplitudes: [0.5, 0, 0, 0.5, -Math.sqrt(3) / 2, 0, 0, -Math.SQRT1_2],
    text: "1/2|00⟩ + i/2|01⟩ - √3/2|10⟩ - i/√2|11⟩",
  },
  { amplitudes: [0.3, 0.4, 0, 0], text: "(0.3+0.4i)|0⟩" },
  { amplitudes: [-1, 0, 1e-12, 0], text: "-|0⟩" },
])("a state is written $text", ({ amplitudes, text }) => {
  expect(formatKet(Float64Array.from(amplitudes))).toBe(text);
});

test.each<{ operation: Operation; text: string }>([
  {
    operation: { name: "rx", target: 1, controls: [], angle: 0.5 },
    text: "I ⊗ Rx(π/2) ⊗ I",
  },
  {
    operation: { name: "x", target: 0, controls: [2] },
    text: "|0⟩⟨0| ⊗ I ⊗ I + |1⟩⟨1| ⊗ I ⊗ X",
  },
  {
    operation: { name: "x", target: 1, controls: [0, 2] },
    text: "I ⊗ I ⊗ I − |1⟩⟨1| ⊗ I ⊗ |1⟩⟨1| + |1⟩⟨1| ⊗ X ⊗ |1⟩⟨1|",
  },
  {
    operation: { name: "swap", targets: [0, 2] },
    text: "|0⟩⟨0| ⊗ I ⊗ |0⟩⟨0| + |1⟩⟨1| ⊗ I ⊗ |1⟩⟨1| + |0⟩⟨1| ⊗ I ⊗ |1⟩⟨0| + |1⟩⟨0| ⊗ I ⊗ |0⟩⟨1|",
  },
])("an operator is written $text", ({ operation, text }) => {
  expect(factoredForm(operation, 3)).toBe(text);
});

test("generated Python uses named methods and fractions of pi", () => {
  const circuit: Circuit = {
    nQubits: 3,
    operations: [
      { name: "h", target: 0, controls: [] },
      { name: "x", target: 1, controls: [0] },
      { name: "rx", target: 2, controls: [], angle: 0.75 },
      { name: "y", target: 2, controls: [0, 1] },
    ],
  };

  const code = pythonCode(circuit, { shots: 1000, seed: 7 });

  expect(code).toBe(`from math import pi

from ketforge import Circuit

circuit = Circuit(3)
circuit.h(0)
circuit.cx(0, 1)
circuit.rx(2, 3 * pi / 4)
circuit.y(2, controls=[0, 1])

print(circuit)
state = circuit.run()
counts = state.sample(1000, seed=7)
print(counts)
`);
});
