export const E2E_VERSION = {
  major: 0, minor: 2, patch: 0,
  compatibleApp: '>=0.1.0 <0.3.0',
  zipName: 'imgcore-0.1.0-linux-x64.zip',  // 实际版本由 Cargo.toml 读取（global-setup 动态解析，此处为 fallback）
};
