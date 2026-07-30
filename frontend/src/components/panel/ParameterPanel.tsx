import { makeStyles, tokens, Text, Button } from '@fluentui/react-components';
import {
  Checkmark24Regular,
  ArrowReset24Regular,
} from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
import { useEffect, useCallback } from 'react';
import { usePipelineStore } from '../../stores/usePipelineStore';
import { useOverrideStore } from '../../stores/useOverrideStore';
import { useAppStore } from '../../stores/useAppStore';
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
  actionBar: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'flex-end',
    gap: tokens.spacingHorizontalS,
    padding: `${tokens.spacingVerticalS} ${tokens.spacingHorizontalM}`,
    borderTop: `1px solid ${tokens.colorNeutralStroke1}`,
    backgroundColor: tokens.colorNeutralBackground1,
  },
  applyButton: {
    backgroundColor: 'var(--color-override)',
    color: tokens.colorNeutralForegroundOnBrand,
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
  const toggleNode = usePipelineStore((s) => s.toggleNode);
  const setNodeParams = usePipelineStore((s) => s.setNodeParams);

  const overrideEnabled = useOverrideStore((s) => s.enabled);
  const setOverrideEnabled = useOverrideStore((s) => s.setEnabled);
  const setActiveImage = useOverrideStore((s) => s.setActiveImage);
  const clearOverrides = useOverrideStore((s) => s.clearOverrides);
  const activeFileId = useAppStore((s) => s.activeFileId);

  useEffect(() => {
    setActiveImage(activeFileId);
  }, [activeFileId, setActiveImage]);

  const handleApplyOverrides = useCallback(() => {
    // Commit overrides and exit override mode — values are already synced to pipeline
    setOverrideEnabled(false);
  }, [setOverrideEnabled]);

  const handleResetOverrides = useCallback(() => {
    // Clear overrides for active image and restore original values
    if (!activeFileId) return;

    const state = useOverrideStore.getState();
    const imageOverrides = state.images[activeFileId];
    if (imageOverrides) {
      // Restore each overridden param to its original value
      for (const [key, override] of Object.entries(imageOverrides.overrides)) {
        updateNodeParams(selectedNodeId!, { [key]: override.originalValue });
      }
    }
    clearOverrides(activeFileId);
  }, [activeFileId, clearOverrides, updateNodeParams, selectedNodeId]);

  const selectedNode = nodes.find((n) => n.id === selectedNodeId);

  if (!selectedNode) {
    return (
      <div className={styles.root} data-testid="parameter-panel">
        <ContextBar
          onTogglePluginBrowser={onTogglePluginBrowser}
          overrideEnabled={overrideEnabled}
          onToggleOverride={() => setOverrideEnabled(!overrideEnabled)}
        />
        <div className={styles.emptyState} data-testid="params-empty">
          <Text>Select a node in the pipeline to edit its parameters</Text>
        </div>
      </div>
    );
  }

  return (
    <div className={styles.root} data-testid="parameter-panel">
      <ContextBar
        onTogglePluginBrowser={onTogglePluginBrowser}
        overrideEnabled={overrideEnabled}
        onToggleOverride={() => setOverrideEnabled(!overrideEnabled)}
      />
      <PluginHeader
        name={selectedNode.data.label ?? selectedNode.data.opId}
        category={selectedNode.data.enabled ? 'Active' : 'Disabled'}
        enabled={selectedNode.data.enabled}
        onToggleEnabled={(enabled) => {
          toggleNode(selectedNode.id, enabled);
        }}
      />
      <div className={styles.scrollArea}>
        <ControlPanel
          nodeId={selectedNode.id}
          params={selectedNode.data.params}
          opId={selectedNode.data.opId}
          onParamChange={async (key, value) => {
            updateNodeParams(selectedNode.id, { [key]: value });
            // Trigger backend preview through setNodeParams (debounced in store)
            if (activeFileId) {
              try {
                await setNodeParams(selectedNode.id, { [key]: value });
              } catch (e) {
                console.warn('Param change API call failed:', e);
              }
            }
          }}
        />
      </div>
      {overrideEnabled && (
        <div className={styles.actionBar}>
          <Button
            size="small"
            icon={<ArrowReset24Regular />}
            onClick={handleResetOverrides}
          >
            Reset
          </Button>
          <Button
            size="small"
            icon={<Checkmark24Regular />}
            appearance="primary"
            className={styles.applyButton}
            onClick={handleApplyOverrides}
          >
            Apply
          </Button>
        </div>
      )}
    </div>
  );
};
