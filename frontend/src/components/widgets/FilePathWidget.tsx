import { Input, Button, Label, makeStyles } from '@fluentui/react-components';
import { FolderOpenRegular } from '@fluentui/react-icons';
import { useRef } from 'react';
import type { FunctionComponent } from 'react';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'row',
    alignItems: 'center',
    gap: '8px',
    width: '100%',
  },
  input: {
    flex: 1,
  },
});

export interface FilePathWidgetProps {
  label: string;
  value: string;
  placeholder?: string;
  disabled?: boolean;
  onChange: (value: string) => void;
}

export const FilePathWidget: FunctionComponent<FilePathWidgetProps> = ({
  label,
  value,
  placeholder,
  disabled = false,
  onChange,
}) => {
  const styles = useStyles();
  const fileInputRef = useRef<HTMLInputElement>(null);

  const handleBrowse = () => {
    fileInputRef.current?.click();
  };

  const handleFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (file) {
      onChange(file.name);
    }
  };

  return (
    <div className={styles.root} data-testid="file-path-widget">
      <Label size="small">{label}</Label>
      <Input
        className={styles.input}
        size="small"
        value={value}
        placeholder={placeholder}
        disabled={disabled}
        onChange={(_e) => onChange((_e.target as HTMLInputElement).value)}
      />
      <Button
        size="small"
        icon={<FolderOpenRegular />}
        disabled={disabled}
        onClick={handleBrowse}
      >
        Browse
      </Button>
      <input
        ref={fileInputRef}
        type="file"
        style={{ display: 'none' }}
        onChange={handleFileChange}
      />
    </div>
  );
};
