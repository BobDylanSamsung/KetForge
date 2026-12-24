import { type DataTable, Then, When } from "@cucumber/cucumber";
import { expect } from "@playwright/test";
import type { EditorWorld } from "./world.ts";

/** Reads the cells of a table, including its header if asked. */
async function expectRows(world: EditorWorld, name: string, rows: string[][]): Promise<void> {
  const table = world.page.getByRole("table", { name });
  const cells = () =>
    table
      .locator("tr")
      .evaluateAll((all) =>
        all.map((row) => [...row.children].map((cell) => cell.textContent?.trim() ?? "")),
      );
  await expect.poll(cells, { timeout: 2_000 }).toEqual(rows);
}

async function expectTerm(world: EditorWorld, term: string, text: string): Promise<void> {
  const definition = world.page.locator("dt", { hasText: term }).locator("+ dd");
  await expect(definition).toHaveText(text);
}

When("I set {string} to {string}", async function (this: EditorWorld, field, value) {
  await this.page.getByRole("spinbutton", { name: field }).fill(value);
});

Then("the state table shows:", async function (this: EditorWorld, table: DataTable) {
  await expectRows(this, "State", table.raw());
});

Then("the counts are:", async function (this: EditorWorld, table: DataTable) {
  await expectRows(this, "Counts", [["State", "Count"], ...table.raw()]);
});

Then("the {string} is {string}", async function (this: EditorWorld, term, text) {
  await expectTerm(this, term, text);
});

Then("the state {string} is {string}", async function (this: EditorWorld, term, text) {
  await expectTerm(this, term, text);
});

Then("the Bloch vector of q{int} is {string}", async function (this: EditorWorld, qubit, text) {
  const name = `Bloch vector of q${qubit}: ${text}`;
  await expect(this.page.getByRole("img", { name, exact: true })).toBeVisible();
});

Then("the clipboard holds:", async function (this: EditorWorld, text: string) {
  const clipboard = () => this.page.evaluate(() => navigator.clipboard.readText());
  await expect.poll(clipboard).toBe(`${text}\n`);
});
