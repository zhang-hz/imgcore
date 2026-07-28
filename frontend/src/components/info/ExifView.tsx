import { makeStyles } from '@fluentui/react-components';
import type { ExifSummary } from '../../types/image';

interface ExifViewProps { exif: ExifSummary }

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

export function ExifView({ exif }: ExifViewProps) {
  const styles = useStyles();
  const rows = [
    ['Camera', [exif.camera_make, exif.camera_model].filter(Boolean).join(' ')],
    ['Lens', exif.lens],
    ['Focal Length', exif.focal_length],
    ['Aperture', exif.aperture],
    ['Shutter', exif.shutter_speed],
    ['ISO', exif.iso?.toString()],
  ].filter(([, v]) => v);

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
