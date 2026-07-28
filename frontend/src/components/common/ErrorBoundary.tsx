import { Component, type ErrorInfo, type ReactNode } from 'react';
import { makeStyles, Text, Button } from '@fluentui/react-components';
import { useToastStore } from '../../stores/useToastStore';

const useStyles = makeStyles({
  container: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    justifyContent: 'center',
    gap: '12px',
    padding: '40px',
  },
  title: {
    fontSize: '16px',
    fontWeight: 600,
    color: '#d13438',
  },
  message: {
    fontSize: '12px',
    color: '#6e6e6e',
    maxWidth: '400px',
    textAlign: 'center',
    fontFamily: 'monospace',
    whiteSpace: 'pre-wrap',
    wordBreak: 'break-word',
  },
});

interface ErrorBoundaryProps {
  children: ReactNode;
  fallback?: ReactNode;
}

interface ErrorBoundaryState {
  hasError: boolean;
  error: Error | null;
}

export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  constructor(props: ErrorBoundaryProps) {
    super(props);
    this.state = { hasError: false, error: null };
  }

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { hasError: true, error };
  }

  componentDidCatch(error: Error, errorInfo: ErrorInfo) {
    console.error('[ErrorBoundary] Caught error:', error, errorInfo);
    // Show error toast via the toast store
    try {
      useToastStore.getState().showToast({
        type: 'error',
        title: 'An error occurred',
        message: error.message,
        duration: 8000,
      });
    } catch {
      // Ignore toast errors in case toast store itself is broken
    }
  }

  handleRetry = () => {
    this.setState({ hasError: false, error: null });
  };

  render() {
    if (this.state.hasError) {
      if (this.props.fallback) {
        return this.props.fallback;
      }

      return (
        <ErrorBoundaryFallback
          message={this.state.error?.message ?? 'An unexpected error occurred'}
          onRetry={this.handleRetry}
        />
      );
    }

    return this.props.children;
  }
}

function ErrorBoundaryFallback({
  message,
  onRetry,
}: {
  message: string;
  onRetry: () => void;
}) {
  const styles = useStyles();

  return (
    <div className={styles.container} data-testid="error-boundary-fallback">
      <Text className={styles.title}>Something went wrong</Text>
      <Text className={styles.message}>{message}</Text>
      <Button appearance="primary" size="small" onClick={onRetry}>
        Retry
      </Button>
    </div>
  );
}
