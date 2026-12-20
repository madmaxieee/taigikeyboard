// Sok-phah (速拍) input mode, D11 passive/focused candidate window, OOV
// Shift+Enter decode, and the on-screen mini keyboard hint panel.

import { expect, test } from "@playwright/test";

import {
  candidates,
  expectText,
  inputMode,
  open,
  panel,
  preedit,
} from "./helpers.mjs";

/** @typedef {import("@playwright/test").Page} Page */

/** @param {Page} page */
const sokphahToggle = (page) =>
  page.getByRole("checkbox", { name: "Sok-phah", exact: true });
/** @param {Page} page */
const sokphahPanel = (page) => page.locator("#sokphah-keyboard");
/** @param {Page} page */
const sokphahSetting = (page) =>
  page.getByRole("checkbox", { name: "Show Sok-phah Mini Keyboard" });
/**
 * @param {Page} page
 * @param {string} key
 */
const sokphahCap = (page, key) =>
  page.locator(`#sokphah-keyboard button[data-key="${key}"]`);

test("enables sok-phah toggle, commits slot 0 via Enter/Space, and decodes OOV on Shift+Enter", async ({
  page,
}) => {
  const editor = await open(page);
  await sokphahToggle(page).check();
  await expect(sokphahToggle(page)).toBeChecked();
  await editor.focus();

  // `tj5zn5` = 台 (tâi) + 灣 (uân); digits type tones in passive mode.
  await editor.pressSequentially("tj5zn5");
  await expect(preedit(page)).toHaveText("tj5zn5|");
  await expect(panel(page)).toBeVisible();
  await expect(candidates(page).first()).toContainText("台灣");
  await expect(candidates(page).first().locator(".index")).toHaveText("");
  await expect(candidates(page).nth(1).locator(".index")).toHaveText(";");

  await editor.press("Enter");
  await expectText(editor, "台灣");

  // Space also commits slot 0 directly from passive mode.
  await editor.pressSequentially("tj5zn5");
  await expect(candidates(page).first()).toContainText("台灣");
  await editor.press("Space");
  await expectText(editor, "台灣台灣");

  // OOV syllable: Shift+Enter decodes phonotactically (TL default).
  await editor.pressSequentially("xik5");
  await expect(preedit(page)).toHaveText("xik5|");
  await editor.press("Shift+Enter");
  await expectText(editor, "台灣台灣phîk");
});

test("POJ input script keeps sok-phah active for POJ output, and TPS masks it", async ({
  page,
}) => {
  const editor = await open(page, {
    settings: { sokphahEnabled: true, sokphahKeyboardShown: true },
  });
  await expect(sokphahPanel(page)).toBeVisible();

  await inputMode(page).selectOption("poj");
  await expect(sokphahToggle(page)).toBeChecked();
  await expect(sokphahToggle(page)).toBeEnabled();
  await editor.focus();
  await editor.pressSequentially("xik5");
  await editor.press("Shift+Enter");
  await expectText(editor, "phêk");

  // Pure POJ via Output Script = Romanization.
  await page.locator('select[name="isTranslateSwapped"]').selectOption("false");
  await editor.focus();
  await editor.pressSequentially("tj5zn5");
  await expect(panel(page)).toBeVisible();
  await editor.press("Enter");
  await expectText(editor, "phêktâi-oân");

  // TPS disables Sok-phah and hides its mini keyboard, then restoring returns both.
  await inputMode(page).selectOption("tps");
  await expect(sokphahToggle(page)).toBeDisabled();
  await expect(sokphahPanel(page)).toBeHidden();
  await inputMode(page).selectOption("poj");
  await expect(sokphahToggle(page)).toBeEnabled();
  await expect(sokphahToggle(page)).toBeChecked();
  await expect(sokphahPanel(page)).toBeVisible();
});

test("D11 passive/focused candidate cycle: ArrowDown focuses, digit picks, Escape unfocuses then cancels", async ({
  page,
}) => {
  const editor = await open(page, { settings: { sokphahEnabled: true } });
  await editor.pressSequentially("tj5");
  await expect(panel(page)).toBeVisible();
  await expect(candidates(page).first().locator(".index")).toHaveText("");

  // ArrowDown focuses and shows 1..9 slot labels.
  await editor.press("ArrowDown");
  await expect(candidates(page).first().locator(".index")).toHaveText("1");

  // First Escape returns to passive typing without discarding preedit.
  await editor.press("Escape");
  await expect(candidates(page).first().locator(".index")).toHaveText("");
  await expect(preedit(page)).toHaveText("tj5|");

  // Focus again and pick slot 1 with digit `1`.
  await editor.press("Tab");
  await expect(candidates(page).first().locator(".index")).toHaveText("1");
  const firstHanji =
    (await candidates(page).first().locator(".text").textContent()) ?? "";
  await editor.press("1");
  await expectText(editor, firstHanji);

  // Focus then double Escape cancels the composition.
  await editor.pressSequentially("tj5");
  await expect(candidates(page).nth(0).locator(".index")).toHaveText("");
  await expect(candidates(page).nth(1).locator(".index")).toHaveText(";");
  await expect(candidates(page).nth(2).locator(".index")).toHaveText("'");
  await expect(candidates(page).nth(3).locator(".index")).toHaveText("");
  await editor.press("ArrowDown");
  await expect(candidates(page).first().locator(".index")).toHaveText("1");
  await editor.press("Escape");
  await expect(preedit(page)).toHaveText("tj5|");
  await editor.press("Escape");
  await expect(panel(page)).toBeHidden();
  await expect(preedit(page)).toBeHidden();

  // Passive `;` commits the 2nd candidate, `'` commits the 3rd, and idle `;` inserts `；`.
  await editor.pressSequentially("tj5");
  await expect(candidates(page).nth(1).locator(".index")).toHaveText(";");
  const secondHanji =
    (await candidates(page).nth(1).locator(".text").textContent()) ?? "";
  await editor.press(";");
  await expectText(editor, `${firstHanji}${secondHanji}`);

  await editor.pressSequentially("tj5");
  await expect(candidates(page).nth(2).locator(".index")).toHaveText("'");
  const thirdHanji =
    (await candidates(page).nth(2).locator(".text").textContent()) ?? "";
  await editor.press("'");
  await expectText(editor, `${firstHanji}${secondHanji}${thirdHanji}`);

  await editor.press(";");
  await expectText(editor, `${firstHanji}${secondHanji}${thirdHanji}；`);
});

test("toggles the sok-phah mini keyboard and clicks caps without losing editor focus", async ({
  page,
}) => {
  await open(page, { settings: { sokphahEnabled: true } });
  await expect(sokphahPanel(page)).toBeHidden();
  await sokphahSetting(page).check();
  await expect(sokphahPanel(page)).toBeVisible();
  await expect(sokphahCap(page, "c")).toContainText("ts");
  await expect(sokphahPanel(page)).toContainText("iau=qu");

  await sokphahCap(page, "t").click();
  await sokphahCap(page, "j").click();
  await sokphahCap(page, "5").click();
  await expect(preedit(page)).toHaveText("tj5|");
  await expect(
    page.evaluate(() => document.activeElement?.closest("#sokphah-keyboard")),
  ).resolves.toBeNull();
});
