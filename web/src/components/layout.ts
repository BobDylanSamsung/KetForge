/** Positions shared by the circuit and the views aligned beneath it, in pixels. */

export const COLUMN_WIDTH = 76;
const WIRE_SPACING = 58;
const TOP = 16;
/** By qubit count: more basis states need closer rows. */
const ROW_HEIGHTS = [56, 50, 38, 30, 23];
const MAX_DISC_RADIUS = 18;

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

function rowHeight(nQubits: number): number {
  return ROW_HEIGHTS[nQubits - 1] ?? 23;
}

export function rowY(state: number, nQubits: number): number {
  return TOP + rowHeight(nQubits) * (state + 0.5);
}

export function evolutionHeight(nQubits: number): number {
  return 2 * TOP + rowHeight(nQubits) * 2 ** nQubits;
}

/** The radius of a disc for an amplitude of size 1. */
export function discRadius(nQubits: number): number {
  return Math.min(MAX_DISC_RADIUS, rowHeight(nQubits) / 2 - 2);
}

export function nearestRow(y: number, nQubits: number): number {
  return clamp(Math.floor((y - TOP) / rowHeight(nQubits)), 2 ** nQubits - 1);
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
