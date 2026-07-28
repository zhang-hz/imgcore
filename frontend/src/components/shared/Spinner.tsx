import { makeStyles } from '@fluentui/react-components';

const useStyles = makeStyles({
  spinner: {
    display: 'inline-block',
    width: '16px',
    height: '16px',
    border: '2px solid var(--neutralStroke1)',
    borderTopColor: 'var(--brandFg1)',
    borderRadius: '50%',
    animation: 'spin 0.6s linear infinite',
  },
});

export function Spinner({ size = 16 }: { size?: number }) {
  const styles = useStyles();
  return <div className={styles.spinner} style={{ width: size, height: size }} data-testid="spinner" />;
}
