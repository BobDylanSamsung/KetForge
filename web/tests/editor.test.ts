import { expect, test } from "vitest";
import type { Gate, Operation } from "../src/model/circuit.ts";
import { type Edit, type Editor, edit, newEditor } from "../src/model/editor.ts";
import { simulate } from "../src/sim/simulate.ts";
import "./load-core.ts";

const h = (target: number): Gate => ({ name: "h", target, controls: [] });
const cx = (control: number, target: number): Gate => ({ name: "x", target, controls: [control] });

function editorWith(nQubits: number, operations: Operation[]): Editor {
  return newEditor({ nQubits, operations });
}

function apply(editor: Editor, ...edits: Edit[]): Editor {
  return edits.reduce(edit, editor);
}

test.each([
  { wire: "the next wire", qubit: 0, control: 1 },
  { wire: "the wire above when dropped on the last", qubit: 1, control: 0 },
])("a new CX takes its control from $wire", ({ qubit, control }) => {
  const editor = editorWith(2, []);

  const { circuit } = edit(editor, { type: "place", tool: "cx", at: 0, qubit });

  expect(circuit.operations).toEqual([cx(control, qubit)]);
});

test("moving a gate to the end of the circuit keeps the order of the others", () => {
  const editor = editorWith(3, [h(0), h(1), h(2)]);

  const { circuit } = edit(editor, { type: "move", from: 0, to: 2, qubit: 0 });

  expect(circuit.operations).toEqual([h(1), h(2), h(0)]);
});

test("moving a target onto one of its controls swaps their roles", () => {
  const editor = editorWith(2, [cx(0, 1)]);

  const { circuit } = edit(editor, { type: "move", from: 0, to: 0, qubit: 0 });

  expect(circuit.operations).toEqual([cx(1, 0)]);
});

test("moving a control leaves the target where it is", () => {
  const editor = editorWith(3, [cx(0, 1)]);

  const { circuit } = edit(editor, { type: "move", from: 0, to: 0, qubit: 2, grabbed: 0 });

  expect(circuit.operations).toEqual([cx(2, 1)]);
});

test("removing a qubit removes every operation that uses it", () => {
  const editor = editorWith(3, [h(0), h(2), cx(2, 0), { name: "swap", targets: [0, 2] }]);

  const { circuit } = edit(editor, { type: "setQubitCount", nQubits: 2 });

  expect(circuit).toEqual({ nQubits: 2, operations: [h(0)] });
});

test.each<{ mistake: string; editor: Editor; change: Edit }>([
  {
    mistake: "adding a 49th gate",
    editor: editorWith(1, Array(48).fill(h(0))),
    change: { type: "place", tool: "h", at: 0, qubit: 0 },
  },
  {
    mistake: "adding a sixth qubit",
    editor: editorWith(5, []),
    change: { type: "setQubitCount", nQubits: 6 },
  },
  {
    mistake: "placing a CX on a single qubit",
    editor: editorWith(1, []),
    change: { type: "place", tool: "cx", at: 0, qubit: 0 },
  },
])("$mistake changes nothing and adds no undo entry", ({ editor, change }) => {
  expect(edit(editor, change)).toBe(editor);
});

test("undo and redo step through the circuits that were edited", () => {
  const editor = apply(
    editorWith(1, []),
    { type: "place", tool: "h", at: 0, qubit: 0 },
    { type: "clear" },
  );

  const undone = edit(editor, { type: "undo" });
  const redone = edit(undone, { type: "redo" });

  expect(undone.circuit.operations).toEqual([h(0)]);
  expect(redone.circuit.operations).toEqual([]);
});

test("a new edit after undo discards the undone circuits", () => {
  const editor = apply(
    editorWith(1, [h(0)]),
    { type: "clear" },
    { type: "undo" },
    { type: "place", tool: "x", at: 1, qubit: 0 },
  );

  expect(edit(editor, { type: "redo" })).toBe(editor);
});

test("each angle drag is one undo entry", () => {
  const editor = apply(
    editorWith(1, [{ name: "rx", target: 0, controls: [], angle: 0.5 }]),
    { type: "setAngle", at: 0, angle: 0.6 },
    { type: "setAngle", at: 0, angle: 0.7 },
    { type: "endAngleDrag" },
    { type: "setAngle", at: 0, angle: 0.8 },
    { type: "endAngleDrag" },
  );

  const undoneOnce = edit(editor, { type: "undo" });
  const undoneTwice = edit(undoneOnce, { type: "undo" });

  expect(undoneOnce.circuit.operations[0]).toMatchObject({ angle: 0.7 });
  expect(undoneTwice.circuit.operations[0]).toMatchObject({ angle: 0.5 });
});

/** Seeded so that a failure can be repeated. */
function randomIntegers(seed: number): (below: number) => number {
  let state = seed;
  return (below) => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return Math.floor((state / 2 ** 32) * below);
  };
}

// Qubits and positions may be out of range, and angles not finite, for the current circuit.
function randomEdit(random: (below: number) => number): Edit {
  const tools = ["h", "x", "y", "z", "s", "t", "phase", "rx", "ry", "rz", "cx", "swap"] as const;
  const at = random(5);
  const qubit = random(5);
  const edits: Edit[] = [
    { type: "place", tool: tools[random(tools.length)] ?? "h", at, qubit },
    { type: "move", from: at, to: random(5), qubit },
    { type: "toggleControl", at, qubit },
    { type: "setSwapPartner", at, qubit },
    { type: "setAngle", at, angle: [0.3, -4, Number.NaN][random(3)] ?? 0 },
    { type: "delete", at },
    { type: "undo" },
    { type: "redo" },
    { type: "setQubitCount", nQubits: random(7) },
  ];
  return edits[random(edits.length)] ?? { type: "clear" };
}

test("the core accepts every circuit that edits can reach", () => {
  const random = randomIntegers(7);
  const start = editorWith(4, [
    { name: "x", target: 0, controls: [1, 3] },
    { name: "swap", targets: [1, 2] },
    { name: "rx", target: 3, controls: [2], angle: 0.5 },
  ]);

  for (let run = 0; run < 300; run++) {
    let editor = start;
    for (let step = 0; step < 8; step++) {
      editor = edit(editor, randomEdit(random));
      const { circuit } = editor;
      const simulated = () => simulate(circuit, { shots: 1, seed: 0 });
      expect(simulated, JSON.stringify(circuit)).not.toThrow();
    }
  }
});
