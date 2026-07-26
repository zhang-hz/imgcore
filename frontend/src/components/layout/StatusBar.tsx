import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { usePipelineStore } from '../../stores/usePipelineStore';
import type { AppMode } from '../../types/image';

const useStyles = makeStyles({
  statusBar: {
    height: '36px',
    display: 'flex',
    alignItems: 'center',
    padding: '0 16px',
    background: '#141414',
    borderTop: '1px solid #383838',
    flexShrink: 0,
    fontSize: '10px',
    color: '#adadad',
    userSelect: 'none',
    gap: '8px',
  },
  left: {
    flex: 1,
    display: 'flex',
    alignItems: 'center',
    gap: '8px',
  },
  center: {
    display: 'flex',
    alignItems: 'center',
    gap: '6px',
  },
  right: {
    display: 'flex',
    alignItems: 'center',
    gap: '8px',
  },
  dot: {
    width: '7px',
    height: '7px',
    borderRadius: '50%',
  },
  separator: {
    color: '#505050',
  },
  modeTag: {
    padding: '1px 6px',
    borderRadius: '2px',
    fontSize: '8px',
    fontWeight: 600,
  },
  ramText: {
    color: '#adadad',
  },
});

const MODE_TAGS: Record<AppMode, { label: string; color: string; bg: string }> = {
  library: { label: 'Library', color: '#54b054', bg: 'rgba(84,176,84,0.12)' },
  develop: { label: 'Develop', color: '#479ef5', bg: 'rgba(71,158,245,0.12)' },
  batch:   { label: 'Batch',   color: '#d59900', bg: 'rgba(213,153,0,0.12)' },
  edit:    { label: 'Edit',    color: '#479ef5', bg: 'rgba(71,158,245,0.12)' },
};

const STATUS_LABELS: Record<string, string> = {
  idle: 'Idle',
  computing: 'Processing',
  done: 'Completed',
  error: 'Error',
};

export function StatusBar() {
  const styles = useStyles();
  const mode = useAppStore((s) => s.mode);
  const backendStatus = useAppStore((s) => s.backendStatus);
  const files = useAppStore((s) => s.files);
  const selectedFileIds = useAppStore((s) => s.selectedFileIds);
  const systemInfo = useAppStore((s) => s.systemInfo);
  const pipelineState = usePipelineStore((s) => s.pipelineState);

  const tag = MODE_TAGS[mode];
  const statusLabel = STATUS_LABELS[pipelineState] ?? 'Idle';
  const ram = systemInfo?.memory;
  const ramUsage = ram ? `${(ram.process_mb / 1024).toFixed(1)} / ${(ram.total_mb / 1024).toFixed(0)} GB` : '—';

  return (
    <div className={styles.statusBar} data-testid="status-bar">
      <div className={styles.left} data-testid="status-left">
        <div className={styles.dot} style={{
          background: backendStatus === 'connected' ? '#54b054' : backendStatus === 'connecting' ? '#d59900' : '#d13447',
        }} data-testid="backend-dot" />
        <span data-testid="backend-status">
          {backendStatus === 'connected' ? 'Backend Ready' : backendStatus === 'connecting' ? 'Connecting…' : 'Offline'}
        </span>
        <span className={styles.separator}>|</span>
        <span data-testid="file-count">{files.length} images</span>
        {selectedFileIds.size > 0 && (
          <>
            <span className={styles.separator}>|</span>
            <span data-testid="selection-count">{selectedFileIds.size} selected</span>
          </>
        )}
      </div>

      <div className={styles.center}>
        <span className={styles.modeTag} style={{ color: tag.color, background: tag.bg }} data-testid="status-mode">
          {tag.label}
        </span>
        <span style={{ color: pipelineState === 'error' ? '#d13447' : pipelineState === 'computing' ? '#479ef5' : '#505050' }} data-testid="pipeline-status">
          {statusLabel}
        </span>
      </div>

      <div className={styles.right}>
        <span className={styles.ramText}>RAM {ramUsage}</span>
        {mode === 'develop' && (
          <>
            <span className={styles.separator}>|</span>
            <span>sRGB</span>
            <span className={styles.separator}>|</span>
            <span>32-bit</span>
          </>
        )}
      </div>
    </div>
  );
}
