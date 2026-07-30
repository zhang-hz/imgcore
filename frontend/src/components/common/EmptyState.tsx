import { makeStyles, Text } from '@fluentui/react-components';
import type { FunctionComponent, ReactNode } from 'react';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    justifyContent: 'center',
    padding: '48px 24px',
    gap: '16px',
  },
  icon: {
    fontSize: '48px',
    lineHeight: 1,
    color: 'var(--color-text-disabled)',
  },
  title: {
    color: 'var(--color-text-disabled)',
    textAlign: 'center',
  },
  description: {
    color: 'var(--color-text-disabled)',
    textAlign: 'center',
    maxWidth: '320px',
  },
  action: {
    marginTop: '8px',
  },
});

export interface EmptyStateProps {
  icon?: ReactNode;
  title?: string;
  description?: string;
  action?: ReactNode;
  testId?: string;
}

export const EmptyState: FunctionComponent<EmptyStateProps> = ({
  icon,
  title,
  description,
  action,
  testId = 'empty-state',
}) => {
  const styles = useStyles();
  return (
    <div className={styles.root} data-testid={testId}>
      {icon && <div className={styles.icon}>{icon}</div>}
      {title && <Text className={styles.title} size={500} weight="semibold">{title}</Text>}
      {description && <Text className={styles.description} size={300}>{description}</Text>}
      {action && <div className={styles.action}>{action}</div>}
    </div>
  );
};
