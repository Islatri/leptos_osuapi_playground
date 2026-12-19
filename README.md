# LeptosOsuapiPlayground

[![CI](https://github.com/Islatri/leptos_osuapi_playground/actions/workflows/ci.yml/badge.svg)](https://github.com/Islatri/leptos_osuapi_playground/actions/workflows/ci.yml)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

[English](README_EN.md) · 中文

LeptosOsuapiPlayground 是用 Rust、Leptos（CSR）和 WebAssembly 编写的
[osynic_osuapi](https://github.com/Osynicite/osynic_osuapi) 浏览器演示站。它展示 osu! API v1
和 v2 的部分查询流程，不是 osu! 官方产品，也不是底层客户端库本身。

## 支持范围

| 能力 | 状态 | 说明 |
| --- | --- | --- |
| osu! API v1 演示 | WebAssembly | 谱面、用户、最近游玩、最佳成绩、成绩查询；需要 API Key 和 CORS 代理 |
| osu! API v2 OAuth | WebAssembly | 授权码回调；令牌仅保存在当前标签页的 `sessionStorage`，不实现 refresh token 流程 |
| osu! API v2 用户资料 | WebAssembly | 当前用户与按 ID/用户名查询；`statistics` 缺失时显示空状态 |
| 多语言界面 | WebAssembly | 提供 7 个 locale；V2 演示区仍有部分英文文案 |
| 托管 | 已迁移 | 生产站点：<https://osynic-osuapi.hakochest.deno.net>；新 Deno Deploy 使用预构建静态上传，平台计划 2027-04 日落 |

这是一个静态前端应用，不提供常驻后端。线上站点已经迁移到新 Deno Deploy，默认 CORS 代理为
`https://osynic-cors.hakochest.deno.net/`，默认 OAuth 入口为
`https://osynic-oauth.hakochest.deno.net/auth`。OAuth 按钮打开独立后端入口，由后端保存
Client Secret、校验签名 state Cookie 并交换 token，完成后通过 URL Fragment 返回本站。
浏览器端不能安全保存 OAuth Client Secret，本应用不会要求填写或提交它。完整授权闭环仍要求
维护者在 osu! 应用后台登记后端回调 `https://osynic-oauth.hakochest.deno.net/callback`。

## 环境要求

- Rust 1.85 及以上（edition 2024，项目 MSRV 为 1.85.0）。
- `wasm32-unknown-unknown` target。
- Trunk 0.21.14 或兼容版本。
- 仅在部署时需要 Deno 2.7+；登录方式为 `deno deploy` 交互登录或临时 `DENO_DEPLOY_TOKEN`。

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.21.14 --locked
```

## 项目结构

```text
src/
  app.rs              页面入口与区块组合
  auth.rs             OAuth 回调解析、会话过期
  config.rs           构建时端点配置
  display.rs          资料展示格式化
  components/         演示组件、OAuth 面板与界面区块
  layouts/ stores/    布局与主题设置
locales/              7 个 Fluent 翻译文件
deno.jsonc            新 Deno Deploy 的 org/app 配置
scripts/              文档校验与预构建部署脚本
public/               静态源资源
```

## 本地运行

```bash
trunk serve
```

打开 `http://localhost:1420`。生产静态产物使用：

```bash
trunk build --release --locked
```

产物位于被 Git 忽略的 `dist/` 目录，可部署到任意静态文件服务器。项目不包含服务端入口，
也不需要 `serve.js`。

## 部署配置

以下变量在编译 WASM 时读取；修改后需要重新构建。

| 变量 | 用途 | 默认值 |
| --- | --- | --- |
| `OSYNIC_OSU_OAUTH_START_URL` | OAuth 授权入口 | `https://osynic-oauth.hakochest.deno.net/auth` |
| `OSYNIC_OSU_PROXY_URL` | CORS 代理前缀 | `https://osynic-cors.hakochest.deno.net/` |

```bash
OSYNIC_OSU_OAUTH_START_URL=https://oauth.example.org/auth \
OSYNIC_OSU_PROXY_URL=https://proxy.example.org/ \
trunk build --release --locked
```

## 部署到 Deno Deploy

新 Deno Deploy 的构建环境不包含 Rust、Cargo 或 Trunk，因此本项目在本地构建，再上传预构建的
`dist/`。部署脚本会把产物复制到仓库外的临时目录，避免 CLI 按 `.gitignore` 跳过 `dist/`。

```bash
python scripts/deploy-deno.py
```

脚本读取 [deno.jsonc](deno.jsonc) 中的 `hakochest/osynic-osuapi`，执行 release 构建、上传并确认
revision 为 `routed`，最后请求生产 URL 验证 HTML。已有构建产物时可用 `--skip-build` 跳过
Trunk；首次使用前需在交互终端完成 `deno deploy` 登录，或在当前进程设置临时
`DENO_DEPLOY_TOKEN`。普通 CI 只跑质量门禁，不执行部署。

## 使用约定

- V1 API Key 只保存在当前页面内存中，不写入浏览器存储；请求会经 CORS 代理转发到 osu!，
  请使用专用演示 Key，不要填写生产密钥。
- OAuth 回调 fragment 按 `application/x-www-form-urlencoded` 解码；错误回调与过期会话会
  显示原因并要求重新授权。
- 令牌带 60 秒过期余量；未来时间戳、空 token、非法 `expires_in` 都视为无效会话。
- 本演示不实现自动刷新令牌，也不会在浏览器中处理 Client Secret。
- 用户资料完全来自 osu! API 响应；字段缺失时展示空状态或 `N/A`，不要把它当作完整模型。
- 上游 0.1.12 的用户名查询尚未对路径片段做 URL 编码；含空格或保留字符的用户名可能失败，优先使用数字用户 ID。
- 新 Deno Deploy 也计划在 2027-04 日落；`dist/` 保持可移植，不要把它当作永久托管方案。

## 开发

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo check --all-features --locked --target wasm32-unknown-unknown
trunk build --release --locked
python scripts/validate-docs.py
```

MSRV 验证使用 `cargo +1.85.0 test --all-features --locked`。CI 还会在稳定版、MSRV 1.85.0
与 WASM/Trunk 目标上执行相同门禁。

- 贡献流程：[CONTRIBUTING.md](CONTRIBUTING.md)
- 编码 Agent 指引：[AGENTS.md](AGENTS.md)
- 变更记录：[CHANGELOG.md](CHANGELOG.md)
- 上游客户端：[Osynicite/osynic_osuapi](https://github.com/Osynicite/osynic_osuapi)

## 致谢与许可

本项目使用 [osynic_osuapi](https://crates.io/crates/osynic_osuapi)、Leptos、Gloo 与
Fluent 生态。osu! 是 ppy 的商标；本项目与 osu! 官方无关。

本项目以 [MIT License](LICENSE) 开源。
