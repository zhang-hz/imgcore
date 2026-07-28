import { makeStyles } from '@fluentui/react-components';

const useStyles = makeStyles({
  skeleton: {
    background: '#292929',
    borderRadius: '4px',
    animation: 'pulse 1.5s ease-in-out infinite',
  },
});

export function Skeleton({ width, height, borderRadius = 4 }: { width: number | string; height: number | string; borderRadius?: number }) {
  const styles = useStyles();
  return <div className={styles.skeleton} style={{ width, height, borderRadius }} data-testid="skeleton" />;
}
