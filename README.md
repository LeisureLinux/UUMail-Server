<p align="center">
    <img src="./img/logo-red.svg" height="150">
</p>

<h1 align="center">
  悠邮（UUMail）
</h1>

<h3 align="center">
  为中小企业构建的单二进制全栈邮件服务器 🛡️
</h3>

<br>

<p align="center">
  <a href="https://github.com/LeisureLinux/UUMail-Server/actions"><img src="https://img.shields.io/github/actions/workflow/status/LeisureLinux/UUMail-Server/ci.yml?style=flat-square" alt="continuous integration"></a>
  &nbsp;
  <a href="https://www.gnu.org/licenses/agpl-3.0"><img src="https://img.shields.io/badge/License-AGPL_v3-blue.svg?label=license&style=flat-square" alt="License: AGPL v3"></a>
  &nbsp;
  <a href="https://github.com/LeisureLinux/UUMail-Server#readme"><img src="https://img.shields.io/badge/read_the-docs-red?style=flat-square" alt="Documentation"></a>
</p>

## 关于

**悠邮（UUMail）** 是为中小企业构建的单二进制全栈邮件服务器。它基于 [Stalwart](https://github.com/stalwartlabs/stalwart) 社区版 fork 而来，使用 Rust 编写，一个可执行文件即可提供完整的邮件与协作服务，无需依赖外部组件即可运行。

- **支持协议**：SMTP、IMAP4rev2 / IMAP4rev1、POP3、JMAP、ManageSieve、CalDAV、CardDAV、WebDAV，以及 Microsoft Exchange 协议族（MAPI over HTTP、EWS、Exchange ActiveSync 14.1 / 16.1、Autodiscover）。
- **内置功能**：AntiSpamming（DMARC / DKIM / SPF / ARC 邮件认证、DNSBL 黑名单、Pyzor、贝叶斯统计过滤、灰名单、钓鱼防护、发件人信誉）、全文搜索、Sieve 脚本、OpenPGP / S/MIME 加密、ACME 自动 TLS 证书、Web 管理后台（简体中文 / English）、OAuth 2.0 / OpenID Connect / LDAP / 两步验证 / Passkey 认证、Prometheus / OpenTelemetry 指标。
- **存储**：默认 RocksDB 单文件部署，另可选择 PostgreSQL、MySQL、SQLite、FoundationDB、S3、Redis 等后端。

## Features

The following features are inherited from the upstream Stalwart Community Edition. Enterprise-only features have been removed — see [与上游 Stalwart 的区别](#与上游-stalwart-的区别).

Key features:

- **Email** server with complete protocol support:
  - JMAP: 
    * [JMAP for Mail](https://datatracker.ietf.org/doc/html/rfc8621) server.
    * [JMAP for Sieve Scripts](https://www.rfc-editor.org/rfc/rfc9661.html).
    * [JMAP Object Metadata](https://datatracker.ietf.org/doc/html/draft-ietf-jmap-metadata-04) for e-mails, mailboxes, calendars, contacts, files and Sieve scripts.
    * [WebSocket](https://datatracker.ietf.org/doc/html/rfc8887), [Blob Management](https://www.rfc-editor.org/rfc/rfc9404.html) and [Quotas](https://www.rfc-editor.org/rfc/rfc9425.html) extensions.
  - IMAP:
    * [IMAP4rev2](https://datatracker.ietf.org/doc/html/rfc9051) and [IMAP4rev1](https://datatracker.ietf.org/doc/html/rfc3501) server.
    * [ManageSieve](https://datatracker.ietf.org/doc/html/rfc5804) server.
    * Numerous [extensions](https://stalw.art/docs/development/rfcs#imap4-and-extensions) supported.
  - POP3:
    - [POP3](https://datatracker.ietf.org/doc/html/rfc1939) server.
    - [STLS](https://datatracker.ietf.org/doc/html/rfc2595) and [SASL](https://datatracker.ietf.org/doc/html/rfc5034) support as well as other [extensions](https://datatracker.ietf.org/doc/html/rfc2449).
  - SMTP:
    * SMTP server with built-in [DMARC](https://datatracker.ietf.org/doc/html/rfc7489), [DKIMv2](https://datatracker.ietf.org/doc/draft-ietf-dkim-dkim2-spec/) (including post-quantum signatures), [DKIMv1](https://datatracker.ietf.org/doc/html/rfc6376), [SPF](https://datatracker.ietf.org/doc/html/rfc7208) and [ARC](https://datatracker.ietf.org/doc/html/rfc8617) support for message authentication.
    * Strong transport security through [DANE](https://datatracker.ietf.org/doc/html/rfc6698), [MTA-STS](https://datatracker.ietf.org/doc/html/rfc8461) and [SMTP TLS](https://datatracker.ietf.org/doc/html/rfc8460) reporting.
    * Automated DKIM key rotation and management.
    * Inbound throttling and filtering with granular configuration rules, sieve scripting, MTA hooks and milter integration.
    * Distributed virtual queues with delayed delivery, priority delivery, quotas, routing rules and throttling support.
    * Envelope rewriting and message modification.
  - Microsoft Exchange (drop-in replacement for Outlook and ActiveSync clients):
    * [MAPI over HTTP](https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-oxcmapihttp/d502edcf-0b22-42f2-8500-019f00d60245) for classic Outlook for Windows, in cached and online mode.
    * Exchange Web Services (EWS) for Outlook for Mac and Apple Mail, Calendar and Contacts.
    * [Exchange ActiveSync](https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-ashttp/4cbf28dc-2876-41c6-9d87-ba9db86cd40d) 14.1 and 16.1 for phones and tablets.
    * Autodiscover, global address list and offline address book.
- **Collaboration** server:
  - Calendaring and scheduling:
    - [CalDAV](https://datatracker.ietf.org/doc/html/rfc4791) and [CalDAV Scheduling](https://datatracker.ietf.org/doc/html/rfc6638) support.
    - [JMAP for Calendars](https://datatracker.ietf.org/doc/html/draft-ietf-jmap-calendars-32) support.
  - Contact management:
    - [CardDAV](https://datatracker.ietf.org/doc/html/rfc6352) support.
    - [JMAP for Contacts](https://datatracker.ietf.org/doc/html/rfc9610) support.
  - File storage:
    - [WebDAV](https://datatracker.ietf.org/doc/html/rfc4918) support.
    - [JMAP for File Storage](https://datatracker.ietf.org/doc/html/draft-ietf-jmap-filenode-17) support.
  - Sharing with fine-grained access controls:
    - [WebDAV ACL](https://datatracker.ietf.org/doc/html/rfc3744) support.
    - [JMAP Sharing](https://datatracker.ietf.org/doc/html/rfc9670) support.
- **Spam** and **Phishing** built-in filter:
  - Comprehensive set of filtering **rules** on par with popular solutions.
  - Statistical **spam classifier** with collaborative filtering, automatic training capabilities and address book integration.
  - DNS Blocklists (**DNSBLs**) checking of IP addresses, domains, and hashes.
  - Collaborative digest-based spam filtering with **Pyzor**.
  - **Phishing** protection against homographic URL attacks, sender spoofing and other techniques.
  - Trusted **reply** tracking to recognize and prioritize genuine e-mail replies.
  - Sender **reputation** monitoring by IP address, ASN, domain and email address.
  - **Greylisting** to temporarily defer unknown senders.
  - **Spam traps** to set up decoy email addresses that catch and analyze spam.
- **Flexible**:
  - Pluggable storage backends with **RocksDB**, **FoundationDB**, **PostgreSQL**, **mySQL**, **SQLite**, **S3-Compatible**, **Azure** and **Redis** support.
  - Full-text search available in 17 languages using the built-in search engine or via **Meilisearch**, **ElasticSearch**, **OpenSearch**, **PostgreSQL** or **mySQL** backends.
  - Text extraction and indexing of **PDF**, **Microsoft Office**, **OpenDocument**, **EPUB** and **RTF** documents.
  - Sieve scripting language with support for all [registered extensions](https://www.iana.org/assignments/sieve-extensions/sieve-extensions.xhtml).
  - Email aliases, mailing lists, subaddressing and catch-all addresses support.
  - Automated DNS management.
  - Automatic account configuration and discovery with [PACC](https://datatracker.ietf.org/doc/draft-ietf-mailmaint-pacc/), [autoconfig](https://datatracker.ietf.org/doc/draft-ietf-mailmaint-autoconfig/) and [autodiscover](https://learn.microsoft.com/en-us/exchange/architecture/client-access/autodiscover?view=exchserver-2019) for Exchange and Outlook clients.
  - Disk quotas per user.
- **Encryption** with **OpenPGP** and **S/MIME**:
  - Encryption at rest of each user's mailbox with their own OpenPGP key or S/MIME certificate.
  - Encryption gateway that encrypts outgoing mail for remote recipients, with opportunistic or required policies and no software needed on the sender's side.
  - Recipient key discovery from Web Key Directory, keys.openpgp.org, HKP keyservers and DNSSEC-validated OPENPGPKEY and SMIMEA records.
  - Key harvesting from S/MIME signatures and Autocrypt headers of authenticated incoming mail.
  - S/MIME certificate validation with bundled root certificates, custom trust anchors and revocation lists.
  - Post-quantum encryption with ML-KEM for both OpenPGP ([RFC 9980](https://www.rfc-editor.org/rfc/rfc9980)) and S/MIME ([RFC 9936](https://www.rfc-editor.org/rfc/rfc9936)).
  - OpenPGP v4 and v6 keys with RSA, ECDH (NIST P-256, P-384, P-521, Curve25519), X25519 and X448, and AES-OCB or AES-GCM authenticated encryption ([RFC 9580](https://www.rfc-editor.org/rfc/rfc9580)).
  - S/MIME with RSA (PKCS #1 v1.5 and RSA-OAEP), ECDH (NIST P-256, P-384, P-521), X25519 and X448 certificates, and AES-CBC or AES-GCM content encryption.
  - [Header protection](https://www.rfc-editor.org/rfc/rfc9788) with Subject hiding.
- **Secure and robust**:
  - Automatic TLS certificate provisioning with [ACME](https://datatracker.ietf.org/doc/html/rfc8555) using `TLS-ALPN-01`, `DNS-01`, `DNS-PERSIST-01` or `HTTP-01` challenges.
  - Blob store encryption with server-held AES-256-GCM or ChaCha20-Poly1305 keys, with key rotation and re-encryption of stored data.
  - Automated blocking of IP addresses that attack, abuse or scan the server for exploits.
  - SSRF protection for outbound requests.
  - Rate limiting.
  - Security audited (read the [report](https://stalw.art/blog/security-audit)).
  - Memory safe (thanks to Rust).
- **Scalable and fault-tolerant**:
  - Designed to handle growth seamlessly, from small setups to large-scale deployments of thousands of nodes.
  - Built with **fault tolerance** and **high availability** in mind, recovers from hardware or software failures with minimal operational impact. 
  - Peer-to-peer cluster coordination or with **Kafka**, **Redpanda**, **NATS** or **Redis**.
  - Tiered caching with snapshots that can be swapped to disk, Redis or the blob store.
- **Authentication and Authorization**:
  - **OpenID Connect** authentication.
  - OAuth 2.0 authorization with [authorization code](https://www.rfc-editor.org/rfc/rfc8628) and [device authorization](https://www.rfc-editor.org/rfc/rfc8628) flows.
  - OAuth scopes, connected applications management and [Client ID Metadata Documents](https://datatracker.ietf.org/doc/draft-ietf-oauth-client-id-metadata-document/).
  - **LDAP**, **OIDC**, **SQL** or built-in authentication backend support.
  - Two-factor authentication with Time-based One-Time Passwords (`2FA-TOTP`) 
  - Passkeys ([WebAuthn](https://www.w3.org/TR/webauthn-3/)) for passwordless, phishing-resistant sign-in.
  - Application passwords (App Passwords).
  - Roles and permissions.
  - Access Control Lists (ACLs).
- **Observability**:
  - Logging and tracing with **OpenTelemetry**, journald, log files and console support.
  - Metrics with **OpenTelemetry** and **Prometheus** integration.
  - Webhooks for event-driven automation.
  - Metrics with Prometheus integration.
- **Web-based administration**:
  - Simplified Chinese and English interface, switchable from the user menu.
  - Account, domain, group and mailing list management.
  - SMTP queue management for messages and outbound DMARC and TLS reports.
  - Report visualization interface for received DMARC, TLS-RPT and Failure (ARF) reports.
  - Configuration of every aspect of the mail server.
  - Self-service portal for password reset and encryption-at-rest key management.

## Screenshots

<img src="./img/demo.gif">

## 架构说明

关于协议支持、部署架构与许可取舍的中文说明，见 [UUMAIL-LICENSE-AND-FORK.md](./UUMAIL-LICENSE-AND-FORK.md)。

## 快速开始

一键安装（自动下载预编译二进制与中文 WebUI，创建 `uumail` 系统用户和 systemd 服务，开箱即用，无需本地编译）：

```bash
curl -fsSL https://raw.githubusercontent.com/LeisureLinux/UUMail-Server/main/install.sh | sudo sh
```

安装后访问 `https://<你的服务器>/admin`，首次启动进入 bootstrap 初始化流程；管理后台左上角用户菜单可切换「简体中文 / English」。

脚本把二进制装到 `/usr/local/bin/uumail`，配置在 `/etc/uumail/config.json`，中文 WebUI 包在 `/etc/uumail/webui.zip`，日志在 `/var/log/uumail/`。

> 从上游 Stalwart 迁移已有数据时，请在管理界面把 `Application.resourceUrl` 改为 `file:///etc/uumail/webui.zip`（bootstrap 默认值只在首次启动时写入）。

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
| 版权声明 | Stalwart Labs LLC | 保留上游归属；fork 及本地化改动遵循 AGPL-3.0 |

具体来说：

- 删除了 66 个纯 SEL 专有源文件与 2123 个企业代码片段（license key 校验、AI 分类、SCIM、多租户、分片存储、archived items 等）。
- 删除了 WebUI 中的 32 个企业功能源文件（实时仪表盘、Live Tracing）。
- 所有源文件的 SPDX 标记统一为 `AGPL-3.0-only`；所有 Cargo `enterprise` feature 已移除。
- 保留并增强了社区版功能：全协议支持、反垃圾邮件、加密、搜索、Web 管理等一应俱全。
- 管理后台新增简体中文（676 条文案完整翻译），并内置于仓库，开箱即用。

详细分析见 [UUMAIL-LICENSE-AND-FORK.md](./UUMAIL-LICENSE-AND-FORK.md)。

## License

本项目全部源码采用 [GNU Affero General Public License v3.0](./LICENSES/AGPL-3.0-only.txt)（AGPL-3.0）授权。原有的 Stalwart Enterprise License v2（SELv2）专有代码已从本 fork 中彻底移除。每个源文件头部均按 [REUSE](https://reuse.software/) 规范标注许可。

## Copyright

Copyright (C) 2020, Stalwart Labs LLC（上游代码）
Copyright (C) 2026, UUMail 悠邮贡献者（fork、本地化与企业功能移除）
