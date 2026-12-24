import { angleFraction, angleInRadians, type GateName, type Operation } from "../model/circuit.ts";

const TOLERANCE = 1e-9;
const DECIMALS = 3;
/** Each value with its text as a real and as an imaginary number. */
const EXACT_VALUES: readonly [number, string, string][] = [
  [1, "1", "i"],
  [Math.SQRT1_2, "1/√2", "i/√2"],
  [0.5, "1/2", "i/2"],
  [Math.sqrt(3) / 2, "√3/2", "√3i/2"],
];
const GATE_LABELS: Record<GateName, string> = {
  h: "H",
  x: "X",
  y: "Y",
  z: "Z",
  s: "S",
  t: "T",
  phase: "P",
  rx: "Rx",
  ry: "Ry",
  rz: "Rz",
};

/** Writes an angle in units of π, showing multiples of π/12 exactly and others in radians. */
export function formatAngle(angle: number): string {
  const fraction = angleFraction(angle);
  if (!fraction) return formatNumber(angleInRadians(angle));
  const { numerator, denominator } = fraction;
  if (numerator === 0) return "0";
  const size = Math.abs(numerator);
  const sign = numerator < 0 ? "-" : "";
  return `${sign}${size === 1 ? "" : size}π${denominator === 1 ? "" : `/${denominator}`}`;
}

/** Names a gate, with its angle if it has one: `H`, `Rx(π/2)`. */
export function gateLabel(name: GateName, angle?: number): string {
  return GATE_LABELS[name] + (angle === undefined ? "" : `(${formatAngle(angle)})`);
}

/** Describes an operation in words: `X on q1, controlled by q0`. */
export function describeOperation(operation: Operation): string {
  const list = (qubits: number[]) => qubits.map((qubit) => `q${qubit}`).join(" and ");
  if (operation.name === "swap") return `Swap ${list(operation.targets)}`;
  const { name, target, controls, angle } = operation;
  const condition = controls.length === 0 ? "" : `, controlled by ${list(controls)}`;
  return `${gateLabel(name, angle)} on q${target}${condition}`;
}

/** Writes flattened amplitudes as a sum of kets with qubit 0 rightmost: `1/√2|00⟩ + 1/√2|11⟩`. */
export function formatKet(amplitudes: Float64Array): string {
  const length = amplitudes.length / 2;
  const width = Math.log2(length);
  let text = "";
  for (let index = 0; index < length; index++) {
    const re = amplitudes[2 * index] ?? 0;
    const im = amplitudes[2 * index + 1] ?? 0;
    if (Math.hypot(re, im) < TOLERANCE) continue;
    const isComplex = Math.abs(re) >= TOLERANCE && Math.abs(im) >= TOLERANCE;
    const amplitude = formatAmplitude(re, im);
    const coefficient = isComplex ? `(${amplitude})` : amplitude;
    const negative = coefficient.startsWith("-");
    const size = negative ? coefficient.slice(1) : coefficient;
    const ket = `${size === "1" ? "" : size}${formatBasisState(index, width)}`;
    if (text === "") text = negative ? `-${ket}` : ket;
    else text += negative ? ` - ${ket}` : ` + ${ket}`;
  }
  return text;
}

/** Writes the operator on all qubits as a tensor product, the highest qubit leftmost. */
export function factoredForm(operation: Operation, nQubits: number): string {
  const product = (factors: Map<number, string>) =>
    Array.from({ length: nQubits }, (_, i) => factors.get(nQubits - 1 - i) ?? "I").join(" ⊗ ");

  if (operation.name === "swap") {
    const [a, b] = operation.targets;
    const [low, high] = [Math.min(a, b), Math.max(a, b)];
    return [
      ["|0⟩⟨0|", "|0⟩⟨0|"],
      ["|1⟩⟨1|", "|1⟩⟨1|"],
      ["|0⟩⟨1|", "|1⟩⟨0|"],
      ["|1⟩⟨0|", "|0⟩⟨1|"],
    ]
      .map(([onHigh = "", onLow = ""]) =>
        product(
          new Map([
            [high, onHigh],
            [low, onLow],
          ]),
        ),
      )
      .join(" + ");
  }

  const { name, target, controls, angle } = operation;
  const onControls = (projector: string) =>
    controls.map((control): [number, string] => [control, projector]);
  const withGate = product(new Map([...onControls("|1⟩⟨1|"), [target, gateLabel(name, angle)]]));
  switch (controls.length) {
    case 0:
      return withGate;
    case 1:
      return `${product(new Map(onControls("|0⟩⟨0|")))} + ${withGate}`;
    default:
      return `${product(new Map())} − ${product(new Map(onControls("|1⟩⟨1|")))} + ${withGate}`;
  }
}

/** Writes a complex number: `1/√2`, `-i/2`, `0.3+0.4i`. */
export function formatAmplitude(re: number, im: number): string {
  if (Math.abs(im) < TOLERANCE) return formatPart(re, false);
  if (Math.abs(re) < TOLERANCE) return formatPart(im, true);
  const imaginary = formatPart(im, true);
  return `${formatPart(re, false)}${imaginary.startsWith("-") ? "" : "+"}${imaginary}`;
}

/** Writes a basis state with qubit 0 rightmost: `|01⟩`. */
export function formatBasisState(state: number, nQubits: number): string {
  return `|${state.toString(2).padStart(nQubits, "0")}⟩`;
}

function formatPart(value: number, imaginary: boolean): string {
  const exact = EXACT_VALUES.find(([size]) => Math.abs(Math.abs(value) - size) < TOLERANCE);
  if (!exact) return formatNumber(value) + (imaginary ? "i" : "");
  return (value < 0 ? "-" : "") + (imaginary ? exact[2] : exact[1]);
}

/** Writes a number with up to three decimals: `0.707`, `1`. */
export function formatNumber(value: number): string {
  return String(Number(value.toFixed(DECIMALS)));
}

export function formatProbability(probability: number): string {
  return `${(100 * probability).toFixed(1)}%`;
}
