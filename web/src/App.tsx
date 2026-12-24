import {
  type KeyboardEvent as ReactKeyboardEvent,
  type PointerEvent as ReactPointerEvent,
  useEffect,
  useMemo,
  useReducer,
  useRef,
  useState,
} from "react";
import { BlochPanel } from "./components/BlochPanel.tsx";
import { CircuitView, type Marker } from "./components/CircuitView.tsx";
import { CodePanel } from "./components/CodePanel.tsx";
import { Evolution } from "./components/Evolution.tsx";
import { Inspector } from "./components/Inspector.tsx";
import {
  COLUMN_WIDTH,
  circuitWidth,
  gapX,
  nearestGap,
  nearestGate,
  nearestWire,
  wireY,
} from "./components/layout.ts";
import { Palette } from "./components/Palette.tsx";
import { PhaseKey } from "./components/PhaseKey.tsx";
import { Playback } from "./components/Playback.tsx";
import { SamplePanel } from "./components/SamplePanel.tsx";
import { StageLabels } from "./components/StageLabels.tsx";
import { StatePanel } from "./components/StatePanel.tsx";
import { Toolbar } from "./components/Toolbar.tsx";
import { type PaletteTool, toolLabel } from "./components/tools.ts";
import { useDrag } from "./components/useDrag.ts";
import { examples } from "./examples.ts";
import { gateLabel } from "./format/format.ts";
import { pythonCode } from "./format/python.ts";
import { MAX_OPERATIONS, type Operation, qubitsOf } from "./model/circuit.ts";
import { newSession, reduce } from "./model/session.ts";
import { type Sampling, simulate } from "./sim/simulate.ts";

/** A tool from the palette, or the part of a placed operation on qubit `grabbed`. */
type Held = { tool: PaletteTool } | { index: number; grabbed: number };

const PLAYBACK_INTERVAL = 750;
const DEFAULT_SAMPLING: Sampling = { shots: 1000, seed: 7 };

/** The qubit of the operation whose wire is closest to `y`. */
function nearestQubit(operation: Operation, y: number): number {
  const distance = (qubit: number) => Math.abs(wireY(qubit) - y);
  return qubitsOf(operation).reduce((best, qubit) =>
    distance(qubit) < distance(best) ? qubit : best,
  );
}

export function App() {
  const [session, dispatch] = useReducer(reduce, examples.grover, newSession);
  const { editor, selected, step, playing } = session;
  const [sampling, setSampling] = useState(DEFAULT_SAMPLING);
  const simulation = useMemo(() => simulate(editor.circuit, sampling), [editor.circuit, sampling]);
  const bloch = simulation.steps[step]?.bloch;
  const [armed, setArmed] = useState<PaletteTool>();
  const [hover, setHover] = useState<{ x: number; y: number }>();
  const svg = useRef<SVGSVGElement>(null);
  const scroller = useRef<HTMLDivElement>(null);
  const focusSelected = useRef(false);
  const { drag, startDrag } = useDrag<Held>(({ item, x, y }) => {
    setArmed(undefined);
    if ("tool" in item) placeAt(item.tool, x, y);
    else moveTo(item.index, item.grabbed, x, y);
  });
  const { nQubits, operations } = editor.circuit;
  const full = operations.length >= MAX_OPERATIONS;

  useEffect(() => {
    if (!focusSelected.current || selected === undefined) return;
    focusSelected.current = false;
    svg.current?.querySelector<SVGGElement>(`[data-index="${selected}"]`)?.focus();
  });

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") setArmed(undefined);
      const typing = event.target instanceof HTMLInputElement && event.target.type === "number";
      if (typing || !(event.ctrlKey || event.metaKey) || event.key.toLowerCase() !== "z") return;
      event.preventDefault();
      dispatch({ type: "edit", change: { type: event.shiftKey ? "redo" : "undo" } });
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  useEffect(() => {
    if (!playing) return;
    const timer = setInterval(() => dispatch({ type: "tick" }), PLAYBACK_INTERVAL);
    return () => clearInterval(timer);
  }, [playing]);

  useEffect(() => {
    const element = scroller.current;
    if (!element) return;
    const x = gapX(step) - element.scrollLeft;
    const visible = x >= COLUMN_WIDTH / 2 && x <= element.clientWidth - COLUMN_WIDTH / 2;
    if (!visible) element.scrollLeft = gapX(step) - element.clientWidth / 2;
  }, [step]);

  /** Converts a point in the window to one in the circuit, or `undefined` outside it. */
  function pointInCircuit(x: number, y: number): { x: number; y: number } | undefined {
    const box = svg.current?.getBoundingClientRect();
    const visible = scroller.current?.getBoundingClientRect();
    if (!box || !visible) return undefined;
    const inside = x >= visible.left && x <= visible.right && y >= box.top && y <= box.bottom;
    return inside ? { x: x - box.left, y: y - box.top } : undefined;
  }

  function placeAt(tool: PaletteTool, x: number, y: number): void {
    const point = pointInCircuit(x, y);
    if (!point) return;
    const qubit = nearestWire(point.y, nQubits);
    if (tool === "control") {
      if (operations.length === 0) return;
      const at = nearestGate(point.x, operations.length);
      dispatch({ type: "edit", change: { type: "toggleControl", at, qubit }, select: at });
    } else {
      const at = nearestGap(point.x, operations.length);
      dispatch({ type: "edit", change: { type: "place", tool, at, qubit }, select: at });
    }
  }

  function moveTo(from: number, grabbed: number, x: number, y: number): void {
    const point = pointInCircuit(x, y);
    if (!point) {
      dispatch({ type: "edit", change: { type: "delete", at: from } });
      return;
    }
    const gap = nearestGap(point.x, operations.length);
    const to = gap > from ? gap - 1 : gap;
    const qubit = nearestWire(point.y, nQubits);
    dispatch({ type: "edit", change: { type: "move", from, to, qubit, grabbed }, select: to });
  }

  function grab(event: ReactPointerEvent, index: number): void {
    const operation = operations[index];
    const point = pointInCircuit(event.clientX, event.clientY);
    if (!operation || !point) return;
    startDrag(event, { index, grabbed: nearestQubit(operation, point.y) });
  }

  function placeWithKeyboard(tool: PaletteTool): void {
    if (tool === "control") {
      setArmed(tool);
      return;
    }
    const at = selected === undefined ? operations.length : selected + 1;
    focusSelected.current = true;
    dispatch({ type: "edit", change: { type: "place", tool, at, qubit: 0 }, select: at });
  }

  function onGateKeyDown(event: ReactKeyboardEvent, index: number): void {
    const operation = operations[index];
    if (!operation) return;
    const qubit = operation.name === "swap" ? operation.targets[0] : operation.target;
    const move = (to: number, newQubit: number) =>
      dispatch({
        type: "edit",
        change: { type: "move", from: index, to, qubit: newQubit },
        select: to,
      });
    switch (event.key) {
      case "ArrowUp":
        move(index, qubit - 1);
        break;
      case "ArrowDown":
        move(index, qubit + 1);
        break;
      case "ArrowLeft":
        move(index - 1, qubit);
        break;
      case "ArrowRight":
        move(index + 1, qubit);
        break;
      case "Delete":
      case "Backspace": {
        const neighbour = Math.min(index, operations.length - 2);
        dispatch({
          type: "edit",
          change: { type: "delete", at: index },
          ...(neighbour >= 0 && { select: neighbour }),
        });
        break;
      }
      case "Enter":
      case " ":
        dispatch({ type: "select", index });
        break;
      default:
        return;
    }
    event.preventDefault();
    focusSelected.current = true;
  }

  const held: Held | undefined = drag?.item ?? (armed && { tool: armed });
  const pointer = drag ?? hover;

  function findMarker(): Marker | undefined {
    const point = held && pointer && pointInCircuit(pointer.x, pointer.y);
    if (!point) return undefined;
    const qubit = nearestWire(point.y, nQubits);
    if (!("tool" in held) || held.tool !== "control") {
      return { type: "gap", index: nearestGap(point.x, operations.length), qubit };
    }
    if (operations.length === 0) return undefined;
    return { type: "control", index: nearestGate(point.x, operations.length), qubit };
  }

  function heldLabel(item: Held): string {
    if ("tool" in item) return item.tool === "control" ? "●" : toolLabel(item.tool);
    const operation = operations[item.index];
    if (!operation) return "";
    return operation.name === "swap" ? "Swap" : gateLabel(operation.name);
  }

  function hint(): string {
    if (armed === "control") {
      return "Click a wire above or below a gate, or select a gate and use its Control buttons. Esc cancels.";
    }
    if (armed) return `Click where ${toolLabel(armed)} should go. Esc cancels.`;
    if (full) return `The circuit is full: ${MAX_OPERATIONS} gates is the limit.`;
    return "Drag a gate onto a wire, or click it and then click the wire.";
  }

  return (
    <>
      <header>
        <div className="top">
          <h1>KetForge circuit builder</h1>
          <Toolbar
            editor={editor}
            onEdit={(change) => {
              setArmed(undefined);
              dispatch({ type: "edit", change });
            }}
          />
        </div>
        <p className="intro">
          See how a quantum circuit works, one gate at a time. It opens with Grover’s search, which
          finds |11⟩ among four states in one round.{" "}
          <a href="https://github.com/BobDylanSamsung/KetForge">Source on GitHub</a>
        </p>
        <Palette
          nQubits={nQubits}
          full={full}
          armed={armed}
          onArm={(tool) => setArmed(armed === tool ? undefined : tool)}
          onPlace={placeWithKeyboard}
          onDragStart={(event, tool) => startDrag(event, { tool })}
        />
        <p role="status">{hint()}</p>
      </header>
      <main>
        <Inspector
          circuit={editor.circuit}
          selected={selected}
          onEdit={(change) =>
            dispatch({
              type: "edit",
              change,
              ...(change.type !== "delete" && selected !== undefined && { select: selected }),
            })
          }
        />
        <div className="stage">
          <StageLabels nQubits={nQubits} />
          <div className="scroller" ref={scroller}>
            <div className="columns" style={{ minWidth: circuitWidth(operations.length) }}>
              <div className="playhead" style={{ translate: `${gapX(step)}px` }} />
              <CircuitView
                ref={svg}
                circuit={editor.circuit}
                selected={selected}
                dragged={drag && "index" in drag.item ? drag.item.index : undefined}
                marker={findMarker()}
                onClick={(event) => {
                  if (armed) {
                    placeAt(armed, event.clientX, event.clientY);
                    setArmed(undefined);
                  } else if (event.target === event.currentTarget) {
                    dispatch({ type: "select", index: undefined });
                  }
                }}
                onPointerMove={(event) => armed && setHover({ x: event.clientX, y: event.clientY })}
                onPointerLeave={() => setHover(undefined)}
                onSelect={(index) => armed || dispatch({ type: "select", index })}
                onGatePointerDown={grab}
                onGateKeyDown={onGateKeyDown}
              />
              <Evolution
                simulation={simulation}
                nQubits={nQubits}
                step={step}
                onGoTo={(to) => dispatch({ type: "goTo", step: to })}
              />
            </div>
          </div>
        </div>
        <Playback
          operations={operations}
          step={step}
          playing={playing}
          onGoTo={(to) => dispatch({ type: "goTo", step: to })}
          onPlay={() => dispatch({ type: "play" })}
          onPause={() => dispatch({ type: "pause" })}
        />
        <PhaseKey />
        <div className="panels">
          <StatePanel circuit={editor.circuit} simulation={simulation} step={step} />
          {bloch && <BlochPanel bloch={bloch} />}
          <SamplePanel
            nQubits={nQubits}
            counts={simulation.counts}
            sampling={sampling}
            onChange={setSampling}
          />
          <CodePanel code={pythonCode(editor.circuit, sampling)} />
        </div>
      </main>
      {drag && (
        <div className="held" style={{ translate: `${drag.x}px ${drag.y}px` }}>
          {heldLabel(drag.item)}
        </div>
      )}
    </>
  );
}
