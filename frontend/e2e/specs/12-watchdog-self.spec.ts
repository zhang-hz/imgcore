// frontend/e2e/specs/12-watchdog-self.spec.ts — 监控器自测（证明检测器算法工作）。
// brief（playwright 语法）适配说明（迁移至 vitest + WebDriver 后的真实行为）：
//  - M1 console.error：WebDriver 无控制台事件通道（adapter.ts page.on('console') 为
//    no-op）——实测断言通道为空（文档化差距）；错误级强制的真实面 = __E2E_LOG_STREAM
//    + LogMonitor(M7) + afterEach 全局 AND（由本 spec 的 M7 / degraded 测试逐一证明）
//  - M8：用直接实例（stallMs=1500）验证算法——武装实例为 10s 默认，不适合测试时长
//  - M9：直接实例 + DOM 插入 toast-item（真实选择器）；武装实例同算法（工厂共享类）
//  - degraded：expectErrors() 豁免下断言流内可见 + LogMonitor.hasDegraded()；强制执行
//    机制由末测试用 it.fails 证明（未豁免 → afterEach AND 抛错 → 测试预期失败）
//    —— session.ts 的 afterEach 已改为 finally 清理，预期失败路径不会泄漏 watchdogs
import { describe, it, expect } from 'vitest';
import { page, expectPoll, expectErrors } from '../helpers/session';
import { ConsoleMonitor } from '../watchdog/ConsoleMonitor';
import { LogMonitor } from '../monitors/LogMonitor';
import { EventStallMonitor } from '../monitors/EventStallMonitor';
import { UnexpectedToastMonitor } from '../monitors/UnexpectedToastMonitor';

describe('12: 监控器自测（证明检测器工作）', () => {
  it('M1: console.error 通道（WebDriver 无控制台事件——文档化差距）', async () => {
    // 1) 页面内真实执行 console.error（无异常、不打断测试）
    await page.evaluate(() => console.error('M1 self-test'));
    // 2) 通道实测：WebDriver 适配层 page.on('console') 为 no-op（adapter.ts 头注）——
    //    ConsoleMonitor 静态缓冲区不出现该条目（诚实断言框架的观测面）
    const buffer = ConsoleMonitor.getBuffer();
    expect(buffer.some((e) => e.text.includes('M1 self-test'))).toBe(false);
    // 3) 文档化：M1 在 WebDriver 框架下不可观测（无事件订阅通道）；错误级强制的
    //    等价真实面 = __E2E_LOG_STREAM + LogMonitor(M7) + afterEach 全局 AND
    //    （由本 spec 的 M7 / degraded 测试逐一证明）
  });

  it('M7: error 级日志被 LogMonitor 捕获（useLogStore 注入）', async () => {
    expectErrors(); // 注入的是真实 error 级条目——豁免 afterEach 全局 AND
    const monitor = new LogMonitor();
    await monitor.start(page);
    await page.evaluate(() => {
      const w = window as unknown as {
        __stores?: { useLogStore?: { getState: () => { add: (e: object) => void } } };
      };
      w.__stores?.useLogStore?.getState().add({ level: 'error', code: 'decode_error', message: 'self-test' });
    });
    await expectPoll(() => monitor.getCount('decode_error'), (n) => n >= 1, 5_000);
    expect(monitor.hasErrorLevel()).toBe(true);
    const inStream = await page.evaluate(() =>
      (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string }> })
        .__E2E_LOG_STREAM?.some((e) => e.code === 'decode_error') ?? false);
    expect(inStream).toBe(true);
    await monitor.stop();
  });

  it('M8: 事件停滞检测（直接实例 stallMs=1500）', async () => {
    const monitor = new EventStallMonitor({ stallMs: 1500 });
    await monitor.start(page);
    // 注入停滞状态：batch_progress running 且 done 不再推进（流契约：kind/state/done）
    await page.evaluate(() => {
      (window as unknown as { __E2E_LOG_STREAM?: Array<object> }).__E2E_LOG_STREAM?.push({
        kind: 'batch_progress',
        state: 'running',
        done: 1,
        total: 10,
        level: 'info',
        code: 'batch_progress',
        message: 'stall self-test',
        ts: Date.now(),
      });
    });
    // 停滞计时只在 done 变化时重置（EventStallMonitor 实现说明）→ 2 个轮询周期后触发
    await expectPoll(() => monitor.isTriggered(), (v) => v === true, 6_000);
    expect(monitor.getReason()?.type).toBe('STALL');
    await monitor.stop();
  });

  it('M9: 未预期 toast 触发（直接实例）', async () => {
    const monitor = new UnexpectedToastMonitor();
    await monitor.start(page);
    await page.evaluate(() => {
      document.body.insertAdjacentHTML('beforeend', '<div data-testid="toast-item">unexpected self-test</div>');
    });
    await expectPoll(() => monitor.isTriggered(), (v) => v === true, 5_000);
    // 清理注入节点（应用单实例跨测试共享 DOM）
    await page.evaluate(() => {
      const el = Array.from(document.querySelectorAll("[data-testid=\"toast-item\"]"))
        .find((n) => (n.textContent ?? '').includes('unexpected self-test'));
      el?.remove();
    });
    await monitor.stop();
  });

  it('degraded 注入 → LogMonitor 检出 + 流内可见（全局 afterEach 为执行者）', async () => {
    expectErrors(); // 豁免本测试的 afterEach AND（注入的就是 degraded 条目）
    const monitor = new LogMonitor();
    await monitor.start(page);
    await page.evaluate(() => {
      const w = window as unknown as {
        __stores?: { useLogStore?: { getState: () => { add: (e: object) => void } } };
      };
      w.__stores?.useLogStore?.getState().add({ level: 'warn', code: 'degraded', message: 'self-test' });
    });
    await expectPoll(() => monitor.hasDegraded(), (v) => v === true, 5_000);
    const inStream = await page.evaluate(() =>
      (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string }> })
        .__E2E_LOG_STREAM?.some((e) => e.code === 'degraded') ?? false);
    expect(inStream).toBe(true);
    await monitor.stop();
    // 文档化：未豁免时 afterEach 全局 AND（helpers/session.ts）抛 GLOBAL ASSERT FAILED
    // ——由下一测试（it.fails）实证执行机制
  });

  it.fails('degraded 注入 → 全局 afterEach 强制失败（未豁免）', async () => {
    // 本测试不调用 expectErrors()：注入后 afterEach AND 必须失败 → it.fails 预期该失败。
    // （session.ts afterEach 已改为 finally 清理——预期失败路径也会对称拆除 watchdogs）
    await page.evaluate(() => {
      const w = window as unknown as {
        __stores?: { useLogStore?: { getState: () => { add: (e: object) => void } } };
      };
      w.__stores?.useLogStore?.getState().add({ level: 'warn', code: 'degraded', message: 'self-test-enforcement' });
    });
    // 先证明注入确实进入流（正文真实断言；失败语义由 afterEach 提供）
    await expectPoll(
      () => page.evaluate(() =>
        (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string; message?: string }> })
          .__E2E_LOG_STREAM?.some((e) => e.code === 'degraded' && e.message === 'self-test-enforcement') ?? false),
      (v) => v === true,
      5_000,
    );
  });
});
