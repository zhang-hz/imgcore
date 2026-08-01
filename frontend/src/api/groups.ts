import { api } from './client';
import type { FileGroup } from '../types/image';

export const groupsApi = {
  list: () => api.invoke<FileGroup[]>('groups_list'),
  create: (name: string, fileIds: string[], color?: string) =>
    api.invoke<string>('groups_create', { name, fileIds, color }),
  remove: (groupId: string) =>
    api.invoke<void>('groups_remove', { groupId }),
  rename: (groupId: string, name: string) =>
    api.invoke<void>('groups_rename', { groupId, name }),
  addFiles: (groupId: string, fileIds: string[]) =>
    api.invoke<void>('groups_add_files', { groupId, fileIds }),
  removeFiles: (groupId: string, fileIds: string[]) =>
    api.invoke<void>('groups_remove_files', { groupId, fileIds }),
  setColor: (groupId: string, color: string) =>
    api.invoke<void>('groups_set_color', { groupId, color }),
};
