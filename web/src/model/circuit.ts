export const MAX_QUBITS = 5;
export const MAX_OPERATIONS = 48;

export type GateName = "h" | "x" | "y" | "z" | "s" | "t" | "phase" | "rx" | "ry" | "rz";

export interface Gate {
  name: GateName;
  target: number;
  controls: number[];
  /** In units of π, which keeps fractions such as π/12 exact enough to recognise. */
  angle?: number;
}

export interface Swap {
  name: "swap";
  targets: [number, number];
}

export type Operation = Gate | Swap;

export interface Circuit {
  nQubits: number;
  operations: Operation[];
}

/** Every qubit an operation uses, its targets first. */
export function qubitsOf(operation: Operation): number[] {
  return operation.name === "swap" ? operation.targets : [operation.target, ...operation.controls];
}

const ANGLE_STEPS = 12;
const TOLERANCE = 1e-9;

/** Writes an angle in units of π as a reduced fraction, or `undefined` if not a multiple of 1/12. */
export function angleFraction(
  angle: number,
): { numerator: number; denominator: number } | undefined {
  const steps = Math.round(angle * ANGLE_STEPS);
  if (Math.abs(angle * ANGLE_STEPS - steps) >= TOLERANCE) return undefined;
  if (steps === 0) return { numerator: 0, denominator: 1 };
  const divisor = gcd(Math.abs(steps), ANGLE_STEPS);
  return { numerator: steps / divisor, denominator: ANGLE_STEPS / divisor };
}

/** Converts to radians in the order the generated Python does, so both get the same double. */
export function angleInRadians(angle: number): number {
  const fraction = angleFraction(angle);
  return fraction ? (fraction.numerator * Math.PI) / fraction.denominator : angle * Math.PI;
}

function gcd(a: number, b: number): number {
  return b === 0 ? a : gcd(b, a % b);
}
