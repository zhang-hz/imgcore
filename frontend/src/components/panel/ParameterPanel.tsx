import { makeStyles, tokens, Text } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { usePipelineStore } from '../../stores/usePipelineStore';
import { ContextBar } from './ContextBar';
import { PluginHeader } from './PluginHeader';
import { ControlPanel } from './ControlPanel';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    overflow: 'hidden',
  },
  emptyState: {
    display: 'flex',
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
    color: tokens.colorNeutralForeground2,
    fontSize: tokens.fontSizeBase200,
    padding: tokens.spacingHorizontalXXL,
    textAlign: 'center',
  },
  scrollArea: {
    flex: 1,
    overflow: 'auto',
  },
});

export interface ParameterPanelProps {
  onTogglePluginBrowser?: () => void;
}

export const ParameterPanel: FunctionComponent<ParameterPanelProps> = ({ onTogglePluginBrowser }) => {
  const styles = useStyles();
  const selectedNodeId = usePipelineStore((s) => s.selectedNodeId);
  const nodes = usePipelineStore((s) => s.nodes);
  const updateNodeParams = usePipelineStore((s) => s.updateNodeParams);

  const selectedNode = nodes.find((n) => n.id === selectedNodeId);

  if (!selectedNode) {
    return (
      <div className={styles.root}>
        <ContextBar onTogglePluginBrowser={onTogglePluginBrowser} />
        <div className={styles.emptyState}>
          <Text>Select a node in the pipeline to edit its parameters</Text>
        </div>
      </div>
    );
  }

  return (
    <div className={styles.root}>
      <ContextBar onTogglePluginBrowser={onTogglePluginBrowser} />
      <PluginHeader
        name={selectedNode.data.label ?? selectedNode.data.opId}
        category={selectedNode.data.enabled ? 'Active' : 'Disabled'}
        enabled={selectedNode.data.enabled}
        onToggleEnabled={(enabled) => {
          updateNodeParams(selectedNode.id, { enabled });
        }}
      />
      <div className={styles.scrollArea}>
        <ControlPanel
          nodeId={selectedNode.id}
          params={selectedNode.data.params}
          opId={selectedNode.data.opId}
          onParamChange={(key, value) => {
            updateNodeParams(selectedNode.id, { [key]: value });
          }}
        />
      </div>
    </div>
  );
};
