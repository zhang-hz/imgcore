# 错误码参考

> 最后更新：2026-07-31
> 适用版本：0.1.0
> 相关主题：[命令参考](commands.md) · [事件参考](events.md) · [术语表](../guide/glossary.md)

本文档列出 imgcore 后端全部 Tauri 命令返回的错误码。所有命令通过 `ApiResult<T>` 返回，失败时统一为 `ApiError` 结构（定义见 `crates/imgcore-tui/src/error.rs`）。错误码表以源码中实际使用的代码为准（19 个），与 [API 参考](imgcore-api-reference.md) §4.2 中的规划代码相比，`unsupported_format`、`io_error`、`metadata_error`、`graph_invalid`、`incompatible_ports`、`would_create_cycle`、`invalid_graph`、`serialize_error`、`batch_not_found`、`batch_already_running`、`no_files`、`not_failed`、`internal_error` 为预留代码，当前版本尚未使用。

## 错误结构

所有 Tauri 命令错误通过统一结构返回：

```json
{
  "code": "invalid_param",
  "message": "invalid thumbnail size",
  "details": null
}
```

| 字段 | 类型 | 描述 |
|------|------|------|
| code | string | 机器可读错误码 |
| message | string | 用户可读错误消息 |
| details | object \| null | 附加结构化信息（可选，未提供时为 `null`） |

**辅助宏**（`crates/imgcore-tui/src/error.rs`）：

```rust
api_err!("file_not_found", format!("file {} not found", file_id))
// 展开为: ApiError::new("file_not_found", "file ... not found")
```

## 错误码表

| 代码 | 所属域 | 描述 | 触发场景 | 处理建议 |
|------|--------|------|----------|----------|
| `file_not_found` | files | 文件不存在 | 引用文件库中不存在的文件 ID（预览、批处理） | 刷新文件列表，检查 file_id |
| `decode_error` | files | 图像解码失败 | 文件损坏或格式不受支持 | 确认文件格式受支持、文件未损坏 |
| `invalid_rating` | files | 评分无效 | rating 不在 1-5 范围 | 调用前校验 rating ∈ [1, 5] |
| `invalid_param` | files | 参数无效 | 参数类型或格式错误（如非法缩略图尺寸） | 检查调用参数 |
| `generate_error` | files | 缩略图生成失败 | 缩略图生成过程出错 | 重试或检查源文件 |
| `not_implemented` | files / system | 功能未实现 | 调用骨架命令（如 `files.open_dialog`、`system.geocode`） | 该命令等待后续版本，勿依赖 |
| `operator_not_found` | operators | 算子不存在 | 引用不存在的算子 ID | 刷新算子列表，检查 op_id |
| `not_found` | pipeline | 通用未找到 | 引用的源/目标节点不存在 | 检查节点 ID 拼写 |
| `node_not_found` | pipeline | 节点不存在 | 引用管线中不存在的节点 ID | 检查节点 ID，刷新管线 |
| `no_active_pipeline` | pipeline | 没有活跃管线 | 未加载管线即操作节点 | 先创建或加载管线 |
| `graph_empty` | pipeline | 管线为空 | 空管线执行渲染 | 先添加节点再执行 |
| `duplicate_edge` | pipeline | 连线已存在 | 重复连接同一对端口 | 先删除已有连线或忽略 |
| `edge_not_found` | pipeline | 连线不存在 | 引用不存在的连线 ID | 刷新管线连线 |
| `group_not_found` | groups | 分组不存在 | 引用不存在的分组 ID | 刷新分组列表 |
| `create_failed` | groups | 创建失败 | 创建分组时底层错误 | 重试，检查存储状态 |
| `save_error` | groups / settings | 保存失败 | 分组或设置写入失败 | 检查磁盘权限与存储状态 |
| `preset_not_found` | presets | 预设不存在 | 引用不存在的预设 ID（预设、管线命令） | 刷新预设列表 |
| `batch_error` | batch | 批处理错误 | 批处理运行失败 | 查看批处理日志定位原因 |
| `render_not_found` | preview | 渲染不存在 | 查询已过期或不存在的渲染 ID | 重新发起渲染获取新 ID |

## 错误传播

前端错误处理流程：

1. Tauri `invoke` 失败 → `frontend/src/api/client.ts` 的 `invoke()` 通过 `try/catch` 捕获
2. 记录 `console.error`，并派发 `imgcore:api-error` 自定义事件（`detail: { cmd, error }`）
3. `frontend/src/components/shared/Toast.tsx` 监听 `imgcore:api-error`，Toast 系统显示错误消息
4. 错误被重新 `throw`，调用方（如 `frontend/src/api/files.ts`）可继续按 `code` 分支处理

```typescript
// 调用方按 code 分支处理示例
import { api } from './client';
try {
  await api.invoke('files.read', { fileId });
} catch (err) {
  const { code, message } = err as { code: string; message: string };
  if (code === 'file_not_found') {
    // 刷新文件列表
  }
}
```

## 相关主题
- [命令参考](commands.md)
- [事件参考](events.md)
- [API 参考](imgcore-api-reference.md)
