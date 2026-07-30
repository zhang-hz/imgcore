import { makeStyles, tokens, Text } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import type { StageProgress as StageProgressType } from '../../types/api';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    gap: '6px',
  },
  header: {
    fontSize: tokens.fontSizeBase200,
    fontWeight: tokens.fontWeightSemibold,
    color: tokens.colorNeutralForeground2,
  },
  bar: {
    display: 'flex',
    height: '6px',
    borderRadius: '3px',
    overflow: 'hidden',
    backgroundColor: tokens.colorNeutralStroke2,
  },
  segment: {
    height: '100%',
    transition: 'background-color 0.3s ease, width 0.3s ease',
  },
  segmentDone: {
    backgroundColor: 'var(--successFg)',
  },
  segmentRunning: {
    backgroundColor: 'var(--brandFg1)',
  },
  segmentPending: {
    backgroundColor: tokens.colorNeutralStroke2,
  },
  labels: {
    display: 'flex',
    justifyContent: 'space-between',
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground3,
  },
});

export interface StageProgressProps {
  stages: StageProgressType[];
}

export const StageProgress: FunctionComponent<StageProgressProps> = ({ stages }) => {
  const styles = useStyles();

  if (!stages || stages.length === 0) return null;

  const getSegmentClass = (state: string) => {
    switch (state) {
      case 'done':
      case 'skipped':
        return styles.segmentDone;
      case 'running':
        return styles.segmentRunning;
      default:
        return styles.segmentPending;
    }
  };

  return (
    <div className={styles.root} data-testid="stage-progress">
      <Text className={styles.header}>STAGES</Text>
      <div className={styles.bar}>
        {stages.map((stage, _index) => (
          <div
            key={stage.name}
            className={getSegmentClass(stage.state)}
            style={{ flex: 1 }}
            title={`${stage.name}: ${stage.state}`}
          />
        ))}
      </div>
      <div className={styles.labels}>
        {stages.map((stage, index) => (
          <span key={stage.name} style={{ color: stage.state === 'running' ? 'var(--brandFg1)' : undefined }}
            data-testid={`stage-${index}`}>
            {stage.name}
            {stage.state === 'running' && stage.progress > 0 ? ` (${Math.round(stage.progress)}%)` : ''}
          </span>
        ))}
      </div>
    </div>
  );
};
