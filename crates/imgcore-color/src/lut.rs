#![allow(clippy::all)]
use crate::{ColorError, ColorResult};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lut3D {
    pub title: String,
    pub size: u32,
    pub domain_min: [f32; 3],
    pub domain_max: [f32; 3],
    pub data: Vec<[f32; 3]>,
}

pub struct CubeLut;

impl CubeLut {
    /// Parse an Iridas .cube v1/v2 file.
    pub fn parse(data: &str) -> ColorResult<Lut3D> {
        let mut title = String::new();
        let mut size = 0u32;
        let mut entries = Vec::new();
        let mut domain_min = [0.0f32; 3];
        let mut domain_max = [1.0f32; 3];

        for line in data.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some(s) = trimmed.strip_prefix("TITLE ") {
                title = s.trim_matches('"').to_string();
            } else if let Some(s) = trimmed.strip_prefix("LUT_3D_SIZE ") {
                size = s.trim().parse::<u32>().map_err(|_| ColorError::LutParse {
                    reason: "invalid LUT_3D_SIZE".into(),
                })?;
                if size > 256 {
                    return Err(ColorError::LutDimensionExceeded {
                        size: size as usize,
                    });
                }
            } else if trimmed.starts_with("DOMAIN_MIN ") {
                let vals: Vec<f32> = trimmed
                    .trim_start_matches("DOMAIN_MIN ")
                    .split_whitespace()
                    .filter_map(|s| s.parse().ok())
                    .collect();
                if vals.len() >= 3 {
                    domain_min = [vals[0], vals[1], vals[2]];
                }
            } else if trimmed.starts_with("DOMAIN_MAX ") {
                let vals: Vec<f32> = trimmed
                    .trim_start_matches("DOMAIN_MAX ")
                    .split_whitespace()
                    .filter_map(|s| s.parse().ok())
                    .collect();
                if vals.len() >= 3 {
                    domain_max = [vals[0], vals[1], vals[2]];
                }
            } else {
                let vals: Vec<f32> = trimmed
                    .split_whitespace()
                    .filter_map(|s| s.parse::<f32>().ok())
                    .collect();
                if vals.len() >= 3 {
                    entries.push([
                        vals[0].clamp(0.0, 1.0),
                        vals[1].clamp(0.0, 1.0),
                        vals[2].clamp(0.0, 1.0),
                    ]);
                }
            }
        }

        if size == 0 {
            return Err(ColorError::LutParse {
                reason: "no LUT_3D_SIZE found".into(),
            });
        }
        let expected = (size * size * size) as usize;
        if entries.len() != expected {
            return Err(ColorError::LutParse {
                reason: format!("expected {expected} entries, got {}", entries.len()),
            });
        }

        Ok(Lut3D {
            title,
            size,
            domain_min,
            domain_max,
            data: entries,
        })
    }
}
