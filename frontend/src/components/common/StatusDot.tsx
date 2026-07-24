import { makeStyles, mergeClasses } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';

const useStyles = makeStyles({
  root: {
    display: 'inline-flex',
    alignItems: 'center',
    justifyContent: 'center',
    width: '8px',
    height: '8px',
    borderRadius: '50%',
    flexShrink: 0,
  },
  success: {
    backgroundColor: 'var(--color-success)',
  },
  warning: {
    backgroundColor: 'var(--color-warning)',
  },
  error: {
    backgroundColor: 'var(--color-error)',
  },
  info: {
    backgroundColor: 'var(--color-info)',
  },
  idle: {
    backgroundColor: 'var(--color-text-disabled)',
  },
  processing: {
    backgroundColor: 'var(--color-accent)',
    animation: 'pulse 1.5s ease-in-out infinite',
  },
});

export type StatusDotVariant = 'success' | 'warning' | 'error' | 'info' | 'idle' | 'processing';

export interface StatusDotProps {
  variant: StatusDotVariant;
}

export const StatusDot: FunctionComponent<StatusDotProps> = ({ variant }) => {
  const styles = useStyles();
  const variantClass = styles[variant] ?? styles.idle;
  return <span className={mergeClasses(styles.root, variantClass)} />;
};
