import { api } from './client';
import type { FileGroup } from '../types/image';

export const groupsApi = {
  list: () => api.invoke<FileGroup[]>('groups.list'),
  create: (name: string, fileIds: string[], color?: string) =>
    api.invoke<string>('groups.create', { name, fileIds, color }),
  remove: (groupId: string) =>
    api.invoke<void>('groups.remove', { groupId }),
  rename: (groupId: string, name: string) =>
    api.invoke<void>('groups.rename', { groupId, name }),
  addFiles: (groupId: string, fileIds: string[]) =>
    api.invoke<void>('groups.add_files', { groupId, fileIds }),
  removeFiles: (groupId: string, fileIds: string[]) =>
    api.invoke<void>('groups.remove_files', { groupId, fileIds }),
  setColor: (groupId: string, color: string) =>
    api.invoke<void>('groups.set_color', { groupId, color }),
};
