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
  const pipelineId = usePipelineStore((s) => s.pipelineId);
  const pipelineName = usePipelineStore((s) => s.pipelineName);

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
            value={String(params.retryCount)}
            disabled={locked}
            onChange={(_e) => {
              const val = parseInt((_e.target as HTMLInputElement).value) || 0;
              updateParams({ retryCount: Math.max(0, Math.min(10, val)) });
            }}
          />
        </div>

        <div className={styles.fieldRow}>
          <Label className={styles.fieldLabel}>On Error</Label>
          <Select
            className={styles.fieldControl}
            size="small"
            value={params.onError}
            disabled={locked}
            onChange={(_e, data) => updateParams({ onError: data.value as 'continue' | 'pause' | 'skip' })}
          >
            <option value="continue">Continue</option>
            <option value="pause">Pause</option>
            <option value="skip">Skip</option>
          </Select>
        </div>

        <Text className={styles.sectionTitle}>Pipeline</Text>

        {/* Preset：当前架构只有"当前管线"一个 preset 来源（startBatchV2 会把
            pipelineId 传给后端，nil 时后端从 active_pipeline 派生），下拉展示
            真实管线名——无其他 preset 可切换，故无 onChange */}
        <div className={styles.fieldRow}>
          <Label className={styles.fieldLabel}>Preset</Label>
          <Select
            className={styles.fieldControl}
            size="small"
            value={pipelineId ? 'current' : 'default'}
            disabled={locked}
          >
            <option value={pipelineId ? 'current' : 'default'}>
              {pipelineId ? (pipelineName || 'Current Pipeline') : 'Default'}
            </option>
          </Select>
        </div>

        {/* Override：模板/分组覆盖尚无后端契约支撑，明确为占位（None 恒选中） */}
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
            const p = state.params;
            // 审计 F04/F07：Apply to All 真实应用参数——面板参数在 onChange
            // 时已实时写入 store.params（start 时随 batch_start 传给后端），
            // 此处显式落定并记录带参数明细的日志（原来只 addLog 不应用）
            state.updateParams({
              concurrency: p.concurrency,
              retryCount: p.retryCount,
              onError: p.onError,
            });
            state.addLog({
              level: 'info',
              code: 'settings_applied',
              message: `Settings applied to ${count} queued items (concurrency=${p.concurrency}, retryCount=${p.retryCount}, onError=${p.onError})`,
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
