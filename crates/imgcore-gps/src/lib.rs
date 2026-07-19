#![warn(missing_docs)]
//! imgcore-gps:GPS 坐标解析 + 地理编码(高德/百度/Google)。

pub mod coord;
pub mod errors;
pub mod geocode;
pub mod providers;

pub use coord::{decimal_to_dms, dms_to_decimal, validate_lat_lon};
pub use errors::{GpsError, GpsResult};
pub use geocode::{Address, Coordinates, GeocodeProvider};
