import { api } from './client';
import type { PingResponse, SystemInfo, DiagnosticsInfo } from '../types/api';

export const systemApi = {
  ping: () => api.invoke<PingResponse>('system.ping'),
  info: () => api.invoke<SystemInfo>('system.info'),
  diagnostics: () => api.invoke<DiagnosticsInfo>('system.diagnostics'),
};
