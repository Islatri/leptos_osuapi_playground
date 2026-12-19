# Contributing to LeptosOsuapiPlayground

感谢你愿意改进这个项目。本文覆盖开发环境、质量门禁和提交要求；使用编码 Agent 时也请先读
[AGENTS.md](AGENTS.md)。

## 开发环境

- Rust 1.85.0 或更高版本（项目 MSRV 为 1.85.0）。
- `wasm32-unknown-unknown` target 与 Trunk 0.21.14（或兼容版本）。
- Python 3 与 PyYAML，用于 `python scripts/validate-docs.py`。

```bash
git clone https://github.com/Islatri/leptos_osuapi_playground.git
cd leptos_osuapi_playground
git switch -c fix/short-description
```

## 提交前检查

在仓库根目录执行；CI 使用同一组命令：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo check --all-features --locked --target wasm32-unknown-unknown
trunk build --release --locked
python scripts/validate-docs.py
```

修改依赖或锁文件时，额外运行 MSRV 检查：

```bash
cargo +1.85.0 test --all-features --locked
```

## 测试与夹具

- 新功能或 bug 修复必须带测试；优先为纯逻辑添加不依赖浏览器的单元测试。
- 测试必须离线、可重复，不依赖真实 osu! API、当前时间、密钥或本机路径。
- 使用合成输入覆盖正常值、`None`/空值、畸形编码、边界值与错误路径；不要提交真实用户资料、成绩或响应转储。
- OAuth 解析、会话过期、展示格式化和配置回退属于重点测试区域。
- 不在公开组件里对不可信 API 数据使用裸 `unwrap`；缺失数据应显示空状态或 `N/A`。

## 报告 Issue

使用仓库的 Issue 表单，包含版本/commit、运行环境、最小复现、预期与实际结果。
涉及密钥、令牌或个人资料时先脱敏；不要提供可用的真实凭据或完整令牌。

## Pull Request

- 一个 PR 聚焦一个主题，并在描述中写 `Fixes #<issue>` / `Closes #<issue>`。
- 说明行为变化、兼容性影响以及实际执行过的验证命令。
- 保持公共行为兼容；如必须改变，明确写在 PR 描述和 [CHANGELOG.md](CHANGELOG.md) 中。
- 等待 CI 各任务通过且没有未解释的注解后再合并。

## 发布与部署

本项目是 `publish = false` 的演示应用，不发布 crate。旧 Deno Deploy Classic workflow 与
`serve.js` 已移除，生产站点迁移到新 Deno Deploy：<https://osynic-osuapi.hakochest.deno.net>。
平台构建环境不含 Rust/Trunk，因此由 `scripts/deploy-deno.py` 在本地完成 release 构建后上传
`dist/`（org/app 记录在 `deno.jsonc`）。部署前需通过交互式 `deno deploy` 登录或临时
`DENO_DEPLOY_TOKEN` 授权；脚本会检查 revision 为 `routed` 并请求生产 URL。普通 PR 不执行
部署，也不要声称未验证的线上结果。V2 OAuth 后端已迁移到
`hakochest/osynic-oauth`，前端默认入口已切换；完整授权闭环仍要求 osu! 应用登记后端回调，
由 [Issue #9](https://github.com/Islatri/leptos_osuapi_playground/issues/9) 跟踪。

## 代码风格

- 运行 `cargo fmt`；保持 `clippy -D warnings` 通过，不增加全局 `allow`。
- 对不可信输入返回错误或展示空状态，避免 panic 和无界预分配。
- 代理与 OAuth 端点只在 `src/config.rs` 维护；不要在新组件里散落硬编码 URL。
- 新增公开函数或模块应有简洁 rustdoc；注释解释原因。
- 文档使用纯 Markdown，不添加无依据的性能数字、装饰性 emoji 或失效徽章。

## License

提交贡献即表示你同意按仓库的 [MIT License](LICENSE) 授权你的贡献。
