import { makeStyles, tokens, Text, Switch } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';

const useStyles = makeStyles({
  root: {
    padding: `${tokens.spacingVerticalM} ${tokens.spacingHorizontalM}`,
    borderBottom: `1px solid ${tokens.colorNeutralStroke1}`,
  },
  topRow: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    marginBottom: tokens.spacingVerticalXS,
  },
  name: {
    fontSize: tokens.fontSizeBase300,
    fontWeight: tokens.fontWeightSemibold,
  },
  category: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground2,
  },
  description: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground3,
    marginTop: tokens.spacingVerticalXS,
  },
});

export interface PluginHeaderProps {
  name: string;
  category?: string;
  description?: string;
  enabled?: boolean;
  onToggleEnabled?: (enabled: boolean) => void;
}

export const PluginHeader: FunctionComponent<PluginHeaderProps> = ({
  name,
  category,
  description,
  enabled = true,
  onToggleEnabled,
}) => {
  const styles = useStyles();

  return (
    <div className={styles.root} data-testid="plugin-header">
      <div className={styles.topRow}>
        <Text className={styles.name}>{name}</Text>
        {onToggleEnabled && (
          <Switch
            size="small"
            checked={enabled}
            onChange={(_e, data) => onToggleEnabled(data.checked === true)}
          />
        )}
      </div>
      {category && <Text className={styles.category}>{category}</Text>}
      {description && <Text className={styles.description}>{description}</Text>}
    </div>
  );
};
