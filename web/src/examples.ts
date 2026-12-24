import type { Circuit, Gate, GateName, Operation } from "./model/circuit.ts";

const gate = (name: GateName, target: number, controls: number[] = []): Gate => ({
  name,
  target,
  controls,
});
const rotation = (
  name: GateName,
  target: number,
  angle: number,
  controls: number[] = [],
): Gate => ({
  ...gate(name, target, controls),
  angle,
});
const onEach = (name: GateName, qubits: number[]) => qubits.map((qubit) => gate(name, qubit));

/** The angles that maximise the expected cut for one QAOA layer on a triangle. */
const MAX_CUT_COST = 0.195;
const MAX_CUT_MIXER = 0.805;

const cutEdge = (a: number, b: number): Operation[] => [
  gate("x", b, [a]),
  rotation("rz", b, MAX_CUT_COST),
  gate("x", b, [a]),
];

export const examples = {
  bell: { nQubits: 2, operations: [gate("h", 0), gate("x", 1, [0])] },
  ghz: { nQubits: 3, operations: [gate("h", 0), gate("x", 1, [0]), gate("x", 2, [1])] },
  interference: {
    nQubits: 1,
    operations: [gate("h", 0), rotation("phase", 0, 0.75), gate("h", 0)],
  },
  /** One round of search for |11⟩. */
  grover: {
    nQubits: 2,
    operations: [
      ...onEach("h", [0, 1]),
      gate("z", 1, [0]),
      ...onEach("h", [0, 1]),
      ...onEach("x", [0, 1]),
      gate("z", 1, [0]),
      ...onEach("x", [0, 1]),
      ...onEach("h", [0, 1]),
    ],
  },
  /** The quantum Fourier transform of |101⟩. */
  fourier: {
    nQubits: 3,
    operations: [
      ...onEach("x", [0, 2]),
      gate("h", 2),
      rotation("phase", 2, 1 / 2, [1]),
      rotation("phase", 2, 1 / 4, [0]),
      gate("h", 1),
      rotation("phase", 1, 1 / 2, [0]),
      gate("h", 0),
      { name: "swap", targets: [0, 2] },
    ],
  },
  /** One layer of QAOA for the maximum cut of a triangle. */
  maxCut: {
    nQubits: 3,
    operations: [
      ...onEach("h", [0, 1, 2]),
      ...cutEdge(0, 1),
      ...cutEdge(1, 2),
      ...cutEdge(0, 2),
      ...[0, 1, 2].map((qubit) => rotation("rx", qubit, MAX_CUT_MIXER)),
    ],
  },
} satisfies Record<string, Circuit>;
