import type { PointerEvent } from "react";
import { type PaletteTool, TOOLS } from "./tools.ts";

interface Props {
  nQubits: number;
  full: boolean;
  /** The tool that the next click on the circuit places. */
  armed: PaletteTool | undefined;
  onArm: (tool: PaletteTool) => void;
  /** Called when a tool is chosen with the keyboard, which cannot point at the circuit. */
  onPlace: (tool: PaletteTool) => void;
  onDragStart: (event: PointerEvent, tool: PaletteTool) => void;
}

export function Palette({ nQubits, full, armed, onArm, onPlace, onDragStart }: Props) {
  const isDisabled = (tool: PaletteTool) =>
    tool === "control" ? nQubits < 2 : full || (nQubits < 2 && (tool === "cx" || tool === "swap"));

  return (
    <fieldset className="palette" aria-label="Gates">
      {TOOLS.map(({ tool, label, description }) => (
        <button
          key={tool}
          type="button"
          aria-label={label}
          aria-pressed={armed === tool}
          title={description}
          disabled={isDisabled(tool)}
          onPointerDown={(event) => onDragStart(event, tool)}
          onClick={(event) => (event.detail === 0 ? onPlace(tool) : onArm(tool))}
        >
          {tool === "control" ? <span className="dot" /> : label}
        </button>
      ))}
    </fieldset>
  );
}
