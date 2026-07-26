# 事件通信 (v2 API)

本文档定义 imgcore v2 API 的前端与后端 Rust 之间通过 Tauri IPC 进行的事件通信机制, 包含 6 个 Tauri 事件、自定义 Hooks 封装、Store 更新模式和错误处理策略。

## 通信架构总览

```mermaid
graph TB
    subgraph "Rust Backend"
        CMD["56 invoke Commands (v2 API)<br/>前端→后端请求"]
        EVT["6 AppEvents<br/>后端→前端通知"]
    end
    
    subgraph "Tauri IPC Bridge"
        IPC["IPC Channel<br/>JSON 序列化"]
        INV["invoke('cmd', args)<br/>请求-响应模式"]
        LSN["listen('event')<br/>发布-订阅模式"]
    end
    
    subgraph "Frontend Hooks"
        UC["useTauriCommand<T><br/>loading/error/data"]
        UE["useTauriEvent<T><br/>自动监听/清理"]
    end
    
    subgraph "Zustand Stores"
        AS["useAppStore"]
        FS["useFilmstripStore"]
        PS["usePipelineStore"]
        BS["useBatchStore"]
        SS["useSettingsStore"]
    end
    
    subgraph "React Components"
        COMP["参数字段/预览/缩略图/进度"]
    end
    
    CMD -->|serde JSON| IPC
    IPC -->|invoke| INV
    IPC -->|emit| LSN
    
    INV --> UC
    LSN --> UE
    
    UC --> AS
    UC --> FS
    UC --> PS
    UC --> SS
    
    UE --> FS
    UE --> PS
    UE --> BS
    
    AS --> COMP
    FS --> COMP
    PS --> COMP
    BS --> COMP
    
    EVT -->|batch_progress| UE
    EVT -->|preview_updated| UE
    EVT -->|thumbnail_ready| UE
    EVT -->|log_error| UE
    EVT -->|state_changed| UE
    EVT -->|settings_changed| UE
```

### 两种通信模式对比

| 特性 | invoke (命令) | event (事件) |
|------|-------------|-------------|
| 方向 | 前端 → 后端 | 后端 → 前端 |
| 模式 | 请求-响应 (双向) | 发布-订阅 (单向) |
| 频次 | 低频 (用户主动操作) | 高频 (后端异步通知) |
| 场景 | 文件管理, 设置读写, 添加节点 | 批处理进度, 预览更新, 缩略图就绪 |
| 错误处理 | Promise reject | 事件处理函数中 try/catch |
| 串行化 | 自动 (serde_json) | 自动 (serde_json) |

---

## 6 个 Tauri 事件

### 事件总表

| # | 事件名 | Payload | 用途 | 触发频率 | 关联 Store |
|---|--------|---------|------|---------|-----------|
| E1 | `batch_progress` | `BatchProgressPayload` | 推送批处理进度 | 每完成一个文件 | useBatchStore |
| E2 | `preview_updated` | `PreviewUpdatedPayload` | 预览图像已更新 | 参数变化后 | usePipelineStore |
| E3 | `thumbnail_ready` | `ThumbnailReadyPayload` | 缩略图生成完成 | 后台异步生成 | useFilmstripStore |
| E4 | `log_error` | `LogErrorPayload` | 错误日志推送 | 出错时 | useBatchStore |
| E5 | `state_changed` | `StateChangedPayload` | 后端状态变更通知 | 状态持久化完成 | useAppStore |
| E6 | `settings_changed` | `SettingsChangedPayload` | 设置已更新 | 设置保存后 | useSettingsStore |

### 事件 Payload 定义

```typescript
// types/events.ts

// E1: 批处理进度
interface BatchProgressPayload {
  batch_id: string;
  done: number;
  total: number;
  current_file: string | null;
  success: number;
  failed: number;
}

// E2: 预览更新
interface PreviewUpdatedPayload {
  node_id: string;
  image_id: string;
  status: 'ok' | 'error' | 'recomputing';
  /** 新图像数据的 URL (blob) */
  image_url?: string;
}

// E3: 缩略图就绪
interface ThumbnailReadyPayload {
  file_id: string;
  size: 'tiny' | 'small' | 'medium' | 'large';
  image_url: string;        // data URL 或 blob URL
}

// E4: 错误日志
interface LogErrorPayload {
  file_id?: string;          // 关联的文件 ID (可选)
  error: string;             // 错误描述
  severity: 'warning' | 'error' | 'fatal';
  timestamp: number;         // Unix 时间戳
}

// E5: 状态变更
interface StateChangedPayload {
  state_kind: 'batch' | 'library' | 'pipeline';
}

// E6: 设置变更
interface SettingsChangedPayload {
  // 无有效载荷 (仅为通知信号)
}
```

---

## useTauriEvent Hook

### Hook 设计

```typescript
// hooks/useTauriEvent.ts
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { useEffect, useRef } from 'react';

/**
 * 监听 Tauri 事件, 自动在组件卸载时取消监听。
 * 
 * @param event - 事件名
 * @param handler - 事件处理函数 (自动更新 ref, 无需加入 deps)
 * @param deps - 可选的依赖数组, 当需要重新注册监听时使用
 */
export function useTauriEvent<T>(
  event: string,
  handler: (payload: T) => void,
  deps: unknown[] = []
): void {
  // 使用 ref 保持最新的 handler 引用
  const handlerRef = useRef(handler);
  handlerRef.current = handler;

  useEffect(() => {
    let unlisten: UnlistenFn;
    
    const setup = async () => {
      unlisten = await listen<T>(event, (e) => {
        try {
          handlerRef.current(e.payload);
        } catch (error) {
          console.error(`[useTauriEvent] Error handling '${event}':`, error);
        }
      });
    };
    
    setup();

    return () => {
      if (unlisten) {
        unlisten();
      }
    };
  }, [event, ...deps]);
}
```

### Hook 特性

| 特性 | 说明 |
|------|------|
| 自动清理 | 组件卸载时自动调用 `unlisten()` |
| 最新 handler | 使用 `useRef` 保持 handler 引用最新, 避免 stale closure |
| 错误隔离 | handler 中的异常被 catch, 不影响 Tauri 事件系统 |
| 类型安全 | 泛型 `<T>` 匹配 payload 类型 |
| 依赖控制 | `deps` 参数控制何时重新注册监听 (默认仅 event 名变化) |

### 使用示例

```typescript
// 在 BatchView 中监听进度事件
function BatchView() {
  const updateProgress = useBatchStore((s) => s.updateProgress);
  const addLog = useBatchStore((s) => s.addLog);

  // E1: 批处理进度
  useTauriEvent<BatchProgressPayload>('batch_progress', (payload) => {
    updateProgress(payload);
  });

  // E4: 错误日志
  useTauriEvent<LogErrorPayload>('log_error', (payload) => {
    addLog({
      file: payload.file_id,
      message: payload.error,
      severity: payload.severity,
      timestamp: payload.timestamp,
    });
  });

  // ...
}

// 在 PipelineEditor 中监听预览更新
function PipelineEditor() {
  const setExecutionState = usePipelineStore((s) => s.setExecutionState);

  // E2: 预览更新
  useTauriEvent<PreviewUpdatedPayload>('preview_updated', (payload) => {
    if (payload.status === 'ok') {
      setExecutionState('done');
    } else if (payload.status === 'error') {
      setExecutionState('error');
    } else {
      setExecutionState('computing');
    }
  });
}
```

---

## useTauriCommand Hook

### Hook 设计

```typescript
// hooks/useTauriCommand.ts
import { invoke } from '@tauri-apps/api/core';
import { useState, useCallback, useEffect } from 'react';

interface UseTauriCommandOptions {
  /** 是否在挂载时立即执行 */
  immediate?: boolean;
  /** 是否启用 (默认 true, false 时跳过) */
  enabled?: boolean;
  /** 成功回调 */
  onSuccess?: (data: unknown) => void;
  /** 失败回调 */
  onError?: (error: string) => void;
}

interface UseTauriCommandResult<T> {
  data: T | null;
  loading: boolean;
  error: string | null;
  /** 重新执行, 可传新参数覆盖初始 args */
  execute: (...args: unknown[]) => Promise<T>;
  /** 重置状态 (data/loading/error) */
  reset: () => void;
}

export function useTauriCommand<T>(
  cmd: string,
  args?: Record<string, unknown>,
  options?: UseTauriCommandOptions
): UseTauriCommandResult<T> {
  const [data, setData] = useState<T | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const execute = useCallback(async (...executeArgs: unknown[]) => {
    setLoading(true);
    setError(null);
    
    try {
      const mergedArgs = executeArgs.length > 0 
        ? executeArgs[0] as Record<string, unknown>
        : args;
      
      const result = await invoke<T>(cmd, mergedArgs);
      setData(result);
      options?.onSuccess?.(result);
      return result;
    } catch (e) {
      const message = typeof e === 'string' 
        ? e 
        : e instanceof Error 
          ? e.message 
          : String(e);
      setError(message);
      options?.onError?.(message);
      throw e;
    } finally {
      setLoading(false);
    }
  }, [cmd, JSON.stringify(args)]);

  const reset = useCallback(() => {
    setData(null);
    setLoading(false);
    setError(null);
  }, []);

  useEffect(() => {
    if (options?.immediate && options?.enabled !== false) {
      execute();
    }
  }, [options?.immediate, options?.enabled]);

  return { data, loading, error, execute, reset };
}
```

### 使用示例

```typescript
// 读取文件列表 (挂载时自动执行)
function FileList() {
  const { data: files, loading, error, execute: refresh } = 
    useTauriCommand<FileEntry[]>('files.list', {}, { immediate: true });

  if (loading) return <Spinner />;
  if (error) return <ErrorState message={error} onRetry={refresh} />;
  return files.map(f => <FileCard key={f.id} file={f} />);
}

// 保存设置 (手动触发)
function SettingsSaveButton() {
  const { execute: save, loading } = 
    useTauriCommand('settings.set');
  
  return (
    <Button loading={loading} onClick={() => save(settings)}>
      Save
    </Button>
  );
}
```

---

## 事件 → Store 更新映射

### E1: batch_progress

```mermaid
sequenceDiagram
    participant Rust as Rust BatchScheduler
    participant IPC as Tauri IPC
    participant BS as useBatchStore
    participant UI as BatchUI
    
    loop 每完成一个文件
        Rust->>IPC: emit('batch_progress', payload)
        IPC->>BS: listen handler
        BS->>BS: updateProgress(payload)
        BS->>BS: 更新 queue 中对应项状态
        BS-->>UI: 重渲染 BatchQueueRow
        BS-->>UI: 更新 BatchProgress
    end
    
    Rust->>IPC: emit('state_changed', {state_kind:'batch'})
    IPC->>BS: batch complete
    BS->>BS: running = false
    BS-->>UI: 显示完成通知
```

```typescript
// 在 BatchView 中
useTauriEvent<BatchProgressPayload>('batch_progress', (payload) => {
  useBatchStore.getState().updateProgress(payload);
  
  // 同时更新队列中当前文件的状态
  if (payload.current_file) {
    const item = useBatchStore.getState().queue
      .find(q => q.file.path === payload.current_file);
    if (item) {
      item.status = payload.current_file === payload.current_file 
        ? 'processing' : item.status;
    }
  }
});
```

### E2: preview_updated

```mermaid
sequenceDiagram
    participant User as 用户
    participant Panel as ParameterPanel
    participant Backend as Rust DAG Executor
    participant Store as usePipelineStore
    participant Canvas as PreviewCanvas
    
    User->>Panel: 拖拽滑块
    Panel->>Backend: invoke('pipeline.set_params', ...)
    Backend->>Backend: 重新计算 DAG
    
    alt 计算中
        Backend->>Store: emit('preview_updated', status='recomputing')
        Store-->>Canvas: 显示 "Computing..." 覆盖层
    else 计算成功
        Backend->>Store: emit('preview_updated', status='ok', image_url)
        Store-->>Canvas: 更新图像
    else 计算失败
        Backend->>Store: emit('preview_updated', status='error')
        Store-->>Canvas: 显示错误提示
    end
```

```typescript
// PipelineEditor 中监听预览更新
useTauriEvent<PreviewUpdatedPayload>('preview_updated', (payload) => {
  const store = usePipelineStore.getState();
  
  switch (payload.status) {
    case 'recomputing':
      store.setExecutionState('computing');
      break;
    case 'ok':
      store.setExecutionState('done');
      // 更新预览图像 URL
      if (payload.image_url) {
        setPreviewUrl(payload.image_url);
      }
      break;
    case 'error':
      store.setExecutionState('error');
      break;
  }
});
```

### E3: thumbnail_ready

```typescript
// FilmstripView 中监听缩略图就绪
useTauriEvent<ThumbnailReadyPayload>('thumbnail_ready', (payload) => {
  // 更新缩略图缓存
  setThumbnailCache((prev) => ({
    ...prev,
    [`${payload.file_id}:${payload.size}`]: payload.image_url,
  }));
  
  // 如果该文件正在显示中, 自动替换占位图
  if (visibleFileIds.has(payload.file_id)) {
    // ImageCard 内部检测到 thumbnailUrl 变化后自动更新
    forceRerender(payload.file_id);
  }
});
```

### E4: log_error

```typescript
// 全局错误日志监听 (在 App 根组件中注册)
useTauriEvent<LogErrorPayload>('log_error', (payload) => {
  // 添加到批处理日志
  useBatchStore.getState().addLog({
    file: payload.file_id,
    message: payload.error,
    severity: payload.severity,
    timestamp: payload.timestamp,
  });
  
  // 严重错误显示 Toast 通知
  if (payload.severity === 'fatal' || payload.severity === 'error') {
    toast.error(payload.error, { duration: 5000 });
  }
});
```

### E5: state_changed

```typescript
// 全局状态变更监听
useTauriEvent<StateChangedPayload>('state_changed', (payload) => {
  switch (payload.state_kind) {
    case 'batch':
      // 批处理结束, 刷新文件列表
      useFilmstripStore.getState().fetchFiles();
      break;
    case 'library':
      // 文件库变更
      useFilmstripStore.getState().fetchFiles();
      useFilmstripStore.getState().fetchGroups();
      break;
    case 'pipeline':
      // 管线持久化完成
      break;
  }
});
```

### E6: settings_changed

```typescript
// 设置变更监听
useTauriEvent<SettingsChangedPayload>('settings_changed', () => {
  // 重新读取设置
  useSettingsStore.getState().fetchSettings();
  // 显示 Toast 通知
  toast.success('Settings saved');
});
```

---

## IPC 错误处理策略

### 错误层级

```mermaid
graph TB
    subgraph "错误分类"
        NET["网络错误<br/>IPC 连接断开"]
        VAL["校验错误<br/>参数格式不正确"]
        BIZ["业务错误<br/>文件不存在/权限不足"]
        PAN["Panic 错误<br/>后端崩溃"]
    end
    
    subgraph "错误处理策略"
        RET["自动重试<br/>最多 3 次, 指数退避"]
        TOAST["Toast 通知<br/>非阻塞提示"]
        UI["UI 状态更新<br/>错误指示器"]
        FALL["降级处理<br/>使用缓存/默认值"]
    end
    
    NET --> RET
    VAL --> TOAST
    BIZ --> UI
    BIZ --> TOAST
    PAN --> FALL
    PAN --> TOAST
```

### 重试策略

```typescript
// hooks/useTauriCommand.ts — 自动重试
async function executeWithRetry<T>(
  cmd: string, 
  args: Record<string, unknown>,
  maxRetries = 3
): Promise<T> {
  let lastError: unknown;
  
  for (let attempt = 0; attempt < maxRetries; attempt++) {
    try {
      return await invoke<T>(cmd, args);
    } catch (e) {
      lastError = e;
      
      // 校验错误不重试
      if (isValidationError(e)) throw e;
      
      // 指数退避: 1s, 2s, 4s
      const delay = Math.pow(2, attempt) * 1000;
      await new Promise(r => setTimeout(r, delay));
    }
  }
  
  throw lastError;
}
```

### 错误展示

| 错误类型 | 用户表现 | 详细 |
|---------|---------|------|
| IPC 连接断开 | StatusBar 显示 🔴 "Backend disconnected" + 重连按钮 | 自动重试 3 次后仍失败 |
| 命令超时 | Toast "Command timed out, please retry" | 超时阈值 30s |
| 参数校验失败 | 控件边框变红 + tooltip 提示错误 | 不提交到后端 |
| 后端 panic | Toast "Backend error, operation failed" + 查看日志按钮 | 监听 log_error 事件 |
| 批处理单文件失败 | BatchQueueRow 显示红色 + Retry 按钮 | 不影响其他文件 |

### 连接健康监控

```typescript
// hooks/useConnectionHealth.ts
export function useConnectionHealth() {
  const [connected, setConnected] = useState(true);
  const [reconnecting, setReconnecting] = useState(false);
  
  // 定期 ping 后端
  useEffect(() => {
    const interval = setInterval(async () => {
      try {
        await invoke('files.list', {}, { timeout: 2000 });
        setConnected(true);
        setReconnecting(false);
      } catch {
        setConnected(false);
      }
    }, 5000);
    
    return () => clearInterval(interval);
  }, []);
  
  return { connected, reconnecting };
}
```

---

## 事件调试

### 开发工具

在开发模式下, 所有 Tauri IPC 通信可以通过环境变量启用详细日志:

```typescript
// vite.config.ts 或 .env
VITE_TAURI_DEBUG=true

// 在 useTauriEvent 中
if (import.meta.env.VITE_TAURI_DEBUG) {
  console.log(`[Tauri Event] ${event}:`, payload);
}

// 在 useTauriCommand 中
if (import.meta.env.VITE_TAURI_DEBUG) {
  console.log(`[Tauri Command] invoke('${cmd}'):`, args);
  console.time(cmd);
  // ... after invoke
  console.timeEnd(cmd);
}
```

### 事件流记录

```typescript
// 集中式事件日志 (仅开发模式)
const eventLog: Array<{ event: string; payload: unknown; timestamp: number }> = [];

export function logEvent(event: string, payload: unknown) {
  if (import.meta.env.DEV) {
    eventLog.push({ event, payload, timestamp: Date.now() });
    // 保留最近 1000 条
    if (eventLog.length > 1000) eventLog.shift();
  }
}

// 在开发者工具中访问
(globalThis as any).__imgcore_event_log = eventLog;
```

---

## 事件使用汇总

### 组件中何处注册事件监听

| 组件 | 监听的事件 | 用途 |
|------|-----------|------|
| `App.tsx` (根) | `log_error`, `state_changed` | 全局错误 Toast + 状态刷新 |
| `DevelopView` | `preview_updated`, `thumbnail_ready` | 预览 + 缩略图 |
| `BatchView` | `batch_progress`, `log_error` | 进度 + 错误日志 |
| `SettingsDialog` | `settings_changed` | 设置保存确认 |
| `Filmstrip` | `thumbnail_ready` | 缩略图加载完成 |
| `PipelineEditor` | `preview_updated` | 管线执行状态 |

### 事件生命周期

```
App 挂载 → 注册全局监听 (log_error, state_changed)
  ↓
视图切换 → 注册视图级监听 (Develop: preview_updated, Batch: batch_progress)
  ↓
视图离开 → 自动清理 (useEffect cleanup → unlisten)
  ↓
App 卸载 → 清理所有监听
```
