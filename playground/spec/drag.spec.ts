import { test, expect } from "@playwright/test";

test("Fleck fills the lower panel, follows the pointer and lands on all tabs", async ({
  page: p,
}) => {
  await p.goto("/#/editor");
  await expect(p.locator(".placeholder").first()).toBeVisible();
  const size = await p.locator(".content").boundingBox();
  const canvas = p.locator(".fleck-slot canvas");
  for (const tab of ["Explain", "Memory", "Output"]) {
    await p.getByRole("button", { name: tab, exact: true }).click();
    const home = (await canvas.boundingBox())!;
    expect(home.width).toBeGreaterThanOrEqual(240);
    expect(home.width % 48).toBe(0);
    const slot = (await p.locator(".fleck-slot").boundingBox())!;
    expect(slot.width).toBe(slot.height);
    const scale = home.width / 48;
    expect(
      Math.abs(home.x + 21 * scale - slot.x - slot.width / 2),
    ).toBeLessThan(1);
    expect(
      Math.abs(home.y + 26 * scale - size!.y - size!.height / 2),
    ).toBeLessThan(1);
    await p.screenshot({ path: "test-results/" + tab + "-sized.png" });
    const x = home.x + home.width / 2,
      y = home.y + home.height / 2;
    await p.mouse.move(x, y);
    await p.mouse.down();
    await p.mouse.move(x + 240, y - 260, { steps: 6 });
    await expect(canvas).toHaveAttribute("data-clip", "dragging");
    expect((await canvas.boundingBox())!.y).toBeCloseTo(home.y - 260, 0);
    await expect(canvas).not.toHaveAttribute("data-frame", "0");
    if (tab === "Explain")
      await p.screenshot({ path: "test-results/dragging.png" });
    await p.mouse.up();
    await expect(canvas).toHaveAttribute("data-clip", "landing");
    expect((await canvas.boundingBox())!.y).toBeCloseTo(home.y, 0);
    await expect(canvas).not.toHaveAttribute("data-clip", "landing");
  }
});
