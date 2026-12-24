import { useId, useState } from "react";
import { formatBasisState } from "../format/format.ts";
import type { Sampling } from "../sim/simulate.ts";

interface Props {
  nQubits: number;
  /** Samples of the final state, by basis state. */
  counts: Uint32Array;
  sampling: Sampling;
  onChange: (sampling: Sampling) => void;
}

export function SamplePanel({ nQubits, counts, sampling, onChange }: Props) {
  const observed = [...counts].flatMap((count, state) => (count > 0 ? [{ state, count }] : []));
  return (
    <section aria-labelledby="sample-heading">
      <h2 id="sample-heading">Measure the finished circuit</h2>
      <p className="note">The same shots and seed always give the same counts.</p>
      <div className="sampling">
        <WholeNumberInput
          label="Shots"
          initial={sampling.shots}
          min={1}
          max={100_000}
          range="1 to 100,000"
          onChange={(shots) => onChange({ ...sampling, shots })}
        />
        <WholeNumberInput
          label="Seed"
          initial={sampling.seed}
          min={0}
          max={Number.MAX_SAFE_INTEGER}
          range="0 to 2^53 − 1"
          onChange={(seed) => onChange({ ...sampling, seed })}
        />
      </div>
      <table aria-label="Counts">
        <thead>
          <tr>
            <th scope="col">State</th>
            <th scope="col">Count</th>
          </tr>
        </thead>
        <tbody>
          {observed.map(({ state, count }) => (
            <tr key={state}>
              <th scope="row">{formatBasisState(state, nQubits)}</th>
              <td
                className="bar"
                style={{ backgroundSize: `${(100 * count) / sampling.shots}% 70%` }}
              >
                {count}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}

/** Reports only valid numbers, and explains what is wrong with any other text. */
function WholeNumberInput(props: {
  label: string;
  initial: number;
  min: number;
  max: number;
  range: string;
  onChange: (value: number) => void;
}) {
  const { label, initial, min, max, range, onChange } = props;
  const [text, setText] = useState(String(initial));
  const errorId = useId();
  const isValid = (candidate: string) => {
    const value = Number(candidate);
    return candidate !== "" && Number.isInteger(value) && value >= min && value <= max;
  };
  const valid = isValid(text);

  return (
    <div>
      <label>
        {label}
        <input
          type="number"
          min={min}
          max={max}
          value={text}
          aria-invalid={!valid}
          aria-describedby={valid ? undefined : errorId}
          onChange={(event) => {
            const typed = event.target.value;
            setText(typed);
            if (isValid(typed)) onChange(Number(typed));
          }}
        />
      </label>
      {!valid && (
        <p id={errorId} className="error" role="alert">
          {label} must be a whole number from {range}.
        </p>
      )}
    </div>
  );
}
