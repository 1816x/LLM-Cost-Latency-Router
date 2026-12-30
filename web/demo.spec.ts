import { expect, test } from "@playwright/test";
import { spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
test.use({
  launchOptions: {
    executablePath:
      process.env.CHROMIUM ||
      (existsSync("/usr/bin/chromium") ? "/usr/bin/chromium" : undefined),
  },
});
test("sign in, generate simulated traffic and inspect a hit", async ({
  page,
}) => {
  const code = randomUUID();
  const bind = "127.0.0.1:3777";
  const bin = resolve(
    process.env.CARGO_TARGET_DIR || "../target",
    "debug/router",
  );
  const server = spawn(bin, [], {
    cwd: "..",
    env: {
      ...process.env,
      ROUTER_DB: ":memory:",
      BIND: bind,
      ROUTER_KEYS: JSON.stringify({ [code]: "browser" }),
    },
  });
  try {
    const url = "http://" + bind;
    await expect
      .poll(async () =>
        fetch(url + "/health")
          .then((r) => r.status)
          .catch(() => 0),
      )
      .toBe(200);
    await page.goto(url);
    await page.getByLabel("Sign-in code").fill(randomUUID());
    await page.getByRole("button", { name: "Open dashboard" }).click();
    await expect(page.getByRole("alert")).toContainText("Invalid code");
    await expect(page.getByLabel("Sign-in code")).toBeFocused();
    await page.getByLabel("Sign-in code").fill(code);
    await page.getByRole("button", { name: "Open dashboard" }).click();
    await expect(page.getByText("No requests yet")).toBeVisible();
    await page.getByRole("button", { name: "Run sample traffic" }).click();
    await expect(page.getByText("6 requests", { exact: true })).toBeVisible({
      timeout: 10000,
    });
    await expect(page.getByText("mock-pro").first()).toBeVisible();
    await page.setViewportSize({ width: 390, height: 844 });
    await page.getByRole("button", { name: /mock-mini hit/ }).click();
    await expect(page.locator("article")).toContainText("mock-mini");
    await expect(
      page.getByRole("heading", { name: "Routing decision" }),
    ).toBeFocused();
    await expect(page.locator("article")).toContainText("Cache hit");
    await expect(page.locator("article")).toContainText("$0.000000");
    await page.route(
      "**/api/recent",
      (route) => route.fulfill({ status: 503 }),
      { times: 1 },
    );
    await expect(page.getByRole("alert")).toContainText(
      "last successful update",
    );
    await expect(page.locator("article")).toContainText("$0.000000");
    await expect(page.getByRole("alert")).toHaveCount(0);
    // Hold the first POST so logout deterministically interrupts an active batch.
    const pending = page.waitForEvent("requestfailed", (req) =>
      req.url().endsWith("/completions"),
    );
    const first = page.waitForRequest("**/v1/chat/completions");
    await page.route("**/v1/chat/completions", () => {});
    await page.getByRole("button", { name: "Run sample traffic" }).click();
    await first;
    await page.getByRole("button", { name: "Sign out" }).click();
    await pending;
    await expect(page.getByLabel("Sign-in code")).toBeVisible();
  } finally {
    server.kill();
  }
});
