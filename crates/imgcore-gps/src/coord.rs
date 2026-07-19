#![allow(clippy::all)]
use crate::{GpsError, GpsResult};

/// 将 GPS 度分秒(DMS)转换为十进制度数(DEC)。
///
/// 输入: degrees(f64), minutes(f64), seconds(f64), direction(&str: N/S/E/W)
/// 输出: 十进制度数(±)
pub fn dms_to_decimal(dd: f64, mm: f64, ss: f64, direction: &str) -> GpsResult<f64> {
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
    let mut dec = dd.abs() + mm / 60.0 + ss / 3600.0;
    match direction.to_uppercase().as_str() {
        "N" | "E" => {} // positive
        "S" | "W" => {
            dec = -dec;
        }
        _ => {
            return Err(GpsError::InvalidCoord {
                value: format!("invalid direction: {direction}"),
            })
        }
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

    #[test]
    fn test_decimal_to_dms_roundtrip() {
        let inputs = [48.85806, -33.85833, 2.28333, -73.96667, 0.0, 90.0, -90.0];
        for &dec in inputs.iter() {
            let (dd, mm, ss) = decimal_to_dms(dec);
            let r = dms_to_decimal(dd as f64, mm, ss, if dec >= 0.0 { "N" } else { "S" }).unwrap();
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
