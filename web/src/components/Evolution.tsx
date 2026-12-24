import {
  type PointerEvent,
  useEffect,
  useMemo,
  useRef,
  useState,
  useSyncExternalStore,
} from "react";
import {
  formatAmplitude,
  formatAngle,
  formatBasisState,
  formatProbability,
} from "../format/format.ts";
import type { Simulation } from "../sim/simulate.ts";
import { drawEvolution } from "./drawEvolution.ts";
import { layoutEvolution } from "./evolutionLayout.ts";
import { circuitWidth, evolutionHeight, nearestGap, nearestRow } from "./layout.ts";

const darkQuery = window.matchMedia("(prefers-color-scheme: dark)");

function useDarkMode(): boolean {
  return useSyncExternalStore(
    (onChange) => {
      darkQuery.addEventListener("change", onChange);
      return () => darkQuery.removeEventListener("change", onChange);
    },
    () => darkQuery.matches,
  );
}

interface Props {
  simulation: Simulation;
  nQubits: number;
  step: number;
  onGoTo: (step: number) => void;
}

/** Shows every amplitude at every step, on a canvas because there can be thousands of shapes. */
export function Evolution({ simulation, nQubits, step, onGoTo }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const dark = useDarkMode();
  const [pointed, setPointed] = useState<{ x: number; y: number; step: number; state: number }>();
  const layout = useMemo(() => layoutEvolution(simulation, nQubits), [simulation, nQubits]);
  const stepCount = simulation.steps.length;
  const width = circuitWidth(stepCount - 1);
  const height = evolutionHeight(nQubits);

  useEffect(() => {
    const element = canvas.current;
    const context = element?.getContext("2d");
    if (!element || !context) return;
    const scale = window.devicePixelRatio;
    // Setting the size also clears the canvas.
    element.width = Math.round(width * scale);
    element.height = Math.round(height * scale);
    context.scale(scale, scale);
    // Canvas cannot read CSS variables, but computed styles have them resolved.
    const line = getComputedStyle(element).color;
    const background = getComputedStyle(document.body).backgroundColor;
    drawEvolution(context, layout, {
      nQubits,
      stepCount,
      step,
      theme: { dark, line, background },
    });
  }, [layout, nQubits, stepCount, step, dark, width, height]);

  const locate = (event: PointerEvent | React.MouseEvent) => {
    const { offsetX, offsetY } = event.nativeEvent;
    return {
      step: nearestGap(offsetX, stepCount - 1),
      state: nearestRow(offsetY, nQubits),
    };
  };

  return (
    <>
      <canvas
        ref={canvas}
        className="evolution"
        role="img"
        aria-label="State evolution"
        style={{ width, height }}
        onClick={(event) => onGoTo(locate(event).step)}
        onPointerMove={(event) =>
          setPointed({ x: event.clientX, y: event.clientY, ...locate(event) })
        }
        onPointerLeave={() => setPointed(undefined)}
      />
      {pointed && <Tooltip simulation={simulation} nQubits={nQubits} pointed={pointed} />}
    </>
  );
}

function Tooltip(props: {
  simulation: Simulation;
  nQubits: number;
  pointed: { x: number; y: number; step: number; state: number };
}) {
  const { simulation, nQubits, pointed } = props;
  const { step, state } = pointed;
  const amplitudes = simulation.steps[step]?.amplitudes;
  const re = amplitudes?.[2 * state];
  const im = amplitudes?.[2 * state + 1];
  if (re === undefined || im === undefined) return null;
  const probability = re ** 2 + im ** 2;
  const onRight = pointed.x > window.innerWidth / 2;
  return (
    <div
      role="tooltip"
      className={onRight ? "tooltip left-of-pointer" : "tooltip"}
      style={{ translate: `${pointed.x}px ${pointed.y}px` }}
    >
      <div>
        {formatBasisState(state, nQubits)} {step === 0 ? "at the start" : `after step ${step}`}
      </div>
      <div>{formatProbability(probability)}</div>
      <div>amplitude {formatAmplitude(re, im)}</div>
      {probability > 1e-12 && <div>phase {formatAngle(Math.atan2(im, re) / Math.PI)}</div>}
    </div>
  );
}
