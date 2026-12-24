import { formatBasisState } from "../format/format.ts";
import { circuitHeight, evolutionHeight, rowY, wireY } from "./layout.ts";

const WIDTH = 72;
/** Moves text from its baseline to its middle. */
const BASELINE = 5;

/** Names the wires and the rows of basis states, and stays put while the columns scroll. */
export function StageLabels({ nQubits }: { nQubits: number }) {
  const indexes = (length: number) => Array.from({ length }, (_, index) => index);
  return (
    <div className="labels">
      <svg width={WIDTH} height={circuitHeight(nQubits)} aria-hidden="true">
        {indexes(nQubits).map((qubit) => (
          <text key={qubit} y={wireY(qubit) + BASELINE}>
            q{qubit} |0⟩
          </text>
        ))}
      </svg>
      <svg width={WIDTH} height={evolutionHeight(nQubits)} aria-hidden="true">
        {indexes(2 ** nQubits).map((state) => (
          <text key={state} y={rowY(state, nQubits) + BASELINE}>
            {formatBasisState(state, nQubits)}
          </text>
        ))}
      </svg>
    </div>
  );
}
