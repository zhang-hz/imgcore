import { makeStyles, tokens, Toolbar, ToolbarButton, ToolbarDivider, Slider, Text } from '@fluentui/react-components';
import {
  ZoomIn24Regular,
  ZoomOut24Regular,
  ArrowFit24Regular,
  ImageMultiple24Regular,
  Eye24Regular,
  FullScreenMaximize24Regular,
} from '@fluentui/react-icons';
import { convertFileSrc } from '@tauri-apps/api/core';
import type { FunctionComponent, CSSProperties } from 'react';
import { useState, useCallback, useRef, useEffect, useMemo } from 'react';
import { useAppStore } from '../../stores/useAppStore';
import { usePipelineStore } from '../../stores/usePipelineStore';
import { PreviewImage } from './PreviewImage';
import type { PreviewImageState } from './PreviewImage';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    overflow: 'hidden',
  },
  toolbar: {
    display: 'flex',
    alignItems: 'center',
    padding: `0 ${tokens.spacingHorizontalS}`,
    borderBottom: `1px solid ${tokens.colorNeutralStroke1}`,
    minHeight: 'var(--toolbar-height)',
    flexShrink: 0,
    gap: tokens.spacingHorizontalXS,
  },
  spacer: {
    flex: 1,
  },
  zoomSlider: {
    width: '100px',
  },
  zoomLabel: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground2,
    minWidth: '40px',
    textAlign: 'right',
  },
  canvas: {
    flex: 1,
    overflow: 'hidden',
    position: 'relative',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: tokens.colorNeutralBackground3,
  },
  placeholder: {
    color: tokens.colorNeutralForeground2,
    fontSize: tokens.fontSizeBase300,
  },
  badge: {
    position: 'absolute',
    bottom: tokens.spacingVerticalM,
    right: tokens.spacingHorizontalM,
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground2,
    backgroundColor: tokens.colorNeutralBackground1,
    padding: `2px ${tokens.spacingHorizontalS}`,
    borderRadius: tokens.borderRadiusSmall,
    opacity: 0.8,
    zIndex: 1,
  },
  // Before/after split view styles
  splitContainer: {
    display: 'flex',
    flexDirection: 'row',
    width: '100%',
    height: '100%',
    position: 'relative',
  },
  beforePane: {
    flex: 1,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    position: 'relative',
    overflow: 'hidden',
  },
  afterPane: {
    flex: 1,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    position: 'relative',
    overflow: 'hidden',
  },
  splitDivider: {
    width: '2px',
    backgroundColor: tokens.colorNeutralStroke2,
    flexShrink: 0,
  },
  splitLabel: {
    position: 'absolute',
    top: tokens.spacingVerticalS,
    left: tokens.spacingHorizontalS,
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground2,
    backgroundColor: tokens.colorNeutralBackground1,
    padding: `2px ${tokens.spacingHorizontalS}`,
    borderRadius: tokens.borderRadiusSmall,
    opacity: 0.8,
    zIndex: 1,
  },
  afterLabel: {
    position: 'absolute',
    top: tokens.spacingVerticalS,
    right: tokens.spacingHorizontalS,
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground2,
    backgroundColor: tokens.colorNeutralBackground1,
    padding: `2px ${tokens.spacingHorizontalS}`,
    borderRadius: tokens.borderRadiusSmall,
    opacity: 0.8,
    zIndex: 1,
  },
  originalImage: {
    width: '100%',
    height: '100%',
    backgroundSize: 'contain',
    backgroundPosition: 'center',
    backgroundRepeat: 'no-repeat',
  },
});

type FitMode = 'fit' | 'fill' | 'original';

/** F07：缩放/平移应用到对比模式两个窗格的共享变换（original 模式）。 */
function zoomPanTransform(zoom: number, pan: { x: number; y: number }): CSSProperties {
  return { transform: `translate(${pan.x}px, ${pan.y}px) scale(${zoom})`, transformOrigin: 'top left' };
}

export const PreviewView: FunctionComponent = () => {
  const styles = useStyles();
  const activeFileId = useAppStore((s) => s.activeFileId);
  const files = useAppStore((s) => s.files);
  const pipelineState = usePipelineStore((s) => s.pipelineState);
  const previewImageUrl = usePipelineStore((s) => s.previewImageUrl);
  const [zoom, setZoom] = useState(1);
  const [pan, setPan] = useState({ x: 0, y: 0 });
  const [fitMode, setFitMode] = useState<FitMode>('fit');
  const [showBeforeAfter, setShowBeforeAfter] = useState(false);
  const [isFullscreen, setIsFullscreen] = useState(false);
  const [previewHovered, setPreviewHovered] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);
  const panDragRef = useRef<{ startX: number; startY: number; panX: number; panY: number } | null>(null);

  const activeFile = activeFileId ? (files.find((f) => f.id === activeFileId) ?? null) : null;

  // F07：缩放比同步给 StatusBar（自定义事件，不改 store 契约）
  useEffect(() => {
    window.dispatchEvent(new CustomEvent('imgcore:preview-zoom', { detail: { zoom } }));
  }, [zoom]);

  // 全屏状态同步（Esc 退出由浏览器 Fullscreen API 处理，fullscreenchange 驱动 UI）
  useEffect(() => {
    const onChange = () => setIsFullscreen(!!document.fullscreenElement);
    document.addEventListener('fullscreenchange', onChange);
    return () => document.removeEventListener('fullscreenchange', onChange);
  }, []);

  const handleZoomIn = useCallback(() => {
    setZoom((z) => Math.min(4, z * 1.25));
    setFitMode('original');
  }, []);

  const handleZoomOut = useCallback(() => {
    setZoom((z) => Math.max(0.1, z / 1.25));
    setFitMode('original');
  }, []);

  const handleFit = useCallback(() => {
    setFitMode('fit');
  }, []);

  // F07：滚轮缩放——以光标为中心（平移补偿保证光标下的内容位置不变）
  const handleWheel = useCallback((e: React.WheelEvent) => {
    e.preventDefault();
    const rect = containerRef.current?.getBoundingClientRect();
    if (!rect) return;
    const cx = e.clientX - rect.left - rect.width / 2;
    const cy = e.clientY - rect.top - rect.height / 2;
    const factor = e.deltaY < 0 ? 1.1 : 1 / 1.1;
    setZoom((prev) => {
      const next = Math.max(0.1, Math.min(4, prev * factor));
      const ratio = next / prev;
      // 以光标为锚点：旧平移按比例缩放 + 光标偏移补偿
      setPan((p) => ({ x: p.x * ratio + cx * (1 - ratio), y: p.y * ratio + cy * (1 - ratio) }));
      return next;
    });
    setFitMode('original');
  }, []);

  // F07：中键拖拽平移（preventDefault 同时抑制浏览器自动滚动）
  const handleMouseDown = useCallback(
    (e: React.MouseEvent) => {
      if (e.button !== 1) return;
      e.preventDefault();
      panDragRef.current = { startX: e.clientX, startY: e.clientY, panX: pan.x, panY: pan.y };
    },
    [pan],
  );

  useEffect(() => {
    const handleMove = (e: MouseEvent) => {
      if (!panDragRef.current) return;
      setPan({
        x: panDragRef.current.panX + (e.clientX - panDragRef.current.startX),
        y: panDragRef.current.panY + (e.clientY - panDragRef.current.startY),
      });
    };
    const handleUp = () => { panDragRef.current = null; };
    window.addEventListener('mousemove', handleMove);
    window.addEventListener('mouseup', handleUp);
    return () => {
      window.removeEventListener('mousemove', handleMove);
      window.removeEventListener('mouseup', handleUp);
    };
  }, []);

  const handleFullscreen = useCallback(async () => {
    try {
      if (document.fullscreenElement) {
        await document.exitFullscreen();
      } else {
        await containerRef.current?.requestFullscreen();
      }
    } catch {
      // Fullscreen API 可能被环境拒绝，静默忽略
    }
  }, []);

  // F07：←/→ 切换图像——仅预览画布悬停时生效（避免与 DAG 编辑器方向键/滚动冲突）
  useEffect(() => {
    if (!previewHovered) return;
    const handleKey = (e: KeyboardEvent) => {
      if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
      const state = useAppStore.getState();
      const idx = state.files.findIndex((f) => f.id === state.activeFileId);
      if (idx === -1 || state.files.length === 0) return;
      e.preventDefault();
      const nextIdx =
        e.key === 'ArrowRight'
          ? (idx + 1) % state.files.length
          : (idx - 1 + state.files.length) % state.files.length;
      state.selectFile(state.files[nextIdx].id);
    };
    window.addEventListener('keydown', handleKey);
    return () => window.removeEventListener('keydown', handleKey);
  }, [previewHovered]);

  // Derive preview state from pipeline state
  const previewState: PreviewImageState = useMemo(() => {
    if (!activeFileId) return 'idle';
    switch (pipelineState) {
      case 'computing':
        return 'loading';
      case 'done':
        return 'loaded';
      case 'error':
        return 'error';
      default:
        return previewImageUrl ? 'loaded' : 'idle';
    }
  }, [pipelineState, previewImageUrl, activeFileId]);

  // F07/F31：后端无 /api/files/{id}/original 路由——原图经 convertFileSrc
  // 加载 FileEntry 的文件绝对路径（files_list 返回 path 字段）
  const originalImageUrl = useMemo(() => {
    if (!activeFile?.path) return null;
    return convertFileSrc(activeFile.path);
  }, [activeFile]);

  // 后端事件携带渲染缓存绝对路径（asset:// 或 http(s) 原样保留，其余转 convertFileSrc）
  const previewSrc = useMemo(() => {
    if (!previewImageUrl) return null;
    return previewImageUrl.startsWith('asset:') || previewImageUrl.startsWith('http')
      ? previewImageUrl
      : convertFileSrc(previewImageUrl);
  }, [previewImageUrl]);

  if (!activeFileId) {
    return (
      <div className={styles.root}>
        <div className={styles.toolbar}>
          <Toolbar size="small">
            <ToolbarButton icon={<ZoomIn24Regular />} disabled />
            <ToolbarButton icon={<ZoomOut24Regular />} disabled />
            <ToolbarButton icon={<ArrowFit24Regular />} disabled />
            <ToolbarDivider />
            <ToolbarButton icon={<ImageMultiple24Regular />} disabled />
            <ToolbarButton icon={<Eye24Regular />} disabled />
          </Toolbar>
          <div className={styles.spacer} />
        </div>
        <div className={styles.canvas} data-testid="preview-empty">
          <span className={styles.placeholder}>Select an image to preview</span>
        </div>
      </div>
    );
  }

  return (
    <div className={styles.root}>
      <div className={styles.toolbar}>
        <Toolbar size="small">
          <ToolbarButton icon={<ZoomIn24Regular />} onClick={handleZoomIn} title="Zoom in" data-testid="zoom-in" />
          <ToolbarButton icon={<ZoomOut24Regular />} onClick={handleZoomOut} title="Zoom out" data-testid="zoom-out" />
          <ToolbarButton icon={<ArrowFit24Regular />} onClick={handleFit} title="Fit to window" data-testid="zoom-fit" />
          <ToolbarDivider />
          <ToolbarButton
            icon={<ImageMultiple24Regular />}
            onClick={() => setShowBeforeAfter((v) => !v)}
            title="Before/After"
            appearance={showBeforeAfter ? 'primary' : 'subtle'}
            data-testid="before-after-toggle"
          />
          <ToolbarButton
            icon={<FullScreenMaximize24Regular />}
            onClick={handleFullscreen}
            title={isFullscreen ? 'Exit fullscreen (Esc)' : 'Fullscreen'}
            appearance={isFullscreen ? 'primary' : 'subtle'}
            data-testid="fullscreen-toggle"
          />
        </Toolbar>
        <div className={styles.spacer} />
        <Slider
          className={styles.zoomSlider}
          min={10}
          max={400}
          value={Math.round(zoom * 100)}
          onChange={(_e, data) => { setZoom(data.value / 100); setFitMode('original'); }}
          size="small"
        />
        <Text className={styles.zoomLabel}>{Math.round(zoom * 100)}%</Text>
      </div>
      <div
        ref={containerRef}
        className={styles.canvas}
        data-testid="preview-canvas"
        onWheel={handleWheel}
        onMouseDown={handleMouseDown}
        onMouseEnter={() => setPreviewHovered(true)}
        onMouseLeave={() => setPreviewHovered(false)}
      >
        {showBeforeAfter ? (
          <div className={styles.splitContainer}>
            <div className={styles.beforePane}>
              <span className={styles.splitLabel}>Before</span>
              <div
                className={styles.originalImage}
                style={{
                  backgroundImage: originalImageUrl ? `url(${originalImageUrl})` : undefined,
                  // F07：缩放/平移应用到对比模式两个窗格
                  ...(fitMode === 'original' ? zoomPanTransform(zoom, pan) : {}),
                }}
              />
            </div>
            <div className={styles.splitDivider} />
            <div className={styles.afterPane}>
              <span className={styles.afterLabel}>After</span>
              <PreviewImage state={previewState} imageUrl={previewSrc} zoom={zoom} fitMode={fitMode} pan={pan} />
            </div>
          </div>
        ) : (
          <>
            <PreviewImage state={previewState} imageUrl={previewSrc} zoom={zoom} fitMode={fitMode} pan={pan} />
            <div className={styles.badge}>
              {Math.round(zoom * 100)}%
            </div>
          </>
        )}
      </div>
    </div>
  );
};
