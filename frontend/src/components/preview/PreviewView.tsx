import { makeStyles, tokens, Toolbar, ToolbarButton, ToolbarDivider, Slider, Text } from '@fluentui/react-components';
import {
  ZoomIn24Regular,
  ZoomOut24Regular,
  ArrowFit24Regular,
  ImageMultiple24Regular,
  Eye24Regular,
} from '@fluentui/react-icons';
import { convertFileSrc } from '@tauri-apps/api/core';
import type { FunctionComponent } from 'react';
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

export const PreviewView: FunctionComponent = () => {
  const styles = useStyles();
  const activeFileId = useAppStore((s) => s.activeFileId);
  const pipelineState = usePipelineStore((s) => s.pipelineState);
  const previewImageUrl = usePipelineStore((s) => s.previewImageUrl);
  const [zoom, setZoom] = useState(1);
  const [fitMode, setFitMode] = useState<FitMode>('fit');
  const [showBeforeAfter, setShowBeforeAfter] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);
  const [_containerSize, setContainerSize] = useState({ w: 0, h: 0 });

  useEffect(() => {
    const container = containerRef.current;
    if (!container) return;
    const observer = new ResizeObserver((entries) => {
      for (const entry of entries) {
        setContainerSize({ w: entry.contentRect.width, h: entry.contentRect.height });
      }
    });
    observer.observe(container);
    return () => observer.disconnect();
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

  const originalImageUrl = activeFileId ? `/api/files/${activeFileId}/original` : null;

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
      <div ref={containerRef} className={styles.canvas} data-testid="preview-canvas">
        {showBeforeAfter ? (
          <div className={styles.splitContainer}>
            <div className={styles.beforePane}>
              <span className={styles.splitLabel}>Before</span>
              <div
                className={styles.originalImage}
                style={{ backgroundImage: originalImageUrl ? `url(${originalImageUrl})` : undefined }}
              />
            </div>
            <div className={styles.splitDivider} />
            <div className={styles.afterPane}>
              <span className={styles.afterLabel}>After</span>
              <PreviewImage state={previewState} imageUrl={previewSrc} zoom={zoom} fitMode={fitMode} />
            </div>
          </div>
        ) : (
          <>
            <PreviewImage state={previewState} imageUrl={previewSrc} zoom={zoom} fitMode={fitMode} />
            <div className={styles.badge}>
              {Math.round(zoom * 100)}%
            </div>
          </>
        )}
      </div>
    </div>
  );
};
