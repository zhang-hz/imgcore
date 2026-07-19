use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::GpsResult;

/// 地理编码结果地址。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Address {
    pub country: String,
    pub province: String,
    pub city: String,
    pub street: String,
}

/// 地理坐标（十进制度数）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Coordinates {
    pub lat: f64,
    pub lon: f64,
}

/// 地理编码器抽象 trait。
#[async_trait]
pub trait GeocodeProvider: Send + Sync {
    /// 服务商名称（如 "gaode"、"baidu"、"google"）。
    fn name(&self) -> &'static str;

    /// 反向地理编码：经纬度 → 地址。
    async fn reverse_geocode(&self, lat: f64, lon: f64) -> GpsResult<Address>;

    /// 正向地理编码：地址 → 坐标。
    async fn geocode(&self, address: &str) -> GpsResult<Coordinates>;
}
