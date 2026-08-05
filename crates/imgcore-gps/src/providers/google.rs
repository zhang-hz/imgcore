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
        let resp = reqwest::get(&url).await.map_err(|e| GpsError::Network {
            reason: e.to_string(),
        })?;
        let json: serde_json::Value = resp.json().await.map_err(|e| GpsError::Network {
            reason: e.to_string(),
        })?;

        if json.get("status").and_then(|v| v.as_str()) != Some("OK") {
            return Err(GpsError::Auth);
        }
        let results =
            json.get("results")
                .and_then(|v| v.as_array())
                .ok_or(GpsError::MissingField {
                    name: "results".into(),
                })?;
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
        let resp = reqwest::get(&url).await.map_err(|e| GpsError::Network {
            reason: e.to_string(),
        })?;
        let json: serde_json::Value = resp.json().await.map_err(|e| GpsError::Network {
            reason: e.to_string(),
        })?;
        parse_geocode_response(&json)
    }
}

/// 解析 Google 正向地理编码响应。
///
/// F21 修复：必须检查 `status == "OK"` 才解析坐标——旧实现直接取
/// `results[0]`，API 失败（key 无效 / 配额耗尽 / 无匹配）时 results 为空，
/// lat/lng 回落 0.0，静默返回坐标 (0,0)。与 `reverse_geocode` 的
/// 状态检查保持一致。独立成纯函数便于无网络回归测试。
fn parse_geocode_response(json: &serde_json::Value) -> GpsResult<Coordinates> {
    let status = json
        .get("status")
        .and_then(|v| v.as_str())
        .ok_or(GpsError::MissingField {
            name: "status".into(),
        })?;
    if status != "OK" {
        return Err(GpsError::Auth);
    }
    let results =
        json.get("results")
            .and_then(|v| v.as_array())
            .ok_or(GpsError::MissingField {
                name: "results".into(),
            })?;
    let first = results.first().ok_or(GpsError::MissingField {
        name: "first result".into(),
    })?;
    let loc = &first["geometry"]["location"];
    let lat = loc["lat"].as_f64().ok_or(GpsError::MissingField {
        name: "geometry.location.lat".into(),
    })?;
    let lng = loc["lng"].as_f64().ok_or(GpsError::MissingField {
        name: "geometry.location.lng".into(),
    })?;
    Ok(Coordinates { lat, lon: lng })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok_json(lat: f64, lng: f64) -> serde_json::Value {
        serde_json::json!({
            "status": "OK",
            "results": [{ "geometry": { "location": { "lat": lat, "lng": lng } } }]
        })
    }

    #[test]
    fn geocode_ok_returns_coordinates() {
        let c = parse_geocode_response(&ok_json(39.9042, 116.4074)).unwrap();
        assert!((c.lat - 39.9042).abs() < 1e-9);
        assert!((c.lon - 116.4074).abs() < 1e-9);
    }

    /// F21 回归：status != "OK"（如 REQUEST_DENIED / ZERO_RESULTS）必须报错，
    /// 不得静默返回 (0,0)。
    #[test]
    fn geocode_non_ok_status_is_error() {
        for status in ["REQUEST_DENIED", "ZERO_RESULTS", "OVER_QUERY_LIMIT", "INVALID_REQUEST"] {
            let json = serde_json::json!({ "status": status, "results": [] });
            assert!(
                parse_geocode_response(&json).is_err(),
                "status={status} 应返回错误而非坐标 (0,0)"
            );
        }
    }

    /// status=OK 但 results 为空（异常但结构合法）→ 明确错误。
    #[test]
    fn geocode_ok_but_no_results_is_error() {
        let json = serde_json::json!({ "status": "OK", "results": [] });
        assert!(parse_geocode_response(&json).is_err());
    }

    /// 缺少 status 字段 → MissingField 错误。
    #[test]
    fn geocode_missing_status_is_error() {
        let json = serde_json::json!({ "results": [] });
        assert!(matches!(
            parse_geocode_response(&json),
            Err(GpsError::MissingField { .. })
        ));
    }

    /// 坐标字段缺失/非数值 → 明确错误而非回落 0.0。
    #[test]
    fn geocode_missing_coordinates_is_error() {
        let json = serde_json::json!({ "status": "OK", "results": [{ "geometry": { "location": {} } }] });
        assert!(parse_geocode_response(&json).is_err());
    }
}
