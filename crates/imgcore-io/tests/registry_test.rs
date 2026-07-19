use imgcore_io::readers::standard::StdImageReader;
use imgcore_io::writers::standard::StdImageWriter;
use imgcore_io::{CodecRegistry, IoError};
use std::path::Path;

#[tokio::test]
async fn test_registry_roundtrip() {
    let mut reg = CodecRegistry::new();
    reg.register_reader(Box::new(StdImageReader));
    reg.register_writer(Box::new(StdImageWriter));
    assert_eq!(reg.formats(), vec!["standard"]);

    let path = Path::new("tests/fixtures/sample.jpg");
    if !path.exists() {
        return;
    }
    let (img, _) = reg.read(path).await.unwrap();
    assert!(img.width() > 0);

    let tmp = std::env::temp_dir().join("reg_test.png");
    reg.write(&tmp, &img, &imgcore_meta::MetaDataBag::new())
        .await
        .unwrap();
    let (img2, _) = reg.read(&tmp).await.unwrap();
    assert_eq!(img.width(), img2.width());
    std::fs::remove_file(&tmp).ok();
}

#[tokio::test]
async fn test_registry_unsupported_format() {
    let reg = CodecRegistry::new();
    let r = reg.read(Path::new("test.xyz")).await;
    assert!(matches!(
        r,
        Err(IoError::Unsupported { .. }) | Err(IoError::NotFound { .. })
    ));
}
