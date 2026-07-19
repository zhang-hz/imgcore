use async_trait::async_trait;

use crate::geocode::{Address, Coordinates, GeocodeProvider};
use crate::{GpsError, GpsResult};

/// Google Maps 地理编码服务。
pub struct GoogleProvider {
    api_key: String,
}

impl GoogleProvider {
    /// 使用 API Key 创建服务。
    pub fn new(api_key: String) -> Self {
        Self { api_key }
    }
}

#[async_trait]
impl GeocodeProvider for GoogleProvider {
    fn name(&self) -> &'static str {
        "google"
    }

    async fn reverse_geocode(&self, lat: f64, lon: f64) -> GpsResult<Address> {
        crate::validate_lat_lon(lat, lon)?;
        let url = format!(
            "https://maps.googleapis.com/maps/api/geocode/json?latlng={},{}&key={}",
            lat, lon, self.api_key
        );
        let resp = reqwest::get(&url)
            .await
            .map_err(|e| GpsError::Network { reason: e.to_string() })?;
        let json: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| GpsError::Network { reason: e.to_string() })?;

        if json.get("status").and_then(|v| v.as_str()) != Some("OK") {
            return Err(GpsError::Auth);
        }
        let results = json.get("results").and_then(|v| v.as_array()).ok_or(
            GpsError::MissingField {
                name: "results".into(),
            },
        )?;
        let first = results.first().ok_or(GpsError::MissingField {
            name: "first result".into(),
        })?;
        let addr = first
            .get("formatted_address")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        Ok(Address {
            country: "".into(),
            province: "".into(),
            city: "".into(),
            street: addr.into(),
        })
    }

    async fn geocode(&self, address: &str) -> GpsResult<Coordinates> {
        let url = format!(
            "https://maps.googleapis.com/maps/api/geocode/json?address={}&key={}",
            urlencoding::encode(address),
            self.api_key
        );
        let resp = reqwest::get(&url)
            .await
            .map_err(|e| GpsError::Network { reason: e.to_string() })?;
        let json: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| GpsError::Network { reason: e.to_string() })?;

        let loc = &json["results"][0]["geometry"]["location"];
        let lat = loc["lat"].as_f64().unwrap_or(0.0);
        let lng = loc["lng"].as_f64().unwrap_or(0.0);
        Ok(Coordinates { lat, lon: lng })
    }
}
