// frontend/e2e/specs/12-watchdog-self.spec.ts — 监控器自测（证明检测器真实工作）。
// 审计 F26 后的真实接线（与监视器实现同契约）：
//  - M1 console.error：页面注入 console 钩子（window.__imgcore_console_hooked 幂等）
//    → console_error 条目进入 __E2E_LOG_STREAM → ConsoleMonitor 游标轮询捕获
//    （expectErrors() 豁免触发；hasConsoleErrors() 为真实捕获数据源）
//  - M4 DOM：MutationObserver 注入页面（幂等）→ 告警经 __E2E_LOG_STREAM
//    （code=dom_alert）上报 → DOMMonitor 游标轮询触发（不再依赖 no-op 的
//    exposeFunction）
//  - M7 error 级日志：LogMonitor 游标轮询 useLogStore 注入
//  - M8 停滞：EventStallMonitor 按真实流形状判定（code 前缀 batch_ + 批次
//    指纹推进；__E2E_LOG_STREAM 无 kind/state/done 字段）
//  - M9 未预期 toast：按内容文本匹配（期望集合子串 + expectErrors 时
//    "Command failed" 属预期）
//  - 强制执行：session afterEach 收集全部告警类型判失败（审计 F26）——
//    M4/M9 自测注入会触发会话装配的监控器 → afterEach 抛错 → it.fails 预期
import { describe, it, expect } from 'vitest';
import { page, expectPoll, expectErrors } from '../helpers/session';
import { ConsoleMonitor } from '../watchdog/ConsoleMonitor';
import { LogMonitor } from '../monitors/LogMonitor';
import { EventStallMonitor } from '../monitors/EventStallMonitor';

describe('12: 监控器自测（证明检测器工作）', () => {
  it('M1: console.error 被页面钩子捕获并进入日志流（expectErrors 豁免）', async () => {
    expectErrors(); // 注入的是真实 error 级 console——豁免会话 M1 触发
    const monitor = new ConsoleMonitor();
    await monitor.start(page);
    // 页面内真实执行 console.error（真实钩子捕获，非 no-op 通道）
    await page.evaluate(() => console.error('M1 self-test'));
    await expectPoll(() => monitor.hasConsoleErrors(), (v) => v === true, 5_000);
    // 捕获内容进入 __E2E_LOG_STREAM（真实通道，code=console_error）
    const inStream = await page.evaluate(() =>
      (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string; message?: string }> })
        .__E2E_LOG_STREAM?.some((e) => e.code === 'console_error' && (e.message ?? '').includes('M1 self-test')) ?? false);
    expect(inStream).toBe(true);
    await monitor.stop();
  });

  it.fails('console.error 未豁免 → 会话 M1 触发 → 全局 afterEach 强制失败', async () => {
    // 不调用 expectErrors()：页面 console.error 被会话装配的 M1 捕获并触发，
    // afterEach 收集告警判失败（审计 F26——真实告警不再被静默丢弃）。
    await page.evaluate(() => console.error('M1 self-test-enforcement'));
    // 正文真实断言：钩子捕获确实进入流（轮询窗口同时覆盖会话 M1 的 500ms 扫描）
    await expectPoll(
      () => page.evaluate(() =>
        (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string; message?: string }> })
          .__E2E_LOG_STREAM?.some((e) => e.code === 'console_error' && (e.message ?? '').includes('M1 self-test-enforcement')) ?? false),
      (v) => v === true,
      5_000,
    );
    // 确定性等待：会话装配的 M1 必须真实触发（告警落账）——消除监控器
    // 轮询周期与 afterEach 的竞态；afterEach 随即据此判失败
    await expectPoll(
      () => {
        const wd = (page as unknown as { __watchdog?: { getDegradationAlerts: () => unknown[] } }).__watchdog;
        return wd ? wd.getDegradationAlerts().length : 0;
      },
      (n) => n > 0,
      5_000,
    );
  });

  it.fails('M4: DOM 异常注入 → 流上报（code=dom_alert）→ 会话告警 → afterEach 强制失败', async () => {
    // 审计 F26：DOMMonitor 不再依赖 no-op 的 exposeFunction——MutationObserver
    // 告警经 __E2E_LOG_STREAM（code=dom_alert）上报，会话装配的 M4 游标轮询捕获
    // 并告警，afterEach 收集全部告警类型判失败。it.fails：正文断言注入经真实
    // 通道上报（若告警未到达流则正文失败）；若会话 M4 未告警则 afterEach 不抛
    // 错 → it.fails 预期失败落空 → 测试失败（双向证明）。
    await page.evaluate(() => {
      const el = document.createElement('div');
      el.setAttribute('data-error-boundary', '');
      el.textContent = 'boundary self-test';
      document.body.appendChild(el);
    });
    // 正文真实断言：告警确实经流上报（MutationObserver → dom_alert 条目）
    await expectPoll(
      () => page.evaluate(() =>
        (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string; message?: string }> })
          .__E2E_LOG_STREAM?.some((e) => e.code === 'dom_alert' && (e.message ?? '').includes('boundary self-test')) ?? false),
      (v) => v === true,
      5_000,
    );
    // 确定性等待：会话装配的 M4 必须真实触发（消除监控器轮询与 afterEach 的竞态）
    await expectPoll(
      () => {
        const wd = (page as unknown as { __watchdog?: { getDegradationAlerts: () => unknown[] } }).__watchdog;
        return wd ? wd.getDegradationAlerts().length : 0;
      },
      (n) => n > 0,
      5_000,
    );
    // 清理注入节点（应用单实例跨测试共享 DOM；告警已记录，不影响 afterEach 判失败）
    await page.evaluate(() => {
      const el = Array.from(document.querySelectorAll('[data-error-boundary]'))
        .find((n) => (n.textContent ?? '').includes('boundary self-test'));
      el?.remove();
    });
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

  it('M8: 事件停滞检测（直接实例 stallMs=1500，真实流形状）', async () => {
    const monitor = new EventStallMonitor({ stallMs: 1500 });
    await monitor.start(page);
    // 注入真实形状条目（LogEntry 契约：{ts, source, level, code, message}，
    // 无 kind/state/done——审计 F26 后停滞判定按 code 前缀 batch_ + 指纹推进）
    await page.evaluate(() => {
      const stream = (window as unknown as { __E2E_LOG_STREAM?: Array<object> }).__E2E_LOG_STREAM ?? [];
      stream.push({ ts: Date.now(), source: 'backend', level: 'info', code: 'batch_started', message: 'batch started' });
      stream.push({ ts: Date.now(), source: 'backend', level: 'info', code: 'decode_done', message: 'decode' });
      stream.push({ ts: Date.now(), source: 'backend', level: 'info', code: 'write_done', message: 'write' });
    });
    // 停滞计时只在推进变化时重置 → 2-3 个轮询周期后触发
    await expectPoll(() => monitor.isTriggered(), (v) => v === true, 8_000);
    expect(monitor.getReason()?.type).toBe('STALL');
    await monitor.stop();
  });

  it.fails('M9: 未预期 toast 注入 → 会话 M9 文本匹配告警 → afterEach 强制失败', async () => {
    // 审计 F26：M9 按 toast 内容文本匹配（非 testid）；会话装配的 M9 捕获该
    // 非预期 toast 并告警，afterEach 收集全部告警类型判失败。it.fails：正文
    // 断言注入确实在 DOM（若会话 M9 未告警则 afterEach 不抛错 → 预期失败落空
    // → 测试失败，双向证明）。
    await page.evaluate(() => {
      document.body.insertAdjacentHTML('beforeend', '<div data-testid="toast-item">unexpected self-test</div>');
    });
    await expectPoll(
      () => page.evaluate(() =>
        Array.from(document.querySelectorAll('[data-testid="toast-item"]'))
          .some((el) => (el.textContent ?? '').includes('unexpected self-test'))),
      (v) => v === true,
      5_000,
    );
    // 确定性等待：会话装配的 M9 必须真实触发（消除监控器轮询与 afterEach 的竞态）
    await expectPoll(
      () => {
        const wd = (page as unknown as { __watchdog?: { getDegradationAlerts: () => unknown[] } }).__watchdog;
        return wd ? wd.getDegradationAlerts().length : 0;
      },
      (n) => n > 0,
      5_000,
    );
    // 清理注入节点（必须：toast-item 常驻 DOM 会触发后续所有测试的会话 M9）
    await page.evaluate(() => {
      const el = Array.from(document.querySelectorAll('[data-testid="toast-item"]'))
        .find((n) => (n.textContent ?? '').includes('unexpected self-test'));
      el?.remove();
    });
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
