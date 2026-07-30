# 测试设计

imgcore 采用分层测试策略，从最底层的 Rust 单元测试到最上层的 GUI E2E 测试，每层提供不同粒度的质量保障。

## 测试金字塔

```
        ╱╲
       ╱  ╲       E2E 测试（GUI 可见）
      ╱    ╲      42 个测试用例
     ╱━━━━━━╲
    ╱        ╲    组件测试 + 属性测试
   ╱          ╲   6 个测试套件
  ╱━━━━━━━━━━━━╲
 ╱              ╲  单元测试（Rust + Frontend）
╱                ╲  70+ 个测试用例
```

## 章节概览

| 章节 | 内容 |
|------|------|
| [测试策略](./strategy) | 分层策略、覆盖率目标、测试命名规范 |
| [单元测试](./unit-tests) | Rust 测试组织、Frontend 测试 |
| [属性测试](./property-tests) | proptest 策略、roundtrip 验证 |
| [组件测试](./component-tests) | Vitest + React Testing Library |
| [E2E 测试框架](./e2e-framework) | Playwright + tauri-driver 架构 |
| [Watchdog 守护引擎](./watchdog) | 6 路并行实时监控 |
| [降级检测](./degradation) | 12 条规则、133 个检测点 |

---

*"降级即错误"是 imgcore 测试的硬性原则。任何静默降级都被视为严重缺陷。*
