import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { ImageCard } from '../../components/filmstrip/ImageCard';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore } from '../../stores/useFilmstripStore';
import type { FileEntry } from '../../types/image';

const mockFilesApi = vi.hoisted(() => ({
  remove: vi.fn().mockResolvedValue(undefined),
  setRating: vi.fn().mockResolvedValue(undefined),
  select: vi.fn().mockResolvedValue(undefined),
}));

vi.mock('../../api/files', () => ({ filesApi: mockFilesApi }));
vi.mock('../../api/groups', () => ({ groupsApi: { list: vi.fn() } }));

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

const FILE: FileEntry = { id: 'f1', path: '/tmp/a.jpg', name: 'a.jpg', size: 100, mtime: 1000 };

describe('ImageCard Remove from Library（审计 F03）', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    useAppStore.setState(useAppStore.getInitialState());
    useFilmstripStore.setState(useFilmstripStore.getInitialState());
    useAppStore.setState({ files: [FILE], library: [FILE], selectedFileId: 'f1' });
  });

  it('右键菜单 Remove from Library 调后端 removeFilesById（重载后不复活）', async () => {
    withFluent(<ImageCard file={FILE} selected multiSelected={false} />);

    // 右键打开上下文菜单
    fireEvent.contextMenu(screen.getByTestId('image-card'));
    const menuItem = await screen.findByText('Remove from Library');
    fireEvent.click(menuItem);

    // removeFilesById → filesApi.remove 后端调用
    await waitFor(() => expect(mockFilesApi.remove).toHaveBeenCalledWith(['f1']));
    // 本地状态同步移除
    await waitFor(() => expect(useAppStore.getState().files).toHaveLength(0));
  });
});
