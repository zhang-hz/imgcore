use crate::BoxedImageOp;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 算子描述，包含算子的标识、展示名称、分类和参数 Schema。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OpDescriptor {
    /// 算子唯一标识符。
    pub id: String,
    /// 算子展示名称（用于 UI 展示）。
    pub display_name: String,
    /// 算子分类。
    pub category: OpCategory,
    /// 算子参数的 JSON Schema。
    pub schema_json: serde_json::Value,
}

/// 算子分类枚举。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpCategory {
    /// 输入算子（加载图像）。
    Input,
    /// 输出算子（保存图像）。
    Output,
    /// 滤镜类算子（模糊、锐化等）。
    Filter,
    /// 变换类算子（缩放、旋转等）。
    Transform,
    /// 几何类算子（裁剪、翻转等）。
    Geometry,
    /// 色彩类算子（亮度、对比度、色彩空间转换等）。
    Color,
    /// 元数据类算子（读取/写入 EXIF 等）。
    Metadata,
}

/// 算子注册表，集中管理所有已注册的算子。
///
/// 通过 `BTreeMap` 按算子 ID 存储，支持注册、查询和列出所有算子。
#[derive(Default)]
pub struct OpRegistry {
    by_id: BTreeMap<String, (BoxedImageOp, OpDescriptor)>,
}

impl OpRegistry {
    /// 创建新的空算子注册表。
    pub fn new() -> Self {
        Self::default()
    }
    /// 注册算子到注册表中。
    ///
    /// # 参数
    /// * `op` — 算子实例。
    /// * `desc` — 算子描述信息。
    ///
    /// 如果已存在相同 ID 的算子，则覆盖。
    pub fn register(&mut self, op: BoxedImageOp, desc: OpDescriptor) {
        self.by_id.insert(desc.id.clone(), (op, desc));
    }
    /// 根据 ID 获取算子实例。
    ///
    /// # 参数
    /// * `id` — 算子唯一标识符。
    ///
    /// # 返回值
    /// 返回算子实例的引用，若未找到则返回 `None`。
    pub fn get(&self, id: &str) -> Option<&BoxedImageOp> {
        self.by_id.get(id).map(|(op, _)| op)
    }
    /// 列出注册表中所有算子的描述信息。
    pub fn list(&self) -> Vec<OpDescriptor> {
        self.by_id.values().map(|(_, d)| d.clone()).collect()
    }
}
