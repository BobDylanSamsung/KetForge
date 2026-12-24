import { describeOperation } from "../format/format.ts";
import type { Operation } from "../model/circuit.ts";

interface Props {
  operations: Operation[];
  step: number;
  playing: boolean;
  onGoTo: (step: number) => void;
  onPlay: () => void;
  onPause: () => void;
}

/** Chooses the step being shown, by hand or by playing through them. */
export function Playback({ operations, step, playing, onGoTo, onPlay, onPause }: Props) {
  const last = operations.length;
  const operation = operations[step - 1];
  return (
    <section className="playback" aria-label="Playback">
      <button type="button" disabled={step === 0} onClick={() => onGoTo(0)}>
        Start
      </button>
      <button type="button" disabled={step === 0} onClick={() => onGoTo(step - 1)}>
        Back
      </button>
      <button
        type="button"
        className="play"
        disabled={last === 0}
        onClick={playing ? onPause : onPlay}
      >
        {playing ? "Pause" : "Play"}
      </button>
      <button type="button" disabled={step === last} onClick={() => onGoTo(step + 1)}>
        Next
      </button>
      <input
        type="range"
        aria-label="Step"
        min={0}
        max={last}
        disabled={last === 0}
        value={step}
        onChange={(event) => onGoTo(event.target.valueAsNumber)}
      />
      <output>
        Step {step} of {last},{" "}
        {operation ? `after ${describeOperation(operation)}` : "before any gate"}
      </output>
    </section>
  );
}
