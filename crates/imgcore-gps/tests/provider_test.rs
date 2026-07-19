use imgcore_gps::GeocodeProvider;

/// 地理编码服务提供商创建与基本功能验证。

#[test]
fn test_gaode_provider_creation() {
    let provider =
        imgcore_gps::providers::gaode::GaodeProvider::new("test_key".into());
    assert_eq!(provider.name(), "gaode");
}

#[test]
fn test_baidu_provider_creation() {
    let provider =
        imgcore_gps::providers::baidu::BaiduProvider::new("test_key".into());
    assert_eq!(provider.name(), "baidu");
}

#[test]
fn test_google_provider_creation() {
    let provider =
        imgcore_gps::providers::google::GoogleProvider::new("test_key".into());
    assert_eq!(provider.name(), "google");
}
