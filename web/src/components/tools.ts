import type { Tool } from "../model/editor.ts";

/** Everything in the palette: the operations, and a control to add to one. */
export type PaletteTool = Tool | "control";

export const TOOLS: readonly { tool: PaletteTool; label: string; description: string }[] = [
  { tool: "h", label: "H", description: "Hadamard: makes and undoes superposition" },
  { tool: "x", label: "X", description: "Flips the qubit" },
  { tool: "y", label: "Y", description: "Flips the qubit and its phase" },
  { tool: "z", label: "Z", description: "Negates the phase of |1⟩" },
  { tool: "s", label: "S", description: "Turns the phase of |1⟩ by π/2" },
  { tool: "t", label: "T", description: "Turns the phase of |1⟩ by π/4" },
  { tool: "phase", label: "P", description: "Turns the phase of |1⟩ by an angle" },
  { tool: "rx", label: "Rx", description: "Rotates about the x axis" },
  { tool: "ry", label: "Ry", description: "Rotates about the y axis" },
  { tool: "rz", label: "Rz", description: "Rotates about the z axis" },
  { tool: "cx", label: "CX", description: "Flips the qubit when another is |1⟩" },
  { tool: "swap", label: "Swap", description: "Exchanges two qubits" },
  { tool: "control", label: "Control", description: "Makes a gate act only when a qubit is |1⟩" },
];

export function toolLabel(tool: PaletteTool): string {
  return TOOLS.find((entry) => entry.tool === tool)?.label ?? tool;
}
