# Tauri 命令参考

> 最后更新：2026-07-31
> 适用版本：0.1.0
> 相关主题：[错误码参考](errors.md) · [事件参考](events.md) · [术语表](../guide/glossary.md)

本文档列出 imgcore 后端的全部 Tauri 命令（57 个）。每个命令包含：签名、参数、返回值、错误码、示例。

> 全部 57 个命令已覆盖：files / operators / system / pipeline / groups / presets / batch / preview / settings 九个模块。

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

## 模块：pipeline — 管线

### pipeline_get_graph

获取当前活动管线的完整图结构（节点、边与元数据）；若尚无活动管线则返回空图。

**签名**

```typescript
pipelineApi.getGraph(pipelineId?: string): Promise<PipelineGraph>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `pipelineId` | `string` | 否 | 管线 ID，缺省时返回当前活动管线 |

**返回值**

| 类型 | 描述 |
|------|------|
| `PipelineGraph` | 管线图（nodes/edges/metadata） |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误（无活动管线时返回空图） |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
const graph = await pipelineApi.getGraph();
console.log(graph.nodes.length, 'nodes');
```

---

### pipeline_set_graph

整体替换当前活动管线图，替换后立即持久化保存。

**签名**

```typescript
pipelineApi.setGraph(graph: PipelineGraph): Promise<string>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `graph` | `PipelineGraph` | 是 | 要写入的完整管线图 |

**返回值**

| 类型 | 描述 |
|------|------|
| `string` | 保存成功后返回新生成的管线 UUID |

**错误码**

| 代码 | 描述 |
|------|------|
| `save_error` | 管线状态保存失败 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
const id = await pipelineApi.setGraph(graph);
```

---

### pipeline_save

将管线图保存为命名预设（preset），返回预设 ID。

**签名**

```typescript
pipelineApi.save(name: string, description: string | undefined, graph: PipelineGraph): Promise<string>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `name` | `string` | 是 | 预设名称 |
| `description` | `string` | 否 | 预设描述，可传 `undefined` |
| `graph` | `PipelineGraph` | 是 | 要保存的管线图（nodes/edges） |

**返回值**

| 类型 | 描述 |
|------|------|
| `string` | 新创建的预设 ID（UUID） |

**错误码**

| 代码 | 描述 |
|------|------|
| `save_error` | 预设状态保存失败 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
const presetId = await pipelineApi.save('夜景人像', undefined, graph);
```

---

### pipeline_load

按预设 ID 加载已保存的管线图。

**签名**

```typescript
pipelineApi.load(presetId: string): Promise<PipelineGraph>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `presetId` | `string` | 是 | 预设 ID（UUID） |

**返回值**

| 类型 | 描述 |
|------|------|
| `PipelineGraph` | 预设中保存的管线图 |

**错误码**

| 代码 | 描述 |
|------|------|
| `preset_not_found` | 指定的预设不存在 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
const graph = await pipelineApi.load(presetId);
```

---

### pipeline_add_node

向当前管线添加一个算子节点（参数初始为空，默认启用）。

**签名**

```typescript
pipelineApi.addNode(opId: string, position: Position): Promise<PipelineNode>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `opId` | `string` | 是 | 算子 ID，如 `builtin:exposure`、`builtin:tone_curve` |
| `position` | `Position` | 是 | 节点位置（`{ x, y }`） |

**返回值**

| 类型 | 描述 |
|------|------|
| `PipelineNode` | 新创建的节点（含分配的 id） |

**错误码**

| 代码 | 描述 |
|------|------|
| `save_error` | 管线状态保存失败 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
const node = await pipelineApi.addNode('builtin:exposure', { x: 120, y: 80 });
```

---

### pipeline_remove_node

按节点 ID 从当前管线移除节点，并自动清理关联的连线。

**签名**

```typescript
pipelineApi.removeNode(nodeId: string): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `nodeId` | `string` | 是 | 节点 ID（UUID） |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `no_active_pipeline` | 当前没有活动管线 |
| `node_not_found` | 节点不在管线中 |
| `save_error` | 管线状态保存失败 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
await pipelineApi.removeNode(node.id);
```

---

### pipeline_rename_node

设置节点的自定义标签（label）。

**签名**

```typescript
pipelineApi.renameNode(nodeId: string, label: string): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `nodeId` | `string` | 是 | 节点 ID（UUID） |
| `label` | `string` | 是 | 新的节点标签 |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `no_active_pipeline` | 当前没有活动管线 |
| `node_not_found` | 节点不在管线中 |
| `save_error` | 管线状态保存失败 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
await pipelineApi.renameNode(node.id, '肤色统一');
```

---

### pipeline_toggle_node

启用或停用节点（停用的节点不参与管线执行）。

**签名**

```typescript
pipelineApi.toggleNode(nodeId: string, enabled: boolean): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `nodeId` | `string` | 是 | 节点 ID（UUID） |
| `enabled` | `boolean` | 是 | 是否启用 |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `no_active_pipeline` | 当前没有活动管线 |
| `node_not_found` | 节点不在管线中 |
| `save_error` | 管线状态保存失败 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
await pipelineApi.toggleNode(node.id, false);
```

---

### pipeline_connect_nodes

在源节点端口与目标节点端口之间创建一条连线（边）。

**签名**

```typescript
pipelineApi.connectNodes(sourceNode: string, sourcePort: string, targetNode: string, targetPort: string): Promise<string>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `sourceNode` | `string` | 是 | 源节点 ID（UUID） |
| `sourcePort` | `string` | 是 | 源端口名 |
| `targetNode` | `string` | 是 | 目标节点 ID（UUID） |
| `targetPort` | `string` | 是 | 目标端口名 |

**返回值**

| 类型 | 描述 |
|------|------|
| `string` | 新创建的边 ID（UUID 字符串） |

**错误码**

| 代码 | 描述 |
|------|------|
| `no_active_pipeline` | 当前没有活动管线 |
| `not_found` | 源节点或目标节点不存在 |
| `duplicate_edge` | 相同源/目标端口的连线已存在 |
| `save_error` | 管线状态保存失败 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
const edgeId = await pipelineApi.connectNodes(src.id, 'out', dst.id, 'in');
```

---

### pipeline_disconnect_nodes

按边 ID 移除一条连线。

**签名**

```typescript
pipelineApi.disconnectNodes(edgeId: string): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `edgeId` | `string` | 是 | 边 ID（UUID） |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `no_active_pipeline` | 当前没有活动管线 |
| `edge_not_found` | 边不在管线中 |
| `save_error` | 管线状态保存失败 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
await pipelineApi.disconnectNodes(edge.id);
```

---

### pipeline_set_params

增量合并更新节点的参数（仅写入传入的键，其余保留）。

**签名**

```typescript
pipelineApi.setParams(nodeId: string, params: Record<string, unknown>): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `nodeId` | `string` | 是 | 节点 ID（UUID） |
| `params` | `Record<string, unknown>` | 是 | 参数字典，合并写入节点参数 |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `no_active_pipeline` | 当前没有活动管线 |
| `node_not_found` | 节点不在管线中 |
| `save_error` | 管线状态保存失败 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
await pipelineApi.setParams(node.id, { exposure: 0.5 });
```

---

### pipeline_get_params

获取节点的全部参数。

**签名**

```typescript
pipelineApi.getParams(nodeId: string): Promise<Record<string, unknown>>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `nodeId` | `string` | 是 | 节点 ID（UUID） |

**返回值**

| 类型 | 描述 |
|------|------|
| `Record<string, unknown>` | 节点参数字典 |

**错误码**

| 代码 | 描述 |
|------|------|
| `no_active_pipeline` | 当前没有活动管线 |
| `node_not_found` | 节点不在管线中 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
const params = await pipelineApi.getParams(node.id);
```

---

### pipeline_copy_node

复制节点的定义数据（算子、参数、标签、启用状态与位置），供剪贴板使用；不修改管线。

**签名**

```typescript
pipelineApi.copyNode(nodeId: string): Promise<PipelineNode>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `nodeId` | `string` | 是 | 节点 ID（UUID） |

**返回值**

| 类型 | 描述 |
|------|------|
| `PipelineNode` | 节点定义（op_id/params/label/enabled/position，即后端的 CopiedNodeData） |

**错误码**

| 代码 | 描述 |
|------|------|
| `no_active_pipeline` | 当前没有活动管线 |
| `node_not_found` | 节点不在管线中 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
const data = await pipelineApi.copyNode(node.id);
```

---

### pipeline_duplicate_node

复制一个节点并插入当前管线，返回新节点。

**签名**

```typescript
pipelineApi.duplicateNode(nodeId: string, offset: Position): Promise<PipelineNode>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `nodeId` | `string` | 是 | 源节点 ID（UUID） |
| `offset` | `Position` | 是 | 新节点位置（`{ x, y }`）；前端参数名 offset，映射为后端的 position |

**返回值**

| 类型 | 描述 |
|------|------|
| `PipelineNode` | 新创建的节点副本（含新分配的 id） |

**错误码**

| 代码 | 描述 |
|------|------|
| `no_active_pipeline` | 当前没有活动管线 |
| `node_not_found` | 节点不在管线中 |
| `save_error` | 管线状态保存失败 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
const copy = await pipelineApi.duplicateNode(node.id, { x: 160, y: 120 });
```

---

### pipeline_execute

执行当前管线（当前为模拟执行），返回执行 ID；执行状态通过 `app_event` 事件通知。

**签名**

```typescript
pipelineApi.execute(): Promise<string>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| — | — | — | 无参数 |

**返回值**

| 类型 | 描述 |
|------|------|
| `string` | 执行 ID（后端返回 `{ execution_id }` 对象，前端当前以 string 接收） |

**错误码**

| 代码 | 描述 |
|------|------|
| `graph_empty` | 没有活动管线可执行 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
const executionId = await pipelineApi.execute();
```

---

### pipeline_validate

校验管线图结构（空图、悬空边、节点存在性），返回校验结果与问题列表。

**签名**

```typescript
pipelineApi.validate(nodeId?: string): Promise<ValidationResult>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `nodeId` | `string` | 否 | 指定时额外校验该节点是否存在 |

**返回值**

| 类型 | 描述 |
|------|------|
| `ValidationResult` | `{ valid, issues }`；issue 含 severity/node_id/message/code，code 可能为 `empty_graph` / `invalid_edge_source` / `invalid_edge_target` / `node_not_found` |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误（校验问题通过 issues 返回） |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
const result = await pipelineApi.validate();
console.log(result.valid, result.issues.map(i => i.code));
```

---

### pipeline_status

获取当前管线的状态（空闲/计算中/完成/错误）与规模信息。

**签名**

```typescript
pipelineApi.status(): Promise<PipelineStatus>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| — | — | — | 无参数 |

**返回值**

| 类型 | 描述 |
|------|------|
| `PipelineStatus` | 后端返回 `{ state, node_count, edge_count, execution_time_ms, error_summary }` |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
const status = await pipelineApi.status();
console.log(status.state, status.node_count, status.edge_count);
```

---

### pipeline_logs

获取管线运行日志（当前返回空列表，等待接入真实日志系统）。

**签名**

```typescript
pipelineApi.logs(maxCount?: number): Promise<LogEntry[]>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `maxCount` | `number` | 否 | 最大日志条数（后端当前忽略该参数） |

**返回值**

| 类型 | 描述 |
|------|------|
| `LogEntry[]` | 日志条目数组（timestamp/level/node_id/message）；当前恒为空数组 |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

**示例**

```typescript
import { pipelineApi } from './api/pipeline';
const logs = await pipelineApi.logs(100);
```

---

## 模块：groups — 分组

### groups_list

列出文件库中的所有分组。

**签名**

```typescript
groupsApi.list(): Promise<FileGroup[]>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| — | — | — | 无参数 |

**返回值**

| 类型 | 描述 |
|------|------|
| `FileGroup[]` | 分组数组（id/name/file_ids/color/created_at） |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

**示例**

```typescript
import { groupsApi } from './api/groups';
const groups = await groupsApi.list();
console.log(groups.map(g => `${g.name} (${g.file_ids.length} files)`));
```

---

### groups_create

创建新分组并返回新分组 ID。

**签名**

```typescript
groupsApi.create(name: string, fileIds: string[], color?: string): Promise<string>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `name` | `string` | 是 | 分组名称 |
| `fileIds` | `string[]` | 是 | 初始加入分组的文件 ID（UUID）列表 |
| `color` | `string` | 否 | 分组颜色标签，可传 `undefined` |

**返回值**

| 类型 | 描述 |
|------|------|
| `string` | 新创建的分组 ID（UUID） |

**错误码**

| 代码 | 描述 |
|------|------|
| `create_failed` | 分组创建失败（库状态不允许创建） |
| `save_error` | 文件库状态保存失败 |

**示例**

```typescript
import { groupsApi } from './api/groups';
const groupId = await groupsApi.create('客户精选', ['b1f2...'], 'red');
```

---

### groups_remove

按 ID 删除分组（不影响组内文件本身）。

**签名**

```typescript
groupsApi.remove(groupId: string): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `groupId` | `string` | 是 | 分组 ID（UUID） |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `save_error` | 文件库状态保存失败 |

> 注意：后端删除不存在的分组不报错（静默成功）。

**示例**

```typescript
import { groupsApi } from './api/groups';
await groupsApi.remove(groupId);
```

---

### groups_rename

重命名分组。

**签名**

```typescript
groupsApi.rename(groupId: string, name: string): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `groupId` | `string` | 是 | 分组 ID（UUID） |
| `name` | `string` | 是 | 新分组名称 |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `group_not_found` | 分组不存在 |
| `save_error` | 文件库状态保存失败 |

**示例**

```typescript
import { groupsApi } from './api/groups';
await groupsApi.rename(groupId, '婚礼精修');
```

---

### groups_add_files

向分组追加文件。

**签名**

```typescript
groupsApi.addFiles(groupId: string, fileIds: string[]): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `groupId` | `string` | 是 | 分组 ID（UUID） |
| `fileIds` | `string[]` | 是 | 要加入分组的文件 ID（UUID）列表 |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `group_not_found` | 分组不存在 |
| `save_error` | 文件库状态保存失败 |

**示例**

```typescript
import { groupsApi } from './api/groups';
await groupsApi.addFiles(groupId, ['c3d4...']);
```

---

### groups_remove_files

从分组移除文件。

**签名**

```typescript
groupsApi.removeFiles(groupId: string, fileIds: string[]): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `groupId` | `string` | 是 | 分组 ID（UUID） |
| `fileIds` | `string[]` | 是 | 要从分组移除的文件 ID（UUID）列表 |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `group_not_found` | 分组不存在 |
| `save_error` | 文件库状态保存失败 |

**示例**

```typescript
import { groupsApi } from './api/groups';
await groupsApi.removeFiles(groupId, ['b1f2...']);
```

---

### groups_set_color

设置分组的颜色标签。

**签名**

```typescript
groupsApi.setColor(groupId: string, color: string): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `groupId` | `string` | 是 | 分组 ID（UUID） |
| `color` | `string` | 是 | 颜色标签值 |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `group_not_found` | 分组不存在 |
| `save_error` | 文件库状态保存失败 |

**示例**

```typescript
import { groupsApi } from './api/groups';
await groupsApi.setColor(groupId, 'blue');
```

---

## 模块：presets — 预设

### presets_list

列出全部预设的摘要信息（不含管线图内容）。

**签名**

```typescript
presetsApi.list(): Promise<PresetSummary[]>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| — | — | — | 无参数 |

**返回值**

| 类型 | 描述 |
|------|------|
| `PresetSummary[]` | 预设摘要数组（id/name/description/created_at/modified_at/node_count） |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

**示例**

```typescript
import { presetsApi } from './api/presets';
const list = await presetsApi.list();
console.log(list.map(p => `${p.name} (${p.node_count} nodes)`));
```

---

### presets_get

按 ID 获取完整预设（含管线图）。

**签名**

```typescript
presetsApi.get(presetId: string): Promise<Preset>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `presetId` | `string` | 是 | 预设 ID（UUID） |

**返回值**

| 类型 | 描述 |
|------|------|
| `Preset` | 预设对象：id/name/description/graph（管线图）/created_at/modified_at |

**错误码**

| 代码 | 描述 |
|------|------|
| `preset_not_found` | 指定的预设不存在 |

**示例**

```typescript
import { presetsApi } from './api/presets';
const preset = await presetsApi.get(presetId);
console.log(preset.graph);
```

---

### presets_save

按 ID 新增或覆盖保存预设（upsert）。

**签名**

```typescript
presetsApi.save(preset: Partial<Preset>): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `preset` | `Partial<Preset>` | 是 | 预设对象；`id` 已存在则整体覆盖，否则追加为新预设 |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误（后端仅更新内存状态，未主动落盘） |

**示例**

```typescript
import { presetsApi } from './api/presets';
await presetsApi.save({ id: presetId, name: '夜景人像 v2', graph });
```

---

## 模块：batch — 批量处理

### batch_start

启动一个批量处理任务并返回批次 ID；任务进度通过 `app_event` 事件（kind=`batch_progress`）通知。

**签名**

```typescript
batchApi.start(presetId: string, fileIds: string[], params: BatchParams): Promise<string>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `presetId` | `string` | 是 | 预设 ID（后端按 UUID 精确匹配预设；已知限制：前端当前固定传入字符串 `'default'`，不是合法 UUID，会因参数反序列化失败而报错） |
| `fileIds` | `string[]` | 是 | 要处理的文件 ID（UUID）列表 |
| `params` | `BatchParams` | 是 | 批处理参数：concurrency / retry_count / retry_delay_sec / on_error（`'pause'` / `'skip'` / `'continue'`）/ output_dir（缺省时后端使用当前目录 `.`） |

**返回值**

| 类型 | 描述 |
|------|------|
| `string` | 批次 ID（UUID） |

**错误码**

| 代码 | 描述 |
|------|------|
| `preset_not_found` | 预设不存在（后端要求真实 UUID） |
| `file_not_found` | 文件 ID 不在文件库中 |
| `batch_error` | 批处理调度器启动失败 |

**示例**

```typescript
import { batchApi } from './api/batch';
const batchId = await batchApi.start(presetId, ['b1f2...', 'c3d4...'], {
  concurrency: 4, retry_count: 3, retry_delay_sec: 5, on_error: 'pause',
});
```

---

### batch_cancel

取消当前批量任务。

**签名**

```typescript
batchApi.cancel(batchId?: string): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `batchId` | `string` | 否 | 批次 ID；后端当前忽略该参数，作用于全局调度器 |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

**示例**

```typescript
import { batchApi } from './api/batch';
await batchApi.cancel();
```

---

### batch_pause

暂停当前批量任务。

**签名**

```typescript
batchApi.pause(batchId?: string): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `batchId` | `string` | 否 | 批次 ID；后端当前忽略该参数，作用于全局调度器 |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

**示例**

```typescript
import { batchApi } from './api/batch';
await batchApi.pause();
```

---

### batch_resume

恢复被暂停的批量任务。

**签名**

```typescript
batchApi.resume(batchId?: string): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `batchId` | `string` | 否 | 批次 ID；后端当前忽略该参数，作用于全局调度器 |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

**示例**

```typescript
import { batchApi } from './api/batch';
await batchApi.resume();
```

---

### batch_status

获取批量任务状态。

**签名**

```typescript
batchApi.status(batchId?: string): Promise<BatchFullStatus>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `batchId` | `string` | 否 | 批次 ID；后端当前忽略该参数，返回最近一次批次的快照 |

**返回值**

| 类型 | 描述 |
|------|------|
| `BatchFullStatus` | `{ batch_id, state, items, total, done, success, failed, started_at?, elapsed_sec?, eta_sec?, stages }` |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

> 已知限制：后端恒返回 `state: "idle"` 且 `items` / `stages` 恒为空数组；若存在最近批次则返回其 total/done/success/failed 统计，否则 batch_id 为 nil UUID 且统计为 0。

**示例**

```typescript
import { batchApi } from './api/batch';
const status = await batchApi.status();
console.log(status.state, status.done, '/', status.total);
```

---

### batch_retry

重试批次中失败的文件。

**签名**

```typescript
batchApi.retry(batchId: string, fileIds: string[]): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `batchId` | `string` | 是 | 批次 ID（UUID） |
| `fileIds` | `string[]` | 是 | 要重试的文件 ID（UUID）列表 |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

> 已知限制：后端当前为 no-op——直接返回成功，不执行任何实际重试。

**示例**

```typescript
import { batchApi } from './api/batch';
await batchApi.retry(batchId, ['b1f2...']);
```

---

### batch_params

获取批处理的默认参数。

**签名**

```typescript
batchApi.params(): Promise<{ concurrency: number; retry_count: number; retry_delay_sec: number; on_error: string }>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| — | — | — | 无参数 |

**返回值**

| 类型 | 描述 |
|------|------|
| 对象 | 固定返回 `{ concurrency: 4, retry_count: 3, retry_delay_sec: 5, on_error: 'pause' }` |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

**示例**

```typescript
import { batchApi } from './api/batch';
const params = await batchApi.params();
console.log(params.concurrency, params.on_error);
```

---

## 模块：preview — 预览

### preview_request

请求渲染指定文件的预览图像，返回渲染 ID；渲染状态变化通过 `app_event` 事件（kind=`preview_updated`）通知。

**签名**

```typescript
previewApi.request(fileId: string, pipelineId: string): Promise<string>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `fileId` | `string` | 是 | 文件 ID（UUID） |
| `pipelineId` | `string` | 是 | 管线 ID；后端当前忽略该参数（映射到 `_pipeline_id`） |

**返回值**

| 类型 | 描述 |
|------|------|
| `string` | 渲染 ID（UUID） |

**错误码**

| 代码 | 描述 |
|------|------|
| `file_not_found` | 文件 ID 不在文件库中 |

> 注意：当前为模拟渲染——约 50ms 后通过事件报告完成，随后清除内部渲染状态，之后查询同一渲染 ID 会返回 `render_not_found`。

**示例**

```typescript
import { previewApi } from './api/preview';
const renderId = await previewApi.request('b1f2...', pipelineId);
```

---

### preview_status

查询渲染状态。

**签名**

```typescript
previewApi.status(renderId: string): Promise<PreviewStatusResponse>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `renderId` | `string` | 是 | 渲染 ID（UUID） |

**返回值**

| 类型 | 描述 |
|------|------|
| `PreviewStatusResponse` | `{ state: 'idle' / 'rendering' / 'done' / 'error', progress?, image_id?, error? }` |

**错误码**

| 代码 | 描述 |
|------|------|
| `render_not_found` | 渲染 ID 不存在（渲染完成或取消后状态已被清除） |

**示例**

```typescript
import { previewApi } from './api/preview';
const status = await previewApi.status(renderId);
console.log(status.state, status.progress);
```

---

### preview_cancel

取消指定渲染任务。

**签名**

```typescript
previewApi.cancel(renderId: string): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `renderId` | `string` | 是 | 渲染 ID（UUID） |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `render_not_found` | 渲染 ID 不存在 |

**示例**

```typescript
import { previewApi } from './api/preview';
await previewApi.cancel(renderId);
```

---

## 模块：settings — 设置

### settings_get

获取当前设置（后端 snake_case 原始格式；前端通过 `toFrontend()` 映射为驼峰 `AppSettings`）。

**签名**

```typescript
settingsApi.get(): Promise<RawSettings>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| — | — | — | 无参数 |

**返回值**

| 类型 | 描述 |
|------|------|
| `RawSettings` | 设置对象：gps_provider / gps_api_keys / smart_debounce_ms / thumbnail_cache_mb / raw_engine / default_output_format / default_output_dir / default_jxl_effort / default_jxl_distance / default_avif_quality / default_heif_quality / theme / language / preview_cache_mb / auto_clear_cache / worker_threads / gpu_acceleration / default_jpeg_quality / plugin_directory / log_level / max_log_size_mb |

**错误码**

| 代码 | 描述 |
|------|------|
| 无 | 该命令不返回错误 |

**示例**

```typescript
import { settingsApi, toFrontend } from './api/settings';
const raw = await settingsApi.get();
const settings = toFrontend(raw);
console.log(settings.rawEngine, settings.themeMode);
```

---

### settings_set

整体覆盖保存设置。

**签名**

```typescript
settingsApi.set(value: RawSettings): Promise<void>
```

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| `value` | `RawSettings` | 是 | 完整设置对象（snake_case 字段；可先用 `toBackend()` 从前端 `AppSettings` 转换） |

**返回值**

| 类型 | 描述 |
|------|------|
| `void` | 无返回值 |

**错误码**

| 代码 | 描述 |
|------|------|
| `save_error` | 设置保存失败 |

**示例**

```typescript
import { settingsApi, toBackend } from './api/settings';
await settingsApi.set(toBackend(settings));
```

---
