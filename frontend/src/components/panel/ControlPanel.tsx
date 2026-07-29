import { makeStyles, tokens } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useMemo, useEffect } from 'react';
import { ParamSection } from './ParamSection';
import { ParamRow } from './ParamRow';
import { useOverrideStore } from '../../stores/useOverrideStore';
import { usePluginStore } from '../../stores/usePluginStore';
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

  const loadSchema = usePluginStore((s) => s.loadSchema);
  const schemas = usePluginStore((s) => s.schemas);

  useEffect(() => {
    if (opId && !schemas[opId]) {
      loadSchema(opId);
    }
  }, [opId, schemas, loadSchema]);

  const groups = useMemo(() => {
    const map = new Map<string, ParamSchema[]>();
    const schemaList = schemas[opId] ?? [];
    for (const s of schemaList) {
      const g = s.group ?? 'General';
      if (!map.has(g)) map.set(g, []);
      map.get(g)!.push(s);
    }
    return map;
  }, [opId, schemas]);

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
    <div className={styles.root} data-testid="control-panel">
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
