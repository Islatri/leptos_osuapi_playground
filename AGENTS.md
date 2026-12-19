# AGENTS.md

本文件面向在该仓库中工作的编码 Agent 和自动维护工具。开始修改前先读完本文件；
面向人的贡献流程见 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 项目概览

- `src/app.rs`、`src/layouts/`、`src/components/`：Leptos CSR 页面、布局与演示组件。
- `src/auth.rs`：OAuth fragment 解析、会话过期与 `StoredOToken` 序列化，纯 Rust 可离线测试。
- `src/display.rs`：用户资料数字、日期、时长格式化纯函数。
- `src/config.rs`：构建时可覆盖的 OAuth 授权入口与 CORS 代理地址。
- `src/i18n.rs`、`locales/`：Fluent 多语言资源，共 7 个 locale。
- `scripts/validate-docs.py`、`scripts/deploy-deno.py`：文档校验与新 Deno Deploy 预构建上传。
- `public/`：静态源资源；`dist/` 是 Trunk 生成物，已被 Git 忽略。
- `README.md` 是中文主文档，`README_EN.md` 是已有英文镜像，两者必须同序同步。

## 必须遵守的不变量

1. 浏览器端不得要求或提交 OAuth Client Secret；不得记录完整 access/refresh token。
2. V1 API Key 只放页面内存，不写 `localStorage`/`sessionStorage`；界面和文档必须说明请求会经 CORS 代理转发。
3. OAuth 令牌只保存到 `sessionStorage`，恢复时必须通过 `token_is_fresh`（含 60 秒余量），未来时间戳视为无效。
4. API 响应是不可信输入：不得对 `statistics`、用户资料或其他 `Option` 字段裸 `unwrap`；缺失字段显示空状态或 `N/A`。
5. 新查询开始或失败时清空旧用户资料，避免把上一个响应展示在新错误下。
6. 代理地址与 OAuth 授权入口只在 `src/config.rs` 维护，通过构建时环境变量覆盖；Client ID 与回调 URI 由 OAuth 后端管理。
7. 测试必须离线、合成、可重复；不得提交真实 token、真实 API 响应转储、`.env`、`dist/` 或 `target/`。
8. 文档不写无依据的性能/兼容性承诺，不添加装饰性 emoji、HTML 居中或失效徽章；命令必须与 CI 一致。
9. 不通过增加全局 `allow`、删除测试或跳过 CI job 来换取绿色。

## 常用命令

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo check --all-features --locked --target wasm32-unknown-unknown
trunk build --release --locked
python scripts/validate-docs.py
```

- MSRV 为 Rust 1.85.0（edition 2024）；修改依赖后必须运行 `cargo +1.85.0 test --all-features --locked`。
- `Cargo.lock` 必须提交；使用 `cargo update -p <crate>` 或重新解析来更新，不手改锁文件。
- 依赖来自 crates.io；不要重新引入 `branch = "master"` 之类的可变 Git 依赖。
- 在升级 Leptos 之前不要把 `server_fn_macro` 升到 0.8.12 / `server_fn_macro_default` 升到 0.8.6（它们切到 syn 3，与 `leptos_macro 0.8.3` 不兼容）；`ignore` 保持 0.4.25 以维持 MSRV 1.85。

## 测试策略

- 纯函数测试位于各模块的 `#[cfg(test)] mod tests`，使用固定输入，不依赖当前时间、网络或本机文件。
- 修改 OAuth 解析/过期、展示格式化或配置回退时先补能失败的断言，再改实现。
- 不把真实 osu! 用户资料、成绩或 API 响应作为夹具；需要样本时在测试内构造最小对象。
- 应用是浏览器 WASM 程序；`cargo test` 在宿主目标验证纯逻辑，`trunk build` 验证真实 WASM 打包。

## 工作方式

- 先看 `git status`，不要覆盖用户未提交的改动；只暂存本任务文件。
- 一个逻辑改动一个提交；Conventional Commits；提交/PR 引用对应 Issue，PR 用 `Fixes #N` 自动关闭。
- 提交前运行 `git diff --check`、完整门禁和文档校验；推送后确认 CI 各 job 与注解。
- 旧 Deno Deploy Classic workflow 已移除；生产站点位于 `hakochest/osynic-osuapi`，由
  `scripts/deploy-deno.py` 预构建上传 `dist/`。不要在没有维护者授权与平台凭据时伪造新域名或宣称已上线。
- V2 OAuth 后端已迁移到 `hakochest/osynic-oauth`，前端默认入口为
  `https://osynic-oauth.hakochest.deno.net/auth`。完整授权闭环仍要求登记后端回调
  `https://osynic-oauth.hakochest.deno.net/callback`，由
  [Issue #9](https://github.com/Islatri/leptos_osuapi_playground/issues/9) 继续跟踪；未完成真实授权验证前不要把整条流程写成已可用。
