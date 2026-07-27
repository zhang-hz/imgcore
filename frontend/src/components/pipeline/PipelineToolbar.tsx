import { useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { usePipelineStore } from '../../stores/usePipelineStore';

const useStyles = makeStyles({
  toolbar: {
    display: 'flex',
    alignItems: 'center',
    gap: '6px',
    height: '36px',
    padding: '0 12px',
    background: '#1f1f1f',
    borderBottom: '1px solid #383838',
    fontSize: '10px',
  },
  title: {
    color: '#6e6e6e',
    fontWeight: 600,
    letterSpacing: '0.5px',
    textTransform: 'uppercase',
  },
  separator: { width: '1px', height: '20px', background: '#383838' },
  btn: {
    padding: '3px 6px',
    background: 'transparent',
    color: '#adadad',
    border: 'none',
    borderRadius: '3px',
    cursor: 'pointer',
    fontSize: '10px',
    ':hover': { background: '#292929' },
    ':disabled': { color: '#505050', cursor: 'default', ':hover': { background: 'transparent' } },
  },
  spacer: { flex: 1 },
  zoomLabel: { color: '#505050', fontSize: '9px' },
});

export function PipelineToolbar() {
  const styles = useStyles();
  const undo = usePipelineStore((s) => s.undo);
  const redo = usePipelineStore((s) => s.redo);
  const selectedNodeId = usePipelineStore((s) => s.selectedNodeId);
  const removeNode = usePipelineStore((s) => s.removeNode);
  const validate = usePipelineStore((s) => s.validate);
  const pipelineState = usePipelineStore((s) => s.pipelineState);

  const handleDelete = useCallback(() => {
    if (selectedNodeId) removeNode(selectedNodeId);
  }, [selectedNodeId, removeNode]);

  const handleValidate = useCallback(() => {
    validate();
  }, [validate]);

  // Use window events for zoom (ReactFlow doesn't expose zoom directly here)
  const handleZoomIn = () => window.dispatchEvent(new CustomEvent('imgcore:zoom-in'));
  const handleZoomOut = () => window.dispatchEvent(new CustomEvent('imgcore:zoom-out'));
  const handleFit = () => window.dispatchEvent(new CustomEvent('imgcore:fit-to-window'));

  return (
    <div className={styles.toolbar} data-testid="pipeline-toolbar">
      <span className={styles.title}>PIPELINE</span>
      <span className={styles.separator} />
      <button className={styles.btn} onClick={undo} title="Undo (Ctrl+Z)">
        ↩ Undo
      </button>
      <button className={styles.btn} onClick={redo} title="Redo (Ctrl+Shift+Z)">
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
      {pipelineState === 'computing' && <span style={{ color: '#479ef5' }}>Computing…</span>}
      {pipelineState === 'error' && <span style={{ color: '#d13447' }}>Error</span>}
    </div>
  );
}
