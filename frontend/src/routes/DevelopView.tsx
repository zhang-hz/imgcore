import { useCallback, useRef, useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { ResizablePanel } from '../components/layout/ResizablePanel';
import { Splitter } from '../components/layout/Splitter';
import { FilmstripPanel } from '../components/filmstrip/FilmstripPanel';
import { PluginBrowser } from '../components/plugin-browser/PluginBrowser';
import { PipelineEditor } from '../components/pipeline/PipelineEditor';
import { PreviewView } from '../components/preview/PreviewView';
import { ParameterPanel } from '../components/panel/ParameterPanel';

const useStyles = makeStyles({
  container: {
    flex: 1,
    display: 'flex',
    overflow: 'hidden',
  },
  centerArea: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
    minWidth: 0,
  },
  leftSidebar: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    overflow: 'hidden',
  },
  // F07：上下分割区容器——minHeight 0 使 flex-basis 收缩生效，拖拽真正改变布局
  editorPane: {
    flex: 1,
    minHeight: 0,
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
  },
  previewPane: {
    flex: 1,
    minHeight: 0,
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
  },
});

export interface DevelopViewProps {
  /** F07：Ctrl+B 折叠 Filmstrip（App 提升状态） */
  filmstripCollapsed?: boolean;
  onToggleFilmstrip?: () => void;
  /** F07：Ctrl+\ 折叠右侧参数面板 */
  sidePanelCollapsed?: boolean;
  onToggleSidePanel?: () => void;
}

export function DevelopView({
  filmstripCollapsed,
  onToggleFilmstrip,
  sidePanelCollapsed,
  onToggleSidePanel,
}: DevelopViewProps) {
  const styles = useStyles();
  // F07：DAG/Preview 中央垂直分割比例（0-1，上/下）。Splitter onResize 接线后
  // 拖拽 delta 按容器高度换算为比例，真正改变布局（原 onResize 为空函数）
  const [splitRatio, setSplitRatio] = useState(0.5);
  const centerAreaRef = useRef<HTMLDivElement>(null);

  const handleSplitterResize = useCallback((delta: number) => {
    const height = centerAreaRef.current?.clientHeight ?? 0;
    if (height <= 0) return;
    setSplitRatio((p) => Math.max(0.15, Math.min(0.85, p + delta / height)));
  }, []);

  return (
    <div className={styles.container}>
      <ResizablePanel
        side="left"
        defaultSize={272}
        minSize={180}
        maxSize={400}
        storageKey="filmstrip-width"
        collapsed={filmstripCollapsed}
        onToggleCollapse={onToggleFilmstrip}
      >
        <div className={styles.leftSidebar}>
          <FilmstripPanel />
          <PluginBrowser />
        </div>
      </ResizablePanel>

      <div className={styles.centerArea} ref={centerAreaRef}>
        <div className={styles.editorPane} style={{ flexBasis: `${splitRatio * 100}%`, flexGrow: splitRatio, flexShrink: splitRatio }}>
          <PipelineEditor />
        </div>
        <Splitter direction="vertical" onResize={handleSplitterResize} />
        <div className={styles.previewPane} style={{ flexBasis: `${(1 - splitRatio) * 100}%`, flexGrow: 1 - splitRatio, flexShrink: 1 - splitRatio }}>
          <PreviewView />
        </div>
      </div>

      <ResizablePanel
        side="right"
        defaultSize={440}
        minSize={280}
        maxSize={600}
        storageKey="panel-width"
        collapsed={sidePanelCollapsed}
        onToggleCollapse={onToggleSidePanel}
      >
        <ParameterPanel onTogglePanel={() => onToggleSidePanel?.()} />
      </ResizablePanel>
    </div>
  );
}
