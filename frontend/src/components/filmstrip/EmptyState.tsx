import { makeStyles, tokens, Button, Text } from '@fluentui/react-components';
import { Image24Regular } from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    justifyContent: 'center',
    padding: tokens.spacingVerticalXXL,
    gap: tokens.spacingVerticalM,
    color: tokens.colorNeutralForeground2,
  },
  icon: {
    fontSize: '48px',
    opacity: 0.4,
  },
  text: {
    textAlign: 'center',
  },
});

export interface FilmstripEmptyStateProps {
  onOpenFiles?: () => void;
}

export const FilmstripEmptyState: FunctionComponent<FilmstripEmptyStateProps> = ({ onOpenFiles }) => {
  const styles = useStyles();

  return (
    <div className={styles.root}>
      <Image24Regular className={styles.icon} />
      <Text className={styles.text} size={200}>
        No images loaded
      </Text>
      {onOpenFiles && (
        <Button appearance="primary" size="small" onClick={onOpenFiles}>
          Open Files
        </Button>
      )}
    </div>
  );
};
