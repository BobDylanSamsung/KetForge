import type { KeyboardEvent, MouseEvent, PointerEvent, Ref } from "react";
import { describeOperation, formatAngle, gateLabel } from "../format/format.ts";
import { type Circuit, type Gate, type Operation, qubitsOf } from "../model/circuit.ts";
import { circuitHeight, circuitWidth, gapX, gateX, wireY } from "./layout.ts";

const BOX = 42;
const WIDE_BOX = 58;

/** Where the held or armed tool would land. */
export type Marker =
  { type: "gap"; index: number; qubit: number } | { type: "control"; index: number; qubit: number };

interface Props {
  ref: Ref<SVGSVGElement>;
  circuit: Circuit;
  selected: number | undefined;
  dragged: number | undefined;
  marker: Marker | undefined;
  onClick: (event: MouseEvent) => void;
  onPointerMove: (event: PointerEvent) => void;
  onPointerLeave: () => void;
  onSelect: (index: number) => void;
  onGatePointerDown: (event: PointerEvent, index: number) => void;
  onGateKeyDown: (event: KeyboardEvent, index: number) => void;
}

export function CircuitView(props: Props) {
  const { circuit, selected, dragged, marker } = props;
  const { nQubits, operations } = circuit;
  const qubits = Array.from({ length: nQubits }, (_, qubit) => qubit);
  const height = circuitHeight(nQubits);

  return (
    <div className="circuit">
      <svg className="wire-labels" width="64" height={height} aria-hidden="true">
        {qubits.map((qubit) => (
          <text key={qubit} y={wireY(qubit) + 5}>
            q{qubit} |0⟩
          </text>
        ))}
      </svg>
      <div className="scroller">
        {/* biome-ignore lint/a11y/useKeyWithClickEvents: the palette and gates have their own keys. */}
        {/* biome-ignore lint/a11y/useSemanticElements: a fieldset cannot be an SVG. */}
        <svg
          ref={props.ref}
          role="group"
          aria-label="Circuit"
          height={height}
          style={{ minWidth: circuitWidth(operations.length) }}
          onClick={props.onClick}
          onPointerMove={props.onPointerMove}
          onPointerLeave={props.onPointerLeave}
        >
          {qubits.map((qubit) => (
            <line key={qubit} className="wire" x2="100%" y1={wireY(qubit)} y2={wireY(qubit)} />
          ))}
          {operations.map((operation, index) => {
            const state = [
              "gate",
              index === selected && "selected",
              index === dragged && "dragged",
            ].filter(Boolean);
            return (
              // biome-ignore lint/a11y/useSemanticElements: HTML buttons cannot be drawn inside an SVG.
              <g
                key={index}
                className={state.join(" ")}
                transform={`translate(${gateX(index)} 0)`}
                role="button"
                tabIndex={0}
                aria-label={describeOperation(operation)}
                aria-pressed={index === selected}
                data-index={index}
                onClick={() => props.onSelect(index)}
                onPointerDown={(event) => props.onGatePointerDown(event, index)}
                onKeyDown={(event) => props.onGateKeyDown(event, index)}
              >
                <OperationSymbol operation={operation} />
              </g>
            );
          })}
          {marker && <MarkerSymbol marker={marker} height={height} />}
        </svg>
      </div>
    </div>
  );
}

function OperationSymbol({ operation }: { operation: Operation }) {
  if (operation.name === "swap") {
    return (
      <>
        <Connector qubits={qubitsOf(operation)} />
        {operation.targets.map((qubit) => (
          <g key={qubit} transform={`translate(0 ${wireY(qubit)})`}>
            <rect className="hit" x={-20} y={-20} width={40} height={40} />
            <path className="cross" d="M-9 -9L9 9M9 -9L-9 9" />
          </g>
        ))}
      </>
    );
  }
  const { target, controls } = operation;
  return (
    <>
      <Connector qubits={qubitsOf(operation)} />
      {controls.map((control) => (
        <g key={control} transform={`translate(0 ${wireY(control)})`}>
          <circle className="hit" r={16} />
          <circle className="dot" r={6.5} />
        </g>
      ))}
      <g transform={`translate(0 ${wireY(target)})`}>
        <GateBox gate={operation} />
      </g>
    </>
  );
}

function GateBox({ gate }: { gate: Gate }) {
  if (gate.name === "x" && gate.controls.length > 0) {
    return (
      <>
        <circle className="box" r={17} />
        <path className="line" d="M-17 0H17M0 -17V17" />
      </>
    );
  }
  const hasAngle = gate.angle !== undefined;
  const width = hasAngle ? WIDE_BOX : BOX;
  return (
    <>
      <rect className="box" x={-width / 2} y={-BOX / 2} width={width} height={BOX} rx={5} />
      <text y={hasAngle ? -1 : 7}>{gateLabel(gate.name)}</text>
      {gate.angle !== undefined && (
        <text className="angle" y={14}>
          {formatAngle(gate.angle)}
        </text>
      )}
    </>
  );
}

function Connector({ qubits }: { qubits: number[] }) {
  if (qubits.length < 2) return null;
  const ys = qubits.map(wireY);
  return <line className="line" y1={Math.min(...ys)} y2={Math.max(...ys)} />;
}

function MarkerSymbol({ marker, height }: { marker: Marker; height: number }) {
  if (marker.type === "control") {
    return <circle className="marker" cx={gateX(marker.index)} cy={wireY(marker.qubit)} r={10} />;
  }
  const x = gapX(marker.index);
  return (
    <g className="marker">
      <line x1={x} x2={x} y1={6} y2={height - 6} />
      <rect x={x - BOX / 2} y={wireY(marker.qubit) - BOX / 2} width={BOX} height={BOX} rx={5} />
    </g>
  );
}
