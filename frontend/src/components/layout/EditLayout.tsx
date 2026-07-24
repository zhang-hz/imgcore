import { makeStyles, tokens } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useState, useCallback, useRef } from 'react';
import { FilmstripPanel } from '../filmstrip/FilmstripPanel';
import { PreviewView } from '../preview/PreviewView';
import { ParameterPanel } from '../panel/ParameterPanel';
import { PluginBrowser } from '../plugin-browser/PluginBrowser';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'row',
    flex: 1,
    overflow: 'hidden',
    minHeight: 0,
  },
  leftPanel: {
    width: 'var(--filmstrip-width)',
    flexShrink: 0,
    display: 'flex',
    flexDirection: 'column',
    borderRight: `1px solid ${tokens.colorNeutralStroke1}`,
    backgroundColor: tokens.colorNeutralBackground1,
  },
  centerPanel: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
    minWidth: '200px',
    position: 'relative',
  },
  rightPanel: {
    width: 'var(--panel-width)',
    flexShrink: 0,
    display: 'flex',
    flexDirection: 'column',
    borderLeft: `1px solid ${tokens.colorNeutralStroke1}`,
    backgroundColor: tokens.colorNeutralBackground1,
  },
  splitter: {
    width: 'var(--splitter-width, 4px)',
    cursor: 'col-resize',
    flexShrink: 0,
    backgroundColor: 'transparent',
    position: 'relative',
    ':hover': {
      backgroundColor: tokens.colorNeutralStroke1Hover,
    },
  },
  pluginBrowserToggle: {
    position: 'absolute',
    bottom: tokens.spacingVerticalM,
    right: tokens.spacingHorizontalM,
    zIndex: 10,
  },
});

export const EditLayout: FunctionComponent = () => {
  const styles = useStyles();
  const [leftWidth, setLeftWidth] = useState(240);
  const [rightWidth, setRightWidth] = useState(320);
  const [showPluginBrowser, setShowPluginBrowser] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);

  const handleLeftDividerMouseDown = useCallback((e: React.MouseEvent) => {
    e.preventDefault();
    const startX = e.clientX;
    const startWidth = leftWidth;

    const handleMouseMove = (ev: MouseEvent) => {
      const delta = ev.clientX - startX;
      setLeftWidth(Math.max(160, Math.min(480, startWidth + delta)));
    };

    const handleMouseUp = () => {
      document.removeEventListener('mousemove', handleMouseMove);
      document.removeEventListener('mouseup', handleMouseUp);
    };

    document.addEventListener('mousemove', handleMouseMove);
    document.addEventListener('mouseup', handleMouseUp);
  }, [leftWidth]);

  const handleRightDividerMouseDown = useCallback((e: React.MouseEvent) => {
    e.preventDefault();
    const startX = e.clientX;
    const startWidth = rightWidth;

    const handleMouseMove = (ev: MouseEvent) => {
      const delta = startX - ev.clientX;
      setRightWidth(Math.max(200, Math.min(480, startWidth + delta)));
    };

    const handleMouseUp = () => {
      document.removeEventListener('mousemove', handleMouseMove);
      document.removeEventListener('mouseup', handleMouseUp);
    };

    document.addEventListener('mousemove', handleMouseMove);
    document.addEventListener('mouseup', handleMouseUp);
  }, [rightWidth]);

  return (
    <div ref={containerRef} className={styles.root}>
      {/* Left: Filmstrip */}
      <div className={styles.leftPanel} style={{ width: leftWidth }}>
        <FilmstripPanel />
      </div>

      {/* Left divider */}
      <div className={styles.splitter} onMouseDown={handleLeftDividerMouseDown} />

      {/* Center: Preview */}
      <div className={styles.centerPanel}>
        <PreviewView />
        {showPluginBrowser && (
          <div style={{ position: 'absolute', inset: 0, zIndex: 5 }}>
            <PluginBrowser onClose={() => setShowPluginBrowser(false)} />
          </div>
        )}
      </div>

      {/* Right divider */}
      <div className={styles.splitter} onMouseDown={handleRightDividerMouseDown} />

      {/* Right: Parameter Panel */}
      <div className={styles.rightPanel} style={{ width: rightWidth }}>
        <ParameterPanel onTogglePluginBrowser={() => setShowPluginBrowser((p) => !p)} />
      </div>
    </div>
  );
};
