import { makeStyles } from '@fluentui/react-components';

const useStyles = makeStyles({
  spinner: {
    display: 'inline-block',
    width: '16px',
    height: '16px',
    border: '2px solid #383838',
    borderTopColor: '#479ef5',
    borderRadius: '50%',
    animation: 'spin 0.6s linear infinite',
    '@keyframes spin': {
      to: { transform: 'rotate(360deg)' },
    },
  },
});

export function Spinner({ size = 16 }: { size?: number }) {
  const styles = useStyles();
  return <div className={styles.spinner} style={{ width: size, height: size }} />;
}
