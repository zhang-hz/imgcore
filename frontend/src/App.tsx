import { makeStyles, tokens } from '@fluentui/react-components';
import { useState, useEffect } from 'react';
import { TitleBar } from './components/layout/TitleBar';
import { StatusBar } from './components/layout/StatusBar';
import { EditLayout } from './components/layout/EditLayout';
import { BatchLayout } from './components/layout/BatchLayout';
import { SettingsDialog } from './components/settings/SettingsDialog';
import { useAppStore } from './stores/useAppStore';
import { useSettingsStore } from './stores/useSettingsStore';
import { useKeyboard, type KeyBinding } from './hooks/useKeyboard';
import { usePipelineStore } from './stores/usePipelineStore';
import { useFilmstripStore } from './stores/useFilmstripStore';
import { useAppEvents } from './hooks/useTauriEvent';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    height: '100vh',
    width: '100vw',
    overflow: 'hidden',
    backgroundColor: tokens.colorNeutralBackground1,
    color: tokens.colorNeutralForeground1,
    fontFamily: tokens.fontFamilyBase,
  },
  main: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
  },
});

export function App() {
  const styles = useStyles();
  const mode = useAppStore((s) => s.mode);
  const [settingsOpen, setSettingsOpen] = useState(false);

  useEffect(() => {
    const handler = () => setSettingsOpen(true);
    window.addEventListener('imgcore:open-settings', handler);
    return () => window.removeEventListener('imgcore:open-settings', handler);
  }, []);

  // Wire up all Tauri events to their respective Zustand stores
  useAppEvents();

  // Tauri backend initialization — load initial data
  useEffect(() => {
    const initialize = async () => {
      try {
        const { invoke } = await import('@tauri-apps/api/core');
        const files = await invoke('list_files');
        useAppStore.getState().setLibrary(files as any[]);
        await useSettingsStore.getState().loadSettings();
      } catch (e) {
        console.warn('Tauri backend not available, running in standalone mode:', e);
      }
    };
    initialize();
  }, []);

  // Keyboard shortcut store selectors
  const toggleMode = useAppStore((s) => s.toggleMode);
  const library = useAppStore((s) => s.library);
  const selectedNodeId = usePipelineStore((s) => s.selectedNodeId);
  const removeNode = usePipelineStore((s) => s.removeNode);
  const setSelectedNode = usePipelineStore((s) => s.setSelectedNode);
  const undo = usePipelineStore((s) => s.undo);
  const redo = usePipelineStore((s) => s.redo);
  const clearSelection = useFilmstripStore((s) => s.clearSelection);
  const setSelectedIds = useFilmstripStore((s) => s.setSelectedIds);

  const bindings: KeyBinding[] = [
    // Edit mode shortcuts
    { key: 'Tab', handler: () => toggleMode(), preventDefault: false, description: 'Toggle Edit/Batch mode' },
    { key: 'Delete', handler: () => { if (selectedNodeId) removeNode(selectedNodeId); }, description: 'Delete selected node' },
    { key: 'Backspace', handler: () => { if (selectedNodeId) removeNode(selectedNodeId); }, description: 'Delete selected node' },

    // Undo/Redo
    { key: 'z', ctrl: true, handler: () => undo(), description: 'Undo' },
    { key: 'z', ctrl: true, shift: true, handler: () => redo(), description: 'Redo' },
    { key: 'y', ctrl: true, handler: () => redo(), description: 'Redo' },

    // Selection
    { key: 'a', ctrl: true, handler: () => setSelectedIds(library.map((f) => f.id)), description: 'Select all' },
    { key: 'd', ctrl: true, handler: () => clearSelection(), description: 'Deselect all' },
    { key: 'i', ctrl: true, shift: true, handler: () => { /* invert selection */ }, description: 'Invert selection' },

    // File operations
    { key: 'o', ctrl: true, handler: () => window.dispatchEvent(new CustomEvent('imgcore:open-files')), description: 'Open files' },
    { key: 's', ctrl: true, handler: () => window.dispatchEvent(new CustomEvent('imgcore:save-pipeline')), description: 'Save pipeline' },
    { key: 's', ctrl: true, shift: true, handler: () => window.dispatchEvent(new CustomEvent('imgcore:save-pipeline-as')), description: 'Save pipeline as' },

    // View shortcuts
    { key: 'f', ctrl: true, handler: () => window.dispatchEvent(new CustomEvent('imgcore:fit-to-window')), description: 'Fit to window' },
    { key: 'Tab', ctrl: true, handler: () => window.dispatchEvent(new CustomEvent('imgcore:focus-next-panel')), description: 'Focus next panel' },

    // Pipeline editing (nudge)
    { key: 'ArrowUp', handler: () => window.dispatchEvent(new CustomEvent('imgcore:nudge-up')), preventDefault: false, description: 'Nudge up' },
    { key: 'ArrowDown', handler: () => window.dispatchEvent(new CustomEvent('imgcore:nudge-down')), preventDefault: false, description: 'Nudge down' },
    { key: 'ArrowLeft', handler: () => window.dispatchEvent(new CustomEvent('imgcore:nudge-left')), preventDefault: false, description: 'Nudge left' },
    { key: 'ArrowRight', handler: () => window.dispatchEvent(new CustomEvent('imgcore:nudge-right')), preventDefault: false, description: 'Nudge right' },

    // Zoom
    { key: '=', ctrl: true, handler: () => window.dispatchEvent(new CustomEvent('imgcore:zoom-in')), description: 'Zoom in' },
    { key: '-', ctrl: true, handler: () => window.dispatchEvent(new CustomEvent('imgcore:zoom-out')), description: 'Zoom out' },
    { key: '0', ctrl: true, handler: () => window.dispatchEvent(new CustomEvent('imgcore:zoom-reset')), description: 'Reset zoom to 100%' },

    // Batch mode shortcuts
    { key: 'Enter', ctrl: true, shift: true, handler: () => window.dispatchEvent(new CustomEvent('imgcore:run-batch')), description: 'Run batch' },
    { key: 'Escape', handler: () => {
      if (mode === 'batch') {
        window.dispatchEvent(new CustomEvent('imgcore:cancel-batch'));
      }
      clearSelection();
      setSelectedNode(null);
    }, description: 'Cancel batch / Clear selection' },

    // Settings
    { key: ',', ctrl: true, handler: () => setSettingsOpen((v) => !v), description: 'Open Settings' },

    // Help
    { key: '/', ctrl: true, handler: () => window.dispatchEvent(new CustomEvent('imgcore:show-shortcuts')), description: 'Show keyboard shortcuts' },
  ];

  useKeyboard(bindings);

  return (
    <div className={styles.root}>
      <TitleBar />
      <div className={styles.main}>
        {mode === 'edit' ? <EditLayout /> : <BatchLayout />}
      </div>
      <StatusBar />
      {settingsOpen && <SettingsDialog open={settingsOpen} onClose={() => setSettingsOpen(false)} />}
    </div>
  );
}
