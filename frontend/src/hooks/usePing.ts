import { useEffect, useState } from 'react';
import { systemApi } from '../api/system';

interface PingState {
  status: 'connected' | 'connecting' | 'disconnected';
  version?: string;
  uptimeSec?: number;
}

export function usePing(intervalMs = 5000): PingState {
  const [state, setState] = useState<PingState>({ status: 'disconnected' });

  useEffect(() => {
    let active = true;

    const check = async () => {
      setState((s) => ({ ...s, status: 'connecting' }));
      try {
        const res = await systemApi.ping();
        if (active) {
          setState({ status: 'connected', version: res.version, uptimeSec: res.uptime_sec });
        }
      } catch {
        if (active) {
          setState({ status: 'disconnected' });
        }
      }
    };

    check();
    const interval = setInterval(check, intervalMs);
    return () => {
      active = false;
      clearInterval(interval);
    };
  }, [intervalMs]);

  return state;
}
