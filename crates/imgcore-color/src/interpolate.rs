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

/// Tetrahedral interpolation (6 tetrahedra, higher quality than tri-linear).
pub fn tetrahedral(lut: &Lut3D, r: f32, g: f32, b: f32) -> [f32; 3] {
    let size = (lut.size - 1) as f32;
    let ir = (r * size).clamp(0.0, size) as usize;
    let ig = (g * size).clamp(0.0, size) as usize;
    let ib = (b * size).clamp(0.0, size) as usize;
    let fr = (r * size - ir as f32).clamp(0.0, 1.0);
    let fg = (g * size - ig as f32).clamp(0.0, 1.0);
    let fb = (b * size - ib as f32).clamp(0.0, 1.0);
    let sz = lut.size as usize;
    let idx = |ir: usize, ig: usize, ib: usize| -> usize {
        (ir.min(sz - 1) * sz + ig.min(sz - 1)) * sz + ib.min(sz - 1)
    };
    let c000 = lut.data[idx(ir, ig, ib)];
    let c111 = lut.data[idx(ir + 1, ig + 1, ib + 1)];
    let c100 = lut.data[idx(ir + 1, ig, ib)];
    let c010 = lut.data[idx(ir, ig + 1, ib)];
    let c001 = lut.data[idx(ir, ig, ib + 1)];
    let c110 = lut.data[idx(ir + 1, ig + 1, ib)];
    let c101 = lut.data[idx(ir + 1, ig, ib + 1)];
    let c011 = lut.data[idx(ir, ig + 1, ib + 1)];

    // Tetrahedral interpolation - divide cube into 6 tetrahedra
    let (p0, p1, p2, p3) = if fr >= fg && fg >= fb {
        (c000, c100, c110, c111)
    } else if fr >= fb && fb >= fg {
        (c000, c100, c101, c111)
    } else if fg >= fr && fr >= fb {
        (c000, c010, c110, c111)
    } else if fg >= fb && fb >= fr {
        (c000, c010, c011, c111)
    } else if fb >= fr && fr >= fg {
        (c000, c001, c101, c111)
    } else {
        (c000, c001, c011, c111)
    };

    let w0 = 1.0 - fr.max(fg.max(fb));
    let w1 = fr.max(fg.max(fb)) - fr.min(fg.min(fb));
    let w2 = fr.min(fg.min(fb));
    let w3 = (fr + fg + fb) - fr.max(fg.max(fb)) - fr.min(fg.min(fb));
    let (w1_val, w2_val, _w3_val) = (w1.abs(), w2.abs(), w3.abs());

    [
        p0[0] * w0 + p1[0] * w1_val + p2[0] * w2_val + p3[0] * w3,
        p0[1] * w0 + p1[1] * w1_val + p2[1] * w2_val + p3[1] * w3,
        p0[2] * w0 + p1[2] * w1_val + p2[2] * w2_val + p3[2] * w3,
    ]
}
