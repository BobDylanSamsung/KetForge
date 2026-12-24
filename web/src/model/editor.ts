import {
  type Circuit,
  type GateName,
  MAX_OPERATIONS,
  MAX_QUBITS,
  type Operation,
  qubitsOf,
} from "./circuit.ts";

const MAX_UNDO = 200;
/** In units of π. */
export const MAX_ANGLE = 4;
const DEFAULT_ANGLE = 0.5;
const ROTATIONS: readonly Tool[] = ["phase", "rx", "ry", "rz"];

/** What the palette places; a CX becomes an X with one control. */
export type Tool = GateName | "cx" | "swap";

type CircuitEdit =
  | { type: "place"; tool: Tool; at: number; qubit: number }
  /**
   * `to` is the operation's position after the move. The part of it on qubit `grabbed`, by default
   * its (first) target, moves to `qubit`.
   */
  | { type: "move"; from: number; to: number; qubit: number; grabbed?: number }
  | { type: "toggleControl"; at: number; qubit: number }
  | { type: "setSwapPartner"; at: number; qubit: number }
  | { type: "setAngle"; at: number; angle: number }
  | { type: "delete"; at: number }
  | { type: "setQubitCount"; nQubits: number }
  | { type: "clear" }
  | { type: "load"; circuit: Circuit };

export type Edit = CircuitEdit | { type: "endAngleDrag" } | { type: "undo" } | { type: "redo" };

export interface Editor {
  circuit: Circuit;
  past: Circuit[];
  future: Circuit[];
  /** While true, angle changes join the current undo entry. */
  draggingAngle: boolean;
}

export function newEditor(circuit: Circuit): Editor {
  return { circuit, past: [], future: [], draggingAngle: false };
}

/** Applies an edit, returning the same editor if the edit is invalid or changes nothing. */
export function edit(editor: Editor, change: Edit): Editor {
  const { circuit, past, future, draggingAngle } = editor;
  switch (change.type) {
    case "undo": {
      const previous = past.at(-1);
      if (!previous) return editor;
      return {
        circuit: previous,
        past: past.slice(0, -1),
        future: [...future, circuit],
        draggingAngle: false,
      };
    }
    case "redo": {
      const next = future.at(-1);
      if (!next) return editor;
      return {
        circuit: next,
        past: [...past, circuit],
        future: future.slice(0, -1),
        draggingAngle: false,
      };
    }
    case "endAngleDrag":
      return draggingAngle ? { ...editor, draggingAngle: false } : editor;
    default: {
      const next = editCircuit(circuit, change);
      if (!next) return editor;
      const isAngle = change.type === "setAngle";
      return {
        circuit: next,
        past: isAngle && draggingAngle ? past : [...past, circuit].slice(-MAX_UNDO),
        future: [],
        draggingAngle: isAngle,
      };
    }
  }
}

/** Returns the edited circuit, or `undefined` if the edit is invalid or changes nothing. */
function editCircuit(circuit: Circuit, change: CircuitEdit): Circuit | undefined {
  const { nQubits, operations } = circuit;
  const isQubit = (qubit: number) => isIndex(qubit, nQubits);

  switch (change.type) {
    case "place": {
      const { tool, at, qubit } = change;
      if (operations.length >= MAX_OPERATIONS) return undefined;
      if (!isIndex(at, operations.length + 1) || !isQubit(qubit)) return undefined;
      if (nQubits < 2 && (tool === "cx" || tool === "swap")) return undefined;
      return { nQubits, operations: operations.toSpliced(at, 0, create(tool, qubit, nQubits)) };
    }
    case "move": {
      const { from, to, qubit } = change;
      const operation = operations[from];
      if (!operation || !isIndex(to, operations.length) || !isQubit(qubit)) return undefined;
      const grabbed = change.grabbed ?? firstTarget(operation);
      if (!qubitsOf(operation).includes(grabbed)) return undefined;
      if (from === to && grabbed === qubit) return undefined;
      const moved = moveQubit(operation, grabbed, qubit);
      return { nQubits, operations: operations.toSpliced(from, 1).toSpliced(to, 0, moved) };
    }
    case "toggleControl": {
      const { at, qubit } = change;
      const gate = operations[at];
      if (!gate || gate.name === "swap" || !isQubit(qubit) || qubit === gate.target) {
        return undefined;
      }
      const controls = gate.controls.includes(qubit)
        ? gate.controls.filter((control) => control !== qubit)
        : [...gate.controls, qubit];
      return { nQubits, operations: operations.with(at, { ...gate, controls }) };
    }
    case "setSwapPartner": {
      const { at, qubit } = change;
      const swap = operations[at];
      if (swap?.name !== "swap" || !isQubit(qubit) || swap.targets.includes(qubit)) {
        return undefined;
      }
      const targets: [number, number] = [swap.targets[0], qubit];
      return { nQubits, operations: operations.with(at, { ...swap, targets }) };
    }
    case "setAngle": {
      const { at, angle } = change;
      const gate = operations[at];
      if (!gate || gate.name === "swap" || gate.angle === undefined || gate.angle === angle) {
        return undefined;
      }
      if (!Number.isFinite(angle) || Math.abs(angle) > MAX_ANGLE) return undefined;
      return { nQubits, operations: operations.with(at, { ...gate, angle }) };
    }
    case "delete":
      if (!isIndex(change.at, operations.length)) return undefined;
      return { nQubits, operations: operations.toSpliced(change.at, 1) };
    case "setQubitCount": {
      const count = change.nQubits;
      if (count === nQubits || !isIndex(count - 1, MAX_QUBITS)) return undefined;
      const fits = (operation: Operation) => qubitsOf(operation).every((q) => q < count);
      return { nQubits: count, operations: operations.filter(fits) };
    }
    case "clear":
      return operations.length === 0 ? undefined : { nQubits, operations: [] };
    case "load":
      return change.circuit;
  }
}

function isIndex(value: number, length: number): boolean {
  return Number.isInteger(value) && value >= 0 && value < length;
}

function create(tool: Tool, qubit: number, nQubits: number): Operation {
  const neighbour = qubit + 1 < nQubits ? qubit + 1 : qubit - 1;
  switch (tool) {
    case "cx":
      return { name: "x", target: qubit, controls: [neighbour] };
    case "swap":
      return { name: "swap", targets: [qubit, neighbour] };
    default: {
      const gate = { name: tool, target: qubit, controls: [] };
      return ROTATIONS.includes(tool) ? { ...gate, angle: DEFAULT_ANGLE } : gate;
    }
  }
}

function firstTarget(operation: Operation): number {
  return operation.name === "swap" ? operation.targets[0] : operation.target;
}

/** Moves the part of an operation on qubit `from` to `to`, trading places with any part there. */
function moveQubit(operation: Operation, from: number, to: number): Operation {
  const move = (qubit: number) => (qubit === from ? to : qubit === to ? from : qubit);
  if (operation.name === "swap") {
    const [a, b] = operation.targets;
    return { ...operation, targets: [move(a), move(b)] };
  }
  const { target, controls } = operation;
  return { ...operation, target: move(target), controls: controls.map(move) };
}
