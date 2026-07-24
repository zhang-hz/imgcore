import { makeStyles, mergeClasses, tokens } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import type { FileEntry } from '../../types/image';

const useStyles = makeStyles({
  root: {
    position: 'relative',
    cursor: 'pointer',
    borderRadius: tokens.borderRadiusMedium,
    overflow: 'hidden',
    border: `1px solid ${tokens.colorNeutralStroke1}`,
    transition: 'border-color 100ms ease',
    '&:hover': {
      border: `1px solid ${tokens.colorNeutralStroke1Hover}`,
    },
  },
  selected: {
    border: `1px solid ${tokens.colorBrandStroke1}`,
    boxShadow: `0 0 0 1px ${tokens.colorBrandStroke1}`,
  },
  thumbnail: {
    width: '100%',
    aspectRatio: '1',
    objectFit: 'cover',
    display: 'block',
    backgroundColor: tokens.colorNeutralBackground3,
  },
  info: {
    padding: `${tokens.spacingVerticalXXS} ${tokens.spacingHorizontalXS}`,
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground2,
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
    backgroundColor: tokens.colorNeutralBackground1,
  },
  name: {
    fontWeight: tokens.fontWeightMedium,
  },
  dims: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground3,
  },
});

export interface ImageCardProps {
  file: FileEntry;
  isSelected: boolean;
  thumbnailUrl?: string;
  onClick: () => void;
  onContextMenu?: (e: React.MouseEvent) => void;
}

export const ImageCard: FunctionComponent<ImageCardProps> = ({
  file,
  isSelected,
  thumbnailUrl,
  onClick,
  onContextMenu,
}) => {
  const styles = useStyles();

  return (
    <div
      className={mergeClasses(styles.root, isSelected && styles.selected)}
      onClick={onClick}
      onContextMenu={onContextMenu}
      title={file.path}
    >
      {thumbnailUrl ? (
        <img className={styles.thumbnail} src={thumbnailUrl} alt={file.name} />
      ) : (
        <div className={styles.thumbnail} style={{ display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
          <span style={{ fontSize: '24px', opacity: 0.3 }}>
            {file.format?.toUpperCase() ?? '?'}
          </span>
        </div>
      )}
      <div className={styles.info}>
        <div className={styles.name}>{file.name}</div>
        {file.width && file.height && (
          <div className={styles.dims}>
            {file.width} x {file.height}
          </div>
        )}
      </div>
    </div>
  );
};
