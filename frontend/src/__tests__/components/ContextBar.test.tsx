import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { ContextBar } from '../../components/panel/ContextBar';

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

describe('ContextBar Collapse 按钮（审计 F03）', () => {
  it('Collapse panel 按钮接线 onClick（此前无事件处理器，完全无响应）', () => {
    const onTogglePanel = vi.fn();
    withFluent(<ContextBar onTogglePanel={onTogglePanel} />);
    const btn = screen.getByTestId('collapse-panel-button');
    expect(btn).toBeInTheDocument();
    fireEvent.click(btn);
    expect(onTogglePanel).toHaveBeenCalledTimes(1);
  });

  it('未提供 onTogglePanel 时点击不抛错', () => {
    expect(() => {
      withFluent(<ContextBar />);
      fireEvent.click(screen.getByTestId('collapse-panel-button'));
    }).not.toThrow();
  });
});
