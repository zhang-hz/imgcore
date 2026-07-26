import { makeStyles, tokens, Dialog, DialogSurface, DialogTitle, DialogBody, DialogActions, Button, Tab, TabList, Input, Select, Switch, Slider, Text, Label } from '@fluentui/react-components';
import { Dismiss24Regular } from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
import { useState, useEffect } from 'react';
import { useSettingsStore } from '../../stores/useSettingsStore';
import { DefaultSettings, type AppSettings, type GpsProvider, type RawEngine, type OutputFormat, type ThemeMode, type Language } from '../../types/settings';

const useStyles = makeStyles({
  surface: {
    width: '640px',
    maxHeight: '560px',
    display: 'flex',
    flexDirection: 'column',
  },
  body: {
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
    padding: '0 !important',
    flex: 1,
  },
  tabPanel: {
    flex: 1,
    overflow: 'auto',
    padding: `${tokens.spacingVerticalL} ${tokens.spacingHorizontalL}`,
  },
  fieldRow: {
    display: 'flex',
    alignItems: 'flex-start',
    marginBottom: tokens.spacingVerticalM,
    gap: tokens.spacingHorizontalL,
  },
  fieldLabelArea: {
    width: '140px',
    flexShrink: 0,
    textAlign: 'right',
    paddingTop: '4px',
  },
  fieldLabel: {
    fontSize: tokens.fontSizeBase200,
  },
  fieldControlArea: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    gap: '2px',
  },
  fieldInput: {
    maxWidth: '240px',
  },
  fieldDescription: {
    fontSize: '9px',
    color: tokens.colorNeutralForeground3,
    lineHeight: 1.4,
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
  footer: {
    display: 'flex',
    justifyContent: 'space-between',
    width: '100%',
    borderTop: `1px solid ${tokens.colorNeutralStroke2}`,
    padding: `${tokens.spacingVerticalM} ${tokens.spacingHorizontalL}`,
  },
  footerRight: {
    display: 'flex',
    gap: tokens.spacingHorizontalS,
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

  const handleReset = () => {
    setLocal({ ...DefaultSettings });
  };

  const updateField = <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => {
    setLocal((prev) => ({ ...prev, [key]: value }));
  };

  return (
    <Dialog open={open} onOpenChange={(_e, data) => { if (!data.open) handleCancel(); }}>
      <DialogSurface className={styles.surface} data-testid="settings-dialog">
        <DialogTitle
          action={<Button appearance="subtle" aria-label="close" icon={<Dismiss24Regular />} onClick={handleCancel} />}
        >
          Settings
        </DialogTitle>
        <DialogBody className={styles.body}>
          <TabList selectedValue={tab} onTabSelect={(_e, data) => setTab(data.value as string)} data-testid="settings-tabs">
            <Tab value="general" data-testid="settings-tab-general">General</Tab>
            <Tab value="backend" data-testid="settings-tab-backend">Backend</Tab>
            <Tab value="output" data-testid="settings-tab-output">Output</Tab>
            <Tab value="advanced" data-testid="settings-tab-advanced">Advanced</Tab>
          </TabList>

          {/* General */}
          {tab === 'general' && (
            <div className={styles.tabPanel}>
              <Text className={styles.sectionTitle}>Appearance</Text>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Theme</Label>
                </div>
                <div className={styles.fieldControlArea}>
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
                  <Text className={styles.fieldDescription}>Choose between dark, light, or auto-detect from system preference</Text>
                </div>
              </div>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Language</Label>
                </div>
                <div className={styles.fieldControlArea}>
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
                  <Text className={styles.fieldDescription}>Interface language (app restart may be required)</Text>
                </div>
              </div>

              <Text className={styles.sectionTitle}>Thumbnails</Text>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Cache size</Label>
                </div>
                <div className={styles.fieldControlArea}>
                  <Slider
                    min={50}
                    max={1000}
                    step={50}
                    value={local.thumbnailCacheMb}
                    onChange={(_e, data) => updateField('thumbnailCacheMb', data.value)}
                  />
                  <Text size={100}>{local.thumbnailCacheMb} MB</Text>
                  <Text className={styles.fieldDescription}>Maximum disk space for thumbnail cache</Text>
                </div>
              </div>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Thumbnail size</Label>
                </div>
                <div className={styles.fieldControlArea}>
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
                  <Text className={styles.fieldDescription}>Resolution of generated thumbnails</Text>
                </div>
              </div>

              <Text className={styles.sectionTitle}>DAG Editor</Text>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Show grid</Label>
                </div>
                <div className={styles.fieldControlArea}>
                  <Switch
                    checked={local.showGrid}
                    onChange={(_e, data) => updateField('showGrid', data.checked === true)}
                  />
                  <Text className={styles.fieldDescription}>Display grid background in the pipeline editor</Text>
                </div>
              </div>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Snap to grid</Label>
                </div>
                <div className={styles.fieldControlArea}>
                  <Switch
                    checked={local.snapToGrid}
                    onChange={(_e, data) => updateField('snapToGrid', data.checked === true)}
                  />
                  <Text className={styles.fieldDescription}>Snap nodes to grid when dragging</Text>
                </div>
              </div>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Grid size</Label>
                </div>
                <div className={styles.fieldControlArea}>
                  <Input
                    className={styles.fieldInput}
                    type="number"
                    min={5}
                    max={50}
                    value={String(local.gridSize)}
                    onChange={(_e) => updateField('gridSize', parseInt((_e.target as HTMLInputElement).value) || 20)}
                    size="small"
                  />
                  <Text className={styles.fieldDescription}>Grid spacing in pixels</Text>
                </div>
              </div>
            </div>
          )}

          {/* Backend */}
          {tab === 'backend' && (
            <div className={styles.tabPanel}>
              <Text className={styles.sectionTitle}>RAW Processing</Text>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>RAW engine</Label>
                </div>
                <div className={styles.fieldControlArea}>
                  <Select
                    className={styles.fieldInput}
                    value={local.rawEngine}
                    onChange={(_e, data) => updateField('rawEngine', data.value as RawEngine)}
                    size="small"
                  >
                    <option value="libraw">LibRaw</option>
                    <option value="libraw_rs">LibRaw RS</option>
                  </Select>
                  <Text className={styles.fieldDescription}>Engine used for decoding RAW files</Text>
                </div>
              </div>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Smart debounce</Label>
                </div>
                <div className={styles.fieldControlArea}>
                  <Slider
                    min={0}
                    max={500}
                    step={10}
                    value={local.smartDebounceMs}
                    onChange={(_e, data) => updateField('smartDebounceMs', data.value)}
                  />
                  <Text size={100}>{local.smartDebounceMs}ms</Text>
                  <Text className={styles.fieldDescription}>Debounce interval for live preview updates</Text>
                </div>
              </div>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Auto-save interval</Label>
                </div>
                <div className={styles.fieldControlArea}>
                  <Slider
                    min={1000}
                    max={30000}
                    step={1000}
                    value={local.autoSaveIntervalMs}
                    onChange={(_e, data) => updateField('autoSaveIntervalMs', data.value)}
                  />
                  <Text size={100}>{local.autoSaveIntervalMs / 1000}s</Text>
                  <Text className={styles.fieldDescription}>Automatic save interval for pipeline changes</Text>
                </div>
              </div>

              <Text className={styles.sectionTitle}>GPS</Text>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Provider</Label>
                </div>
                <div className={styles.fieldControlArea}>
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
                  <Text className={styles.fieldDescription}>GPS reverse-geocoding provider for location data</Text>
                </div>
              </div>
            </div>
          )}

          {/* Output */}
          {tab === 'output' && (
            <div className={styles.tabPanel}>
              <Text className={styles.sectionTitle}>Default Output</Text>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Format</Label>
                </div>
                <div className={styles.fieldControlArea}>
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
                  <Text className={styles.fieldDescription}>Default output format for processed images</Text>
                </div>
              </div>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Output directory</Label>
                </div>
                <div className={styles.fieldControlArea}>
                  <Input
                    className={styles.fieldInput}
                    value={local.defaultOutputDir}
                    onChange={(_e) => updateField('defaultOutputDir', (_e.target as HTMLInputElement).value)}
                    placeholder="Same as input"
                    size="small"
                  />
                  <Text className={styles.fieldDescription}>Default directory for saving processed images</Text>
                </div>
              </div>

              <Text className={styles.sectionTitle}>JXL Settings</Text>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Effort</Label>
                </div>
                <div className={styles.fieldControlArea}>
                  <Slider
                    min={1}
                    max={9}
                    step={1}
                    value={local.defaultJxlEffort}
                    onChange={(_e, data) => updateField('defaultJxlEffort', data.value)}
                  />
                  <Text size={100}>{local.defaultJxlEffort}</Text>
                  <Text className={styles.fieldDescription}>JPEG XL encoding effort (higher = better compression, slower)</Text>
                </div>
              </div>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Distance</Label>
                </div>
                <div className={styles.fieldControlArea}>
                  <Slider
                    min={0.1}
                    max={5}
                    step={0.1}
                    value={local.defaultJxlDistance}
                    onChange={(_e, data) => updateField('defaultJxlDistance', data.value)}
                  />
                  <Text size={100}>{local.defaultJxlDistance.toFixed(1)}</Text>
                  <Text className={styles.fieldDescription}>JPEG XL distance (lower = higher quality, larger files)</Text>
                </div>
              </div>

              <Text className={styles.sectionTitle}>AVIF / HEIF Quality</Text>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>AVIF quality</Label>
                </div>
                <div className={styles.fieldControlArea}>
                  <Slider
                    className={styles.fieldInput}
                    min={1}
                    max={100}
                    step={1}
                    value={local.defaultAvifQuality}
                    onChange={(_e, data) => updateField('defaultAvifQuality', data.value)}
                  />
                  <Text className={styles.fieldDescription}>Default AVIF encode quality</Text>
                </div>
              </div>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>HEIF quality</Label>
                </div>
                <div className={styles.fieldControlArea}>
                  <Slider
                    className={styles.fieldInput}
                    min={1}
                    max={100}
                    step={1}
                    value={local.defaultHeifQuality}
                    onChange={(_e, data) => updateField('defaultHeifQuality', data.value)}
                  />
                  <Text className={styles.fieldDescription}>Default HEIF encode quality</Text>
                </div>
              </div>
            </div>
          )}

          {/* Advanced */}
          {tab === 'advanced' && (
            <div className={styles.tabPanel}>
              <Text className={styles.sectionTitle}>GPS API Keys</Text>
              <Text className={styles.fieldDescription}>API keys for GPS reverse-geocoding providers</Text>
              {(['gaode', 'baidu', 'google'] as GpsProvider[]).map((provider) => (
                <div className={styles.fieldRow} key={provider}>
                  <div className={styles.fieldLabelArea}>
                    <Label className={styles.fieldLabel}>{provider.charAt(0).toUpperCase() + provider.slice(1)}</Label>
                  </div>
                  <div className={styles.fieldControlArea}>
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
                    <Text className={styles.fieldDescription}>API key for {provider} reverse-geocoding service</Text>
                  </div>
                </div>
              ))}

              <Text className={styles.sectionTitle}>Raw Engine Settings</Text>
              <Text className={styles.fieldDescription}>Configure raw decoding engine parameters</Text>
              <div className={styles.fieldRow}>
                <div className={styles.fieldLabelArea}>
                  <Label className={styles.fieldLabel}>Reset all settings</Label>
                </div>
                <div className={styles.fieldControlArea}>
                  <Button
                    appearance="secondary"
                    size="small"
                    onClick={handleReset}
                  >
                    Reset to Defaults
                  </Button>
                  <Text className={styles.fieldDescription}>Restore all settings to their default values</Text>
                </div>
              </div>
            </div>
          )}
        </DialogBody>
        <DialogActions className={styles.footer}>
          <Button appearance="secondary" onClick={handleReset}>Reset</Button>
          <div className={styles.footerRight}>
            <Button appearance="secondary" onClick={handleCancel}>Cancel</Button>
            <Button appearance="primary" onClick={handleSave}>Save</Button>
          </div>
        </DialogActions>
      </DialogSurface>
    </Dialog>
  );
};
