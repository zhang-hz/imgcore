import { makeStyles, tokens, Toolbar, ToolbarButton, Text } from '@fluentui/react-components';
import { Add24Regular, Play24Regular, ArrowFit24Regular } from '@fluentui/react-icons';
import { useReactFlow } from '@xyflow/react';
import type { FunctionComponent } from 'react';
import { useCallback } from 'react';
import { usePipelineStore } from '../../stores/usePipelineStore';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    alignItems: 'center',
    padding: `0 ${tokens.spacingHorizontalS}`,
    borderBottom: `1px solid ${tokens.colorNeutralStroke1}`,
    minHeight: 'var(--toolbar-height)',
    flexShrink: 0,
    gap: tokens.spacingHorizontalXS,
    backgroundColor: tokens.colorNeutralBackground1,
  },
  title: {
    fontSize: tokens.fontSizeBase200,
    fontWeight: tokens.fontWeightSemibold,
    color: tokens.colorNeutralForeground1,
    marginRight: tokens.spacingHorizontalS,
    userSelect: 'none',
  },
  spacer: {
    flex: 1,
  },
});

export const PipelineToolbar: FunctionComponent = () => {
  const styles = useStyles();
  const { fitView } = useReactFlow();

  const handleAddNode = useCallback(() => {
    usePipelineStore.getState().addNode({
      id: '',
      opId: 'default',
      x: 100 + Math.random() * 200,
      y: 100 + Math.random() * 200,
      params: {},
      enabled: true,
      label: 'New Node',
    });
  }, []);

  const handleExecute = useCallback(() => {
    // Placeholder: actual execution wired in T30
    console.log('Execute pipeline (T30)');
  }, []);

  const handleFit = useCallback(() => {
    fitView({ duration: 200 });
  }, [fitView]);

  return (
    <div className={styles.root}>
      <Text className={styles.title}>PIPELINE</Text>
      <Toolbar size="small">
        <ToolbarButton icon={<Add24Regular />} onClick={handleAddNode} title="Add Node" />
        <ToolbarButton icon={<Play24Regular />} onClick={handleExecute} title="Execute" />
        <ToolbarButton icon={<ArrowFit24Regular />} onClick={handleFit} title="Fit to window" />
      </Toolbar>
      <div className={styles.spacer} />
    </div>
  );
};
