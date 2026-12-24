import { useState } from "react";
import { formatAngle, gateLabel } from "../format/format.ts";
import type { Circuit } from "../model/circuit.ts";
import { type Edit, MAX_ANGLE } from "../model/editor.ts";

const SLIDER_STEPS_PER_PI = 12;

interface Props {
  circuit: Circuit;
  selected: number | undefined;
  onEdit: (change: Edit) => void;
}

/** Changes the selected operation. */
export function Inspector({ circuit, selected, onEdit }: Props) {
  const operation = selected === undefined ? undefined : circuit.operations[selected];
  if (selected === undefined || !operation) {
    return (
      <section className="inspector" aria-label="Selected gate">
        <p>
          {circuit.operations.length === 0
            ? "The circuit is empty. Drag a gate onto a wire to begin."
            : "Select a gate to change its qubit, controls or angle. Drag it off the circuit to delete it."}
        </p>
      </section>
    );
  }

  const qubits = Array.from({ length: circuit.nQubits }, (_, qubit) => qubit);
  const isSwap = operation.name === "swap";
  const target = isSwap ? operation.targets[0] : operation.target;
  return (
    <section className="inspector" aria-label="Selected gate">
      <strong>{isSwap ? "Swap" : gateLabel(operation.name)}</strong>
      <QubitButtons
        label={isSwap ? "Swap" : "Target"}
        qubits={qubits}
        isOn={(qubit) => qubit === target}
        onToggle={(qubit) => onEdit({ type: "move", from: selected, to: selected, qubit })}
      />
      {circuit.nQubits > 1 && (
        <QubitButtons
          label={isSwap ? "With" : "Control"}
          qubits={qubits.filter((qubit) => qubit !== target)}
          isOn={(qubit) =>
            isSwap ? operation.targets[1] === qubit : operation.controls.includes(qubit)
          }
          onToggle={(qubit) =>
            onEdit({ type: isSwap ? "setSwapPartner" : "toggleControl", at: selected, qubit })
          }
        />
      )}
      {!isSwap && operation.angle !== undefined && (
        <AngleInput
          key={selected}
          angle={operation.angle}
          onChange={(angle) => onEdit({ type: "setAngle", at: selected, angle })}
          onEnd={() => onEdit({ type: "endAngleDrag" })}
        />
      )}
      <button
        type="button"
        className="delete"
        onClick={() => onEdit({ type: "delete", at: selected })}
      >
        Delete
      </button>
    </section>
  );
}

function QubitButtons(props: {
  label: string;
  qubits: number[];
  isOn: (qubit: number) => boolean;
  onToggle: (qubit: number) => void;
}) {
  const { label, qubits, isOn, onToggle } = props;
  return (
    <fieldset aria-label={label}>
      <span>{label}</span>
      {qubits.map((qubit) => (
        <button
          key={qubit}
          type="button"
          aria-label={`${label} q${qubit}`}
          aria-pressed={isOn(qubit)}
          onClick={() => onToggle(qubit)}
        >
          q{qubit}
        </button>
      ))}
    </fieldset>
  );
}

function AngleInput(props: {
  angle: number;
  onChange: (angle: number) => void;
  /** Called when a drag, held key or typed value is finished. */
  onEnd: () => void;
}) {
  const { angle, onChange, onEnd } = props;
  // Kept while typing, so that unfinished text such as "-" or "0." is not replaced.
  const [draft, setDraft] = useState<string>();
  const type = (text: string) => {
    setDraft(text);
    if (text !== "") onChange(Number(text));
  };

  return (
    <fieldset className="angle" aria-label="Angle">
      <input
        type="range"
        aria-label="Angle"
        aria-valuetext={formatAngle(angle)}
        min={-2 * SLIDER_STEPS_PER_PI}
        max={2 * SLIDER_STEPS_PER_PI}
        value={Math.round(angle * SLIDER_STEPS_PER_PI)}
        onChange={(event) => onChange(event.target.valueAsNumber / SLIDER_STEPS_PER_PI)}
        onPointerDown={(event) => event.currentTarget.setPointerCapture(event.pointerId)}
        onLostPointerCapture={onEnd}
        onKeyUp={onEnd}
      />
      <input
        type="number"
        aria-label="Angle in units of π"
        min={-MAX_ANGLE}
        max={MAX_ANGLE}
        step="any"
        value={draft ?? String(Number(angle.toFixed(4)))}
        onChange={(event) => type(event.target.value)}
        onBlur={() => {
          setDraft(undefined);
          onEnd();
        }}
      />
      <span>π</span>
    </fieldset>
  );
}
