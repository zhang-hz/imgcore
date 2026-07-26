import { makeStyles } from '@fluentui/react-components';

const useStyles = makeStyles({
  container: {
    flex: 1,
    display: 'flex',
    overflow: 'hidden',
  },
  placeholder: {
    flex: 1,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    color: '#6e6e6e',
    fontSize: '12px',
  },
});

export function BatchView() {
  const styles = useStyles();

  return (
    <div className={styles.container}>
      <div className={styles.placeholder}>
        Batch view coming in Plan D
      </div>
    </div>
  );
}
