# imgcore

专业摄影师图像处理平台。对标 Darktable / RAW Therapee。

SP1 spec: `docs/superpowers/specs/2026-07-19-imgcore-sp1-design.md`

## 构建

    cargo build
    cargo test

## 跨平台

vcpkg + cargo-vcpkg。`vcpkg.json` 控制 C 依赖。
