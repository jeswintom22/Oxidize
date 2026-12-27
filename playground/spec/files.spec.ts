import { test, expect } from "@playwright/test";
import records from "../src/verified.json" with { type: "json" };
import { readFile } from "node:fs/promises";
test("local file conversion, session draft and Rust download", async ({
  page,
}) => {
  await page.goto("/");
  const source = "height = 178.5\nprint(height)\n";
  await page.locator("#load-file").setInputFiles({
    name: "demo.py",
    mimeType: "text/plain",
    buffer: Buffer.from(source),
  });
  await expect(page.locator(".output pre")).toHaveText("178.5");
  await page.reload();
  await expect(page.locator(".output pre")).toHaveText("178.5");
  const save = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download Rust" }).click();
  const file = await save;
  expect(file.suggestedFilename()).toBe("main.rs");
  expect(await readFile(await file.path(), "utf8")).toContain(
    "let height: f64 = 178.5;",
  );
});
test("Wasm matches the locally compiled examples", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Learn Rust" }).click();
  for (const sample of records) {
    await page.getByLabel("Example", { exact: true }).selectOption(sample.id);
    await expect(page.locator(".output pre")).toHaveText(sample.pythonOutput);
    await page.getByRole("button", { name: "Tests" }).click();
    await expect(page.getByText("Outputs match")).toBeVisible();
    await page.getByRole("button", { name: "Explain" }).click();
  }
});
