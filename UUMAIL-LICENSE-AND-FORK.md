# UUMail 悠邮 — Fork 版权分析与企业功能移除说明

> 更新日期：2026-11-29
> 上游：`https://github.com/stalwartlabs/stalwart.git`，克隆点 `0b1342eda2eb8a211f44e1d6308cbf9d7ed61aeb`（v1.2.1，2026-11-25）
> 本仓库：`https://github.com/LeisureLinux/UUMail-Server`（`origin`），`upstream` 指向 stalwart
> 关联仓库：`https://github.com/stalwartlabs/webui.git`（v2.1.1，已 vendor 到 `webui/`）

## 1. 结论速览

| 事项 | 结论 |
|---|---|
| 能否 fork/clone 源码？ | 可以。上游公开且 README 明确双许可。 |
| 社区版许可 | **AGPL-3.0-only**（原为 `AGPL-3.0-only OR LicenseRef-SEL`，本 fork 已统一改为纯 AGPL-3.0）。 |
| 企业版许可 | 原为 **LicenseRef-SEL**（SELv2，专有）——**本 fork 已全部移除**。 |
| 本 fork 的路线 | **AGPL-3.0 社区版**：删除全部 SEL 专有代码与商业授权/license key 功能，只保留开源部分。 |
| 商标/品牌 | 上游保留 Stalwart 商标权；UUMail 悠邮是独立衍生品牌，发布时保留上游版权归属声明。 |

> ⚠️ 本文是技术调研与执行记录，不是法律意见。

## 2. 版权分析（移除前）

- 服务端原始 `LICENSES/`：`AGPL-3.0-only.txt`、`LicenseRef-SEL.txt`、`Apache-2.0.txt`、`MIT.txt`、`Unlicense.txt`（其中 `LicenseRef-SEL.txt` 已随企业代码一并删除）。
- 原代码库：
  - ~2300 个文件为 `AGPL-3.0-only OR LicenseRef-SEL`（双许可，可选 AGPL）。
  - **66 个纯 SEL-only 文件**：`crates/common/src/enterprise/**`（license key、AI、logo、alerts）、`telemetry/{tracers,metrics}/store.rs`、AI 垃圾邮件过滤、`scim`/`scim-proto` 全模块、sharded/read-replica 存储、tenant 队列、archived item 等。
  - **2123 个 SEL 代码片段**：以 `SPDX-SnippetBegin ... SPDX-SnippetEnd` 精确标记，绝大多数带 `#[cfg(feature="enterprise")]`。
  - `default = ["rocks", "enterprise", "keep", "exchange"]` —— enterprise feature 默认编译。
- WebUI（v2.1.1）：32 个纯 SEL 文件（dashboard 仪表盘、tracing 实时追踪、`pages.sel.ts`），7 个 SEL 片段。
- **SELv2 关键限制**：§2.3 禁止转售/再许可/公开再分发；§3 必须 license key、禁止篡改校验；§4 仅内部使用、修改不产生所有权、不得创建公开衍生作品；§5.2 不得删除版权/商标声明。
- AGPL 义务：修改版对外提供网络服务须提供完整对应源码，衍生作品整体按 AGPL-3.0，保留版权声明。

## 3. 已执行的企业功能移除

### 3.1 服务端（crates/）

| 项目 | 数量 | 处理 |
|---|---|---|
| 纯 SEL 文件删除 | **66** | 删除 `enterprise/`、`scim/`、`scim-proto/`、AI telemetry、sharded storage、tenant queue 等 |
| SEL 代码片段删除 | **2123** | 所有 `SPDX-SnippetBegin...End` 中含 `LicenseRef-SEL` 的块 |
| `cfg(feature="enterprise")` 代码 | 17 处 | 删除恒假属性及其守护的 tenant/quota/license 语句 |
| `cfg(not(enterprise))` / `cfg_attr(not(enterprise))` | ~600 处 | 恒真属性，去掉或改为 `#[allow(unused_variables)]` |
| 双许可 SPDX 头 | **2300** | `AGPL-3.0-only OR LicenseRef-SEL` → `AGPL-3.0-only` |
| Cargo enterprise feature | 全部 crate | 删除 feature 定义；默认改为 `["rocks", "keep", "exchange"]` |
| workspace 成员 | 2 | 移除 `scim`、`scim-proto` |

移除后验证（全部为 0）：`LicenseRef-SEL`、`feature = "enterprise"`、`TenantQuota`、`LicenseKey` 引用。
唯一保留的 `SPDX-SnippetBegin` 是 journald 中的 **MIT 许可**第三方代码（合法保留）。

### 3.2 WebUI（webui/）

| 项目 | 数量 | 处理 |
|---|---|---|
| 纯 SEL 文件删除 | **32** | dashboard 仪表盘、tracing 实时追踪、`pages.sel.ts` |
| SEL 片段删除 | **7** | `pages.ts`、`AdminPanel.tsx`、`types/schema.ts` 中的企业引用 |
| 双许可 SPDX 头 | 214 + index.css | 统一改为 `AGPL-3.0-only` |

### 3.3 保留的简体中文功能

- `webui/src/i18n/zh-CN.json`：676 条叶子键，与 `en.json` 一一对应，占位符校验通过。
- `webui/src/i18n/index.ts`：中英双语、localStorage 持久化、中文默认。
- `webui/src/components/layout/TopBar.tsx`：用户菜单「语言 / Language」子菜单。
- `crates/common/src/manager/defaults.rs`：默认使用本地 WebUI bundle（`UUMAIL_WEBUI_URL` 可覆盖；`install.sh` 安装为 `file:///etc/uumail/webui.zip`）。

## 4. 验证结果

- `cargo check -p uumail` ✅（无 error，无 unexpected-cfg 警告；剩余 100 条均为 `unused variable` 类警告，因删除企业参数后不再使用，不影响功能）。
- `cd webui && npm run typecheck` ✅
- `cd webui && npm run build` ✅
- `webui/.ignore/webui.zip` 已重建，含简体中文与企业功能移除。

## 5. 使用说明

```bash
# 构建 UI bundle
cd webui && ./uumail-build.sh

# 启动服务端（首次启动自动使用本地中文 bundle）
cargo run --release -p uumail
```

已有实例：需在管理界面把 `Application.resourceUrl` 改为 `file:///usr/lib/uumail/webui.zip`（bootstrap 默认值只在首次启动时写入）。

## 6. 注意事项

- 数据库 schema 版本：原代码用 `DATABASE_SCHEMA_VERSION_BASE | OSS_FLAG`（无 enterprise feature 时）区分社区版 schema。本 fork 已固定为社区版 schema，与上游 Community Edition 的**数据库 key 布局兼容**；`verify_schema_version` 遇到仅 OSS flag 不同的旧数据目录会自动改写版本标记后打开。
- 但兼容不等于"整个数据格式不变"：本 fork 改了 blob key 派生 salt（`stalwart-blob-v1` → `uumail-blob-v1`）和缓存前缀（`UUMAIL_APP_` / `UUMAIL_SWAP_`）。未加密的 blob 仍可直接读（mail2 已实测原地升级成功，邮件完好）；**若旧实例启用了 blob 加密，salt 变化会让加密 blob 解不开**，这种情况要先备份并重建数据目录，或保留兼容映射。WebUI bundle 缓存、swap 缓存和垃圾邮件训练模型会按新前缀自动重建，贝叶斯分类器需重新训练。
- 现有 Stalwart 企业版数据（tenant、archived items、dashboard 配置等）在本 fork 中不再支持。
- 上游后续版本的更新需要手动 rebase 到 `upstream/main`，并重新执行企业代码移除脚本。
