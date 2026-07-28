import { api } from './client';
import type { PingResponse, SystemInfo, DiagnosticsInfo } from '../types/api';

export interface GeocodeRequest {
  mode: string;
  lat?: number;
  lon?: number;
  address?: string;
}

export const systemApi = {
  ping: () => api.invoke<PingResponse>('system.ping'),
  info: () => api.invoke<SystemInfo>('system.info'),
  diagnostics: () => api.invoke<DiagnosticsInfo>('system.diagnostics'),
  geocode: (req: GeocodeRequest) => api.invoke('system.geocode', { req }),
};
