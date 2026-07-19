use async_trait::async_trait;

use crate::geocode::{Address, Coordinates, GeocodeProvider};
use crate::{GpsError, GpsResult};

/// 高德地图地理编码服务。
pub struct GaodeProvider {
    api_key: String,
}

impl GaodeProvider {
    /// 使用 API Key 创建服务。
    pub fn new(api_key: String) -> Self {
        Self { api_key }
    }
}

#[async_trait]
impl GeocodeProvider for GaodeProvider {
    fn name(&self) -> &'static str {
        "gaode"
    }

    async fn reverse_geocode(&self, lat: f64, lon: f64) -> GpsResult<Address> {
        let url = format!(
            "https://restapi.amap.com/v3/geocode/regeo?location={},{}&key={}&output=json",
            lon, lat, self.api_key
        );
        let resp = reqwest::get(&url)
            .await
            .map_err(|e| GpsError::Network { reason: e.to_string() })?;
        let json: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| GpsError::Network { reason: e.to_string() })?;

        if let Some(regeo) = json.get("regeocode") {
            let addr = regeo
                .get("formatted_address")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            Ok(Address {
                country: regeo
                    .get("addressComponent")
                    .and_then(|c| c.get("country"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .into(),
                province: regeo
                    .get("addressComponent")
                    .and_then(|c| c.get("province"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .into(),
                city: regeo
                    .get("addressComponent")
                    .and_then(|c| c.get("city"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .into(),
                street: addr.into(),
            })
        } else {
            Err(GpsError::MissingField {
                name: "regeocode".into(),
            })
        }
    }

    async fn geocode(&self, address: &str) -> GpsResult<Coordinates> {
        let params = &[
            ("address", address),
            ("key", &self.api_key),
            ("output", "json"),
        ];
        let url = reqwest::Url::parse_with_params(
            "https://restapi.amap.com/v3/geocode/geo",
            params,
        )
        .map_err(|e| GpsError::Network { reason: e.to_string() })?;

        let resp = reqwest::get(url)
            .await
            .map_err(|e| GpsError::Network { reason: e.to_string() })?;
        let json: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| GpsError::Network { reason: e.to_string() })?;

        if let Some(geocodes) = json.get("geocodes").and_then(|v| v.as_array()) {
            if let Some(first) = geocodes.first() {
                if let Some(location) = first.get("location").and_then(|v| v.as_str()) {
                    let parts: Vec<&str> = location.split(',').collect();
                    if parts.len() == 2 {
                        let lon: f64 = parts[0].parse().map_err(|_| {
                            GpsError::InvalidCoord {
                                value: format!("invalid location: {}", location),
                            }
                        })?;
                        let lat: f64 = parts[1].parse().map_err(|_| {
                            GpsError::InvalidCoord {
                                value: format!("invalid location: {}", location),
                            }
                        })?;
                        return Ok(Coordinates { lat, lon });
                    }
                }
            }
        }
        Err(GpsError::MissingField {
            name: "location".into(),
        })
    }
}
