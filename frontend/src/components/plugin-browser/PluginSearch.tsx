import { Input, makeStyles, tokens } from '@fluentui/react-components';
import { Search24Regular } from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
import { usePluginStore } from '../../stores/usePluginStore';

const useStyles = makeStyles({
  root: {
    padding: tokens.spacingHorizontalM,
    borderBottom: `1px solid ${tokens.colorNeutralStroke1}`,
  },
});

export const PluginSearch: FunctionComponent = () => {
  const styles = useStyles();
  const searchQuery = usePluginStore((s) => s.searchQuery);
  const setSearchQuery = usePluginStore((s) => s.setSearchQuery);

  return (
    <div className={styles.root}>
      <Input
        contentBefore={<Search24Regular />}
        placeholder="Search plugins..."
        size="small"
        value={searchQuery}
        onChange={(_ev, data) => setSearchQuery(data.value)}
      />
    </div>
  );
};
