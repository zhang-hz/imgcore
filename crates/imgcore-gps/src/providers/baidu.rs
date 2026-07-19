use async_trait::async_trait;

use crate::geocode::{Address, Coordinates, GeocodeProvider};
use crate::{GpsError, GpsResult};

/// 百度地图地理编码服务。
pub struct BaiduProvider {
    api_key: String,
}

impl BaiduProvider {
    /// 使用 API Key 创建服务。
    pub fn new(api_key: String) -> Self {
        Self { api_key }
    }
}

#[async_trait]
impl GeocodeProvider for BaiduProvider {
    fn name(&self) -> &'static str {
        "baidu"
    }

    async fn reverse_geocode(&self, lat: f64, lon: f64) -> GpsResult<Address> {
        crate::validate_lat_lon(lat, lon)?;
        let url = format!(
            "https://api.map.baidu.com/reverse_geocoding/v3/?ak={}&output=json&coordtype=wgs84ll&location={},{}",
            self.api_key, lat, lon
        );
        let resp = reqwest::get(&url)
            .await
            .map_err(|e| GpsError::Network { reason: e.to_string() })?;
        let json: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| GpsError::Network { reason: e.to_string() })?;

        if json.get("status").and_then(|v| v.as_i64()) == Some(0) {
            let result = json.get("result").ok_or(GpsError::MissingField {
                name: "result".into(),
            })?;
            let address = result
                .get("formatted_address")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            Ok(Address {
                country: "".into(),
                province: "".into(),
                city: "".into(),
                street: address.into(),
            })
        } else {
            Err(GpsError::Auth)
        }
    }

    async fn geocode(&self, address: &str) -> GpsResult<Coordinates> {
        let url = format!(
            "https://api.map.baidu.com/geocoding/v3/?ak={}&output=json&address={}",
            self.api_key,
            urlencoding::encode(address)
        );
        let resp = reqwest::get(&url)
            .await
            .map_err(|e| GpsError::Network { reason: e.to_string() })?;
        let json: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| GpsError::Network { reason: e.to_string() })?;

        if json.get("status").and_then(|v| v.as_i64()) == Some(0) {
            let loc = json["result"]["location"].clone();
            let lng = loc["lng"].as_f64().unwrap_or(0.0);
            let lat = loc["lat"].as_f64().unwrap_or(0.0);
            Ok(Coordinates { lat, lon: lng })
        } else {
            Err(GpsError::Auth)
        }
    }
}
