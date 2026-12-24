import type { Circuit } from "./circuit.ts";
import { type Edit, type Editor, edit, newEditor } from "./editor.ts";

/** The circuit being edited, and the place in it that the learner is looking at. */
export interface Session {
  editor: Editor;
  selected: number | undefined;
  /** How many operations have been applied to the state being shown. */
  step: number;
  playing: boolean;
}

export type Action =
  /** `select` is the operation to select if the edit changes the circuit. */
  | { type: "edit"; change: Edit; select?: number }
  | { type: "select"; index: number | undefined }
  | { type: "goTo"; step: number }
  | { type: "play" }
  | { type: "pause" }
  | { type: "tick" };

export function newSession(circuit: Circuit): Session {
  return {
    editor: newEditor(circuit),
    selected: undefined,
    step: circuit.operations.length,
    playing: false,
  };
}

export function reduce(session: Session, action: Action): Session {
  const { step } = session;
  const last = session.editor.circuit.operations.length;
  switch (action.type) {
    case "edit":
      return applyEdit(session, action.change, action.select);
    case "select":
      return { ...session, selected: action.index };
    case "goTo":
      return { ...session, step: Math.max(0, Math.min(action.step, last)), playing: false };
    case "play":
      return last === 0 ? session : { ...session, step: step === last ? 0 : step, playing: true };
    case "pause":
      return { ...session, playing: false };
    case "tick": {
      if (!session.playing) return session;
      const next = Math.min(step + 1, last);
      return { ...session, step: next, playing: next < last };
    }
  }
}

function applyEdit(session: Session, change: Edit, select: number | undefined): Session {
  const before = session.editor.circuit;
  const editor = edit(session.editor, change);
  if (editor.circuit === before) return { ...session, editor };

  const length = editor.circuit.operations.length;
  const isHistory = change.type === "undo" || change.type === "redo";
  const sameLength = length === before.operations.length;
  return {
    editor,
    selected: isHistory && sameLength ? session.selected : select,
    step: Math.min(stepAfter(session.step, change, select), length),
    playing: false,
  };
}

function stepAfter(step: number, change: Edit, select: number | undefined): number {
  switch (change.type) {
    case "delete":
      return change.at < step ? step - 1 : step;
    case "load":
      return change.circuit.operations.length;
    default:
      return select === undefined ? step : select + 1;
  }
}
