import { expect, test } from "@playwright/test";

const pageUrl = new URL("./fixtures/page.html", import.meta.url).href;

test("planted script does not run", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto(pageUrl);
  await expect(page.locator("figure.visualization svg")).toHaveCount(1);
  await expect(page.locator("#theory")).toContainText("<script>window.planted = true</script>");
  const planted = await page.evaluate(() => (window as unknown as { planted?: boolean }).planted);
  expect(planted).toBeUndefined();
  const injected = await page.evaluate(() => {
    const script = document.createElement("script");
    script.textContent = "window.injected = true";
    document.body.append(script);
    return (window as unknown as { injected?: boolean }).injected;
  });
  expect(injected, "the policy blocks a script added at run time").toBeUndefined();
  expect(errors).toEqual([]);
});

test("the page makes no network request", async ({ page }) => {
  const asked: string[] = [];
  page.on("request", (request) => asked.push(request.url()));
  await page.goto(pageUrl);
  const figure = page.locator("figure.visualization");
  await figure.getByRole("button", { name: "Next ▶" }).click();
  await expect(figure).toContainText("step 2 of 2");
  await expect(figure.locator("line.signal.answer")).toHaveCount(1);
  expect(asked).toEqual([pageUrl]);
});
