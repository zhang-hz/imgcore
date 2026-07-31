import { expect, Page } from '@playwright/test';
import { SEL } from '../selectors';
import { expectNoLogEntry } from '../actions/asserts';

export async function expectElementVisible(page: Page, selector: string, timeout = 5000) {
  await expect(page.locator(selector)).toBeVisible({ timeout });
}

export async function expectElementNotVisible(page: Page, selector: string) {
  await expect(page.locator(selector)).not.toBeVisible();
}

export async function expectTextContent(page: Page, selector: string, text: string | RegExp) {
  await expect(page.locator(selector)).toHaveText(text);
}

export async function expectValue(page: Page, selector: string, value: string) {
  await expect(page.locator(selector)).toHaveValue(value);
}

export async function expectCount(page: Page, selector: string, count: number) {
  await expect(page.locator(selector)).toHaveCount(count);
}

export async function expectAttribute(
  page: Page, selector: string, attr: string, value: string | RegExp
) {
  await expect(page.locator(selector)).toHaveAttribute(attr, value);
}

export async function expectToasterror(page: Page, contains: string) {
  await expect(page.locator(SEL.errorToast)).toContainText(contains);
}

export { expectNoLogEntry };
