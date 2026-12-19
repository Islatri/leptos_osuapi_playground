# Changelog

## [Unreleased]

### Added

- 新增 OAuth fragment 解析、会话过期与展示格式化纯函数单元测试，建立离线回归基线。
- 新增 `AGENTS.md`、`CONTRIBUTING.md`、Issue 表单、PR 模板与文档校验脚本。
- 新增 Cargo 与 GitHub Actions 的 Dependabot 周更配置，以及稳定版、MSRV、WASM/Trunk 的 CI 门禁。
- 新增 `deno.jsonc` 与 `scripts/deploy-deno.py`：在新 Deno Deploy 创建 `hakochest/osynic-osuapi` 静态应用，生产 URL 为 <https://osynic-osuapi.hakochest.deno.net>；脚本在仓库外暂存 `dist/` 后上传，并验证 `routed` 与生产 HTML（#9）。
- 迁移 CORS 代理到新 Deno Deploy 的 `hakochest/osynic-cors`（<https://osynic-cors.hakochest.deno.net/>）：原生 `Deno.serve` 通过平台 warmup，白名单限定为新前端域名；上游修复见 [deno_osynic_cors#2](https://github.com/Islatri/deno_osynic_cors/pull/2)。
- OAuth 按钮改为打开新 Deno Deploy 后端 `https://osynic-oauth.hakochest.deno.net/auth`，由后端负责 Client Secret、state 校验与 token 交换，前端继续解析返回的 URL Fragment。

### Changed

- OAuth 令牌从 `localStorage` 改为当前标签页的 `sessionStorage`，并显示过期或回调错误原因。
- 代理地址与 OAuth 授权入口统一由 `src/config.rs` 读取，可用构建时环境变量覆盖。
- 依赖来源改为 crates.io：`leptos-fluent` 固定到 `0.3.1`；`osynic_osuapi` 升级到 2026-12-18 发布的 `0.1.12`（OAuth 表单编码与错误处理修复），并更新锁文件中的安全修复版本。
- 保留 `server_fn_macro 0.8.10` / `server_fn_macro_default 0.8.5` 与 `ignore 0.4.25` 的兼容性锁定，避免 proc-macro 的 syn 3 漂移和 MSRV 回退。
- 中英文 README 统一为纯 Markdown、同序章节与支持范围矩阵。
- 移除已失效的 Deno Deploy Classic workflow、`serve.js` 与 `.denoignore`；托管迁移改为 Issue 跟踪。
- 默认 CORS 代理从旧 `osynic-cors.deno.dev` 更新为 `https://osynic-cors.hakochest.deno.net/`；OAuth 默认入口从旧 `osynic-oauth.deno.dev` 切换到 `https://osynic-oauth.hakochest.deno.net/auth`，构建时变量改为 `OSYNIC_OSU_OAUTH_START_URL`。

### Fixed

- 修复 OAuth 回调未做 URL 解码、忽略错误回调以及未来时间戳被当作长期有效会话的问题（#1）。
- 修复 V2 资料页在缺失 `statistics` 时反复裸 `unwrap`、失败查询后展示旧用户资料的问题（#2）。
- 更正 7 个 locale 中“API Key 不会传输到其他地方”的不实提示，并在输入框关闭自动填充与拼写检查（#3）。
- 清除 V1 展示代码中的单字符 `push_str`、冗余 `format!` 等 42 项 Clippy 基线错误（#5）。
- 修正 Cargo 包描述、仓库地址与 `publish` 状态，删除应用内示例的令牌 Debug 输出与 `.expect`（#6）。
- 修复 `index.html` 的 favicon 指向不存在路径导致的首页 404 控制台错误（#13）。

### Removed

- 删除已跟踪的 `dist/public/*` 构建生成物，以及未使用的 `leptos_router`、`leptos-use`、`uuid` 依赖（#7）。
- 删除无效的 “Refresh Token” 按钮、未使用的 client secret 状态/输入框和旧 Deno Deploy Classic 链路（#1、#8）。

### Security

- `cargo audit` 基线中的 7 项漏洞通过锁文件升级消除；剩余 2 项为无修复版本的未维护警告（`paste`、`proc-macro-error2`），见 PR 验证记录。
- API Key 与 OAuth 令牌的存储、代理边界及文档说明已同步收紧（#1、#3）。
