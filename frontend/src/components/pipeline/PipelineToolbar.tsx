import { useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';
import {
  Copy24Regular,
  CopyArrowRight24Regular,
  Save24Regular,
} from '@fluentui/react-icons';
import { useAppStore } from '../../stores/useAppStore';
import { usePipelineStore } from '../../stores/usePipelineStore';

const useStyles = makeStyles({
  toolbar: {
    display: 'flex',
    alignItems: 'center',
    gap: '6px',
    height: '36px',
    padding: '0 12px',
    background: 'var(--neutralBg2)',
    borderBottom: '1px solid var(--neutralStroke1)',
    fontSize: '10px',
  },
  title: {
    color: 'var(--neutralFg3)',
    fontWeight: 600,
    letterSpacing: '0.5px',
    textTransform: 'uppercase',
  },
  separator: { width: '1px', height: '20px', background: 'var(--neutralStroke1)' },
  btn: {
    padding: '3px 6px',
    background: 'transparent',
    color: 'var(--neutralFg2)',
    border: 'none',
    borderRadius: '3px',
    cursor: 'pointer',
    fontSize: '10px',
    ':hover': { background: 'var(--neutralBg3)' },
    ':disabled': { color: 'var(--neutralFg4)', cursor: 'default', ':hover': { background: 'transparent' } },
  },
  spacer: { flex: 1 },
  zoomLabel: { color: 'var(--neutralFg4)', fontSize: '9px' },
});

export function PipelineToolbar() {
  const styles = useStyles();
  const undo = usePipelineStore((s) => s.undo);
  const redo = usePipelineStore((s) => s.redo);
  const selectedNodeId = usePipelineStore((s) => s.selectedNodeId);
  const removeNode = usePipelineStore((s) => s.removeNode);
  const copyNode = usePipelineStore((s) => s.copyNode);
  const duplicateNode = usePipelineStore((s) => s.duplicateNode);
  const saveGraph = usePipelineStore((s) => s.saveGraph);
  const savePipelineAs = usePipelineStore((s) => s.savePipelineAs);
  const loadPipeline = usePipelineStore((s) => s.loadPipeline);
  const validate = usePipelineStore((s) => s.validate);
  const pipelineState = usePipelineStore((s) => s.pipelineState);
  // F02：isDirty 的 UI 消费方——未保存指示（saveGraph 成功后 markClean 熄灭）
  const isDirty = useAppStore((s) => s.isDirty);

  const handleDelete = useCallback(() => {
    if (selectedNodeId) removeNode(selectedNodeId);
  }, [selectedNodeId, removeNode]);

  const handleValidate = useCallback(() => {
    validate();
  }, [validate]);

  const handleCopy = useCallback(() => {
    if (selectedNodeId) copyNode(selectedNodeId);
  }, [selectedNodeId, copyNode]);

  const handleDuplicate = useCallback(() => {
    if (selectedNodeId) duplicateNode(selectedNodeId, { x: 100, y: 100 });
  }, [selectedNodeId, duplicateNode]);

  const handleSave = useCallback(() => {
    saveGraph();
  }, [saveGraph]);

  // 审计 F15：预设保存/加载 UI 接线（此前 presetsApi/pipeline_save/pipeline_load
  // 均无 UI 调用点）。走 store 动作：savePipelineAs → pipeline_save（后端写入
  // state.presets）、loadPipeline → pipeline_load（P0-E 已修复为安装
  // active_pipeline），并保留 pipelineId 记录（batch preset_id 来源）。
  // 完整预设列表/重命名对话框属于后续功能（当前以 prompt 输入名称/ID）。
  const handleSavePreset = useCallback(async () => {
    const name = prompt('Preset name:');
    if (!name) return;
    try {
      await savePipelineAs(name);
    } catch (e) {
      window.alert(`保存预设失败：${e instanceof Error ? e.message : String(e)}`);
    }
  }, [savePipelineAs]);

  const handleLoadPreset = useCallback(async () => {
    const presetId = prompt('Preset ID:');
    if (!presetId) return;
    try {
      await loadPipeline(presetId);
    } catch (e) {
      window.alert(`加载预设失败：${e instanceof Error ? e.message : String(e)}`);
    }
  }, [loadPipeline]);

  // Use window events for zoom (ReactFlow doesn't expose zoom directly here)
  const handleZoomIn = () => window.dispatchEvent(new CustomEvent('imgcore:zoom-in'));
  const handleZoomOut = () => window.dispatchEvent(new CustomEvent('imgcore:zoom-out'));
  const handleFit = () => window.dispatchEvent(new CustomEvent('imgcore:fit-to-window'));

  return (
    <div className={styles.toolbar} data-testid="pipeline-toolbar">
      <span className={styles.title}>PIPELINE</span>
      <span className={styles.separator} />
      <button className={styles.btn} onClick={undo} title="Undo (Ctrl+Z)" data-testid="undo-button">
        ↩ Undo
      </button>
      <button className={styles.btn} onClick={redo} title="Redo (Ctrl+Shift+Z)" data-testid="redo-button">
        ↪ Redo
      </button>
      <button
        className={styles.btn}
        onClick={handleDelete}
        disabled={!selectedNodeId}
        title="Delete (Del)"
      >
        ✕ Delete
      </button>
      <button
        className={styles.btn}
        onClick={handleCopy}
        disabled={!selectedNodeId}
        title="Copy (Ctrl+C)"
      >
        <Copy24Regular />
      </button>
      <button
        className={styles.btn}
        onClick={handleDuplicate}
        disabled={!selectedNodeId}
        title="Duplicate (Ctrl+D)"
      >
        <CopyArrowRight24Regular />
      </button>
      <button
        className={styles.btn}
        onClick={handleSave}
        title="Save (Ctrl+S)"
      >
        <Save24Regular />
      </button>
      <button
        className={styles.btn}
        onClick={handleSavePreset}
        title="Save as preset (审计 F15)"
        data-testid="save-preset-button"
      >
        💾 Preset
      </button>
      <button
        className={styles.btn}
        onClick={handleLoadPreset}
        title="Load preset by ID (审计 F15)"
        data-testid="load-preset-button"
      >
        📂 Load
      </button>
      <span className={styles.separator} />
      <button className={styles.btn} onClick={handleValidate} title="Validate">
        ✓ Validate
      </button>
      <span className={styles.separator} />
      <button className={styles.btn} onClick={handleZoomOut}>
        🔍−
      </button>
      <button className={styles.btn} onClick={handleZoomIn}>
        🔍+
      </button>
      <button className={styles.btn} onClick={handleFit}>
        ⊞ Fit
      </button>
      <div className={styles.spacer} />
      {pipelineState === 'computing' && <span style={{ color: 'var(--brandFg1)' }}>Computing…</span>}
      {pipelineState === 'error' && <span style={{ color: 'var(--dangerFg)' }}>Error</span>}
      {isDirty && (
        <span
          style={{ color: 'var(--warningFg)', fontWeight: 600 }}
          title="管线有未保存更改"
          data-testid="unsaved-indicator"
        >
          ● Unsaved
        </span>
      )}
    </div>
  );
}
