import type { E2EPage as Page } from '../webdriver/adapter';
import { BehaviorMonitor } from '../watchdog/BehaviorMonitor';
import { Watchdog } from '../watchdog/Watchdog';

export async function expectNoSilentDegradation(
  page: Page,
  watchdog: Watchdog,
  operation: () => Promise<void>,
  label: string
) {
  const monitor = new BehaviorMonitor();
  await monitor.start(page);
  await monitor.expectResponsive(page, operation, label);
  await monitor.stop();
}

export async function expectPreviewResponds(
  page: Page,
  watchdog: Watchdog,
  sliderSelector: string,
  previewSelector: string,
  value: string
) {
  await watchdog.expectSliderUpdatesPreview(sliderSelector, previewSelector, value);
}
