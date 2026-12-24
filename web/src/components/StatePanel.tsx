import {
  factoredForm,
  formatAmplitude,
  formatBasisState,
  formatKet,
  formatProbability,
} from "../format/format.ts";
import type { Circuit } from "../model/circuit.ts";
import type { Simulation } from "../sim/simulate.ts";

interface Props {
  circuit: Circuit;
  simulation: Simulation;
  step: number;
}

/** Writes out the state at a step, and the operation that led to it. */
export function StatePanel({ circuit, simulation, step }: Props) {
  const { nQubits, operations } = circuit;
  const operation = operations[step - 1];
  const before = simulation.steps[step - 1]?.amplitudes;
  const amplitudes = simulation.steps[step]?.amplitudes;
  if (!amplitudes) return null;
  return (
    <section aria-labelledby="state-heading">
      <h2 id="state-heading">State at this step</h2>
      <p className="note">Qubit 0 is the rightmost bit.</p>
      <table aria-label="State">
        <thead>
          <tr>
            <th scope="col">State</th>
            <th scope="col">Probability</th>
            <th scope="col">Amplitude</th>
          </tr>
        </thead>
        <tbody>
          {Array.from({ length: 2 ** nQubits }, (_, state) => {
            const re = amplitudes[2 * state] ?? 0;
            const im = amplitudes[2 * state + 1] ?? 0;
            const probability = re ** 2 + im ** 2;
            return (
              <tr key={state}>
                <th scope="row">{formatBasisState(state, nQubits)}</th>
                <td className="bar" style={{ backgroundSize: `${100 * probability}% 70%` }}>
                  {formatProbability(probability)}
                </td>
                <td>{formatAmplitude(re, im)}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
      <dl>
        {operation && before && (
          <>
            <dt>Operator</dt>
            <dd>{factoredForm(operation, nQubits)}</dd>
            <dt>Before</dt>
            <dd>{formatKet(before)}</dd>
          </>
        )}
        <dt>{operation ? "After" : "Start"}</dt>
        <dd>{formatKet(amplitudes)}</dd>
      </dl>
    </section>
  );
}
