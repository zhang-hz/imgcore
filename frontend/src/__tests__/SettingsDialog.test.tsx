import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { SettingsDialog } from '../components/settings/SettingsDialog';
import { useSettingsStore } from '../stores/useSettingsStore';

const mockSettingsGet = vi.hoisted(() => vi.fn());

vi.mock('../api/settings', async (importOriginal) => {
  const mod = await importOriginal<typeof import('../api/settings')>();
  return { ...mod, settingsApi: { get: mockSettingsGet, set: vi.fn() } };
});

function fullRawSettings() {
  return {
    gps_provider: 'google',
    gps_api_keys: { google: 'key-1' },
    smart_debounce_ms: 250,
    thumbnail_cache_mb: 200,
    raw_engine: 'lib_raw',
    default_output_format: 'avif',
    default_output_dir: '/tmp/out',
    default_jxl_effort: 5,
    default_jxl_distance: 2.0,
    default_avif_quality: 80,
    default_heif_quality: 70,
    theme: 'light',
    language: 'zh-CN',
    preview_cache_mb: null,
    auto_clear_cache: null,
    worker_threads: null,
    gpu_acceleration: null,
    default_jpeg_quality: null,
    plugin_directory: null,
    log_level: null,
    max_log_size_mb: null,
  };
}

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

describe('SettingsDialog', () => {
  beforeEach(() => {
    mockSettingsGet.mockReset();
    useSettingsStore.setState({ hasLoaded: false, isLoading: false });
  });

  it('打开时若尚未从后端加载，先 loadSettings 再渲染真实配置（审计 F02）', async () => {
    mockSettingsGet.mockResolvedValue(fullRawSettings());
    withFluent(<SettingsDialog open onClose={() => {}} />);
    expect(mockSettingsGet).toHaveBeenCalledTimes(1);
    await waitFor(() => expect(useSettingsStore.getState().hasLoaded).toBe(true));
    // 加载完成后 store 持有后端真实配置
    expect(useSettingsStore.getState().settings.themeMode).toBe('light');
    expect(screen.getByText('Settings')).toBeDefined();
  });

  it('已加载过则不重复请求后端', () => {
    useSettingsStore.setState({ hasLoaded: true });
    mockSettingsGet.mockResolvedValue(fullRawSettings());
    withFluent(<SettingsDialog open onClose={() => {}} />);
    expect(mockSettingsGet).not.toHaveBeenCalled();
  });
});

describe('SettingsDialog 规格补齐字段（审计 F31）', () => {
  beforeEach(() => {
    mockSettingsGet.mockReset();
    useSettingsStore.setState({ hasLoaded: true, settings: useSettingsStore.getInitialState().settings });
  });

  it('General 页签渲染 Debounce/Preview Cache/Auto Clear', () => {
    withFluent(<SettingsDialog open onClose={() => {}} />);
    // 默认在 general 页签
    expect(screen.getByText('Debounce (ms)')).toBeInTheDocument();
    expect(screen.getByText('Preview Cache')).toBeInTheDocument();
    expect(screen.getByText('Auto Clear')).toBeInTheDocument();
  });

  it('Backend 页签渲染 Worker Threads/Memory Budget/GPU Acceleration', () => {
    withFluent(<SettingsDialog open onClose={() => {}} />);
    fireEvent.click(screen.getByTestId('settings-tab-backend'));
    expect(screen.getByText('Worker Threads')).toBeInTheDocument();
    expect(screen.getByText('Memory Budget')).toBeInTheDocument();
    expect(screen.getByText('GPU Acceleration')).toBeInTheDocument();
  });

  it('Output 页签渲染 JPEG Quality', () => {
    withFluent(<SettingsDialog open onClose={() => {}} />);
    fireEvent.click(screen.getByTestId('settings-tab-output'));
    expect(screen.getByText('JPEG quality')).toBeInTheDocument();
  });

  it('Advanced 页签渲染 Plugin Directory/Log Level/Max Log Size', () => {
    withFluent(<SettingsDialog open onClose={() => {}} />);
    fireEvent.click(screen.getByTestId('settings-tab-advanced'));
    expect(screen.getByText('Plugin Directory')).toBeInTheDocument();
    expect(screen.getByText('Log Level')).toBeInTheDocument();
    expect(screen.getByText('Max Log Size')).toBeInTheDocument();
  });
});
