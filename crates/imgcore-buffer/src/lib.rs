#![doc = "imgcore-buffer:图像数据结构(Interleaved RGBA f32 + Arc Copy-on-Write + ICC + 元数据)"]

pub fn placeholder() -> &'static str {
    "imgcore-buffer"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_smoke() {
        assert_eq!(placeholder(), "imgcore-buffer");
    }
}
