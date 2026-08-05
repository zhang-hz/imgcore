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

    // F21 修复：四面体重心坐标必须满足凸组合（权重和=1）。
    // 旧公式 (1-max, max-min, min, mid) 权重和为 1+mid，且把 mid 误配给
    // 顶点 p3（权重 min 应为 p3）。正确权重：
    //   w0 = 1 - max     （p0 = c000 一侧的残差）
    //   w1 = max - mid   （沿 p0→p1 方向的移动量）
    //   w2 = mid - min   （沿 p1→p2 方向的移动量）
    //   w3 = min         （p3 = c111 一侧的移动量）
    // 顶点顺序按四面体切分（p1 含最大分量、p2 含次大、p3 含最小），
    // 与上述权重一一对应，见 audit F21 反例：LUT size=2, fr=0.5, fg=0.25, fb=0
    // 应输出 (0.5, 0.25, 0)，旧公式输出 (0.5, 0.25, 0.25)。
    let max = fr.max(fg.max(fb));
    let mid = (fr + fg + fb) - fr.max(fg.max(fb)) - fr.min(fg.min(fb));
    let min = fr.min(fg.min(fb));
    let w0 = 1.0 - max;
    let w1 = max - mid;
    let w2 = mid - min;
    let w3 = min;

    [
        p0[0] * w0 + p1[0] * w1 + p2[0] * w2 + p3[0] * w3,
        p0[1] * w0 + p1[1] * w1 + p2[1] * w2 + p3[1] * w3,
        p0[2] * w0 + p1[2] * w1 + p2[2] * w2 + p3[2] * w3,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 构造"恒等"LUT：size×size×size，顶点值为其格点坐标
    /// （data[(ir*size+ig)*size+ib] = (ir, ig, ib) 归一化到 0..1）。
    /// 此时四面体插值应精确还原输入分数坐标。
    fn identity_lut(size: usize) -> Lut3D {
        let mut data = vec![[0f32; 3]; size * size * size];
        let s = (size - 1) as f32;
        for ir in 0..size {
            for ig in 0..size {
                for ib in 0..size {
                    let i = (ir * size + ig) * size + ib;
                    data[i] = [ir as f32 / s, ig as f32 / s, ib as f32 / s];
                }
            }
        }
        Lut3D {
            title: String::new(),
            size: size as u32,
            domain_min: [0.0; 3],
            domain_max: [1.0; 3],
            data,
        }
    }

    fn assert_close(a: [f32; 3], b: [f32; 3], eps: f32, ctx: &str) {
        for c in 0..3 {
            assert!(
                (a[c] - b[c]).abs() <= eps,
                "{ctx}: channel {c}: got {:.6}, expected {:.6}",
                a[c],
                b[c]
            );
        }
    }

    /// F21 回归：审计给出的反例 —— LUT size=2, fr=0.5, fg=0.25, fb=0
    /// 正确输出 0.5（r 通道），旧权重公式输出错误。
    #[test]
    fn tetrahedral_identity_audit_counterexample() {
        let lut = identity_lut(2);
        let out = tetrahedral(&lut, 0.5, 0.25, 0.0);
        assert_close(out, [0.5, 0.25, 0.0], 1e-5, "audit counterexample");
    }

    /// 权重必须为凸组合：输出 = 顶点值按 (1-max, max-mid, mid-min, min) 加权。
    #[test]
    fn tetrahedral_identity_all_orderings() {
        let lut = identity_lut(4);
        // 覆盖 6 种分量排序（6 个四面体）+ 内部一点
        let cases: [(f32, f32, f32); 7] = [
            (0.6, 0.4, 0.2), // r >= g >= b
            (0.6, 0.2, 0.4), // r >= b >= g
            (0.4, 0.6, 0.2), // g >= r >= b
            (0.2, 0.6, 0.4), // g >= b >= r
            (0.4, 0.2, 0.6), // b >= r >= g
            (0.2, 0.4, 0.6), // b >= g >= r
            (0.33, 0.33, 0.34), // 三分量接近
        ];
        for (r, g, b) in cases {
            let out = tetrahedral(&lut, r, g, b);
            assert_close(out, [r, g, b], 1e-4, &format!("ordering ({r},{g},{b})"));
        }
    }

    /// 顶点处精确命中；边界分数（0 或 1）不越界。
    #[test]
    fn tetrahedral_vertex_and_boundary() {
        let lut = identity_lut(3);
        // 顶点
        assert_close(tetrahedral(&lut, 0.0, 0.0, 0.0), [0.0, 0.0, 0.0], 1e-6, "c000");
        assert_close(tetrahedral(&lut, 1.0, 1.0, 1.0), [1.0, 1.0, 1.0], 1e-6, "c111");
        assert_close(tetrahedral(&lut, 0.5, 0.0, 0.5), [0.5, 0.0, 0.5], 1e-6, "face");
        // 输入越界被 clamp
        assert_close(
            tetrahedral(&lut, 1.5, -0.5, 0.25),
            [1.0, 0.0, 0.25],
            1e-5,
            "clamped input",
        );
    }

    /// 权重和恒为 1：任意输入下输出不因权重溢出而偏离凸包。
    #[test]
    fn tetrahedral_weights_are_convex() {
        let lut = identity_lut(2);
        for i in 0..64 {
            let r = ((i % 4) as f32) / 3.0;
            let g = (((i / 4) % 4) as f32) / 3.0;
            let b = ((i / 16) as f32) / 3.0;
            let out = tetrahedral(&lut, r, g, b);
            for c in 0..3 {
                assert!(
                    (-0.001..=1.001).contains(&out[c]),
                    "out of convex hull at ({r},{g},{b}) ch {c}: {}",
                    out[c]
                );
            }
        }
    }

    /// 与三线性插值在内部点应一致（两者都精确插值线性函数）。
    #[test]
    fn tetrahedral_matches_trilinear_on_linear_lut() {
        let lut = identity_lut(5);
        for i in 0..125 {
            let r = ((i % 5) as f32) / 4.0;
            let g = (((i / 5) % 5) as f32) / 4.0;
            let b = ((i / 25) as f32) / 4.0;
            let t = tetrahedral(&lut, r, g, b);
            let l = tri_linear(&lut, r, g, b);
            assert_close(t, l, 1e-4, &format!("tri vs tetra at ({r},{g},{b})"));
        }
    }
}
