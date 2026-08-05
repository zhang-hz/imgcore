use crate::{GpsError, GpsResult};

/// 将 GPS 度分秒(DMS)转换为十进制度数(DEC)。
///
/// 输入: degrees(f64), minutes(f64), seconds(f64), direction(&str: N/S/E/W)
/// 输出: 十进制度数(±)
pub fn dms_to_decimal(dd: f64, mm: f64, ss: f64, direction: &str) -> GpsResult<f64> {
    // F21 修复：度数值域校验——纬度 [0,90]，经度 [0,180]；NaN/∞ 一律拒绝。
    // 旧代码只校验分/秒，dd 传 100.0（纬度）或 NaN 会被静默接受。
    let direction_upper = direction.to_uppercase();
    let max_deg = match direction_upper.as_str() {
        "N" | "S" => 90.0,
        "E" | "W" => 180.0,
        _ => {
            return Err(GpsError::InvalidCoord {
                value: format!("invalid direction: {direction}"),
            })
        }
    };
    if !dd.is_finite() {
        return Err(GpsError::InvalidDms {
            reason: "degrees must be finite".into(),
            value: dd,
        });
    }
    if !(0.0..=max_deg).contains(&dd) {
        return Err(GpsError::InvalidDms {
            reason: format!("degrees out of range for {direction_upper} (0..={max_deg})"),
            value: dd,
        });
    }
    if !(0.0..=59.0).contains(&mm) {
        return Err(GpsError::InvalidDms {
            reason: "minutes out of range".into(),
            value: mm,
        });
    }
    if !(0.0..60.0).contains(&ss) {
        return Err(GpsError::InvalidDms {
            reason: "seconds out of range".into(),
            value: ss,
        });
    }
    let mut dec = dd + mm / 60.0 + ss / 3600.0;
    match direction_upper.as_str() {
        "N" | "E" => {} // positive
        "S" | "W" => {
            dec = -dec;
        }
        _ => unreachable!("direction 已在上面校验"),
    }
    Ok(dec)
}

/// 将十进制度数(DEC)转换为度分秒(DMS)。
pub fn decimal_to_dms(dec: f64) -> (i32, f64, f64) {
    let d = dec.abs();
    let dd = d.trunc() as i32;
    let m = (d - d.trunc()) * 60.0;
    let mm = m.trunc();
    let ss = (m - m.trunc()) * 60.0;
    if dec < 0.0 {
        (-dd, mm, ss)
    } else {
        (dd, mm, ss)
    }
}

/// 验证经纬度范围。
pub fn validate_lat_lon(lat: f64, lon: f64) -> GpsResult<()> {
    if !(-90.0..=90.0).contains(&lat) {
        return Err(GpsError::InvalidCoord {
            value: format!("latitude {lat} not in [-90, 90]"),
        });
    }
    if !(-180.0..=180.0).contains(&lon) {
        return Err(GpsError::InvalidCoord {
            value: format!("longitude {lon} not in [-180, 180]"),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dms_to_decimal_north() {
        let dec = dms_to_decimal(48.0, 51.0, 29.0, "N").unwrap();
        assert!((dec - 48.85806).abs() < 0.001);
    }

    #[test]
    fn test_dms_to_decimal_south() {
        let dec = dms_to_decimal(33.0, 51.0, 30.0, "S").unwrap();
        assert!((dec - (-33.85833)).abs() < 0.001);
    }

    #[test]
    fn test_dms_to_decimal_east() {
        let dec = dms_to_decimal(2.0, 17.0, 0.0, "E").unwrap();
        assert!((dec - 2.28333).abs() < 0.001);
    }

    #[test]
    fn test_dms_to_decimal_west() {
        let dec = dms_to_decimal(73.0, 58.0, 0.0, "W").unwrap();
        assert!((dec - (-73.96667)).abs() < 0.001);
    }

    #[test]
    fn test_dms_minutes_out_of_range() {
        assert!(dms_to_decimal(10.0, 60.0, 0.0, "N").is_err());
    }

    #[test]
    fn test_dms_seconds_out_of_range() {
        assert!(dms_to_decimal(10.0, 0.0, 60.0, "N").is_err());
    }

    /// F21 回归：纬度度数超过 90 必须拒绝（旧代码静默接受）。
    #[test]
    fn test_dms_latitude_degrees_out_of_range() {
        assert!(dms_to_decimal(100.0, 0.0, 0.0, "N").is_err());
        assert!(dms_to_decimal(91.0, 0.0, 0.0, "S").is_err());
    }

    /// F21 回归：经度度数超过 180 必须拒绝。
    #[test]
    fn test_dms_longitude_degrees_out_of_range() {
        assert!(dms_to_decimal(181.0, 0.0, 0.0, "E").is_err());
        assert!(dms_to_decimal(200.0, 0.0, 0.0, "W").is_err());
    }

    /// F21 回归：边界值合法（纬度 90、经度 180）。
    #[test]
    fn test_dms_degree_boundaries_ok() {
        assert!((dms_to_decimal(90.0, 0.0, 0.0, "N").unwrap() - 90.0).abs() < 1e-9);
        assert!((dms_to_decimal(180.0, 0.0, 0.0, "E").unwrap() - 180.0).abs() < 1e-9);
    }

    /// F21 回归：NaN/∞ 度数必须拒绝（旧代码 NaN 透传）。
    #[test]
    fn test_dms_degrees_nan_rejected() {
        assert!(dms_to_decimal(f64::NAN, 0.0, 0.0, "N").is_err());
        assert!(dms_to_decimal(f64::INFINITY, 0.0, 0.0, "E").is_err());
        assert!(dms_to_decimal(f64::NEG_INFINITY, 0.0, 0.0, "W").is_err());
    }

    /// 负度数（非标准 DMS 表示）被拒绝，方向必须来自 direction 字段。
    #[test]
    fn test_dms_negative_degrees_rejected() {
        assert!(dms_to_decimal(-48.0, 51.0, 29.0, "S").is_err());
    }

    #[test]
    fn test_decimal_to_dms_roundtrip() {
        let inputs = [48.85806, -33.85833, 2.28333, -73.96667, 0.0, 90.0, -90.0];
        for &dec in inputs.iter() {
            let (dd, mm, ss) = decimal_to_dms(dec);
            // DMS 度数非负（方向由 N/S 表达）：decimal_to_dms 对负值返回负 dd，
            // 回喂 dms_to_decimal 前取绝对值（F21 度数校验新增要求）。
            let r = dms_to_decimal(
                dd.unsigned_abs() as f64,
                mm,
                ss,
                if dec >= 0.0 { "N" } else { "S" },
            )
            .unwrap();
            assert!(
                (r - dec).abs() < 0.001,
                "roundtrip failed for {dec}: got {r}"
            );
        }
    }

    #[test]
    fn test_validate_valid() {
        assert!(validate_lat_lon(39.9042, 116.4074).is_ok());
    }

    #[test]
    fn test_validate_invalid_lat() {
        assert!(validate_lat_lon(100.0, 0.0).is_err());
    }

    #[test]
    fn test_validate_invalid_lon() {
        assert!(validate_lat_lon(0.0, 200.0).is_err());
    }
}
