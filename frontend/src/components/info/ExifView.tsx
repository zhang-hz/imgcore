import { makeStyles } from '@fluentui/react-components';
import type { ExifSummary, GpsCoord, ImageInfo } from '../../types/image';

interface ExifViewProps {
  exif: ExifSummary;
  /** 图片尺寸/格式（后端无法读取时为 null） */
  imageInfo?: ImageInfo | null;
  /** GPS 坐标（后端无 GPS 时为 null） */
  gps?: GpsCoord | null;
  /** 文件大小（字节） */
  size?: number;
}

const useStyles = makeStyles({
  section: { marginBottom: 'var(--spacing-l)' },
  title: {
    fontSize: 'var(--fontSizeCaption1)',
    fontWeight: 600,
    color: 'var(--neutralFg3)',
    textTransform: 'uppercase',
    marginBottom: 'var(--spacing-s)',
    letterSpacing: '0.3px',
  },
  row: {
    display: 'flex',
    justifyContent: 'space-between',
    padding: '2px 0',
    fontSize: 'var(--fontSizeCaption1)',
  },
  label: { color: 'var(--neutralFg3)' },
  value: { color: 'var(--neutralFg2)', textAlign: 'right' as const },
});

/** 文件大小可读显示（B/KB/MB）。 */
function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(2)} MB`;
}

/** 经纬度可读显示：48.8581° N / 73.9667° W（5 位小数）。 */
function formatCoord(value: number, pos: string, neg: string): string {
  const dir = value >= 0 ? pos : neg;
  return `${Math.abs(value).toFixed(5)}° ${dir}`;
}

export function ExifView({ exif, imageInfo, gps, size }: ExifViewProps) {
  const styles = useStyles();

  // 空值行直接剔除（保持与旧版"有值才显示"契约一致）
  const rows = [
    ['Camera', [exif.camera_make, exif.camera_model].filter(Boolean).join(' ')],
    ['Lens', exif.lens],
    ['Focal Length', exif.focal_length],
    ['Aperture', exif.aperture],
    ['Shutter', exif.shutter_speed],
    ['ISO', exif.iso?.toString()],
    [
      'Date Taken',
      exif.date_taken ? new Date(exif.date_taken * 1000).toLocaleString() : undefined,
    ],
    // 图片信息（后端 image_info 为 null 时整组隐藏）
    ['Dimensions', imageInfo ? `${imageInfo.width}×${imageInfo.height} px` : undefined],
    ['Format', imageInfo?.format],
    ['Size', size !== undefined ? formatSize(size) : undefined],
    // GPS（后端 gps 为 null 时整组隐藏）
    [
      'Coordinates',
      gps
        ? `${formatCoord(gps.latitude, 'N', 'S')}, ${formatCoord(gps.longitude, 'E', 'W')}`
        : undefined,
    ],
    [
      'Altitude',
      gps?.altitude !== undefined ? `${gps.altitude.toFixed(1)} m` : undefined,
    ],
  ].filter(([, v]) => v !== undefined && v !== '');

  return (
    <div className={styles.section} data-testid="exif-view">
      <div className={styles.title}>Camera</div>
      {rows.map(([label, value]) => (
        <div key={label as string} className={styles.row}>
          <span className={styles.label}>{label as string}</span>
          <span className={styles.value}>{value as string}</span>
        </div>
      ))}
    </div>
  );
}
