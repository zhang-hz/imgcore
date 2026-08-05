// frontend/e2e/webdriver/adapter.ts — Playwright 兼容适配层（selenium-webdriver + tauri-driver）。
// 目标：框架层（actions/sequences/monitors/helpers）以最小改动迁移 —— 把
// `import { Page } from '@playwright/test'` 换成 `import type { E2EPage as Page } from '../webdriver/adapter'`。
// 实现方式：tauri-driver 是标准 WebDriver 服务端（:4444），selenium-webdriver 是官方 WebDriver 客户端；
// 本文件把 selenium 的 WebElement/WebDriver API 包成 Playwright 风格的 locator/page 表面。
// 已知差异（有意为之，见 report）：
//  - page.on('console'|'pageerror'|'crash') 为 no-op：WebDriver 无事件订阅通道；
//    控制台/关键字/停滞等监控改经真实可达通道——向页面注入 console 钩子 +
//    游标轮询 __E2E_LOG_STREAM（M1/M4/M5/M7/M8 同模式），审计 F26 修复后非死监控。
//  - page.exposeFunction：经 WebDriver execute 注入页面 window 函数（真实注入），
//    但 WebDriver 无法跨进程回调 Node——注入的函数把调用参数写入
//    __E2E_LOG_STREAM（code='exposed_fn'），调用方经流轮询观测（审计 F26）。
//  - page.goto 为 no-op：Tauri 应用已由 global-setup 启动并渲染完毕。
//  - 断言一律显式轮询（waitForVisible/waitForCount/expectPoll），无 Playwright auto-wait。
import { By, Builder, Capabilities, Key, WebDriver, WebElement } from 'selenium-webdriver';
import { existsSync, readFileSync } from 'fs';
import { resolve } from 'path';
import { fileURLToPath } from 'url';

// ---------------------------------------------------------------------------
// 类型表面（框架层只依赖这些）
// ---------------------------------------------------------------------------

export interface E2ELocator {
  click(): Promise<void>;
  fill(value: string): Promise<void>;
  count(): Promise<number>;               // 命中数（0 表示不存在）
  isVisible(): Promise<boolean>;          // 存在 + displayed
  text(): Promise<string>;                // textContent（隐藏元素也有值，贴近 Playwright textContent）
  attr(name: string): Promise<string | null>;
  waitForVisible(timeoutMs: number): Promise<void>;
  waitForCount(n: number, timeoutMs: number): Promise<void>;
  // —— 扩展表面（actions/ 迁移用，贴近 Playwright locator API）——
  nth(idx: number): E2ELocator;
  first(): E2ELocator;
  or(other: E2ELocator): E2ELocator;
  filter(opts: { hasText?: string; has?: E2ELocator }): E2ELocator;
  locator(subSelector: string): E2ELocator;
  waitFor(opts: { state: 'visible' | 'hidden' | 'attached'; timeout?: number }): Promise<void>;
  setInputFiles(paths: string[]): Promise<void>;
  dragTo(target: E2ELocator): Promise<void>;
}

export interface E2EPage {
  locator(selector: string): E2ELocator;
  evaluate<T = unknown>(fn: string | ((...args: any[]) => T), ...args: any[]): Promise<T>;
  click(selector: string): Promise<void>;              // 页面级快捷方式（BehaviorMonitor 使用）
  fill(selector: string, value: string): Promise<void>; // 页面级快捷方式（Watchdog.expectSliderUpdatesPreview 使用）
  waitForFunction<T = unknown>(fn: (...args: any[]) => T, ...args: any[]): Promise<T>;
  goto(url: string): Promise<void>;                    // no-op：Tauri 应用已加载
  wait(ms: number): Promise<void>;
  keyboard: { press(key: string): Promise<void> };
  on(event: string, handler: unknown): void;           // no-op（WebDriver 无事件订阅）
  removeListener(event: string, handler: unknown): void; // no-op（与 on 对称，ConsoleMonitor 清理用）
  exposeFunction(name: string, fn: unknown): Promise<void>; // 审计 F26：真实注入页面 window 函数（参数写入 __E2E_LOG_STREAM）
  driver: WebDriver;                                   // 原始访问（高级用法）
}

// ---------------------------------------------------------------------------
// 内部工具
// ---------------------------------------------------------------------------

const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

/** 元素引用失效/空文本类 WebDriver 错误（React 重渲染竞态）——可重查重试 */
function isStaleError(err: unknown): boolean {
  const msg = String(err);
  return (
    msg.includes('stale element') ||
    msg.includes('was not found') ||
    msg.includes('Missing text parameter') ||
    msg.includes('element not found') ||
    msg.includes('not focusable') ||
    msg.includes('not interactable') ||
    // 页面侧自检抛出的"元素已脱离文档"（fill 的 range JS 赋值路径——React
    // 重渲染已替换输入节点时，对旧节点的派发会静默丢失；显式抛错触发重查重试）
    msg.includes('ELEMENT_DETACHED')
  );
}

/** 轮询直到 predicate 为真或超时；超时抛错（含最后的值/错误）。 */
async function pollUntil<T>(
  fn: () => Promise<T> | T,
  predicate: (v: T) => boolean,
  timeoutMs: number,
  label: string,
  intervalMs = 200,
): Promise<T> {
  const deadline = Date.now() + timeoutMs;
  let last: T | undefined;
  let lastError: unknown;
  while (Date.now() < deadline) {
    try {
      last = await fn();
      lastError = undefined;
      if (predicate(last)) return last;
    } catch (err) {
      lastError = err;
    }
    await sleep(intervalMs);
  }
  const lastStr = (() => {
    try { return JSON.stringify(last); } catch { return String(last); }
  })();
  throw new Error(
    `${label} 超时（${timeoutMs}ms）；最后值: ${lastStr}${lastError ? `；最后错误: ${lastError}` : ''}`,
  );
}

/** 元素查找/定位策略：CSS 选择器 或 已解析的 WebElement。 */
type ElementResolver = () => Promise<WebElement>;

class WebDriverLocator implements E2ELocator {
  private readonly element: WebElement | null = null;
  private readonly selector: string | null = null;
  private readonly customResolver: ElementResolver | null = null;

  constructor(
    private readonly page: E2EPageImpl,
    opts: { selector?: string; element?: WebElement; resolver?: ElementResolver },
  ) {
    this.selector = opts.selector ?? null;
    this.element = opts.element ?? null;
    this.customResolver = opts.resolver ?? null;
  }

  private css(): string {
    if (!this.selector) throw new Error('该 locator 无 CSS 选择器（element/resolver 形态），不支持此操作');
    return this.selector;
  }

  private async findEl(): Promise<WebElement> {
    if (this.customResolver) return this.customResolver();
    if (this.element) return this.element;
    return this.page.driver.findElement(By.css(this.css()));
  }

  private async findEls(): Promise<WebElement[]> {
    if (this.customResolver) {
      const el = await this.customResolver().catch(() => null);
      return el ? [el] : [];
    }
    if (this.element) return [this.element];
    return this.page.driver.findElements(By.css(this.css()));
  }

  async click(): Promise<void> {
    // React 重渲染竞态（StaleElementReferenceError）→ 重查重试
    for (let attempt = 0; ; attempt++) {
      try {
        await (await this.findEl()).click();
        return;
      } catch (err) {
        if (attempt >= 2 || !isStaleError(err)) throw err;
      }
    }
  }

  async fill(value: string): Promise<void> {
    const text = String(value);
    for (let attempt = 0; ; attempt++) {
      try {
        const el = await this.findEl();
        const tag = await el.getTagName().catch(() => '');
        const type = await el.getAttribute('type').catch(() => '');
        if (tag === 'input' && type === 'range') {
          // WebDriver 无法直接给 range input sendKeys（浏览器语义）；走 JS 赋值 + 事件派发。
          // isConnected 自检：React 重渲染可能已把旧节点替换为新的——对脱离文档的
          // 节点派发事件不会到达 React 根部（静默丢失，实测 10-backend-real FP2 参数
          // 写入竞态）；显式抛 ELEMENT_DETACHED 由调用方重查重试。
          await this.page.driver.executeScript(
            'const el = arguments[0];' +
              "if (!el.isConnected) throw new Error('ELEMENT_DETACHED');" +
              'el.value = String(arguments[1]);' +
              "el.dispatchEvent(new Event('input', { bubbles: true }));" +
              "el.dispatchEvent(new Event('change', { bubbles: true }));",
            el,
            text,
          );
          return;
        }
        if (text.length === 0) {
          // 空值：全选 + Backspace（真实按键 → React onChange 触发；
          // WebKit 拒绝 sendKeys('')——"Missing text parameter"；
          // clear()/JS value+dispatch 实测不触发 React onChange）
          await el.sendKeys(Key.chord(Key.CONTROL, 'a'), Key.BACK_SPACE);
          return;
        }
        await el.clear().catch(() => { /* 非可编辑元素忽略 */ });
        await el.sendKeys(text);
        return;
      } catch (err) {
        if (attempt >= 2 || !isStaleError(err)) throw err;
        // React 重渲染替换输入节点：稍候重查（范围 ~100-400ms 的 schema/面板重渲染）
        await sleep(250);
      }
    }
  }

  async count(): Promise<number> {
    return (await this.findEls()).length;
  }

  async isVisible(): Promise<boolean> {
    const els = await this.findEls();
    if (els.length === 0) return false;
    return els[0].isDisplayed().catch(() => false);
  }

  async text(): Promise<string> {
    const el = await this.findEl();
    const t = await this.page.driver.executeScript<string>(
      'return arguments[0] ? (arguments[0].textContent ?? "") : "";',
      el,
    );
    return t ?? '';
  }

  async attr(name: string): Promise<string | null> {
    const el = await this.findEl();
    const v = await this.page.driver.executeScript<string | null>(
      'return arguments[0].getAttribute(arguments[1]);',
      el,
      name,
    );
    return v ?? null;
  }

  async waitForVisible(timeoutMs: number): Promise<void> {
    await pollUntil(() => this.isVisible(), (v) => v, timeoutMs, `等待可见: ${this.selector ?? '<element>'}`);
  }

  async waitForCount(n: number, timeoutMs: number): Promise<void> {
    await pollUntil(() => this.count(), (c) => c === n, timeoutMs, `等待数量=${n}: ${this.selector ?? '<element>'}`);
  }

  // —— 扩展表面 ——

  nth(idx: number): E2ELocator {
    // executeScript 返回元素引用 → selenium 自动包装为 WebElement
    return new WebDriverLocator(this.page, {
      resolver: async () => {
        const el = await this.page.driver.executeScript<unknown>(
          'const els = document.querySelectorAll(arguments[0]); return els[arguments[1]] ?? null;',
          this.css(),
          idx,
        );
        if (!el) throw new Error(`nth(${idx}) 无匹配: ${this.css()}`);
        return el as WebElement;
      },
    });
  }

  first(): E2ELocator {
    return this.nth(0);
  }

  or(other: E2ELocator): E2ELocator {
    if (this.selector && other instanceof WebDriverLocator && other.selector) {
      // CSS 并集 = DOM 顺序第一个命中（Playwright .or().first() 的既有用法语义一致）
      return new WebDriverLocator(this.page, { selector: `${this.selector}, ${other.selector}` });
    }
    return new WebDriverLocator(this.page, {
      resolver: async () => {
        try { return await this.findEl(); } catch { return (other as WebDriverLocator).findEl(); }
      },
    });
  }

  filter(opts: { hasText?: string; has?: E2ELocator }): E2ELocator {
    return new WebDriverLocator(this.page, {
      resolver: async () => {
        const el = await this.page.driver.executeScript<unknown>(
          `const q = arguments[0];
           const text = arguments[1];
           const els = Array.from(document.querySelectorAll(q));
           const hit = els.find((el) => {
             const okText = text === null || (el.textContent ?? '').includes(text);
             return okText;
           });
           return hit ?? null;`,
          this.css(),
          opts.hasText ?? null,
        );
        if (!el) throw new Error(`filter 无匹配: ${this.css()}${opts.hasText ? ` hasText=${opts.hasText}` : ''}`);
        return el as WebElement;
      },
    });
  }

  locator(subSelector: string): E2ELocator {
    if (!this.selector) throw new Error('元素形态 locator 不支持子级 locator()');
    return new WebDriverLocator(this.page, { selector: `${this.selector} ${subSelector}` });
  }

  async waitFor(opts: { state: 'visible' | 'hidden' | 'attached'; timeout?: number }): Promise<void> {
    const timeout = opts.timeout ?? 5_000;
    if (opts.state === 'visible') return this.waitForVisible(timeout);
    if (opts.state === 'attached') {
      await pollUntil(() => this.count(), (c) => c > 0, timeout, `等待附加: ${this.selector ?? '<element>'}`);
      return;
    }
    // hidden
    await pollUntil(() => this.isVisible(), (v) => !v, timeout, `等待隐藏: ${this.selector ?? '<element>'}`);
  }

  async setInputFiles(paths: string[]): Promise<void> {
    // WebDriver 对 <input type=file> sendKeys 绝对路径即选择文件（WebKitGTK 支持）
    const el = await this.findEl();
    await el.sendKeys(paths.join('\n'));
  }

  async dragTo(target: E2ELocator): Promise<void> {
    const src = await this.findEl();
    const dst = await (target as WebDriverLocator).findEl();
    await this.page.driver.actions({ async: true }).dragAndDrop(src, dst).perform();
  }
}

// ---------------------------------------------------------------------------
// E2EPage 实现
// ---------------------------------------------------------------------------

const KEY_MAP: Record<string, string> = {
  Control: Key.CONTROL,
  Enter: Key.ENTER,
  Delete: Key.DELETE,
  Shift: Key.SHIFT,
  Alt: Key.ALT,
  Meta: Key.META,
  Escape: Key.ESCAPE,
  Tab: Key.TAB,
  Backspace: Key.BACK_SPACE,
  ArrowUp: Key.ARROW_UP,
  ArrowDown: Key.ARROW_DOWN,
  ArrowLeft: Key.ARROW_LEFT,
  ArrowRight: Key.ARROW_RIGHT,
  Home: Key.HOME,
  End: Key.END,
  PageUp: Key.PAGE_UP,
  PageDown: Key.PAGE_DOWN,
  F1: Key.F1, F2: Key.F2, F3: Key.F3, F4: Key.F4, F5: Key.F5, F6: Key.F6,
  F7: Key.F7, F8: Key.F8, F9: Key.F9, F10: Key.F10, F11: Key.F11, F12: Key.F12,
};

class E2EPageImpl implements E2EPage {
  readonly driver: WebDriver;

  constructor(driver: WebDriver) {
    this.driver = driver;
  }

  locator(selector: string): E2ELocator {
    return new WebDriverLocator(this, { selector });
  }

  async evaluate<T = unknown>(fn: string | ((...args: any[]) => T), ...args: any[]): Promise<T> {
    // selenium 的 executeScript 接受 string 或 Function（内部 toString 包装成
    // `return (fn).apply(null, arguments)`，与 Playwright 序列化方式一致）；
    // 参数经 W3C 协议 JSON 序列化（元素引用由 selenium 自动处理）。
    // WebKit 间歇性 "Could not parse script result"（序列化失败）→ 重试
    for (let attempt = 0; ; attempt++) {
      try {
        return await this.driver.executeScript(fn as never, ...args) as T;
      } catch (err) {
        if (attempt >= 2 || !String(err).includes('Could not parse script result')) throw err;
        await sleep(300);
      }
    }
  }

  async click(selector: string): Promise<void> {
    await this.locator(selector).click();
  }

  async fill(selector: string, value: string): Promise<void> {
    await this.locator(selector).fill(value);
  }

  async waitForFunction<T = unknown>(fn: (...args: any[]) => T, ...args: any[]): Promise<T> {
    // 兼容 Playwright 形态：最后参数为 { timeout } 选项对象（Watchdog 既有用法）
    let timeout = 3_000;
    let callArgs = args;
    if (args.length > 0 && typeof args[args.length - 1] === 'object' && args[args.length - 1] !== null) {
      const maybeOpts = args[args.length - 1] as { timeout?: number };
      if (typeof maybeOpts.timeout === 'number') {
        timeout = maybeOpts.timeout;
        callArgs = args.slice(0, -1);
      }
    }
    const result = await pollUntil(
      () => this.driver.executeScript(fn as never, ...callArgs) as Promise<T>,
      (v) => Boolean(v),
      timeout,
      'waitForFunction',
    );
    return result;
  }

  async goto(_url: string): Promise<void> {
    // no-op：Tauri 应用由 global-setup 启动并已渲染（WebDriver 无跨窗口导航语义）
  }

  async wait(ms: number): Promise<void> {
    await sleep(ms);
  }

  keyboard = {
    press: async (key: string): Promise<void> => {
      const parts = key.split('+').map((k) => k.trim());
      const mapped = parts.map((k) => KEY_MAP[k] ?? k);
      const action = this.driver.actions({ async: true });
      for (const k of mapped.slice(0, -1)) action.keyDown(k);
      action.sendKeys(mapped[mapped.length - 1]);
      for (const k of mapped.slice(0, -1)) action.keyUp(k);
      await action.perform();
    },
  };

  on(_event: string, _handler: unknown): void {
    // no-op：WebDriver 无事件订阅通道（控制台错误由 M7 LogMonitor 轮询兜底）
  }

  removeListener(_event: string, _handler: unknown): void {
    // no-op：与 on() 对称（ConsoleMonitor.stop 的清理调用）
  }

  async exposeFunction(name: string, _fn: unknown): Promise<void> {
    // 审计 F26：由 no-op 改为真实注入——WebDriver 经 execute 注入页面 window 函数；
    // 但 WebDriver 无法跨进程回调 Node，注入函数把调用参数写入 __E2E_LOG_STREAM
    // （code='exposed_fn'），调用方经流轮询观测（DOMMonitor 已改走 stream 上报，
    // 此实现供兼容层语义完整：window[name] 真实存在且调用可观测）。
    await this.evaluate((fnName: string) => {
      const w = window as unknown as Record<string, unknown>;
      if (typeof w[fnName] === 'function') return;
      w[fnName] = (...args: unknown[]) => {
        const stream = (window as unknown as { __E2E_LOG_STREAM?: Array<Record<string, unknown>> }).__E2E_LOG_STREAM;
        if (Array.isArray(stream)) {
          stream.push({
            ts: Date.now(), source: 'frontend', level: 'warn',
            code: 'exposed_fn', message: `${fnName}: ${args.map((a) => {
              try { return JSON.stringify(a); } catch { return String(a); }
            }).join(',')}`,
          });
        }
      };
    }, name).catch(() => { /* 页面不可用期间忽略 */ });
  }
}

// ---------------------------------------------------------------------------
// 会话管理
// ---------------------------------------------------------------------------

/** 读取 global-setup 写入的状态文件（binaryPath 等）；不存在返回 null。 */
function readStateFile(): { binaryPath?: string } | null {
  const here = fileURLToPath(new URL('.', import.meta.url));
  const stateFile = resolve(here, '..', '.e2e-state.json');
  try {
    if (!existsSync(stateFile)) return null;
    return JSON.parse(readFileSync(stateFile, 'utf-8')) as { binaryPath?: string };
  } catch {
    return null;
  }
}

/**
 * 连接 tauri-driver（:4444）并建立 WebDriver 会话。
 * tauri:options.application 指向 global-setup 解压的二进制；应用已运行时驱动直接 attach
 * （Task 11 已验证的路径：带 application capability 的 POST /session 返回 sessionId）。
 */
export async function createTauriSession(): Promise<E2EPage> {
  const state = readStateFile();
  const caps = new Capabilities();
  caps.set('tauri:options', { application: state?.binaryPath ?? '' });

  // 实测（curl 探测，见 task-11-migration-part1-report）：tauri-driver 的能力匹配
  // 拒绝 browserName=tauri（"Failed to match capabilities"），接受 browserName=wry
  // （返回 capabilities 亦为 wry）；不传 browserName 也可，但 selenium 4.x build()
  // 要求 browserName 必须为 string。注意调用顺序：withCapabilities 会整体替换
  // capabilities（其后的 forBrowser 才写 browserName）。
  const builder = new Builder()
    .usingServer('http://localhost:4444')
    .withCapabilities(caps)
    .forBrowser('wry');

  let driver: WebDriver;
  try {
    driver = await builder.build();
  } catch (err) {
    throw new Error(
      `selenium-webdriver 无法在 :4444 创建 tauri-driver 会话（tauri-driver 未启动或应用未 attach）: ${String(err)}`,
    );
  }
  return new E2EPageImpl(driver);
}

/** 关闭 WebDriver 会话（驱动/应用由 global-teardown 负责终止）。 */
export async function closeSession(page: E2EPage): Promise<void> {
  try {
    await page.driver.quit();
  } catch {
    // 会话已死，忽略
  }
}
