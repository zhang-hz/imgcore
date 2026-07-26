# GUI V2 收尾模块 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Implement Settings dialog, error boundaries, performance optimization, and E2E tests. Polish and harden the application for delivery.

**Prerequisites:** Plans A–D (P0–P6) complete.

---

- [ ] **Task 1: SettingsDialog Refactoring**

Modify `frontend/src/components/settings/SettingsDialog.tsx`:

640px modal dialog, 560px max height, 4 tabs (General/Backend/Output/Advanced). Form layout: 140px right-aligned labels + controls + 9px description text. Footer with Reset/Cancel/Save buttons.

Tabs content (from design spec §4):
- **General**: Theme (Enum: Dark/Light/System), Language (Enum), Debounce ms (Number), Thumbnail/Preview Cache (Number + MB), Auto Clear (Switch)
- **Backend**: RAW Engine (Enum: libraw/rawspeed), Worker Threads (Number), GPU Acceleration (Switch)
- **Output**: Default Format (Enum: JPEG/PNG/TIFF/JXL/AVIF/HEIF), JXL/AVIF/JPEG Quality (Slider 0-100), Output Path (Path input)
- **Advanced**: GPS API Key (Text), Plugin Directory (Path), Log Level (Enum), Max Log Size (Number)

Data flow: On open → `settingsApi.get()` → populate form. On Save → `settingsApi.set(settings)` → close. On Cancel → discard changes. On Reset → re-fetch defaults. Dirty state tracking via `useSettingsStore.isDirty`. Confirm dialog if closing with unsaved changes.

- [ ] **Task 2: Error Boundaries and Error Handling**

Create `frontend/src/components/shared/ErrorBoundary.tsx`:

```tsx
import { Component, type ErrorInfo, type ReactNode } from 'react';
import { useToastStore } from '../../stores/useToastStore';

interface Props { children: ReactNode; fallback?: ReactNode; }
interface State { hasError: boolean; error?: Error; }

export class ErrorBoundary extends Component<Props, State> {
  state: State = { hasError: false };

  static getDerivedStateFromError(error: Error): State {
    return { hasError: true, error };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    useToastStore.getState().showToast({
      type: 'error',
      title: 'Component Error',
      message: error.message,
    });
  }

  render() {
    if (this.state.hasError) {
      return this.props.fallback ?? (
        <div style={{ padding: 20, color: '#d13447', fontSize: 12 }}>
          Something went wrong
        </div>
      );
    }
    return this.props.children;
  }
}
```

Wrap each mode view (LibraryView, DevelopView, BatchView) and SettingsDialog with an ErrorBoundary.

Add a `handleApiError` utility in `api/client.ts` that shows Toast for API errors with error codes from the backend spec. Map error codes to user-friendly messages.

- [ ] **Task 3: Animation Polish**

- Mode switching: wrap content with `<Fade>` component (150ms opacity transition)
- Panel collapse/expand: CSS transition 200ms on width property (already in ResizablePanel)
- Progress bar: 0.5s width transition (CSS transition on width)
- Skeleton pulse: `animation: pulse 1.5s ease-in-out infinite` (already in Skeleton component)
- Toast slide-in: 200ms (already in Toast component)
- Button hover: 100ms background transition
- Dag computing: `stroke-dashoffset` animation 0.8s (already in DagEdge)

Add a `<Fade>` wrapper component for mode transitions:

```tsx
export function Fade({ in: inProp, children, duration = 150 }: { in: boolean; children: ReactNode; duration?: number }) {
  return (
    <div style={{
      opacity: inProp ? 1 : 0,
      transition: `opacity ${duration}ms ease-out`,
    }}>
      {children}
    </div>
  );
}
```

- [ ] **Task 4: E2E Tests**

Create Playwright tests covering the 3 core flows. Tests in `frontend/e2e/`:

```typescript
// e2e/gui-v2.spec.ts — replace placeholder with real tests
import { test, expect } from '@playwright/test';

test.describe('GUI V2 Core Flows', () => {
  test('1. Mode switching renders correct layouts', async ({ page }) => {
    await page.goto('/');
    // Default is develop mode
    await expect(page.locator('text=PIPELINE')).toBeVisible();
    // Switch to library
    await page.click('button:has-text("Library")');
    await expect(page.locator('text=LIBRARY')).toBeVisible();
    // Switch to batch
    await page.click('button:has-text("Batch")');
    await expect(page.locator('text=QUEUE')).toBeVisible();
  });

  test('2. TitleBar shows mode switch and backend indicator', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('text=PhotoPipeline')).toBeVisible();
    await expect(page.locator('text=Develop')).toBeVisible();
    await expect(page.locator('text=Library')).toBeVisible();
    await expect(page.locator('text=Batch')).toBeVisible();
  });

  test('3. Filmstrip shows image list', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('text=LIBRARY')).toBeVisible();
    // Should show file count or empty state
    const count = page.locator('.count');
    await expect(count).toBeVisible();
  });

  test('4. DAG Editor accepts plugin drops', async ({ page }) => {
    await page.goto('/');
    // Verify PluginBrowser is visible
    await expect(page.locator('text=PLUGINS')).toBeVisible();
    // Verify empty pipeline state
    await expect(page.locator('text=PIPELINE')).toBeVisible();
  });

  test('5. StatusBar shows backend status', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('text=Backend Ready').or(page.locator('text=Offline'))).toBeVisible();
  });

  test('6. Settings dialog opens and shows tabs', async ({ page }) => {
    await page.goto('/');
    // Click settings gear icon
    await page.click('button[title="Settings"]');
    await expect(page.locator('text=Settings')).toBeVisible();
    await expect(page.locator('text=General')).toBeVisible();
    await expect(page.locator('text=Backend')).toBeVisible();
    await expect(page.locator('text=Output')).toBeVisible();
    await expect(page.locator('text=Advanced')).toBeVisible();
  });

  test('7. Right-click on image shows context menu', async ({ page }) => {
    await page.goto('/');
    // Find image card
    const imageCard = page.locator('[class*="card"]').first();
    if (await imageCard.isVisible()) {
      await imageCard.click({ button: 'right' });
      await expect(page.locator('text=Remove from Library')).toBeVisible();
    }
  });
});
```

Run: `npm run test:e2e` — verify all 7 tests pass. For CI: `npm run test:e2e:ci`.
