## 摘要

<!-- 这个 PR 解决了什么问题？有哪些关键实现选择？ -->

## 关联 Issue

<!-- 使用 Fixes #123 / Closes #123 让合并后自动关闭。 -->

Fixes #

## 改动类型

- [ ] Bug 修复
- [ ] 新功能
- [ ] 测试或开发基础设施
- [ ] 文档 / Agent 适配
- [ ] 依赖或构建更新

## 验证

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --all-features --locked -- -D warnings`
- [ ] `cargo test --all-features --locked`
- [ ] `cargo check --all-features --locked --target wasm32-unknown-unknown`
- [ ] `trunk build --release --locked`
- [ ] `python scripts/validate-docs.py`
- [ ] 修改依赖时额外运行 `cargo +1.85.0 test --all-features --locked` 与 `cargo audit`

补充验证或无法运行的项目：

## 兼容性与文档

- [ ] 已说明公共行为、OAuth/Key 存储、MSRV 或部署配置的兼容性影响
- [ ] 已同步相关 README / rustdoc / `CHANGELOG.md`
- [ ] 没有提交 `.env`、真实 token/API Key、用户资料转储、`dist/`、`target/` 或其他生成物 / 私人数据
