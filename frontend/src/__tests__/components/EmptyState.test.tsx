import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { EmptyState } from '../../components/common/EmptyState';

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

describe('EmptyState', () => {
  it('renders title and description', () => {
    withFluent(
      <EmptyState title="No items" description="Nothing to show here" />,
    );
    expect(screen.getByText('No items')).toBeInTheDocument();
    expect(screen.getByText('Nothing to show here')).toBeInTheDocument();
  });

  it('renders with default data-testid when no testId provided', () => {
    withFluent(
      <EmptyState title="Empty" description="" />,
    );
    const el = document.querySelector('[data-testid="empty-state"]');
    expect(el).toBeInTheDocument();
  });

  it('renders with custom data-testid when testId is provided', () => {
    withFluent(
      <EmptyState title="Empty" description="" testId="my-empty" />,
    );
    const el = document.querySelector('[data-testid="my-empty"]');
    expect(el).toBeInTheDocument();
  });

  it('renders icon and action when provided', () => {
    withFluent(
      <EmptyState
        title="Error"
        description="Something went wrong"
        icon={<span>🔔</span>}
        action={<button>Retry</button>}
      />,
    );
    expect(screen.getByText('🔔')).toBeInTheDocument();
    expect(screen.getByText('Retry')).toBeInTheDocument();
  });

  it('does not render optional sections when not provided', () => {
    withFluent(<EmptyState />);
    const el = document.querySelector('[data-testid="empty-state"]');
    expect(el).toBeInTheDocument();
    expect(screen.queryByText('🔔')).not.toBeInTheDocument();
  });
});
