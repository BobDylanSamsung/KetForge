import { expect, test } from "vitest";
import type { Gate } from "../src/model/circuit.ts";
import { type Action, newSession, reduce, type Session } from "../src/model/session.ts";

const h = (target: number): Gate => ({ name: "h", target, controls: [] });

/** A three-gate circuit, showing the state at `step`. */
function sessionAt(step: number): Session {
  const session = newSession({ nQubits: 3, operations: [h(0), h(1), h(2)] });
  return reduce(session, { type: "goTo", step });
}

const place: Action = {
  type: "edit",
  change: { type: "place", tool: "x", at: 1, qubit: 0 },
  select: 1,
};

test.each<{ behaviour: string; from: number; action: Action; to: number }>([
  { behaviour: "a placed gate shows the state just after it", from: 0, action: place, to: 2 },
  {
    behaviour: "deleting an earlier gate stays after the same gate",
    from: 2,
    action: { type: "edit", change: { type: "delete", at: 0 } },
    to: 1,
  },
  {
    behaviour: "clearing the circuit returns to the start",
    from: 3,
    action: { type: "edit", change: { type: "clear" } },
    to: 0,
  },
  {
    behaviour: "a loaded circuit shows its final state",
    from: 0,
    action: { type: "edit", change: { type: "load", circuit: { nQubits: 1, operations: [h(0)] } } },
    to: 1,
  },
  {
    behaviour: "stepping stops at the end",
    from: 3,
    action: { type: "goTo", step: 4 },
    to: 3,
  },
  {
    behaviour: "stepping stops at the start",
    from: 0,
    action: { type: "goTo", step: -1 },
    to: 0,
  },
])("$behaviour", ({ from, action, to }) => {
  expect(reduce(sessionAt(from), action).step).toBe(to);
});

test("playback stops when it reaches the end", () => {
  const playing = reduce(sessionAt(1), { type: "play" });

  const next = reduce(playing, { type: "tick" });
  const last = reduce(next, { type: "tick" });

  expect(next).toMatchObject({ step: 2, playing: true });
  expect(last).toMatchObject({ step: 3, playing: false });
});

test("playing from the end starts again from the beginning", () => {
  expect(reduce(sessionAt(3), { type: "play" })).toMatchObject({ step: 0, playing: true });
});

test.each<{ change: string; action: Action }>([
  { change: "editing the circuit", action: place },
  { change: "choosing a step", action: { type: "goTo", step: 2 } },
])("$change stops playback", ({ action }) => {
  const playing = reduce(sessionAt(0), { type: "play" });

  expect(reduce(playing, action).playing).toBe(false);
});
