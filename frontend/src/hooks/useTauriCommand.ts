import { useCallback, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

export interface UseTauriCommandOptions<TResult> {
  command: string;
  args?: Record<string, unknown>;
  onSuccess?: (result: TResult) => void;
  onError?: (error: string) => void;
}

export function useTauriCommand<TResult = unknown>(options: UseTauriCommandOptions<TResult>) {
  const { command, onSuccess, onError } = options;
  const [data, setData] = useState<TResult | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const execute = useCallback(
    async (args?: Record<string, unknown>) => {
      setIsLoading(true);
      setError(null);
      try {
        const result = await invoke<TResult>(command, args ?? options.args);
        setData(result);
        onSuccess?.(result);
        return result;
      } catch (e) {
        const msg = typeof e === 'string' ? e : e instanceof Error ? e.message : String(e);
        setError(msg);
        onError?.(msg);
        return null;
      } finally {
        setIsLoading(false);
      }
    },
    [command, options.args, onSuccess, onError],
  );

  return { data, isLoading, error, execute, setData };
}

/** Simplified one-shot command runner (no state) */
export async function runCommand<TResult = unknown>(
  command: string,
  args?: Record<string, unknown>,
): Promise<TResult> {
  return invoke<TResult>(command, args);
}
