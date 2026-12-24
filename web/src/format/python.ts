import { angleFraction, type Circuit, type Operation } from "../model/circuit.ts";
import type { Sampling } from "../sim/simulate.ts";

/** Writes a Python script that rebuilds, runs and samples the circuit with KetForge. */
export function pythonCode(circuit: Circuit, { shots, seed }: Sampling): string {
  const calls = circuit.operations.map((operation) => `circuit.${pythonCall(operation)}`);
  const usesPi = circuit.operations.some(
    (operation) => operation.name !== "swap" && pythonAngle(operation.angle ?? 0) !== "0",
  );
  return [
    ...(usesPi ? ["from math import pi", ""] : []),
    "from ketforge import Circuit",
    "",
    `circuit = Circuit(${circuit.nQubits})`,
    ...calls,
    "",
    "print(circuit)",
    "state = circuit.run()",
    `counts = state.sample(${shots}, seed=${seed})`,
    "print(counts)",
    "",
  ].join("\n");
}

/** Writes the method call that adds an operation: `cx(0, 1)`. */
export function pythonCall(operation: Operation): string {
  if (operation.name === "swap") return `swap(${operation.targets.join(", ")})`;

  const { name, target, controls, angle } = operation;
  const angles = angle === undefined ? [] : [pythonAngle(angle)];
  const controlled = (method: string) =>
    `${method}(${[...controls, target, ...angles].join(", ")})`;
  switch (`${name} ${controls.length}`) {
    case "x 1":
      return controlled("cx");
    case "z 1":
      return controlled("cz");
    case "phase 1":
      return controlled("cp");
    case "x 2":
      return controlled("ccx");
    default: {
      const keyword = controls.length === 0 ? [] : [`controls=[${controls.join(", ")}]`];
      return `${name}(${[target, ...angles, ...keyword].join(", ")})`;
    }
  }
}

function pythonAngle(angle: number): string {
  const fraction = angleFraction(angle);
  if (!fraction) return `${angle} * pi`;
  const { numerator, denominator } = fraction;
  if (numerator === 0) return "0";
  const over = denominator === 1 ? "" : ` / ${denominator}`;
  switch (numerator) {
    case 1:
      return `pi${over}`;
    case -1:
      return `-pi${over}`;
    default:
      return `${numerator} * pi${over}`;
  }
}
