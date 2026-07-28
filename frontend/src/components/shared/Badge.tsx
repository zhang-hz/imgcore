import { makeStyles } from '@fluentui/react-components';

interface BadgeProps {
  text: string;
  variant?: 'default' | 'warning' | 'success' | 'error';
}

const useStyles = makeStyles({
  badge: {
    display: 'inline-block',
    padding: '1px 6px',
    borderRadius: '2px',
    fontSize: '8px',
    fontWeight: 600,
  },
  default: {
    background: '#333333',
    color: '#6e6e6e',
  },
  warning: {
    background: 'rgba(213,153,0,0.08)',
    color: '#d59900',
  },
  success: {
    background: 'rgba(84,176,84,0.08)',
    color: '#54b054',
  },
  error: {
    background: 'rgba(209,52,71,0.08)',
    color: '#d13447',
  },
});

export function Badge({ text, variant = 'default' }: BadgeProps) {
  const styles = useStyles();
  return (
    <span className={`${styles.badge} ${styles[variant]}`} data-testid="badge">
      {text}
    </span>
  );
}
