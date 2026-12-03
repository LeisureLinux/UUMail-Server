<p align="center">
  <img src="./img/uumail-app-icon.svg" width="112" alt="UUMail 悠邮 Logo" />
</p>

<h1 align="center">悠邮（UUMail）</h1>

<p align="center">
  悠闲一点，邮件从容到达。<br/>
  为中小企业构建的单二进制全栈邮件服务器 🛡️
</p>

<p align="center">
  <a href="https://github.com/LeisureLinux/UUMail-Server/actions"><img src="https://img.shields.io/github/actions/workflow/status/LeisureLinux/UUMail-Server/ci.yml?style=flat-square" alt="构建状态"></a>
  &nbsp;
  <a href="https://www.gnu.org/licenses/agpl-3.0"><img src="https://img.shields.io/badge/许可证-AGPL_v3-blue.svg?label=license&style=flat-square" alt="许可证：AGPL v3"></a>
  &nbsp;
  <a href="https://github.com/LeisureLinux/UUMail-Server#readme"><img src="https://img.shields.io/badge/阅读文档-red?style=flat-square" alt="文档"></a>
</p>

## 关于

**悠邮（UUMail）** 是为中小企业构建的单二进制全栈邮件服务器。它基于 [Stalwart](https://github.com/stalwartlabs/stalwart) 社区版 fork 而来，使用 Rust 编写，一个可执行文件即可提供完整的邮件与协作服务，默认 RocksDB 存储无需外部数据库。运行需要可用的 DNS 解析（反垃圾邮件的 RBL/SPF/DKIM 校验依赖外部 DNS 查询）。

- **支持协议**：SMTP、IMAP4rev2 / IMAP4rev1、POP3、JMAP、ManageSieve、CalDAV、CardDAV、WebDAV，以及 Microsoft Exchange 协议族（MAPI over HTTP、EWS、Exchange ActiveSync 14.1 / 16.1、Autodiscover）。
- **内置功能**：反垃圾邮件（DMARC / DKIM / SPF / ARC 邮件认证、DNSBL 黑名单、Pyzor、贝叶斯统计过滤、灰名单、钓鱼防护、发件人信誉）、全文搜索、Sieve 脚本、OpenPGP / S/MIME 加密、ACME 自动 TLS 证书、Web 管理后台（简体中文 / English）、OAuth 2.0 / OpenID Connect / LDAP / 两步验证 / Passkey 认证、Prometheus / OpenTelemetry 指标。
- **存储**：默认 RocksDB 单文件部署，另可选择 PostgreSQL、MySQL、SQLite、FoundationDB、S3、Redis 等后端。

下面列出的功能继承自 [Stalwart](https://github.com/stalwartlabs/stalwart) 社区版；企业版专有功能已全部移除，详见[与上游 Stalwart 的区别](#与上游-stalwart-的区别)。

## 功能特性

- **邮件服务器**，协议支持完整：
  - JMAP：
    * [邮件 JMAP](https://datatracker.ietf.org/doc/html/rfc8621)（RFC 8621）。
    * [Sieve 脚本 JMAP](https://www.rfc-editor.org/rfc/rfc9661.html)（RFC 9661）。
    * [JMAP 对象元数据](https://datatracker.ietf.org/doc/html/draft-ietf-jmap-metadata-04)，覆盖邮件、邮箱、日历、通讯录、文件和 Sieve 脚本。
    * [WebSocket](https://datatracker.ietf.org/doc/html/rfc8887)、[Blob 管理](https://www.rfc-editor.org/rfc/rfc9404.html)和[配额](https://www.rfc-editor.org/rfc/rfc9425.html)扩展。
  - IMAP：
    * [IMAP4rev2](https://datatracker.ietf.org/doc/html/rfc9051) 与 [IMAP4rev1](https://datatracker.ietf.org/doc/html/rfc3501) 服务端。
    * [ManageSieve](https://datatracker.ietf.org/doc/html/rfc5804) 服务端。
    * 支持大量 IMAP 协议扩展。
  - POP3：
    * [POP3](https://datatracker.ietf.org/doc/html/rfc1939) 服务端。
    * 支持 [STLS](https://datatracker.ietf.org/doc/html/rfc2595)、[SASL](https://datatracker.ietf.org/doc/html/rfc5034) 及其它[扩展](https://datatracker.ietf.org/doc/html/rfc2449)。
  - SMTP：
    * 内置 [DMARC](https://datatracker.ietf.org/doc/html/rfc7489)、[DKIMv2](https://datatracker.ietf.org/doc/draft-ietf-dkim-dkim2-spec/)（含后量子签名）、[DKIMv1](https://datatracker.ietf.org/doc/html/rfc6376)、[SPF](https://datatracker.ietf.org/doc/html/rfc7208) 和 [ARC](https://datatracker.ietf.org/doc/html/rfc8617) 邮件认证。
    * 通过 [DANE](https://datatracker.ietf.org/doc/html/rfc6698)、[MTA-STS](https://datatracker.ietf.org/doc/html/rfc8461) 和 [SMTP TLS](https://datatracker.ietf.org/doc/html/rfc8460) 报告提供强传输安全。
    * 自动 DKIM 密钥轮换与管理。
    * 通过细粒度配置规则、Sieve 脚本、MTA 钩子和 milter 集成实现入站限流与过滤。
    * 分布式虚拟队列，支持延迟投递、优先投递、配额、路由规则和限流。
    * 信封改写与邮件内容修改。
  - Microsoft Exchange（可替代 Outlook 与 ActiveSync 客户端的后端）：
    * [MAPI over HTTP](https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-oxcmapihttp/d502edcf-0b22-42f2-8500-019f00d60245)，支持经典 Outlook for Windows 的缓存与在线模式。
    * 面向 Outlook for Mac 与 Apple 邮件、日历、通讯录的 Exchange Web Services（EWS）。
    * 面向手机和平板的 [Exchange ActiveSync](https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-ashttp/4cbf28dc-2876-41c6-9d87-ba9db86cd40d) 14.1 与 16.1。
    * Autodiscover、全局地址列表和离线通讯录。
- **协作服务器**：
  - 日历与日程：
    * [CalDAV](https://datatracker.ietf.org/doc/html/rfc4791) 和 [CalDAV 日程安排](https://datatracker.ietf.org/doc/html/rfc6638)。
    * [日历 JMAP](https://datatracker.ietf.org/doc/html/draft-ietf-jmap-calendars-32)。
  - 通讯录管理：
    * [CardDAV](https://datatracker.ietf.org/doc/html/rfc6352)。
    * [通讯录 JMAP](https://datatracker.ietf.org/doc/html/rfc9610)。
  - 文件存储：
    * [WebDAV](https://datatracker.ietf.org/doc/html/rfc4918)。
    * [文件存储 JMAP](https://datatracker.ietf.org/doc/html/draft-ietf-jmap-filenode-17)。
  - 细粒度访问控制共享：
    * [WebDAV ACL](https://datatracker.ietf.org/doc/html/rfc3744)。
    * [JMAP 共享](https://datatracker.ietf.org/doc/html/rfc9670)。
- **内置反垃圾邮件与反钓鱼过滤**：
  - 功能全面的过滤**规则**，可与主流方案媲美。
  - 具备协同过滤、自动训练能力和通讯录集成的统计式**垃圾邮件分类器**。
  - 对 IP 地址、域名和哈希进行 DNS 黑名单（**DNSBL**）检查。
  - 基于摘要的协同垃圾邮件过滤（**Pyzor**）。
  - 针对同形异义 URL 攻击、发件人伪造等手法的**钓鱼**防护。
  - 可信**回信**追踪，识别并优先展示真实回复。
  - 按 IP、ASN、域名和邮件地址进行发件人**信誉**监控。
  - **灰名单**，对未知发件人暂时退信。
  - **垃圾邮件陷阱**，用诱饵邮箱捕获并分析垃圾邮件。
- **灵活**：
  - 可插拔存储后端：**RocksDB**、**FoundationDB**、**PostgreSQL**、**MySQL**、**SQLite**、**S3 兼容**、**Azure** 和 **Redis**。
  - 内置搜索引擎支持多语言全文检索（含中文、日文分词），也可使用 **Meilisearch**、**ElasticSearch**、**OpenSearch**、**PostgreSQL** 或 **MySQL** 后端。
  - 对 **PDF**、**Microsoft Office**、**OpenDocument**、**EPUB** 和 **RTF** 文档进行文本提取与索引。
  - Sieve 脚本语言，支持所有[已注册扩展](https://www.iana.org/assignments/sieve-extensions/sieve-extensions.xhtml)。
  - 支持邮件别名、邮件列表、子地址和 catch-all 地址。
  - 自动 DNS 管理。
  - 通过 [PACC](https://datatracker.ietf.org/doc/draft-ietf-mailmaint-pacc/)、[autoconfig](https://datatracker.ietf.org/doc/draft-ietf-mailmaint-autoconfig/) 和面向 Exchange、Outlook 客户端的 [autodiscover](https://learn.microsoft.com/en-us/exchange/architecture/client-access/autodiscover?view=exchserver-2019) 实现账户自动配置与发现。
  - 按用户分配磁盘配额。
- **OpenPGP 与 S/MIME 加密**：
  - 用每个用户自己的 OpenPGP 密钥或 S/MIME 证书对其邮箱进行静态加密。
  - 加密网关：为远程收件人加密外发邮件，支持机会式或强制策略，发件端无需安装任何软件。
  - 从 Web Key Directory、keys.openpgp.org、HKP 密钥服务器以及经 DNSSEC 验证的 OPENPGPKEY、SMIMEA 记录发现收件人公钥。
  - 从经过认证的入站邮件的 S/MIME 签名和 Autocrypt 头中收集密钥。
  - 使用内置根证书、自定义信任锚和吊销列表进行 S/MIME 证书校验。
  - OpenPGP（[RFC 9980](https://www.rfc-editor.org/rfc/rfc9980)）与 S/MIME（[RFC 9936](https://www.rfc-editor.org/rfc/rfc9936)）均支持 ML-KEM 后量子加密。
  - OpenPGP v4 / v6 密钥，支持 RSA、ECDH（NIST P-256 / P-384 / P-521、Curve25519）、X25519、X448，以及 AES-OCB 或 AES-GCM 认证加密（[RFC 9580](https://www.rfc-editor.org/rfc/rfc9580)）。
  - S/MIME 支持 RSA（PKCS #1 v1.5 和 RSA-OAEP）、ECDH（NIST P-256 / P-384 / P-521）、X25519、X448 证书，以及 AES-CBC 或 AES-GCM 内容加密。
  - [邮件头保护](https://www.rfc-editor.org/rfc/rfc9788)，可隐藏主题。
- **安全可靠**：
  - 通过 [ACME](https://datatracker.ietf.org/doc/html/rfc8555) 自动签发 TLS 证书，支持 `TLS-ALPN-01`、`DNS-01`、`DNS-PERSIST-01` 或 `HTTP-01` 挑战。
  - Blob 存储加密：使用服务端持有的 AES-256-GCM 或 ChaCha20-Poly1305 密钥，支持密钥轮换与已存储数据重加密。
  - 自动封禁攻击、滥用或扫描服务器漏洞的 IP 地址。
  - 对外发请求提供 SSRF 防护。
  - 速率限制。
  - 上游 Stalwart 代码经过独立安全审计；本 fork 的改动尚未单独审计。
  - 内存安全（得益于 Rust）。
- **可扩展、高可用**：
  - 从小型部署到数千节点的大规模部署，都能平滑增长。
  - 以**容错**和**高可用**为设计目标，硬件或软件故障时以最小运维影响恢复。
  - 点对点集群协调，或使用 **Kafka**、**Redpanda**、**NATS**、**Redis**。
  - 分层缓存，快照可换出到磁盘、Redis 或 blob 存储。
- **认证与授权**：
  - **OpenID Connect** 认证。
  - OAuth 2.0 授权，支持[授权码](https://www.rfc-editor.org/rfc/rfc8628)与[设备授权](https://www.rfc-editor.org/rfc/rfc8628)流程。
  - OAuth scopes、已连接应用管理和[客户端 ID 元数据文档](https://datatracker.ietf.org/doc/draft-ietf-oauth-client-id-metadata-document/)。
  - 支持 **LDAP**、**OIDC**、**SQL** 或内置认证后端。
  - 基于时间的一次性密码双因素认证（`2FA-TOTP`）。
  - [Passkey（WebAuthn）](https://www.w3.org/TR/webauthn-3/)，无密码、抗钓鱼登录。
  - 应用专用密码（App Passwords）。
  - 角色与权限。
  - 访问控制列表（ACL）。
- **可观测性**：
  - 日志与追踪：支持 **OpenTelemetry**、journald、日志文件和控制台。
  - 集成 **Prometheus** 与 **OpenTelemetry** 的指标。
  - Webhook 事件驱动自动化。
- **Web 管理后台**：
  - 简体中文与 English 界面，可在用户菜单中随时切换。
  - 账户、域名、群组和邮件列表管理。
  - SMTP 队列管理，含外发 DMARC 与 TLS 报告。
  - 收到的 DMARC、TLS-RPT 和故障报告（ARF）的可视化界面。
  - 可配置邮件服务器的方方面面。
  - 自助服务门户：密码重置与静态加密密钥管理。

## 界面预览

Web 管理后台（简体中文，右上角用户菜单可切换 English）：

<img src="./img/admin-zh.png" width="860" alt="UUMail 悠邮管理后台：中文监听器（SMTP/IMAP/HTTP 等服务端口）管理界面" />

## 架构说明

关于协议支持、部署架构与许可取舍的中文说明，见 [UUMAIL-LICENSE-AND-FORK.md](./UUMAIL-LICENSE-AND-FORK.md)。

## 快速开始

一键安装（自动下载预编译二进制与中文 WebUI，创建 `uumail` 系统用户和 systemd 服务，开箱即用，无需本地编译）。前置依赖：`curl` 或 `wget`、`tar`、`zstd`（Debian/Ubuntu 可执行 `sudo apt-get install -y zstd`）：

```bash
curl -fsSL https://raw.githubusercontent.com/LeisureLinux/UUMail-Server/main/install.sh | sudo sh
```

安装后访问 `https://<你的服务器>/admin`，首次启动进入 bootstrap 初始化流程；管理后台右上角用户菜单可切换「简体中文 / English」。

脚本把二进制装到 `/usr/local/bin/uumail`，配置在 `/etc/uumail/config.json`，中文 WebUI 包在 `/etc/uumail/webui.zip`，日志在 `/var/log/uumail/`。

> 从上游 Stalwart 或旧版悠邮迁移数据时请注意：
> 1. 首次启动前在管理界面把 `Application.resourceUrl` 改为 `file:///etc/uumail/webui.zip`（bootstrap 默认值只在首次启动时写入）。
> 2. 悠邮改用了 `UUMAIL_*` 缓存键前缀，WebUI bundle 缓存、磁盘 swap 缓存和垃圾邮件训练模型不会沿用旧数据，会在启动后自动重建；垃圾邮件贝叶斯分类器需要重新训练。

## 支持

这是社区维护的独立 fork，问题请通过 [GitHub Issues](https://github.com/LeisureLinux/UUMail-Server/issues) 反馈。上游 Stalwart 的商业支持与企业版请自行联系 Stalwart Labs LLC。

## 与上游 Stalwart 的区别

悠邮是 [Stalwart](https://github.com/stalwartlabs/stalwart) 的独立 fork，为了得到一份**完全开源、无商业授权依赖**的邮件服务器，我们做了以下取舍：

| 项目 | 上游 Stalwart | 悠邮 UUMail |
|---|---|---|
| 许可 | AGPL-3.0 与 **SELv2 专有许可**双许可 | **纯 AGPL-3.0**，全部专有代码已移除 |
| 企业功能 | 含 license key、多租户、SCIM、AI 垃圾邮件过滤、仪表盘、实时追踪、分片/只读副本存储等 | 全部删除；不再需要 license key，无商业授权功能 |
| 默认编译 | `default = [..., "enterprise", ...]` | `default = ["rocks", "keep", "exchange"]` |
| 管理后台 | 运行时从 `stalwartlabs/webui` 下载 `webui.zip` | 内置本地 bundle，默认简体中文，可在用户菜单切换中英文 |
| 部署方式 | 提供 Docker 镜像与二进制脚本 | 仅二进制一键安装脚本，移除 Docker 相关文件 |
| 品牌 | Stalwart / Stalwart Labs LLC | 悠邮（UUMail），沿用 UUMail-Client 的品牌 Logo |

具体来说：

- 删除了 66 个纯 SEL 专有源文件与 2123 个企业代码片段（license key 校验、AI 分类、SCIM、多租户、分片存储、archived items 等）。
- 删除了 WebUI 中的 32 个企业功能源文件（实时仪表盘、Live Tracing）。
- 所有源文件的 SPDX 标记统一为 `AGPL-3.0-only`；所有 Cargo `enterprise` feature 已移除。
- 保留并增强了社区版功能：全协议支持、反垃圾邮件、加密、搜索、Web 管理等一应俱全。
- 管理后台新增简体中文（676 条文案完整翻译），并内置于发布包，开箱即用。
- 部署相关文件（CI、systemd/launchd 服务模板、安装脚本）全部改为 UUMail 品牌，移除 Docker 部署。

详细分析见 [UUMAIL-LICENSE-AND-FORK.md](./UUMAIL-LICENSE-AND-FORK.md)。

## 许可证

本项目全部源码采用 [GNU Affero General Public License v3.0](./LICENSES/AGPL-3.0-only.txt)（AGPL-3.0）授权。原有的 Stalwart Enterprise License v2（SELv2）专有代码已从本 fork 中彻底移除。每个源文件头部均按 [REUSE](https://reuse.software/) 规范标注许可。

## 版权

Copyright (C) 2020, Stalwart Labs LLC（上游代码）
Copyright (C) 2026, UUMail 悠邮贡献者（fork、本地化、企业功能移除与品牌化）
