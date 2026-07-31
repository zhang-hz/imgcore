# Tauri 命令参考

> 最后更新：2026-07-31
> 适用版本：0.1.0
> 相关主题：[错误码参考](errors.md) · [事件参考](events.md) · [术语表](../guide/glossary.md)

本文档列出 imgcore 后端的全部 Tauri 命令（57 个）。每个命令包含：签名、参数、返回值、错误码、示例。

> 当前部分覆盖 files / operators / system 三个模块共 17 个命令，其余模块（pipeline / groups / presets / batch / preview / settings）在后续部分补充。

## 模块：files — 文件管理

### files_list

列出文件库中的所有文件。

**签名**

```typescript
filesApi.list(): Promise<FileEntry[]>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| — | — | — | 无参数 |

**返回值**

| 类型 | 描述 |
|------|------|
| `FileEntry[]` | 文件条目数组（id/path/size/mtime/rating/color_label/tags） |

**错误码**

| 代码 | 描述 |
|------|------|
| `state_error` | 文件库状态加载失败 |

**示例**

```typescript
import { filesApi } from './api/files';
const files = await filesApi.list();
console.log(files.length, 'files in library');
```

---

### files_add

将一批文件路径加入文件库，并为每个文件分配新的 UUID 条目。

**签名**

```typescript
filesApi.add(paths: string[]): Promise<FileEntry[]>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `paths` | `string[]` | 是 | 要加入文件库的文件路径列表 |

**返回值**

| 类型 | 描述 |
|------|------|
| `FileEntry[]` | 新创建的文件条目数组（含分配的 id） |

**错误码**

| 代码 | 描述 |
|------|------|
| `save_error` | 文件库状态保存失败 |

**示例**

```typescript
import { filesApi } from './api/files';
const entries = await filesApi.add(['/photos/IMG_0001.arw', '/photos/IMG_0002.arw']);
console.log(entries.map(e => e.id));
```

---

### files_remove

按文件 ID 从文件库中移除文件。

**签名**

```typescript
filesApi.remove(fileIds: string[]): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `fileIds` | `string[]` | 是 | 要移除的文件 ID（UUID）列表 |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `save_error` | 文件库状态保存失败 |

**示例**

```typescript
import { filesApi } from './api/files';
await filesApi.remove(['b1f2...', 'c3d4...']);
```

---

### files_read

读取并解码指定文件的图像数据与元数据。

**签名**

```typescript
filesApi.read(fileId: string): Promise<unknown>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `fileId` | `string` | 是 | 文件 ID（UUID） |

**返回值**

| 类型 | 描述 |
|------|------|
| `unknown` | 解码后的图像（SharedImage）与元数据（MetaDataBag）；前端当前以 `unknown` 接收 |

**错误码**

| 代码 | 描述 |
|------|------|
| `file_not_found` | 文件 ID 不在文件库中 |
| `decode_error` | 图像解码失败（格式不支持或文件损坏） |

**示例**

```typescript
import { filesApi } from './api/files';
const data = await filesApi.read('b1f2...');
console.log('decoded image payload', data);
```

---

### files_thumbnails

为一批文件生成或获取指定尺寸的缩略图。

**签名**

```typescript
filesApi.thumbnails(fileIds: string[], size: ThumbnailSize): Promise<{ file_id: string; image_url: string }[]>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `fileIds` | `string[]` | 是 | 文件 ID（UUID）列表 |
| `size` | `ThumbnailSize` | 是 | 缩略图尺寸：`tiny` / `small` / `medium` / `large` |

**返回值**

| 类型 | 描述 |
|------|------|
| `{ file_id: string; image_url: string }[]` | 缩略图条目数组（file_id 与 image_url 一一对应） |

**错误码**

| 代码 | 描述 |
|------|------|
| `invalid_param` | 无效的缩略图尺寸 |
| `file_not_found` | 文件 ID 不在文件库中 |
| `generate_error` | 缩略图生成失败 |

**示例**

```typescript
import { filesApi } from './api/files';
const thumbs = await filesApi.thumbnails(['b1f2...'], 'small');
console.log(thumbs[0].image_url);
```

---

### files_metadata

获取单个文件的完整元数据（EXIF、评分、标签、GPS 等）。

**签名**

```typescript
filesApi.metadata(fileId: string): Promise<FileMetadata>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `fileId` | `string` | 是 | 文件 ID（UUID） |

**返回值**

| 类型 | 描述 |
|------|------|
| `FileMetadata` | 文件元数据：file_id/path/size/mtime/image_info/exif/rating/color_label/tags/gps |

**错误码**

| 代码 | 描述 |
|------|------|
| `file_not_found` | 文件 ID 不在文件库中 |

**示例**

```typescript
import { filesApi } from './api/files';
const meta = await filesApi.metadata('b1f2...');
console.log(meta.exif.camera_model, meta.tags);
```

---

### files_histogram

获取文件的直方图数据（R/G/B/Luminance 通道）。

**签名**

```typescript
filesApi.histogram(fileId: string, bins?: number): Promise<HistogramData>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `fileId` | `string` | 是 | 文件 ID（UUID） |
| `bins` | `number` | 否 | 分箱数量（后端当前固定为 256，忽略该参数） |

**返回值**

| 类型 | 描述 |
|------|------|
| `HistogramData` | 直方图：r/g/b/luminance 四个通道数组及 bins 分箱数 |

**错误码**

| 代码 | 描述 |
|------|------|
| `file_not_found` | 文件 ID 不在文件库中 |

**示例**

```typescript
import { filesApi } from './api/files';
const hist = await filesApi.histogram('b1f2...');
console.log(hist.bins, hist.luminance.length);
```

---

### files_set_rating

设置文件的评分与颜色标签。

**签名**

```typescript
filesApi.setRating(fileId: string, rating?: number, colorLabel?: string): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `fileId` | `string` | 是 | 文件 ID（UUID） |
| `rating` | `number` | 否 | 评分，1-5 星；传 `undefined` 清除 |
| `colorLabel` | `string` | 否 | 颜色标签；传 `undefined` 清除 |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `invalid_rating` | 评分不在 1-5 范围内 |
| `file_not_found` | 文件 ID 不在文件库中 |
| `save_error` | 文件库状态保存失败 |

**示例**

```typescript
import { filesApi } from './api/files';
await filesApi.setRating('b1f2...', 5, 'red');
```

---

### files_set_tags

整体覆盖设置文件的标签列表。

**签名**

```typescript
filesApi.setTags(fileId: string, tags: string[]): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `fileId` | `string` | 是 | 文件 ID（UUID） |
| `tags` | `string[]` | 是 | 标签列表（整体覆盖原标签） |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `file_not_found` | 文件 ID 不在文件库中 |
| `save_error` | 文件库状态保存失败 |

**示例**

```typescript
import { filesApi } from './api/files';
await filesApi.setTags('b1f2...', ['portrait', 'client']);
```

---

### files_open_dialog

打开系统文件选择对话框，返回选中的文件路径。

**签名**

```typescript
filesApi.openDialog(multiple: boolean): Promise<string[]>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `multiple` | `boolean` | 是 | 是否允许多选 |

**返回值**

| 类型 | 描述 |
|------|------|
| `string[]` | 用户选择的文件路径列表 |

**错误码**

| 代码 | 描述 |
|------|------|
| `not_implemented` | 需要集成 tauri-plugin-dialog 后可用 |

**示例**

```typescript
import { filesApi } from './api/files';
const paths = await filesApi.openDialog(true);
await filesApi.add(paths);
```

---

## 模块：operators — 算子

### operators_list

列出全部已注册的算子描述（内置 14 个）。

**签名**

```typescript
operatorsApi.list(): Promise<OperatorDescriptor[]>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| — | — | — | 无参数 |

**返回值**

| 类型 | 描述 |
|------|------|
| `OperatorDescriptor[]` | 算子描述数组（id/display_name/description/category/icon/color/tags/version/is_builtin） |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

**示例**

```typescript
import { operatorsApi } from './api/operators';
const ops = await operatorsApi.list();
console.log(ops.filter(op => op.is_builtin).length, 'builtin operators');
```

---

### operators_categories

列出算子的类别定义及每类算子数量。

**签名**

```typescript
operatorsApi.categories(): Promise<OpCategoryDef[]>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| — | — | — | 无参数 |

**返回值**

| 类型 | 描述 |
|------|------|
| `OpCategoryDef[]` | 类别定义数组（id/name/color/count），共 7 类：Input/Transform/Color/Correct/Enhance/Metadata/Export |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

**示例**

```typescript
import { operatorsApi } from './api/operators';
const cats = await operatorsApi.categories();
cats.forEach(c => console.log(c.name, c.count));
```

---

### operators_schema

获取指定算子的完整参数 Schema（输入输出端口、参数定义、分组）。

**签名**

```typescript
operatorsApi.schema(opId: string): Promise<OperatorSchema>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `opId` | `string` | 是 | 算子 ID，如 `builtin:exposure`、`builtin:tone_curve` |

**返回值**

| 类型 | 描述 |
|------|------|
| `OperatorSchema` | 算子 Schema：op_id/display_name/description/icon/color/tags/inputs/outputs/parameters/groups |

**错误码**

| 代码 | 描述 |
|------|------|
| `operator_not_found` | 算子不存在（当前仅支持 `builtin:exposure` 与 `builtin:tone_curve`） |

**示例**

```typescript
import { operatorsApi } from './api/operators';
const schema = await operatorsApi.schema('builtin:exposure');
console.log(schema.parameters[0].label, schema.parameters[0].min, schema.parameters[0].max);
```

---

## 模块：system — 系统

### system_ping

健康检查：返回后端状态、版本与运行时长。

**签名**

```typescript
systemApi.ping(): Promise<PingResponse>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| — | — | — | 无参数 |

**返回值**

| 类型 | 描述 |
|------|------|
| `PingResponse` | `{ status: 'ok', version: string, uptime_sec: number }` |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

**示例**

```typescript
import { systemApi } from './api/system';
const pong = await systemApi.ping();
console.log(pong.status, pong.version);
```

---

### system_info

获取系统运行信息（内存与缓存配置）。

**签名**

```typescript
systemApi.info(): Promise<SystemInfo>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| — | — | — | 无参数 |

**返回值**

| 类型 | 描述 |
|------|------|
| `SystemInfo` | `{ memory: { total_mb, used_mb, process_mb }, cache: { thumbnail_cache_mb, thumbnail_cache_count, preview_cache_mb } }` |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

**示例**

```typescript
import { systemApi } from './api/system';
const info = await systemApi.info();
console.log(info.cache.thumbnail_cache_mb, 'MB thumbnail cache');
```

---

### system_diagnostics

获取运行时诊断信息（DAG 规模、插件、缓存命中率、活动任务与近期日志）。

**签名**

```typescript
systemApi.diagnostics(): Promise<DiagnosticsInfo>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| — | — | — | 无参数 |

**返回值**

| 类型 | 描述 |
|------|------|
| `DiagnosticsInfo` | `{ dag_nodes, dag_edges, loaded_plugins, cache_hit_ratio, active_tasks, recent_logs }` |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

**示例**

```typescript
import { systemApi } from './api/system';
const diag = await systemApi.diagnostics();
console.log(diag.dag_nodes, 'nodes,', diag.dag_edges, 'edges');
```

---

### system_geocode

将地址或经纬度转换为 GPS 坐标。

**签名**

```typescript
systemApi.geocode(req: GeocodeRequest): Promise<unknown>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `req` | `GeocodeRequest` | 是 | 地理编码请求：`mode: string`（必填，`lat`/`lon` 或 `address` 之一）`lat?: number`、`lon?: number`、`address?: string` |

**返回值**

| 类型 | 描述 |
|------|------|
| `unknown` | 地理位置 JSON（当前未实现） |

**错误码**

| 代码 | 描述 |
|------|------|
| `not_implemented` | 需要配置 GPS API key 后可用 |

**示例**

```typescript
import { systemApi } from './api/system';
const result = await systemApi.geocode({ mode: 'coords', lat: 31.23, lon: 121.47 });
console.log(result);
```

---
