import { makeStyles, tokens, Dialog, DialogSurface, DialogTitle, DialogBody, DialogActions, Button, Tab, TabList, Input, Select, Switch, Slider, Text, Label } from '@fluentui/react-components';
import { Dismiss24Regular } from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
import { useState, useEffect } from 'react';
import { useSettingsStore } from '../../stores/useSettingsStore';
import { DefaultSettings, type AppSettings, type GpsProvider, type RawEngine, type OutputFormat, type ThemeMode, type Language } from '../../types/settings';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    minHeight: '400px',
    minWidth: '500px',
  },
  tabPanel: {
    flex: 1,
    overflow: 'auto',
    padding: `${tokens.spacingVerticalL} ${tokens.spacingHorizontalL}`,
  },
  fieldRow: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    marginBottom: tokens.spacingVerticalM,
    gap: tokens.spacingHorizontalL,
  },
  fieldLabel: {
    fontSize: tokens.fontSizeBase200,
    minWidth: '120px',
  },
  fieldInput: {
    maxWidth: '200px',
  },
  sectionTitle: {
    fontSize: tokens.fontSizeBase300,
    fontWeight: tokens.fontWeightSemibold,
    marginBottom: tokens.spacingVerticalM,
    marginTop: tokens.spacingVerticalL,
    '&:first-child': {
      marginTop: 0,
    },
  },
  description: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground3,
    marginTop: `-${tokens.spacingVerticalS}`,
    marginBottom: tokens.spacingVerticalM,
  },
});

export const SettingsDialog: FunctionComponent<{ open: boolean; onClose: () => void }> = ({ open, onClose }) => {
  const styles = useStyles();
  const { settings, setSettings, saveSettings } = useSettingsStore();
  const [tab, setTab] = useState<string>('general');
  const [local, setLocal] = useState<AppSettings>({ ...settings });

  useEffect(() => {
    if (open) setLocal({ ...settings });
  }, [open, settings]);

  const handleSave = async () => {
    setSettings(local);
    await saveSettings();
    onClose();
  };

  const handleCancel = () => {
    setLocal({ ...settings });
    onClose();
  };

  const updateField = <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => {
    setLocal((prev) => ({ ...prev, [key]: value }));
  };

  return (
    <Dialog open={open} onOpenChange={(_e, data) => { if (!data.open) handleCancel(); }}>
      <DialogSurface className={styles.root}>
        <DialogTitle
          action={<Button appearance="subtle" aria-label="close" icon={<Dismiss24Regular />} onClick={handleCancel} />}
        >
          Settings
        </DialogTitle>
        <DialogBody style={{ display: 'flex', flexDirection: 'column', overflow: 'hidden', padding: 0 }}>
          <TabList selectedValue={tab} onTabSelect={(_e, data) => setTab(data.value as string)}>
            <Tab value="general">General</Tab>
            <Tab value="backend">Backend</Tab>
            <Tab value="output">Output</Tab>
            <Tab value="advanced">Advanced</Tab>
          </TabList>

          {/* General */}
          {tab === 'general' && (
            <div className={styles.tabPanel}>
              <Text className={styles.sectionTitle}>Appearance</Text>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Theme</Label>
                <Select
                  className={styles.fieldInput}
                  value={local.themeMode}
                  onChange={(_e, data) => updateField('themeMode', data.value as ThemeMode)}
                  size="small"
                >
                  <option value="dark">Dark</option>
                  <option value="light">Light</option>
                  <option value="system">System</option>
                </Select>
              </div>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Language</Label>
                <Select
                  className={styles.fieldInput}
                  value={local.language}
                  onChange={(_e, data) => updateField('language', data.value as Language)}
                  size="small"
                >
                  <option value="en">English</option>
                  <option value="zh-CN">简体中文</option>
                  <option value="ja">日本語</option>
                </Select>
              </div>

              <Text className={styles.sectionTitle}>Thumbnails</Text>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Cache size</Label>
                <div className={styles.fieldInput}>
                  <Slider
                    min={50}
                    max={1000}
                    step={50}
                    value={local.thumbnailCacheMb}
                    onChange={(_e, data) => updateField('thumbnailCacheMb', data.value)}
                  />
                  <Text size={100}>{local.thumbnailCacheMb} MB</Text>
                </div>
              </div>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Thumbnail size</Label>
                <Select
                  className={styles.fieldInput}
                  value={local.thumbnailSize}
                  onChange={(_e, data) => updateField('thumbnailSize', data.value as 'tiny' | 'small' | 'medium' | 'large')}
                  size="small"
                >
                  <option value="tiny">Tiny (16px)</option>
                  <option value="small">Small (64px)</option>
                  <option value="medium">Medium (256px)</option>
                  <option value="large">Large (1024px)</option>
                </Select>
              </div>

              <Text className={styles.sectionTitle}>DAG Editor</Text>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Show grid</Label>
                <Switch
                  checked={local.showGrid}
                  onChange={(_e, data) => updateField('showGrid', data.checked === true)}
                />
              </div>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Snap to grid</Label>
                <Switch
                  checked={local.snapToGrid}
                  onChange={(_e, data) => updateField('snapToGrid', data.checked === true)}
                />
              </div>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Grid size</Label>
                <Input
                  className={styles.fieldInput}
                  type="number"
                  min={5}
                  max={50}
                  value={String(local.gridSize)}
                  onChange={(_e) => updateField('gridSize', parseInt((_e.target as HTMLInputElement).value) || 20)}
                  size="small"
                />
              </div>
            </div>
          )}

          {/* Backend */}
          {tab === 'backend' && (
            <div className={styles.tabPanel}>
              <Text className={styles.sectionTitle}>RAW Processing</Text>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>RAW engine</Label>
                <Select
                  className={styles.fieldInput}
                  value={local.rawEngine}
                  onChange={(_e, data) => updateField('rawEngine', data.value as RawEngine)}
                  size="small"
                >
                  <option value="libraw">LibRaw</option>
                  <option value="libraw_rs">LibRaw RS</option>
                </Select>
              </div>

              <Text className={styles.sectionTitle}>GPS</Text>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Provider</Label>
                <Select
                  className={styles.fieldInput}
                  value={local.gpsProvider}
                  onChange={(_e, data) => updateField('gpsProvider', data.value as GpsProvider)}
                  size="small"
                >
                  <option value="none">None</option>
                  <option value="gaode">Gaode</option>
                  <option value="baidu">Baidu</option>
                  <option value="google">Google</option>
                </Select>
              </div>

              <Text className={styles.sectionTitle}>Performance</Text>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Smart debounce</Label>
                <div className={styles.fieldInput}>
                  <Slider
                    min={0}
                    max={500}
                    step={10}
                    value={local.smartDebounceMs}
                    onChange={(_e, data) => updateField('smartDebounceMs', data.value)}
                  />
                  <Text size={100}>{local.smartDebounceMs}ms</Text>
                </div>
              </div>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Auto-save interval</Label>
                <div className={styles.fieldInput}>
                  <Slider
                    min={1000}
                    max={30000}
                    step={1000}
                    value={local.autoSaveIntervalMs}
                    onChange={(_e, data) => updateField('autoSaveIntervalMs', data.value)}
                  />
                  <Text size={100}>{local.autoSaveIntervalMs / 1000}s</Text>
                </div>
              </div>
            </div>
          )}

          {/* Output */}
          {tab === 'output' && (
            <div className={styles.tabPanel}>
              <Text className={styles.sectionTitle}>Default Output</Text>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Format</Label>
                <Select
                  className={styles.fieldInput}
                  value={local.defaultOutputFormat}
                  onChange={(_e, data) => updateField('defaultOutputFormat', data.value as OutputFormat)}
                  size="small"
                >
                  <option value="jxl">JPEG XL (JXL)</option>
                  <option value="avif">AVIF</option>
                  <option value="heif">HEIF</option>
                  <option value="png">PNG</option>
                  <option value="jpeg">JPEG</option>
                  <option value="tiff">TIFF</option>
                </Select>
              </div>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Output directory</Label>
                <Input
                  className={styles.fieldInput}
                  value={local.defaultOutputDir}
                  onChange={(_e) => updateField('defaultOutputDir', (_e.target as HTMLInputElement).value)}
                  placeholder="Same as input"
                  size="small"
                />
              </div>

              <Text className={styles.sectionTitle}>JXL Settings</Text>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Effort</Label>
                <div className={styles.fieldInput}>
                  <Slider
                    min={1}
                    max={9}
                    step={1}
                    value={local.defaultJxlEffort}
                    onChange={(_e, data) => updateField('defaultJxlEffort', data.value)}
                  />
                  <Text size={100}>{local.defaultJxlEffort}</Text>
                </div>
              </div>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Distance</Label>
                <div className={styles.fieldInput}>
                  <Slider
                    min={0.1}
                    max={5}
                    step={0.1}
                    value={local.defaultJxlDistance}
                    onChange={(_e, data) => updateField('defaultJxlDistance', data.value)}
                  />
                  <Text size={100}>{local.defaultJxlDistance.toFixed(1)}</Text>
                </div>
              </div>

              <Text className={styles.sectionTitle}>AVIF / HEIF Quality</Text>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>AVIF quality</Label>
                <Slider
                  className={styles.fieldInput}
                  min={1}
                  max={100}
                  step={1}
                  value={local.defaultAvifQuality}
                  onChange={(_e, data) => updateField('defaultAvifQuality', data.value)}
                />
              </div>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>HEIF quality</Label>
                <Slider
                  className={styles.fieldInput}
                  min={1}
                  max={100}
                  step={1}
                  value={local.defaultHeifQuality}
                  onChange={(_e, data) => updateField('defaultHeifQuality', data.value)}
                />
              </div>
            </div>
          )}

          {/* Advanced */}
          {tab === 'advanced' && (
            <div className={styles.tabPanel}>
              <Text className={styles.sectionTitle}>GPS API Keys</Text>
              <Text className={styles.description}>API keys for GPS reverse-geocoding providers</Text>
              {(['gaode', 'baidu', 'google'] as GpsProvider[]).map((provider) => (
                <div className={styles.fieldRow} key={provider}>
                  <Label className={styles.fieldLabel}>{provider.charAt(0).toUpperCase() + provider.slice(1)}</Label>
                  <Input
                    className={styles.fieldInput}
                    type="password"
                    value={local.gpsApiKeys[provider] ?? ''}
                    onChange={(_e) => {
                      const val = (_e.target as HTMLInputElement).value;
                      updateField('gpsApiKeys', { ...local.gpsApiKeys, [provider]: val });
                    }}
                    placeholder="API key"
                    size="small"
                  />
                </div>
              ))}

              <Text className={styles.sectionTitle}>Raw Engine Settings</Text>
              <Text className={styles.description}>Configure raw decoding engine parameters</Text>
              <div className={styles.fieldRow}>
                <Label className={styles.fieldLabel}>Reset all settings</Label>
                <Button
                  appearance="secondary"
                  size="small"
                  onClick={() => {
                    setLocal({ ...DefaultSettings });
                  }}
                >
                  Reset to Defaults
                </Button>
              </div>
            </div>
          )}
        </DialogBody>
        <DialogActions>
          <Button appearance="secondary" onClick={handleCancel}>Cancel</Button>
          <Button appearance="primary" onClick={handleSave}>Save</Button>
        </DialogActions>
      </DialogSurface>
    </Dialog>
  );
};
