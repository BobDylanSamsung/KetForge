import { examples } from "../examples.ts";
import { MAX_QUBITS } from "../model/circuit.ts";
import type { Edit, Editor } from "../model/editor.ts";

const EXAMPLE_LABELS: Record<keyof typeof examples, string> = {
  bell: "Bell",
  ghz: "GHZ",
  interference: "Interference",
  grover: "Grover search",
  fourier: "Fourier transform",
  maxCut: "QAOA Max-Cut",
};

interface Props {
  editor: Editor;
  onEdit: (change: Edit) => void;
}

export function Toolbar({ editor, onEdit }: Props) {
  const { nQubits, operations } = editor.circuit;
  const load = (name: string) => {
    if (name in examples) {
      onEdit({ type: "load", circuit: examples[name as keyof typeof examples] });
    }
  };

  return (
    <div className="toolbar">
      <select aria-label="Example" value="" onChange={(event) => load(event.target.value)}>
        <option value="">Load an example</option>
        {Object.entries(EXAMPLE_LABELS).map(([name, label]) => (
          <option key={name} value={name}>
            {label}
          </option>
        ))}
      </select>
      <button
        type="button"
        aria-label="Remove a qubit"
        disabled={nQubits === 1}
        onClick={() => onEdit({ type: "setQubitCount", nQubits: nQubits - 1 })}
      >
        −
      </button>
      <output>{nQubits === 1 ? "1 qubit" : `${nQubits} qubits`}</output>
      <button
        type="button"
        aria-label="Add a qubit"
        disabled={nQubits === MAX_QUBITS}
        onClick={() => onEdit({ type: "setQubitCount", nQubits: nQubits + 1 })}
      >
        +
      </button>
      <button
        type="button"
        disabled={editor.past.length === 0}
        onClick={() => onEdit({ type: "undo" })}
      >
        Undo
      </button>
      <button
        type="button"
        disabled={editor.future.length === 0}
        onClick={() => onEdit({ type: "redo" })}
      >
        Redo
      </button>
      <button
        type="button"
        disabled={operations.length === 0}
        onClick={() => onEdit({ type: "clear" })}
      >
        Clear
      </button>
    </div>
  );
}
