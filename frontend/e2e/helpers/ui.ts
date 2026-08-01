// frontend/e2e/helpers/ui.ts — 页面交互小工具（WebDriver 合成点击在部分场景落点异常，
// 见 task-11-migration-part2-report；JS 原生 click 走真实 React onClick 处理器）。
import type { E2EPage } from '../webdriver/adapter';

/** 以 JS 原生 click 触发元素（React 合成事件链路为真实路径） */
export async function jsClick(page: E2EPage, sel: string): Promise<void> {
  const hit = await page.evaluate((s: string) => {
    const el = document.querySelector(s) as HTMLElement | null;
    if (!el) return false;
    el.click();
    return true;
  }, sel);
  if (!hit) throw new Error(`jsClick: 选择器未命中 ${sel}`);
}

/** 读取 input/select 当前值（React 受控组件以 property 持有值，getAttribute 拿不到） */
export async function inputValue(page: E2EPage, sel: string): Promise<string> {
  return page.evaluate((s: string) => {
    const el = document.querySelector(s) as HTMLInputElement | HTMLSelectElement | null;
    return el ? el.value : '';
  }, sel);
}

/** Ctrl+单击（MouseEvent ctrlKey 模拟——ImageCard 多选真实路径） */
export async function ctrlClick(page: E2EPage, sel: string): Promise<void> {
  const hit = await page.evaluate((s: string) => {
    const el = document.querySelector(s) as HTMLElement | null;
    if (!el) return false;
    el.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, view: window, ctrlKey: true }));
    return true;
  }, sel);
  if (!hit) throw new Error(`ctrlClick: 选择器未命中 ${sel}`);
}

/** 设置 select 值并派发 change（React 受控 Select onChange 真实路径） */
export async function selectValue(page: E2EPage, sel: string, value: string): Promise<void> {
  const ok = await page.evaluate((s: string, v: string) => {
    const el = document.querySelector(s) as HTMLSelectElement | null;
    if (!el) return false;
    el.value = v;
    el.dispatchEvent(new Event('change', { bubbles: true }));
    return true;
  }, sel, value);
  if (!ok) throw new Error(`selectValue: 选择器未命中 ${sel}`);
}
