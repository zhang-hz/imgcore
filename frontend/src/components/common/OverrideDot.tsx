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
    backgroundColor: 'var(--color-override)',
    flexShrink: 0,
  },
  active: {
    boxShadow: `0 0 4px var(--color-override)`,
  },
  small: {
    width: '6px',
    height: '6px',
  },
});

export interface OverrideDotProps {
  active?: boolean;
  size?: 'small' | 'default';
}

export const OverrideDot: FunctionComponent<OverrideDotProps> = ({ active = true, size = 'default' }) => {
  const styles = useStyles();
  return (
    <span
      className={mergeClasses(
        styles.root,
        active && styles.active,
        size === 'small' && styles.small,
      )}
      data-testid="override-dot"
    />
  );
};
