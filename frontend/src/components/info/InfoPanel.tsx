import { useEffect, useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { convertFileSrc } from '@tauri-apps/api/core';
import { useAppStore } from '../../stores/useAppStore';
import { filesApi } from '../../api/files';
import { ExifView } from './ExifView';
import { HistogramView } from './HistogramView';
import { RatingEditor } from './RatingEditor';
import { Skeleton } from '../shared/Skeleton';
import type { FileMetadata } from '../../types/image';

const useStyles = makeStyles({
  panel: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    background: 'var(--neutralBg2)',
  },
  header: {
    height: '32px',
    display: 'flex',
    alignItems: 'center',
    padding: '0 var(--spacing-l)',
    fontSize: 'var(--fontSizeCaption1)',
    fontWeight: 600,
    textTransform: 'uppercase',
    color: 'var(--neutralFg3)',
    borderBottom: '1px solid var(--neutralStroke1)',
  },
  body: {
    flex: 1,
    overflow: 'auto',
    padding: 'var(--spacing-m)',
  },
  empty: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    height: '100%',
    color: 'var(--neutralFg3)',
    fontSize: '11px',
  },
  preview: {
    width: '100%',
    height: '120px',
    borderRadius: 'var(--radiusMedium)',
    background: 'var(--neutralBg1)',
    overflow: 'hidden',
    marginBottom: 'var(--spacing-m)',
  },
  previewImg: { width: '100%', height: '100%', objectFit: 'contain' },
  skeletons: {
    display: 'flex',
    flexDirection: 'column',
    gap: 'var(--spacing-s)',
  },
});

export function InfoPanel() {
  const styles = useStyles();
  const selectedFileId = useAppStore((s) => s.selectedFileId);
  const [metadata, setMetadata] = useState<FileMetadata | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (!selectedFileId) { setMetadata(null); setLoading(false); return; }

    // F01：cancelled 守卫（对照 HistogramView）——快切文件时旧响应不覆盖新选择
    let cancelled = false;
    setLoading(true);
    filesApi.metadata(selectedFileId)
      .then((data) => { if (!cancelled) setMetadata(data); })
      .catch(() => { if (!cancelled) setMetadata(null); })
      .finally(() => { if (!cancelled) setLoading(false); });
    return () => { cancelled = true; };
  }, [selectedFileId]);

  // F07/F31：后端无 tauri://localhost/image/{id} 协议（恒破图）——
  // 预览图经 convertFileSrc(文件绝对路径) 加载（metadata 返回 path 字段）
  const previewSrc = metadata ? convertFileSrc(metadata.path) : null;

  return (
    <div className={styles.panel} data-testid="info-panel">
      <div className={styles.header}>INFO</div>
      <div className={styles.body}>
        {!selectedFileId ? (
          <div className={styles.empty}>Select an image to view details</div>
        ) : loading ? (
          <div className={styles.skeletons}>
            <Skeleton width="100%" height={120} />
            <Skeleton width="100%" height={12} />
            <Skeleton width="60%" height={12} />
          </div>
        ) : metadata ? (
          <>
            <div className={styles.preview}>
              <img className={styles.previewImg} src={previewSrc ?? undefined} alt="" data-testid="info-preview-img" />
            </div>
            <ExifView
              exif={metadata.exif}
              imageInfo={metadata.image_info}
              gps={metadata.gps}
              size={metadata.size}
            />
            <HistogramView fileId={metadata.file_id} />
            <RatingEditor fileId={metadata.file_id} currentRating={metadata.rating} colorLabel={metadata.color_label} />
          </>
        ) : (
          <div className={styles.empty}>Failed to load metadata</div>
        )}
      </div>
    </div>
  );
}
