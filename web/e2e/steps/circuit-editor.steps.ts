import { type DataTable, Given, Then, When } from "@cucumber/cucumber";
import { expect } from "@playwright/test";
import { gapX, gateX, wireY } from "../../src/components/layout.ts";
import type { EditorWorld } from "./world.ts";

Given("I have just opened the page", async function (this: EditorWorld) {
  await this.page.goto("http://localhost:4173");
});

Given("an empty 2-qubit circuit", async function (this: EditorWorld) {
  await this.page.goto("http://localhost:4173");
  await this.page.getByRole("button", { name: "Clear" }).click();
});

Given("I have placed {string} on q{int}", async function (this: EditorWorld, tool, qubit) {
  await this.placeByClicking(tool, gapX(await this.operations.count()), qubit);
});

When(
  "I click {string} and then the end of q{int}",
  async function (this: EditorWorld, tool, qubit) {
    await this.placeByClicking(tool, gapX(await this.operations.count()), qubit);
  },
);

When("I drag {string} to the end of q{int}", async function (this: EditorWorld, name, qubit) {
  const source = this.tool(name).or(this.operation(name));
  await this.dragTo(source, gapX(await this.operations.count()), wireY(qubit));
});

When("I drag {string} off the circuit", async function (this: EditorWorld, operation) {
  await this.dragTo(this.operation(operation), gapX(0), -100);
});

When(
  "I drag a control onto q{int} of gate {int}",
  async function (this: EditorWorld, qubit, position) {
    await this.dragTo(this.tool("Control"), gateX(position - 1), wireY(qubit));
  },
);

When("I press Enter on {string}", async function (this: EditorWorld, tool) {
  await this.tool(tool).press("Enter");
});

When("I press {string}", async function (this: EditorWorld, key) {
  await this.page.keyboard.press(key);
});

When(
  "I drag the angle slider to its lowest value and keep holding it",
  async function (this: EditorWorld) {
    const slider = this.page.getByRole("slider", { name: "Angle" });
    const box = await slider.boundingBox();
    if (!box) throw new Error("the angle slider is not visible");
    await slider.hover();
    await this.page.mouse.down();
    await this.page.mouse.move(box.x, box.y + box.height / 2, { steps: 5 });
  },
);

When("I release the slider", async function (this: EditorWorld) {
  await this.page.mouse.up();
});

When("I undo once", async function (this: EditorWorld) {
  await this.page.getByRole("button", { name: "Undo" }).click();
});

When("I load the {string} example", async function (this: EditorWorld, example) {
  await this.page.getByRole("combobox", { name: "Example" }).selectOption(example);
});

Then("the circuit is:", async function (this: EditorWorld, table: DataTable) {
  const expected = table.raw().map(([operation]) => operation);
  const names = () =>
    this.operations.evaluateAll((all) => all.map((one) => one.getAttribute("aria-label")));
  await expect.poll(names, { timeout: 2_000 }).toEqual(expected);
});
