import { formatNumber } from "../format/format.ts";
import { arrowTip } from "./blochSphere.ts";

const RADIUS = 52;
const X_AXIS = arrowTip([1, 0, 0]);

interface Props {
  /** `[x, y, z]` for each qubit, flattened. */
  bloch: Float64Array;
}

export function BlochPanel({ bloch }: Props) {
  return (
    <section aria-labelledby="bloch-heading">
      <h2 id="bloch-heading">Each qubit on its own</h2>
      <p className="note">
        A full-length arrow is a qubit with a state of its own. It shrinks as the qubit becomes
        entangled.
      </p>
      <div className="spheres">
        {Array.from({ length: bloch.length / 3 }, (_, qubit) => {
          const [x = 0, y = 0, z = 0] = bloch.subarray(3 * qubit, 3 * qubit + 3);
          return <BlochSphere key={qubit} qubit={qubit} vector={[x, y, z]} />;
        })}
      </div>
    </section>
  );
}

function BlochSphere({ qubit, vector }: { qubit: number; vector: [number, number, number] }) {
  const [x, y, z] = vector.map(formatNumber);
  const length = formatNumber(Math.hypot(...vector));
  const tip = arrowTip(vector);
  const tipX = RADIUS * tip.right;
  const tipY = RADIUS * tip.down;
  const axisX = RADIUS * X_AXIS.right;
  const axisY = RADIUS * X_AXIS.down;
  return (
    <figure>
      <svg
        viewBox="-75 -73 150 146"
        role="img"
        aria-label={`Bloch vector of q${qubit}: x ${x}, y ${y}, z ${z}, length ${length}`}
      >
        <circle className="sphere" r={RADIUS} />
        <ellipse className="axis" rx={RADIUS} ry={RADIUS / 3} />
        <path
          className="axis"
          d={`M0 ${-RADIUS}V${RADIUS}M${-RADIUS} 0H${RADIUS}M${axisX} ${axisY}L${-axisX} ${-axisY}`}
        />
        <text y={-RADIUS - 7}>|0⟩</text>
        <text y={RADIUS + 17}>|1⟩</text>
        <text x={axisX - 9} y={axisY + 9}>
          x
        </text>
        <text x={RADIUS + 9} y={4}>
          y
        </text>
        <line className="arrow" x2={tipX} y2={tipY} />
        <circle className="tip" cx={tipX} cy={tipY} r={5.5} />
      </svg>
      <figcaption>
        <strong>q{qubit}</strong> length {length}
      </figcaption>
    </figure>
  );
}
