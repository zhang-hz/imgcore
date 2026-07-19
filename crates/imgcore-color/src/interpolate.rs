#![allow(clippy::all)]
use crate::lut::Lut3D;

/// Tri-linear interpolation (8 nearest neighbors).
pub fn tri_linear(lut: &Lut3D, r: f32, g: f32, b: f32) -> [f32; 3] {
    let s = (lut.size - 1) as f32;
    let ri = (r * s).clamp(0.0, s) as usize;
    let gi = (g * s).clamp(0.0, s) as usize;
    let bi = (b * s).clamp(0.0, s) as usize;
    let rf = (r * s - ri as f32).clamp(0.0, 1.0);
    let gf = (g * s - gi as f32).clamp(0.0, 1.0);
    let bf = (b * s - bi as f32).clamp(0.0, 1.0);
    let size = lut.size as usize;
    let idx = |ir: usize, ig: usize, ib: usize| -> usize {
        let ir = ir.min(size - 1);
        let ig = ig.min(size - 1);
        let ib = ib.min(size - 1);
        (ir * size + ig) * size + ib
    };
    let lerp = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] {
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ]
    };
    let c000 = lut.data[idx(ri, gi, bi)];
    let c100 = lut.data[idx(ri + 1, gi, bi)];
    let c010 = lut.data[idx(ri, gi + 1, bi)];
    let c001 = lut.data[idx(ri, gi, bi + 1)];
    let c110 = lut.data[idx(ri + 1, gi + 1, bi)];
    let c101 = lut.data[idx(ri + 1, gi, bi + 1)];
    let c011 = lut.data[idx(ri, gi + 1, bi + 1)];
    let c111 = lut.data[idx(ri + 1, gi + 1, bi + 1)];
    let c00 = lerp(c000, c100, rf);
    let c01 = lerp(c001, c101, rf);
    let c10 = lerp(c010, c110, rf);
    let c11 = lerp(c011, c111, rf);
    let c0 = lerp(c00, c10, gf);
    let c1 = lerp(c01, c11, gf);
    lerp(c0, c1, bf)
}
