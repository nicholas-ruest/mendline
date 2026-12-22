import { expect, test } from "@playwright/test";

test.beforeEach(async ({ page }) => {
  page.on("console", (message) => { if (message.type() === "error") throw new Error(`console: ${message.text()}`); });
  page.on("pageerror", (error) => { throw error; });
  page.on("requestfailed", (request) => { throw new Error(`request failed: ${request.url()}`); });
  page.on("response", (response) => { if (response.status() >= 400) throw new Error(`HTTP ${response.status()}: ${response.url()}`); });
});

test("happy path compiles and exports a closure", async ({ page }, testInfo) => {
  await page.goto("/"); await page.getByRole("button",{name:"Load affected-party case"}).click();
  await expect(page.getByRole("heading",{name:"rehearsal required"})).toBeVisible();
  await page.getByRole("button",{name:"Record customer disclosure"}).click();
  await expect(page.getByRole("heading",{name:"closure ready"})).toBeVisible();
  await expect(page.getByText("All six closure obligations")).toBeVisible();
  await expect(page.getByText("receipt",{exact:false})).toBeVisible();
  await page.screenshot({path:`../evidence/${testInfo.project.name}-happy.png`,fullPage:true});
  const downloadPromise=page.waitForEvent("download"); await page.getByRole("button",{name:"Export closure pack"}).click();
  expect((await downloadPromise).suggestedFilename()).toContain("closure.json");
});

test("hostile input preserves the accepted result", async ({ page }) => {
  await page.goto("/"); await page.getByRole("button",{name:"Load affected-party case"}).click(); await page.getByRole("button",{name:"Record customer disclosure"}).click();
  const receipt=await page.locator(".receipt code").textContent();
  await page.locator("textarea").fill("{ not-json"); await page.getByRole("button",{name:"Compile remedy"}).click();
  await expect(page.getByText("last accepted plan preserved",{exact:false})).toBeVisible();
  await expect(page.locator(".receipt code")).toHaveText(receipt??"");
});

test("restart restores and Rust revalidates accepted state", async ({ page }) => {
  await page.goto("/"); await page.getByRole("button",{name:"Load affected-party case"}).click();
  const receipt=await page.locator(".receipt code").textContent(); await page.reload();
  await expect(page.getByText("Rust-revalidated",{exact:false})).toBeVisible();
  await expect(page.locator(".receipt code")).toHaveText(receipt??"");
});

test("keyboard and responsive layout remain usable", async ({ page }) => {
  await page.goto("/"); await page.keyboard.press("Tab"); await page.keyboard.press("Tab");
  await expect(page.locator(":focus")).toBeVisible();
  const overflow=await page.evaluate(()=>document.documentElement.scrollWidth-document.documentElement.clientWidth);
  expect(overflow).toBe(0);
});

test("reduced motion disables visual animation", async ({ page }) => {
  await page.emulateMedia({ reducedMotion:"reduce" }); await page.goto("/");
  const animation=await page.locator(".hero-orbit i").first().evaluate((node)=>getComputedStyle(node).animationName);
  expect(animation).toBe("none");
});
