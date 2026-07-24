import { makeStyles, tokens, Button, Dropdown, Option, Text } from '@fluentui/react-components';
import {
  Play24Regular,
  Square24Regular,
  ArrowReset24Regular,
} from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
import { useBatchStore } from '../../stores/useBatchStore';
import { useAppStore } from '../../stores/useAppStore';
import { usePipelineStore } from '../../stores/usePipelineStore';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    gap: tokens.spacingVerticalS,
  },
  row: {
    display: 'flex',
    alignItems: 'center',
    gap: tokens.spacingHorizontalS,
  },
  label: {
    fontSize: tokens.fontSizeBase200,
    color: tokens.colorNeutralForeground2,
    minWidth: '60px',
  },
  dropdown: {
    flex: 1,
  },
  toolbar: {
    display: 'flex',
    gap: tokens.spacingHorizontalXS,
  },
});

export const BatchControls: FunctionComponent = () => {
  const styles = useStyles();
  const createJob = useBatchStore((s) => s.createJob);
  const updateJobState = useBatchStore((s) => s.updateJobState);
  const setActiveJob = useBatchStore((s) => s.setActiveJob);
  const addLogEntry = useBatchStore((s) => s.addLogEntry);
  const activeJobId = useBatchStore((s) => s.activeJobId);
  const jobs = useBatchStore((s) => s.jobs);
  const library = useAppStore((s) => s.library);
  const pipelineName = usePipelineStore((s) => s.pipelineName);

  const activeJob = activeJobId ? jobs[activeJobId] : null;
  const isRunning = activeJob?.state === 'running';

  const handleRun = () => {
    if (isRunning) return;
    if (!activeJob) {
      const jobId = createJob(`Batch - ${pipelineName}`);
      // Add library files to job
      useBatchStore.getState().addItems(
        jobId,
        library.map((f) => ({
          id: `item_${f.id}`,
          fileId: f.id,
          fileName: f.name,
          state: 'queued' as const,
        })),
      );
      setActiveJob(jobId);
      updateJobState(jobId, 'running');
      addLogEntry({
        id: `log_${Date.now()}`,
        timestamp: Date.now(),
        level: 'info',
        message: `Batch started with ${library.length} files`,
      });
    } else {
      updateJobState(activeJobId!, 'running');
    }
  };

  const handleStop = () => {
    if (activeJobId) {
      updateJobState(activeJobId, 'cancelled');
      addLogEntry({
        id: `log_${Date.now()}`,
        timestamp: Date.now(),
        level: 'warn',
        message: 'Batch cancelled by user',
      });
    }
  };

  const handleReset = () => {
    if (activeJobId) {
      setActiveJob(null);
    }
  };

  return (
    <div className={styles.root}>
      <div className={styles.row}>
        <span className={styles.label}>Preset:</span>
        <Dropdown className={styles.dropdown} value={pipelineName} placeholder="Current pipeline..." size="small">
          <Option>{pipelineName}</Option>
        </Dropdown>
      </div>
      <div className={styles.row}>
        <span className={styles.label}>Files:</span>
        <Text size={200}>{library.length} files in library</Text>
      </div>
      <div className={styles.toolbar}>
        <Button
          icon={<Play24Regular />}
          appearance="primary"
          size="small"
          onClick={handleRun}
          disabled={isRunning || library.length === 0}
        >
          Run
        </Button>
        <Button
          icon={<Square24Regular />}
          size="small"
          onClick={handleStop}
          disabled={!isRunning}
        >
          Stop
        </Button>
        <Button
          icon={<ArrowReset24Regular />}
          size="small"
          onClick={handleReset}
          disabled={!activeJob}
        >
          Reset
        </Button>
      </div>
    </div>
  );
};
