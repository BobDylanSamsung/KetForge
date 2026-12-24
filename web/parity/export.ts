/** Prints each circuit's generated Python and simulated results as JSON, for test_parity.py. */

import { examples } from "../src/examples.ts";
import { pythonCode } from "../src/format/python.ts";
import type { Circuit } from "../src/model/circuit.ts";
import { simulate } from "../src/sim/simulate.ts";
import "../tests/load-core.ts";

const everyGate: Circuit = {
  nQubits: 4,
  operations: [
    { name: "h", target: 0, controls: [] },
    { name: "ry", target: 1, controls: [], angle: 0.123 },
    { name: "rx", target: 2, controls: [0], angle: -7 / 12 },
    { name: "y", target: 3, controls: [1, 2] },
    { name: "s", target: 0, controls: [] },
    { name: "t", target: 1, controls: [3] },
    { name: "rz", target: 2, controls: [], angle: 1 / 3 },
    { name: "phase", target: 3, controls: [], angle: -1 },
    { name: "phase", target: 0, controls: [2], angle: 1e-7 },
    { name: "z", target: 1, controls: [0] },
    { name: "x", target: 3, controls: [0, 1] },
    { name: "h", target: 2, controls: [] },
    { name: "swap", targets: [3, 1] },
  ],
};

// The largest seed the page accepts.
const sampling = { shots: 10_000, seed: Number.MAX_SAFE_INTEGER };

const cases = Object.entries({ ...examples, everyGate }).map(([name, circuit]) => {
  const { steps, counts } = simulate(circuit, sampling);
  return {
    name,
    code: pythonCode(circuit, sampling),
    steps: steps.map(({ amplitudes }) => [...amplitudes]),
    counts: [...counts],
  };
});
console.log(JSON.stringify(cases));
