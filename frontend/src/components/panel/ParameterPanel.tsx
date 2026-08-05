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
  /** F03：Collapse panel 按钮接线（透传给 ContextBar，宿主面板折叠） */
  onTogglePanel?: () => void;
}

export const ParameterPanel: FunctionComponent<ParameterPanelProps> = ({ onTogglePluginBrowser, onTogglePanel }) => {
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
    // 清除当前节点+当前图片的覆盖，并把各覆盖参数恢复到原始值。
    // 覆盖按 (nodeId, imageId) 键控（审计 F03）——只取本节点的覆盖，
    // 避免把其他节点的 originalValue 写进本节点参数。
    if (!activeFileId || !selectedNodeId) return;

    const state = useOverrideStore.getState();
    const imageOverrides = state.images[selectedNodeId]?.[activeFileId];
    if (imageOverrides) {
      // 逐参数恢复原始值
      for (const [key, override] of Object.entries(imageOverrides.overrides)) {
        updateNodeParams(selectedNodeId, { [key]: override.originalValue });
      }
    }
    clearOverrides(selectedNodeId, activeFileId);
  }, [activeFileId, selectedNodeId, clearOverrides, updateNodeParams]);

  const selectedNode = nodes.find((n) => n.id === selectedNodeId);

  if (!selectedNode) {
    return (
      <div className={styles.root} data-testid="parameter-panel">
        <ContextBar
          onTogglePluginBrowser={onTogglePluginBrowser}
          overrideEnabled={overrideEnabled}
          onToggleOverride={() => setOverrideEnabled(!overrideEnabled)}
          onTogglePanel={onTogglePanel}
        />
        <div className={styles.emptyState} data-testid="params-empty">
          <Text>Select a node in the pipeline to edit its parameters</Text>
        </div>
      </div>
    );
  }

  // 后端 PersistedNode 无 data 字段（op_id/label/enabled/params 为顶层）——
  // 与 PipelineEditor 同一契约修复：顶层字段优先，data 仅作旧形态回退
  const nodeData = selectedNode.data ?? {};
  const nodeLabel = selectedNode.label ?? nodeData.label ?? nodeData.opId ?? selectedNode.op_id;
  const nodeEnabled = selectedNode.enabled ?? nodeData.enabled ?? true;

  return (
    <div className={styles.root} data-testid="parameter-panel">
      <ContextBar
        onTogglePluginBrowser={onTogglePluginBrowser}
        overrideEnabled={overrideEnabled}
        onToggleOverride={() => setOverrideEnabled(!overrideEnabled)}
        onTogglePanel={onTogglePanel}
      />
      <PluginHeader
        name={nodeLabel}
        category={nodeEnabled ? 'Active' : 'Disabled'}
        enabled={nodeEnabled}
        onToggleEnabled={(enabled) => {
          toggleNode(selectedNode.id, enabled);
        }}
      />
      <div className={styles.scrollArea}>
        <ControlPanel
          nodeId={selectedNode.id}
          params={selectedNode.params ?? nodeData.params}
          opId={selectedNode.op_id ?? nodeData.opId}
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
