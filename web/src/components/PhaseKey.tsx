import { formatAngle } from "../format/format.ts";
import { phaseColour } from "./phase.ts";

const ANGLES = [0, 1 / 2, 1, -1 / 2];
const RADIUS = 9;

export function PhaseKey() {
  return (
    <p className="phase-key">
      <span>
        Each row is one basis state of all the qubits. Disc size is its amplitude; colour and hand
        are its phase:
      </span>
      {ANGLES.map((angle) => {
        const phase = angle * Math.PI;
        const colour = `light-dark(${phaseColour(phase, false)}, ${phaseColour(phase, true)})`;
        return (
          <span key={angle}>
            <svg viewBox="-11 -11 22 22" width="22" height="22" aria-hidden="true">
              <circle r={RADIUS} style={{ fill: colour }} />
              <line x2={0.82 * RADIUS * Math.cos(phase)} y2={-0.82 * RADIUS * Math.sin(phase)} />
            </svg>
            {formatAngle(angle)}
          </span>
        );
      })}
      <span>Ribbons show where amplitude goes; opposite colours cancel where they meet.</span>
    </p>
  );
}
