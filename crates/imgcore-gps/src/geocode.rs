use serde::{Deserialize, Serialize};
use crate::GpsResult;
use async_trait::async_trait;

/// 地理编码结果地址。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Address {
    pub country: String,
    pub province: String,
    pub city: String,
    pub street: String,
}

/// 地理编码器抽象 trait。
#[async_trait]
pub trait GeocodeProvider: Send + Sync {
    fn name(&self) -> &str;
    async fn reverse_geocode(&self, lat: f64, lon: f64) -> GpsResult<Address>;
}
