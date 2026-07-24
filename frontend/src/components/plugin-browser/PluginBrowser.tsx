import { makeStyles, tokens, Button } from '@fluentui/react-components';
import { Dismiss24Regular } from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
import { usePluginStore } from '../../stores/usePluginStore';
import { PluginSearch } from './PluginSearch';
import { PluginCard } from './PluginCard';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    backgroundColor: tokens.colorNeutralBackground1,
    borderLeft: `1px solid ${tokens.colorNeutralStroke1}`,
  },
  header: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    padding: tokens.spacingHorizontalM,
    borderBottom: `1px solid ${tokens.colorNeutralStroke1}`,
  },
  title: {
    fontSize: tokens.fontSizeBase300,
    fontWeight: tokens.fontWeightSemibold,
  },
  content: {
    flex: 1,
    overflow: 'auto',
    paddingTop: tokens.spacingVerticalS,
  },
  categoryGroup: {
    display: 'flex',
    flexDirection: 'column',
    gap: tokens.spacingVerticalXS,
    padding: `0 ${tokens.spacingHorizontalS}`,
  },
  categoryTitle: {
    fontSize: tokens.fontSizeBase100,
    fontWeight: tokens.fontWeightSemibold,
    color: tokens.colorNeutralForeground2,
    padding: `${tokens.spacingVerticalXS} ${tokens.spacingHorizontalS}`,
    textTransform: 'uppercase',
    letterSpacing: '0.5px',
  },
  emptyText: {
    padding: tokens.spacingVerticalXXL,
    textAlign: 'center',
    color: tokens.colorNeutralForeground2,
    fontSize: tokens.fontSizeBase200,
  },
});

export interface PluginBrowserProps {
  onClose: () => void;
}

export const PluginBrowser: FunctionComponent<PluginBrowserProps> = ({ onClose }) => {
  const styles = useStyles();
  const categories = usePluginStore((s) => s.categories);
  const searchQuery = usePluginStore((s) => s.searchQuery);
  const filteredOperators = usePluginStore((s) => s.filteredOperators);

  const operators = searchQuery || categories.length === 0
    ? filteredOperators()
    : [];

  return (
    <div className={styles.root}>
      <div className={styles.header}>
        <span className={styles.title}>Plugin Browser</span>
        <Button appearance="subtle" icon={<Dismiss24Regular />} onClick={onClose} size="small" />
      </div>
      <PluginSearch />
      <div className={styles.content}>
        {searchQuery ? (
          operators.length > 0 ? (
            <div className={styles.categoryGroup}>
              {operators.map((op) => (
                <PluginCard key={op.op_id} operator={op} />
              ))}
            </div>
          ) : (
            <div className={styles.emptyText}>No plugins match your search</div>
          )
        ) : (
          categories.map((cat) => (
            <div key={cat.id} className={styles.categoryGroup}>
              <div className={styles.categoryTitle}>{cat.name}</div>
              {cat.operators.map((op) => (
                <PluginCard key={op.op_id} operator={op} />
              ))}
            </div>
          ))
        )}
      </div>
    </div>
  );
};
