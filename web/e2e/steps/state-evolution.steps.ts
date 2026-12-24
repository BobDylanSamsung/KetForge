import { Then, When } from "@cucumber/cucumber";
import { expect, type Locator } from "@playwright/test";
import { gapX, rowY } from "../../src/components/layout.ts";
import type { EditorWorld } from "./world.ts";

const N_QUBITS = 2;
/** Far enough from the centre to miss the dot that marks an empty state. */
const INSIDE_DISC = 6;

const evolution = (world: EditorWorld): Locator =>
  world.page.getByRole("img", { name: "State evolution" });

const positionOf = (state: string, step: number) => ({
  x: gapX(step),
  y: rowY(Number.parseInt(state, 2), N_QUBITS),
});

/** Whether the canvas has the same colour inside the disc's place as in an empty corner. */
async function isBlank(world: EditorWorld, state: string, step: number): Promise<boolean> {
  const { x, y } = positionOf(state, step);
  return evolution(world).evaluate(
    (element, point) => {
      const canvas = element as HTMLCanvasElement;
      const scale = canvas.width / canvas.clientWidth;
      const colour = (x: number, y: number) =>
        canvas
          .getContext("2d")
          ?.getImageData(x * scale, y * scale, 1, 1)
          .data.join();
      return colour(point.x, point.y) === colour(1, 1);
    },
    { x: x - INSIDE_DISC, y },
  );
}

When("I click the {string} button", async function (this: EditorWorld, name) {
  await this.page.getByRole("button", { name, exact: true }).click();
});

When("I move the step slider to {int}", async function (this: EditorWorld, step) {
  await this.page.getByRole("slider", { name: "Step" }).fill(String(step));
});

When("I point at {string} at step {int}", async function (this: EditorWorld, state, step) {
  await evolution(this).hover({ position: positionOf(state, step) });
});

Then("the page shows {string}", async function (this: EditorWorld, text) {
  await expect(this.page.getByText(text)).toBeVisible();
});

Then("the tooltip shows {string}", async function (this: EditorWorld, text) {
  await expect(this.page.getByRole("tooltip")).toContainText(text);
});

Then("the {string} button is shown again", async function (this: EditorWorld, name) {
  await expect(this.page.getByRole("button", { name, exact: true })).toBeVisible();
});

Then("a disc is drawn for {string} at step {int}", async function (this: EditorWorld, state, step) {
  await expect.poll(() => isBlank(this, state, step)).toBe(false);
});

Then(
  "no disc is drawn for {string} at step {int}",
  async function (this: EditorWorld, state, step) {
    expect(await isBlank(this, state, step)).toBe(true);
  },
);
