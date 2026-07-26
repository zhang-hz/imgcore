import { api } from './client';
import type { PreviewStatusResponse } from '../types/api';

export const previewApi = {
  request: (fileId: string, pipelineId: string) =>
    api.invoke<string>('preview.request', { fileId, pipelineId }),
  status: (renderId: string) =>
    api.invoke<PreviewStatusResponse>('preview.status', { renderId }),
  cancel: (renderId: string) =>
    api.invoke<void>('preview.cancel', { renderId }),
};
