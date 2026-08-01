// frontend/e2e/monitors/WatchdogFactory.ts
import type { E2EPage as Page } from '../webdriver/adapter';
import { Watchdog } from '../watchdog/Watchdog';
import { BaseMonitor } from '../watchdog/Watchdog';
import { LogMonitor } from './LogMonitor';
import { EventStallMonitor } from './EventStallMonitor';
import { UnexpectedToastMonitor } from './UnexpectedToastMonitor';

/**
 * 全量装配 M1-M9：Watchdog.arm() 启动 M1-M6（watchdog/ 零改动），
 * 工厂负责追加 M7-M9 并管理其生命周期：
 *  - 新 monitor 不进入 Watchdog 内部 monitors 数组（私有字段，不改 watchdog/），
 *    由工厂自己的 tick 轮询其触发态，命中时 forward 到 watchdog.forceTerminate
 *    （触发 onTerminate 回调 → fixture 终止测试）。
 */
export async function armFullWatchdog(page: Page): Promise<Watchdog> {
  const watchdog = new Watchdog(page);
  await watchdog.arm(); // M1-M6

  const extra = [new LogMonitor(), new EventStallMonitor(), new UnexpectedToastMonitor()];
  for (const m of extra) await m.start(page);

  // 工厂侧 tick：把 M7-M9 的触发转发给 Watchdog（不触碰 watchdog/ 内部实现）
  const tick = setInterval(async () => {
    for (const m of extra) {
      if (m.isTriggered()) {
        await watchdog.forceTerminate(m.getReason());
        return;
      }
    }
  }, 500);
  (tick as unknown as { unref?: () => void }).unref?.();

  (watchdog as any).__extraMonitors = extra;
  (watchdog as any).__extraTick = tick;
  (page as any).__watchdog = watchdog;
  return watchdog;
}

/** 对称拆除：停掉 M7-M9 + 工厂 tick；Watchdog 自身用其 disarm() */
export async function disarmFullWatchdog(watchdog: Watchdog, page: Page): Promise<void> {
  const extra: BaseMonitor[] = (watchdog as any).__extraMonitors ?? [];
  const tick: ReturnType<typeof setInterval> | undefined = (watchdog as any).__extraTick;
  if (tick) clearInterval(tick);
  for (const m of extra) await m.stop();
  await watchdog.disarm();
  if ((page as any).__watchdog === watchdog) delete (page as any).__watchdog;
}
