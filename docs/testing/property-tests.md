# 属性测试

> 本文档介绍 imgcore 中使用 proptest 进行的属性测试。属性测试通过随机生成大量输入并验证不变量来发现边界情况和逻辑错误，是传统示例测试的重要补充。

## 概述

属性测试（Property Testing）是一种不同于传统示例测试的测试方法。传统测试验证特定输入下的特定输出（"example-based"），而属性测试随机生成大量输入，验证在这些输入下某些**不变量**（invariant）始终成立。

```mermaid
flowchart LR
    subgraph EXAMPLE["示例测试"]
        IN1["固定输入<br/>width=4, height=4"] --> ASSERT1["验证具体值<br/>assert_eq!(img.width(), 4)"]
    end

    subgraph PROPERTY["属性测试"]
        STRATEGY["随机策略<br/>width: 1..1920<br/>height: 1..1920"] --> GENERATE["生成 100 组输入"]
        GENERATE --> ASSERT2["验证不变量<br/>stride % 64 == 0"]
        GENERATE --> ASSERT3["验证 roundtrip<br/>encode → decode == original"]
    end
```

### 优势

- **自动化边界探索**：手动测试难以覆盖所有边界组合（如 width=1, height=1920, channels=3）
- **不变量文档化**：属性测试本身就是可执行的不变量文档
- **发现意外行为**：传统测试验证"我认为会出错的输入"，属性测试探索"我觉得可能对的输入"
- **Shrinking**：失败时自动最小化复现输入，大幅提升调试效率

### 劣势

- 不适合测试复杂的业务工作流
- 对纯函数/确定性的代码效果最好
- 学习曲线较陡

## 测试套件

imgcore 在 4 个 crate 中部署了属性测试套件，覆盖图像缓存、DAG 图操作和参数 Schema 三大核心域。

| Crate | 测试文件 | 策略数 | 用例数/轮 | 验证内容 |
|-------|---------|--------|----------|---------|
| `imgcore-buffer` | `tests/proptest.rs` | 8 | 100 | 图像创建 roundtrip、COW 语义、ICC 序列化、色彩空间解析 |
| `imgcore-dag` | `tests/proptest.rs` | 2 | 50 | NodeId 唯一性、线性链求值正确性 |
| `imgcore-schema` | `tests/proptest.rs` | 1 | 256 | WidgetKind 序列化 roundtrip |
| `imgcore-ops-builtin` | `tests/proptest.rs` | 2 | 50 | 算子参数边界不变量 |

## imgcore-buffer 属性测试

`imgcore-buffer` 的属性测试是最丰富的，包含 8 个属性，覆盖图像创建的核心不变量。

### 策略定义

```rust
// crates/imgcore-buffer/tests/proptest.rs
use proptest::prelude::*;

// 有效图像尺寸：从典型值中选
fn small_dim() -> impl Strategy<Value = u32> {
    prop::sample::select(vec![1u32, 2, 3, 4, 8, 16, 32, 64, 100, 1920])
}

// 有效通道数：1（灰度）、3（RGB）、4（RGBA）
fn channel_count() -> impl Strategy<Value = u8> {
    prop::sample::select(vec![1u8, 3, 4])
}

// 所有支持的色彩空间
fn color_space() -> impl Strategy<Value = ColorSpaceTag> {
    prop::sample::select(vec![
        ColorSpaceTag::Srgb,
        ColorSpaceTag::LinearRgb,
        ColorSpaceTag::DisplayP3,
        ColorSpaceTag::ProPhotoRgb,
        ColorSpaceTag::Rec2020,
        ColorSpaceTag::Rec709,
        ColorSpaceTag::Lab,
        ColorSpaceTag::Custom,
    ])
}
```

### 属性 1：图像创建 Roundtrip

**不变量**：使用任意有效参数创建的 ImageF32，读取属性时返回匹配的值。

```rust
proptest! {
    #[test]
    fn image_f32_creation_round_trip(
        w in small_dim(),
        h in small_dim(),
        ch in channel_count(),
        cs in color_space(),
    ) {
        let img = ImageF32::new(w, h, ch, cs).unwrap();
        prop_assert_eq!(img.width(), w);
        prop_assert_eq!(img.height(), h);
        prop_assert_eq!(img.channels(), ch);
        prop_assert_eq!(img.color_space(), cs);
        prop_assert_eq!(img.stride_bytes() as usize % 64, 0);
    }
}
```

### 属性 2：零尺寸拒绝

**不变量**：任何包含 0 维度的图像创建必须失败。

```rust
proptest! {
    #[test]
    fn image_f32_zero_dim_rejected(
        w in 0u32..10,
        h in small_dim(),
        ch in channel_count(),
    ) {
        prop_assume!(w == 0);  // 确保 w 为 0
        prop_assert!(ImageF32::new(w, h, ch, ColorSpaceTag::Srgb).is_err());
        prop_assert!(ImageF32::new(h, w, ch, ColorSpaceTag::Srgb).is_err());
    }
}
```

### 属性 3：无效通道数拒绝

**不变量**：只有 1、3、4 通道是有效的，其他所有值必须被拒绝。

```rust
proptest! {
    #[test]
    fn image_f32_invalid_channels_rejected(ch in 0u8..=10) {
        prop_assume!(!matches!(ch, 1 | 3 | 4));
        prop_assert!(ImageF32::new(10, 10, ch, ColorSpaceTag::Srgb).is_err());
    }
}
```

### 属性 4：色彩空间字符串 Roundtrip

**不变量**：`ColorSpaceTag::as_str()` → `str::parse()` 必须返回原始值。

```rust
proptest! {
    #[test]
    fn color_space_str_round_trip(cs in color_space()) {
        let s = cs.as_str();
        let parsed = s.parse::<ColorSpaceTag>().unwrap();
        prop_assert_eq!(parsed, cs);
    }
}
```

### 属性 5-6：ICC Profile Roundtrip

**不变量**：任意 ICC Profile blob 序列化后必须与原始内容一致；空的 ICC Profile 序列化必须失败。

```rust
proptest! {
    #[test]
    fn icc_profile_round_trip(
        cs in color_space(),
        size in 16usize..512,
    ) {
        let bytes: Vec<u8> = (0..size).map(|i| (i % 256) as u8).collect();
        let profile = IccProfile::from_bytes(cs, bytes.clone());
        let serialized = profile.serialize().unwrap();
        prop_assert_eq!(serialized, bytes);
    }

    #[test]
    fn icc_empty_fails_serialize() {
        let profile = IccProfile::empty();
        prop_assert!(profile.serialize().is_err());
    }
}
```

### 属性 7-8：COW 克隆语义

**不变量**：写时复制（Copy-on-Write）克隆必须保留像素数据。当只有单一所有者时，克隆返回相同 image_id（零拷贝优化）；当有多个所有者时，克隆返回新的 image_id（深拷贝）。

```rust
proptest! {
    #[test]
    fn cow_clone_for_write_preserves_data(
        w in small_dim(), h in small_dim(), ch in channel_count(),
    ) {
        let img: SharedImage = Arc::new(
            ImageF32::new(w, h, ch, ColorSpaceTag::Srgb).unwrap()
        );
        let cloned = cow_clone_for_write(&img).unwrap();
        prop_assert_eq!(cloned.width(), w);
        prop_assert_eq!(cloned.height(), h);
        prop_assert_eq!(cloned.channels(), ch);
    }

    #[test]
    fn cow_clone_single_owner_preserves_id(
        w in small_dim(), h in small_dim(), ch in channel_count(),
    ) {
        let img: SharedImage = Arc::new(
            ImageF32::new(w, h, ch, ColorSpaceTag::Srgb).unwrap()
        );
        let cloned = cow_clone_for_write(&img).unwrap();
        // 单一所有者 → 零拷贝，image_id 不变
        prop_assert_eq!(cloned.image_id(), img.image_id());
    }

    #[test]
    fn cow_clone_multi_owner_clones(
        w in small_dim(), h in small_dim(), ch in channel_count(),
    ) {
        let img: SharedImage = Arc::new(
            ImageF32::new(w, h, ch, ColorSpaceTag::Srgb).unwrap()
        );
        let _s2 = Arc::clone(&img); // 增加引用计数
        let cloned = cow_clone_for_write(&img).unwrap();
        // 多所有者 → 深拷贝，image_id 必须不同
        prop_assert_ne!(cloned.image_id(), img.image_id());
    }
}
```

## imgcore-dag 属性测试

### 属性 1：NodeId 唯一性

**不变量**：向图中添加 N 个节点，所有 NodeId 必须唯一。

```rust
proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    #[test]
    fn node_id_uniqueness(n in 1usize..50) {
        let mut g = Graph::new();
        let img = Arc::new(ImageF32::new(4, 4, 4, ColorSpaceTag::Srgb).unwrap());
        let mut ids: Vec<NodeId> = Vec::new();
        for i in 0..n {
            ids.push(g.add_node(Box::new(MemoryInput::new(
                format!("n{i}"), Arc::clone(&img),
            ))));
        }
        let mut raw: Vec<u64> = ids.iter().map(|id| id.0).collect();
        raw.sort();
        raw.dedup();
        prop_assert_eq!(raw.len(), ids.len(), "NodeId 必须唯一");
    }
}
```

### 属性 2：线性链求值

**不变量**：任意长度的线性节点链（A → B → C → ...）必须能成功求值。

```rust
proptest! {
    #[test]
    fn linear_chain_evaluates(len in 1usize..10) {
        let mut g = Graph::new();
        let img = Arc::new(ImageF32::new(8, 8, 4, ColorSpaceTag::Srgb).unwrap());
        let mut prev = g.add_node(Box::new(MemoryInput::new("in", img)));
        for _ in 0..len {
            let next = g.add_node(Box::new(Exposure::new("e")));
            g.connect(prev, 0, next, 0).unwrap();
            prev = next;
        }
        prop_assert!(
            imgcore_dag::executor::evaluate_graph(&mut g).is_ok(),
            "len={} 的线性链必须能求值", len
        );
    }
}
```

## imgcore-schema 属性测试

### WidgetKind Roundtrip

**不变量**：所有 13 种 WidgetKind 变体的 JSON 序列化/反序列化必须保持值不变。

```rust
use proptest::prelude::*;
use imgcore_schema::widgets::WidgetKind;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn widget_kind_roundtrip(kind in prop_oneof![
        Just(WidgetKind::Slider),
        Just(WidgetKind::Number),
        Just(WidgetKind::Enum),
        Just(WidgetKind::Bool),
        Just(WidgetKind::Color),
        Just(WidgetKind::Point),
        Just(WidgetKind::Size),
        Just(WidgetKind::Path),
        Just(WidgetKind::Curve),
        Just(WidgetKind::MaskHls),
        Just(WidgetKind::Lensfun),
        Just(WidgetKind::Rectangle),
        Just(WidgetKind::Brush),
    ]) {
        let json = serde_json::to_string(&kind).unwrap();
        let back: WidgetKind = serde_json::from_str(&json).unwrap();
        assert_eq!(kind, back);
    }
}
```

13 种 WidgetKind 涵盖了 imgcore 参数面板中的所有控件类型。这个属性测试验证了所有类型的 JSON 序列化/反序列化一致性——这是前后端通信的基础保证。如果任意一种 WidgetKind 的 Serde 实现存在偏差，会导致前端无法正确解析后端的参数 Schema。

## imgcore-ops-builtin 属性测试

内置算子（Exposure、ToneCurve、Levels 等）的属性测试验证算子参数边界的不变量：

- Exposure 算子的 EV 值必须在 [-10, +10] 范围内，越界时不会导致 panic
- ToneCurve 算子的控制点必须在 [0, 1] 范围内且单调递增
- Levels 算子的黑点/白点满足白点 > 黑点

## Shrinking 机制

proptest 最强大的功能之一是 **shrinking（收缩）**——当测试失败时，proptest 会自动尝试简化输入，找到最小的复现用例。

```mermaid
flowchart TB
    FAIL["测试失败<br/>输入: width=1920<br/>height=0, ch=5"] --> SHRINK1["尝试收缩 width=1000"]
    SHRINK1 --> STILL_FAIL["仍然失败"]
    STILL_FAIL --> SHRINK2["尝试收缩 width=100"]
    SHRINK2 --> STILL_FAIL2["仍然失败"]
    STILL_FAIL2 --> SHRINK3["尝试收缩 width=1"]
    SHRINK3 --> STILL_FAIL3["仍然失败"]
    STILL_FAIL3 --> MINIMAL["最小失败输入<br/>width=1, height=0, ch=3"]
```

### 示例：shriking 输出

```
Test failed: assertion failed: stride_bytes() % 64 == 0
minimal input: w = 1, h = 0, ch = 3, cs = Srgb
	After 3 shrinks: tried w = 0, h = 1024, ch = 1
	After 2 shrinks: tried w = 1, h = 20, ch = 3
	After 1 shrink:  tried w = 1, h = 1, ch = 3
	seed: 0x12345678
```

Shrinking 将调试时间从"猜测哪个输入出错了"缩短为"直接修复最小复现用例的问题"。

## 属性测试配置

```rust
// 全局配置（在 proptest! 宏顶部）
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 100,          // 每轮测试生成 100 组输入（默认 256）
        max_shrink_iters: 500, // 最多收缩 500 次
        timeout: 30000,      // 单测试超时 30 秒
        failure_persistence: None, // CI 中不持久化失败记录
        .. ProptestConfig::default()
    })]
    // ...
}
```

| 参数 | 默认值 | imgcore 配置 | 说明 |
|------|--------|-------------|------|
| `cases` | 256 | 50-100 | 降低数量以缩短 CI 时间 |
| `max_shrink_iters` | 上限 | 500 | 足够找到最小复现用例 |
| `timeout` | 无 | 30000ms | 防止无限循环 |

## CI 集成

在 CI 中，属性测试作为 `cargo test` 的一部分运行，无需额外配置。属性测试失败会以标准的测试失败报告形式呈现，proptest 会自动打印 seed 和 shrunk 输入。

```yaml
# .github/workflows/ci.yml 中的测试步骤
- name: Run tests (including proptest)
  run: cargo test
  env:
    PROPTEST_CASES: 50  # CI 中使用更少的用例加快速度
```

开发者可以通过环境变量控制属性测试的用例数量：

```bash
# 本地调试：快速迭代（10 个用例）
PROPTEST_CASES=10 cargo test proptest

# CI：标准覆盖（50 个用例）
PROPTEST_CASES=50 cargo test proptest

# 深度验证：全面覆盖（1000 个用例）
PROPTEST_CASES=1000 cargo test proptest
```

## 属性测试最佳实践

1. **从简单的不变量开始**：先验证"所有有效输入都不 panic"，再验证更具体的属性
2. **使用 `prop_assert!` 而非 `assert!`**：`prop_assert!` 能提供更好的收缩信息
3. **`prop_assume!` 过滤无效输入**：跳过不符合前提条件的输入组合
4. **策略可组合**：从小策略组合成大策略，如 `small_dim().prop_map(...)`
5. **不要生成海量数据**：图像尺寸选择 1..1920 而不是 0..u32::MAX
6. **记录 seed**：CI 中失败的 seed 可以用于本地精确复现

---

*"降级即错误"是 imgcore 测试的硬性原则。任何静默降级都被视为严重缺陷。*
