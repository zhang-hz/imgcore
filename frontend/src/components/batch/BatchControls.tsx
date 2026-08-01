import { makeStyles, tokens, Button, Text, Input, Select, Label } from '@fluentui/react-components';
import { Play24Regular } from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
import { usePipelineStore } from '../../stores/usePipelineStore';
import { useToastStore } from '../../stores/useToastStore';
import { useBatchStore } from '../../stores/useBatchStore';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    overflow: 'hidden',
  },
  header: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    padding: `${tokens.spacingVerticalXS} ${tokens.spacingHorizontalM}`,
    borderBottom: `1px solid ${tokens.colorNeutralStroke2}`,
    fontSize: tokens.fontSizeBase200,
    fontWeight: tokens.fontWeightSemibold,
    color: tokens.colorNeutralForeground2,
    flexShrink: 0,
  },
  content: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    gap: tokens.spacingVerticalM,
    padding: tokens.spacingVerticalM,
    overflow: 'auto',
  },
  sectionTitle: {
    fontSize: tokens.fontSizeBase100,
    fontWeight: tokens.fontWeightSemibold,
    color: tokens.colorNeutralForeground3,
    textTransform: 'uppercase',
    letterSpacing: '0.5px',
    marginTop: tokens.spacingVerticalS,
    '&:first-child': {
      marginTop: 0,
    },
  },
  fieldRow: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: tokens.spacingHorizontalS,
  },
  fieldLabel: {
    fontSize: tokens.fontSizeBase200,
    color: tokens.colorNeutralForeground2,
    flexShrink: 0,
  },
  fieldControl: {
    maxWidth: '100px',
    minWidth: '60px',
  },
  applyBtn: {
    width: '100%',
    border: `1px solid var(--brandFg1)`,
    color: 'var(--brandFg1)',
    backgroundColor: 'transparent',
    marginTop: 'auto',
  },
});

export const BatchControls: FunctionComponent = () => {
  const styles = useStyles();
  const params = useBatchStore((s) => s.params);
  const isRunning = useBatchStore((s) => s.isRunning);
  const isPaused = useBatchStore((s) => s.isPaused);
  const queue = useBatchStore((s) => s.queue);
  const startBatchV2 = useBatchStore((s) => s.startBatchV2);
  const updateParams = useBatchStore((s) => s.updateParams);

  const locked = isRunning || isPaused;

  const handleStart = () => {
    // T4b：preset_id 契约修正——传当前管线的 preset id（loadPipeline 后非空），
    // 无 preset 时传空串 → startBatchV2 内转 nil-UUID → 后端从 active_pipeline 派生
    const presetId = usePipelineStore.getState().pipelineId ?? '';
    startBatchV2(presetId, queue.map((i) => i.file_id))
      .catch((err) => {
        console.warn('[BatchControls] start failed:', err);
        useToastStore.getState().showToast({ type: 'error', title: 'Batch start failed', message: String(err) });
      });
  };

  return (
    <div className={styles.root} data-testid="batch-params">
      <div className={styles.header}>
        <span>BATCH SETTINGS</span>
      </div>
      <div className={styles.content}>
        <Text className={styles.sectionTitle}>Process</Text>

        <div className={styles.fieldRow}>
          <Label className={styles.fieldLabel}>Concurrency</Label>
          <Input
            className={styles.fieldControl}
            type="number"
            size="small"
            min={1}
            max={16}
            value={String(params.concurrency)}
            disabled={locked}
            onChange={(_e) => {
              const val = parseInt((_e.target as HTMLInputElement).value) || 1;
              updateParams({ concurrency: Math.max(1, Math.min(16, val)) });
            }}
          />
        </div>

        <div className={styles.fieldRow}>
          <Label className={styles.fieldLabel}>Retry</Label>
          <Input
            className={styles.fieldControl}
            type="number"
            size="small"
            min={0}
            max={10}
            value={String(params.retry_count)}
            disabled={locked}
            onChange={(_e) => {
              const val = parseInt((_e.target as HTMLInputElement).value) || 0;
              updateParams({ retry_count: Math.max(0, Math.min(10, val)) });
            }}
          />
        </div>

        <div className={styles.fieldRow}>
          <Label className={styles.fieldLabel}>On Error</Label>
          <Select
            className={styles.fieldControl}
            size="small"
            value={params.on_error}
            disabled={locked}
            onChange={(_e, data) => updateParams({ on_error: data.value as 'continue' | 'pause' | 'skip' })}
          >
            <option value="continue">Continue</option>
            <option value="pause">Pause</option>
            <option value="skip">Skip</option>
          </Select>
        </div>

        <Text className={styles.sectionTitle}>Pipeline</Text>

        <div className={styles.fieldRow}>
          <Label className={styles.fieldLabel}>Preset</Label>
          <Select
            className={styles.fieldControl}
            size="small"
            value="default"
            disabled={locked}
          >
            <option value="default">Default</option>
          </Select>
        </div>

        <div className={styles.fieldRow}>
          <Label className={styles.fieldLabel}>Override</Label>
          <Select
            className={styles.fieldControl}
            size="small"
            value="none"
            disabled={locked}
          >
            <option value="none">None</option>
            <option value="template">Template</option>
            <option value="group">Group</option>
          </Select>
        </div>

        <Button
          className={styles.applyBtn}
          appearance="outline"
          disabled={locked}
          onClick={() => {
            const state = useBatchStore.getState();
            const count = state.queue.length;
            state.addLog({
              level: 'info',
              code: 'settings_applied',
              message: `Settings applied to ${count} queued items`,
            });
          }}
          data-testid="apply-to-all"
        >
          Apply to All
        </Button>

        <Button
          icon={<Play24Regular />}
          appearance="primary"
          size="small"
          onClick={handleStart}
          disabled={locked || queue.length === 0}
          style={{ width: '100%', marginTop: '8px' }}
          data-testid="batch-start"
        >
          Start
        </Button>
      </div>
    </div>
  );
};
