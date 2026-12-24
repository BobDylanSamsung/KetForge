import { angleInRadians, type Circuit } from "../model/circuit.ts";
import { Circuit as CoreCircuit, type Run } from "../wasm/ketforge_wasm.js";

export interface Sampling {
  shots: number;
  seed: number;
}

export interface Step {
  /** `[re, im]` for each basis state, flattened. */
  amplitudes: Float64Array;
  /** `[x, y, z]` for each qubit, flattened. */
  bloch: Float64Array;
}

export interface Simulation {
  /** The state before the first operation and after each one. */
  steps: Step[];
  /** For each operation, `[from, to, re, im]` for each flow, flattened. */
  flows: Float64Array[];
  /** Samples of the final state, by basis state. */
  counts: Uint32Array;
}

/** Runs the circuit in the core and copies out everything the page shows. */
export function simulate(circuit: Circuit, sampling: Sampling): Simulation {
  const run = runCore(circuit);
  // WebAssembly memory is not garbage-collected.
  try {
    return {
      steps: Array.from({ length: circuit.operations.length + 1 }, (_, step) => ({
        amplitudes: run.amplitudes(step),
        bloch: run.bloch(step),
      })),
      flows: circuit.operations.map((_, step) => run.amplitudeFlows(step)),
      counts: run.sample(sampling.shots, BigInt(sampling.seed)),
    };
  } finally {
    run.free();
  }
}

function runCore({ nQubits, operations }: Circuit): Run {
  const core = new CoreCircuit(nQubits);
  try {
    for (const operation of operations) {
      if (operation.name === "swap") {
        core.swap(...operation.targets);
      } else {
        const { name, target, controls, angle } = operation;
        const theta = angle === undefined ? undefined : angleInRadians(angle);
        core.gate(name, target, Uint32Array.from(controls), theta);
      }
    }
    return core.runSteps();
  } finally {
    core.free();
  }
}
