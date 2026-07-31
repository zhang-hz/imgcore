# 常见问题

> 最后更新：2026-07-31
> 适用版本：0.1.0

本文档汇总 imgcore 安装、使用、性能与错误处理中的常见问题。每个条目包含症状描述与分步解决方案。

## 安装问题

### Q1: 编译失败，缺少系统依赖？

**症状**：执行 `cargo build` 或 `cargo make dev` 时，编译报错形如 `error: linking with cc failed` 或 `Package libraw was not found in the pkg-config search path`，通常指向某个系统库缺失或版本过低。

**解决方案**：

1. 安装全部系统依赖：

   ```bash
   sudo apt-get install -y \
     lcms2-dev libraw-dev libjxl-dev libheif-dev \
     libdav1d-dev libwebp-dev libssl-dev \
     libwebkit2gtk-4.1-dev libxdo-dev \
     libayatana-appindicator3-dev librsvg2-dev
   ```

2. 确认 Rust 工具链为 stable 且组件完整：

   ```bash
   rustup show
   rustup component add clippy rustfmt
   ```

3. 清理缓存后重新构建：

   ```bash
   cargo clean && cargo make dev
   ```

4. 若报错指向 `cargo-make` 不存在，先执行 `cargo install cargo-make`。

> 提示：报错信息中的 `pkg-config` 行会明确指出缺失的库名，可按名单独安装。

### Q2: Windows 上无法构建？

**症状**：在 Windows 上运行 `cargo build` 失败，常见报错包括 `link.exe not found`、WebView2 相关错误，或前端构建时找不到 `node` 命令。

**解决方案**：

1. 安装 [VS Build Tools (C++)](https://visualstudio.microsoft.com/visual-cpp-build-tools/)，并勾选「使用 C++ 的桌面开发」工作负载
2. 安装 [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)（Windows 11 通常已内置）
3. 安装 Rust 工具链：从 [rustup.rs](https://rustup.rs) 下载并运行 `rustup-init.exe`
4. 安装 Node.js 18+（含 npm）
5. 在项目根目录执行：

   ```powershell
   cargo install cargo-make
   cd frontend; npm install; cd ..
   cargo make dev
   ```

> 提示：若防火墙或代理导致 crates.io 下载失败，可配置 `~/.cargo/config.toml` 使用镜像源（如 rsproxy）。

## 使用问题

### Q3: 如何导入 RAW 文件？

**症状**：想导入相机 RAW 文件（CR2 / CR3 / NEF / ARW 等），但文件选择器中无法选择或导入后缩略图为灰色占位。

**解决方案**：

1. 点击 Filmstrip 面板顶部的 **Import** 按钮（快捷键 `Ctrl+I`），或将文件直接拖拽到应用窗口
2. 在文件对话框中将筛选类型切换为 RAW（或「所有文件」），选择 RAW 文件
3. 若缩略图显示为灰色占位：

   - 确认系统已安装 libraw：`apt list --installed | grep libraw`，未安装则执行 `sudo apt-get install libraw-dev`
   - 较新的相机型号可能需要更新 libraw 版本
   - 首次生成缩略图需要解码完整 RAW 文件，大文件可能需要数秒，请稍候

> 支持格式：DNG、CR2、CR3、NEF、NRW、ARW、SR2、RAF、ORF、PEF、RW2、X3F 等。

### Q4: 如何批量处理照片？

**症状**：需要对几十张照片应用相同的调色管线并统一导出，逐张手动编辑效率太低。

**解决方案**：

1. 先在 **Develop** 模式中编辑一张照片，构建完整的 DAG 管线（如 White Balance → Exposure → Tone Curve → File Output）
2. 将管线保存为预设：点击管线编辑器工具栏的保存按钮，输入预设名称
3. 切换到 **Library** 模式（`Ctrl+1`），用 `Ctrl+Click` 多选要处理的照片
4. 点击 **Send to Batch** 按钮，选中图片自动加入批处理队列并切换到 Batch 模式
5. 在 **Batch** 模式中选择预设、设置输出目录，点击 **Start** 开始批处理
6. 通过进度面板实时监控进度，处理完成后在输出目录中查看结果

> 详见 [Batch 模式指南](batch.md)。

### Q5: 管线节点无法连接？

**症状**：在管线编辑器中拖拽节点连线时，鼠标变为 `not-allowed` 光标、目标端口变红，或松开鼠标后连接未建立。

**解决方案**：

1. 确认连接方向正确：从**源节点的输出端口**（右侧圆形）拖向**目标节点的输入端口**（左侧圆形），反向无法连接
2. 检查是否存在循环：imgcore 禁止循环连接（如 A 是 B 的上游时，B 的输出不能连回 A 的输入）
3. 检查端口是否被占用：每个输入端口只能接收一条连接，已占用端口需先删除旧连接（单击连线后按 `Delete`）
4. 检查是否尝试自连接：节点的输出端口不能连接到自身输入端口
5. 确认管线包含起点：请先添加 **Image Input** 节点作为输入源，否则下游节点无数据可处理

> 当前版本所有图像端口互相兼容；若使用插件算子，请确认其端口声明正确。

## 性能问题

### Q6: 预览更新缓慢？

**症状**：拖动参数滑块时预览明显卡顿，画面响应延迟超过 1 秒，或拖动结束后仍在持续刷新。

**解决方案**：

1. 减少 DAG 中的节点数量：删除不必要的节点，或将低频调整合并到同一节点中
2. 降低预览负载：减少在预览区同时显示的照片数量
3. 检查系统内存与 CPU 占用：确认没有其他高负载进程抢占资源
4. 耐心等待拖动停止后的防抖刷新：imgcore 采用智能防抖（拖拽中 50ms 刷新、停止后 300ms 刷新），快速拖动时预览会合并刷新
5. 若调整的是 4K/高分辨率 RAW 原图，可先裁剪或缩放后再处理

> 提示：RAW 解码与管线执行均为 CPU 密集操作，处理超大原图时属于正常现象。

### Q7: 大量图片加载卡顿？

**症状**：导入上千张图片后，滚动胶片带（Filmstrip）时明显卡顿，或缩略图长时间不显示。

**解决方案**：

1. 等待缩略图异步生成：imgcore 使用后台线程生成缩略图，导入大量图片时需按队列依次处理，请稍候
2. 检查缩略图缓存：缩略图基于 LRU 缓存，重复浏览同一目录会命中缓存并显著提速
3. 使用分组与筛选缩小浏览范围：按分组（Group）或类型过滤，减少一次性渲染的卡片数量
4. 确认磁盘为 SSD：机械硬盘上首次生成大量缩略图的 I/O 会成为瓶颈
5. 若仍无响应，点击重试按钮重新生成缩略图

## 错误解决

### Q8: 出现 "Backend unavailable" 提示？

**症状**：应用启动后提示无法连接后端，界面空白或操作无响应，开发者模式下终端输出 `Init warning (Tauri backend may not be available)`。

**解决方案**：

1. 确认后端进程正在运行：开发模式下执行 `cargo make dev` 后，终端应保持运行状态，不要关闭终端窗口
2. 检查后端是否启动失败：查看 `cargo make dev` 的终端输出，若有编译错误或 panic 日志，先解决后重启
3. 若使用已安装的桌面版本，尝试重启应用；仍失败则重新安装
4. 重置应用状态后重启（注意：会清除设置与预设）：

   ```bash
   rm -rf ~/.imgcore
   ```

5. 若问题持续，收集终端日志并到 [GitHub Issues](https://github.com/gmweinberg/PhotoPipeline/issues) 提交报告

### Q9: 导出失败？

**症状**：点击导出或批处理导出时任务失败，进度面板显示失败状态，或输出目录中没有生成文件。

**解决方案**：

1. 检查 **File Output** 节点：确认管线末端已连接 File Output 节点，且输出路径填写正确（目录必须存在）
2. 检查输出目录权限：确认应用对目标目录有写入权限（Linux 下检查目录所有者与权限位）
3. 检查磁盘空间：`df -h` 确认磁盘剩余空间充足
4. 检查输出格式：确认选择的格式受支持（JPEG / PNG / TIFF / WebP / JPEG-XL / AVIF / HEIF 等）
5. 查看批处理日志面板中的具体错误信息，根据提示针对性处理
6. 若导出 RAW 原图失败，确认 libraw 版本支持该相机型号

## 相关主题

- [快速入门](quickstart.md)
- [术语表](glossary.md)
