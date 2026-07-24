import { makeStyles, tokens, Text, Card } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import type { OpSchema, OpCategoryKind } from '../../types/schema';

const CATEGORY_COLORS: Record<OpCategoryKind, string> = {
  Input: '#0078d4',
  Filter: '#4caf50',
  Color: '#5c5fc7',
  Geometry: '#d4a017',
  Metadata: '#9e9e9e',
  Output: '#009688',
  Transform: '#ed6b2c',
};

const useStyles = makeStyles({
  root: {
    cursor: 'grab',
    margin: `0 ${tokens.spacingHorizontalS} ${tokens.spacingVerticalXS}`,
    '&:hover': {
      backgroundColor: tokens.colorNeutralBackground1Hover,
    },
  },
  inner: {
    display: 'flex',
    gap: tokens.spacingHorizontalS,
    alignItems: 'flex-start',
  },
  icon: {
    width: '26px',
    height: '26px',
    borderRadius: tokens.borderRadiusSmall,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    flexShrink: 0,
    fontSize: tokens.fontSizeBase200,
    fontWeight: tokens.fontWeightSemibold,
    color: '#fff',
    lineHeight: 1,
  },
  body: {
    display: 'flex',
    flexDirection: 'column',
    gap: '2px',
    flex: 1,
    minWidth: 0,
  },
  headerRow: {
    display: 'flex',
    alignItems: 'center',
    gap: tokens.spacingHorizontalXS,
  },
  name: {
    fontSize: tokens.fontSizeBase200,
    fontWeight: tokens.fontWeightMedium,
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
  },
  version: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground3,
    flexShrink: 0,
    lineHeight: 1,
  },
  description: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground2,
    display: '-webkit-box',
    WebkitLineClamp: 2,
    WebkitBoxOrient: 'vertical',
    overflow: 'hidden',
    lineHeight: '1.3',
  },
  badge: {
    fontSize: tokens.fontSizeBase100,
    fontWeight: tokens.fontWeightMedium,
    lineHeight: '18px',
    padding: `0 ${tokens.spacingHorizontalXS}`,
    borderRadius: tokens.borderRadiusSmall,
    alignSelf: 'flex-start',
  },
});

export interface PluginCardProps {
  operator: OpSchema;
  onDragStart?: (e: React.DragEvent, op: OpSchema) => void;
}

export const PluginCard: FunctionComponent<PluginCardProps> = ({ operator, onDragStart }) => {
  const styles = useStyles();

  const handleDragStart = (e: React.DragEvent) => {
    e.dataTransfer.setData('application/json', JSON.stringify(operator));
    e.dataTransfer.effectAllowed = 'copy';
    onDragStart?.(e, operator);
  };

  const categoryColor = CATEGORY_COLORS[operator.category];

  return (
    <Card
      className={styles.root}
      size="small"
      appearance="outline"
      draggable
      onDragStart={handleDragStart}
    >
      <div className={styles.inner}>
        <div className={styles.icon} style={{ backgroundColor: categoryColor }}>
          {operator.name.charAt(0).toUpperCase()}
        </div>
        <div className={styles.body}>
          <div className={styles.headerRow}>
            <Text className={styles.name}>{operator.name}</Text>
            <Text className={styles.version}>v{operator.version}</Text>
          </div>
          <Text className={styles.description}>{operator.description}</Text>
          <span className={styles.badge} style={{ backgroundColor: `${categoryColor}22`, color: categoryColor }}>
            {operator.category}
          </span>
        </div>
      </div>
    </Card>
  );
};
