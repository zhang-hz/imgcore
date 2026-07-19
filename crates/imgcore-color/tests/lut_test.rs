use imgcore_color::{tri_linear, CubeLut, Lut3D};

#[test]
fn test_identity_lut() {
    let mut data = Vec::new();
    let size = 17u32;
    for r in 0..size {
        for g in 0..size {
            for b in 0..size {
                data.push([
                    r as f32 / (size - 1) as f32,
                    g as f32 / (size - 1) as f32,
                    b as f32 / (size - 1) as f32,
                ]);
            }
        }
    }
    let lut = Lut3D {
        title: "identity".into(),
        size,
        domain_min: [0.0; 3],
        domain_max: [1.0; 3],
        data,
    };
    let result = tri_linear(&lut, 0.5, 0.5, 0.5);
    assert!((result[0] - 0.5).abs() < 0.01);
    assert!((result[1] - 0.5).abs() < 0.01);
    assert!((result[2] - 0.5).abs() < 0.01);
}

#[test]
fn test_cube_parse() {
    let cube = r#"TITLE "Test LUT"
LUT_3D_SIZE 2
0.0 0.0 0.0
1.0 0.0 0.0
0.0 1.0 0.0
0.0 0.0 1.0
1.0 1.0 0.0
1.0 0.0 1.0
0.0 1.0 1.0
1.0 1.0 1.0
"#;
    let lut = CubeLut::parse(cube).unwrap();
    assert_eq!(lut.size, 2);
    assert_eq!(lut.data.len(), 8);
}
