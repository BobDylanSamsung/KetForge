/** Positions shared by the circuit and the views aligned beneath it, in pixels. */

export const COLUMN_WIDTH = 76;
const WIRE_SPACING = 58;
const TOP = 16;

/** The centre of the gap before the operation at `index`; the last gap follows them all. */
export function gapX(index: number): number {
  return COLUMN_WIDTH / 2 + index * COLUMN_WIDTH;
}

export function gateX(index: number): number {
  return (index + 1) * COLUMN_WIDTH;
}

export function wireY(qubit: number): number {
  return TOP + WIRE_SPACING / 2 + qubit * WIRE_SPACING;
}

export function circuitWidth(operationCount: number): number {
  return (operationCount + 2) * COLUMN_WIDTH;
}

export function circuitHeight(nQubits: number): number {
  return 2 * TOP + nQubits * WIRE_SPACING;
}

export function nearestGap(x: number, operationCount: number): number {
  return clamp(Math.round(x / COLUMN_WIDTH - 0.5), operationCount);
}

export function nearestGate(x: number, operationCount: number): number {
  return clamp(Math.round(x / COLUMN_WIDTH) - 1, operationCount - 1);
}

export function nearestWire(y: number, nQubits: number): number {
  return clamp(Math.floor((y - TOP) / WIRE_SPACING), nQubits - 1);
}

function clamp(value: number, max: number): number {
  return Math.max(0, Math.min(value, max));
}
