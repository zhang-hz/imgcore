import { makeStyles, tokens } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useMemo } from 'react';
import { ParamSection } from './ParamSection';
import { ParamRow } from './ParamRow';
import { useOverrideStore } from '../../stores/useOverrideStore';
import type { ParamSchema } from '../../types/schema';
import type { OverrideMode } from './ParamRow';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
  },
  emptyState: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    padding: tokens.spacingVerticalXXL,
    color: tokens.colorNeutralForeground2,
    fontSize: tokens.fontSizeBase200,
  },
  noParams: {
    padding: tokens.spacingVerticalL,
    textAlign: 'center',
    color: tokens.colorNeutralForeground3,
    fontSize: tokens.fontSizeBase100,
  },
});

export interface ControlPanelProps {
  nodeId: string;
  params: Record<string, unknown>;
  opId: string;
  onParamChange: (key: string, value: unknown) => void;
}

/** Mock param schemas for display — in production these come from the backend via Tauri invoke */
const MOCK_SCHEMAS: Record<string, ParamSchema[]> = {
  exposure: [
    { key: 'exposure', label: 'Exposure', type: 'f32', default_value: 0.0, min: -5, max: 5, step: 0.01, unit: 'EV', group: 'Basic', description: 'Adjust overall brightness' },
    { key: 'offset', label: 'Offset', type: 'f32', default_value: 0.0, min: -1, max: 1, step: 0.01, group: 'Basic' },
    { key: 'gamma', label: 'Gamma', type: 'f32', default_value: 1.0, min: 0.1, max: 5, step: 0.01, group: 'Advanced' },
  ],
  tone_curve: [
    { key: 'curve', label: 'Tone Curve', type: 'curve', default_value: [{ x: 0, y: 0 }, { x: 1, y: 1 }], group: 'Curve' },
    { key: 'mode', label: 'Mode', type: 'enum', default_value: 'rgb', enum_values: ['rgb', 'luminosity', 'individual'], enum_labels: ['RGB', 'Luminosity', 'Individual'], group: 'Curve' },
  ],
  sharpen: [
    { key: 'amount', label: 'Amount', type: 'f32', default_value: 1.0, min: 0, max: 5, step: 0.1, group: 'Basic' },
    { key: 'radius', label: 'Radius', type: 'f32', default_value: 1.0, min: 0.1, max: 10, step: 0.1, unit: 'px', group: 'Basic' },
    { key: 'threshold', label: 'Threshold', type: 'f32', default_value: 0.0, min: 0, max: 1, step: 0.01, group: 'Advanced' },
  ],
};

export const ControlPanel: FunctionComponent<ControlPanelProps> = ({
  nodeId: _nodeId,
  params,
  opId,
  onParamChange,
}) => {
  const styles = useStyles();
  const overrideEnabled = useOverrideStore((s) => s.enabled);
  const activeImageId = useOverrideStore((s) => s.activeImageId);
  const setOverride = useOverrideStore((s) => s.setOverride);
  const hasOverride = useOverrideStore((s) => s.hasOverride);

  const schemas = MOCK_SCHEMAS[opId] ?? [];
  if (schemas.length === 0) {
    return <div className={styles.noParams}>No parameters available</div>;
  }

  // Group by schema.group
  const groups = useMemo(() => {
    const map = new Map<string, ParamSchema[]>();
    for (const s of schemas) {
      const g = s.group ?? 'General';
      if (!map.has(g)) map.set(g, []);
      map.get(g)!.push(s);
    }
    return map;
  }, [schemas]);

  const getParamValue = (key: string, defaultValue: unknown): unknown => {
    if (overrideEnabled && activeImageId && hasOverride(activeImageId, key)) {
      return useOverrideStore.getState().getEffectiveValue(activeImageId, key, defaultValue);
    }
    return params[key] ?? defaultValue;
  };

  const getOverrideMode = (key: string): OverrideMode => {
    if (!overrideEnabled) return 'inherited';
    if (activeImageId && hasOverride(activeImageId, key)) return 'override';
    return 'inherited';
  };

  const handleParamChange = (key: string, value: unknown) => {
    if (overrideEnabled && activeImageId) {
      const originalValue = params[key] ?? null;
      setOverride(activeImageId, key, value, originalValue);
    }
    onParamChange(key, value);
  };

  if (groups.size === 0) {
    return <div className={styles.noParams}>No parameters available</div>;
  }

  return (
    <div className={styles.root}>
      {Array.from(groups.entries()).map(([groupName, groupSchemas]) => (
        <ParamSection key={groupName} title={groupName}>
          {groupSchemas.map((schema) => {
            const mode = getOverrideMode(schema.key);
            return (
              <ParamRow
                key={schema.key}
                schema={schema}
                value={getParamValue(schema.key, schema.default_value)}
                hasOverride={mode === 'override'}
                overrideMode={mode}
                disabled={mode === 'inherited' && overrideEnabled}
                onChange={(v) => handleParamChange(schema.key, v)}
              />
            );
          })}
        </ParamSection>
      ))}
    </div>
  );
};
