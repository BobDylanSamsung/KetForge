import {
  After,
  AfterAll,
  Before,
  BeforeAll,
  setDefaultTimeout,
  setWorldConstructor,
  World,
} from "@cucumber/cucumber";
import { type Browser, chromium, type Locator, type Page } from "@playwright/test";
import { type PreviewServer, preview } from "vite";
import { wireY } from "../../src/components/layout.ts";

const PORT = 4173;

/** The page under test, with the actions the steps share. */
export class EditorWorld extends World {
  page!: Page;

  get circuit(): Locator {
    return this.page.getByRole("group", { name: "Circuit" });
  }

  get operations(): Locator {
    return this.circuit.getByRole("button");
  }

  operation(name: string): Locator {
    return this.circuit.getByRole("button", { name, exact: true });
  }

  tool(name: string): Locator {
    return this.page
      .getByRole("group", { name: "Gates" })
      .getByRole("button", { name, exact: true });
  }

  async placeByClicking(tool: string, x: number, qubit: number): Promise<void> {
    await this.tool(tool).click();
    await this.circuit.click({ position: { x, y: wireY(qubit) } });
  }

  /** Drags to a point given relative to the circuit's top left corner. */
  async dragTo(source: Locator, x: number, y: number): Promise<void> {
    const box = await this.circuit.boundingBox();
    if (!box) throw new Error("the circuit is not visible");
    await source.hover();
    await this.page.mouse.down();
    await this.page.mouse.move(box.x + x, box.y + y, { steps: 5 });
    await this.page.mouse.up();
  }
}

setWorldConstructor(EditorWorld);
setDefaultTimeout(10_000);

let server: PreviewServer;
let browser: Browser;

BeforeAll(async () => {
  server = await preview({ preview: { port: PORT, strictPort: true } });
  browser = await chromium.launch();
});

AfterAll(async () => {
  await browser?.close();
  await server?.close();
});

Before(async function (this: EditorWorld) {
  this.page = await browser.newPage({ permissions: ["clipboard-read", "clipboard-write"] });
  // Shorter than Cucumber's limit, so that a failure names the element it was waiting for.
  this.page.setDefaultTimeout(5_000);
});

After(async function (this: EditorWorld) {
  await this.page.close();
});
