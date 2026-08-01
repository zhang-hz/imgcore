// frontend/e2e/helpers/assertions.ts — 兼容层：旧 spec 断言助手 → webdriver/expect 轮询实现
import type { E2EPage as Page } from '../webdriver/adapter';
import { expectVisible, expectNotVisible, expectCount, expectText } from '../webdriver/expect';
import { expectPoll } from '../webdriver/expect';
import { inputValue } from './ui';
import { expectNoLogEntry } from '../actions/asserts';
import { SEL } from '../selectors';

export async function expectElementVisible(page: Page, selector: string, timeout = 5000) {
  await expectVisible(page, selector, timeout);
}

export async function expectElementNotVisible(page: Page, selector: string) {
  await expectNotVisible(page, selector);
}

export async function expectTextContent(page: Page, selector: string, text: string | RegExp) {
  await expectText(page, selector, text);
}

export async function expectValue(page: Page, selector: string, value: string) {
  await expectPoll(() => inputValue(page, selector), (v) => v === value, 5_000);
}

export async function expectCountOf(page: Page, selector: string, count: number) {
  await expectCount(page, selector, count);
}

export async function expectAttribute(
  page: Page, selector: string, attr: string, value: string | RegExp
) {
  await expectPoll(
    () => page.locator(selector).attr(attr),
    (v) => (typeof value === 'string' ? v === value : v !== null && value.test(v)),
    5_000,
  );
}

/** 错误 toast 断言（真实 DOM：toast-item，非旧的 error-toast） */
export async function expectToastError(page: Page, contains: string) {
  await expectText(page, SEL.toastItem, contains);
}

export { expectNoLogEntry };
