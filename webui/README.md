<p align="center">
  <img src="../../img/uumail-app-icon.svg" width="112" alt="UUMail 悠邮 Logo" />
</p>

<h3 align="center">
  悠邮（UUMail）Web 管理后台 🛡️
</h3>

<br>

<p align="center">
  <a href="https://www.gnu.org/licenses/agpl-3.0"><img src="https://img.shields.io/badge/许可证-AGPL_v3-blue.svg?style=flat-square" alt="许可证：AGPL v3"></a>
</p>

悠邮 WebUI 是基于 schema 驱动的单页应用，用于管理 UUMail 邮件服务器。登录后从服务端 `/api/schema` 获取 JSON schema，动态生成所有表单、列表、导航和布局——没有硬编码的对象类型、字段名或布局。

> 本目录是从 [stalwartlabs/webui](https://github.com/stalwartlabs/webui) fork 而来，已移除企业版代码并完成简体中文本地化。

## 功能特性

- **Schema 驱动 UI**：所有表单、列表和导航由登录后获取的 JSON schema 生成。
- **JMAP 协议**：所有数据操作（查询、创建、更新、删除、blob 上传）使用 JMAP（RFC 8620）。
- **权限感知**：每个按钮、链接、字段和分区都遵循用户权限。
- **简体中文**：默认简体中文，用户菜单可切换 English；服务端 schema 字段也提供中文翻译。

## 开发

前置条件：

- Node.js 18 或更高版本
- 运行中的 UUMail 实例（用于 JMAP API 调用）

安装依赖：

```
npm install
```

### 环境变量

在根目录复制或编辑 `.env.development`：

```
VITE_API_BASE_URL=http://localhost:443
VITE_ACCESS_TOKEN=
VITE_OAUTH_SCOPES=
```

| 变量 | 说明 |
|---|---|
| `VITE_API_BASE_URL` | UUMail 服务器地址；开发环境用于所有 API 请求。生产构建为空时请求当前站点相对路径。 |
| `VITE_ACCESS_TOKEN` | 设置后跳过 OAuth 流程，直接用该 token 请求。仅用于本地开发测试。 |
| `VITE_OAUTH_SCOPES` | 可选的 OAuth scopes。 |

### OAuth 客户端 ID

OAuth 2.0 客户端 ID 不是构建时设置，而是在运行时从 `index.html` 的 meta 标签读取：

```html
<meta name="oauth-client-id" content="" />
```

服务端在返回页面时重写 `content` 属性，因此一份构建可用于任何部署。未配置时属性留空，后台回退到 `stalwart-webui`（兼容标识）。

### 开发模式跳过 OAuth

设置 `VITE_ACCESS_TOKEN` 为有效 token 可跳过登录页直接进入后台。token 可从 UUMail 服务器的 token endpoint 或 API key 获取。

```
VITE_ACCESS_TOKEN=your-bearer-token-here
```

### 启动开发服务器

```
npm run dev
```

默认地址 `http://localhost:5173`。

## 构建

```
npm run build
```

输出在 `dist/` 目录。本地预览：

```
npm run preview
```

或使用仓库提供的打包脚本生成 `webui.zip`：

```
./uumail-build.sh
```

## 支持

问题请通过 [GitHub Issues](https://github.com/LeisureLinux/UUMail-Server/issues) 反馈。

## 许可证

本项目（UUMail WebUI，fork 自 Stalwart WebUI）采用 [GNU Affero General Public License v3.0](./LICENSES/AGPL-3.0-only.txt)（AGPL-3.0）授权。所有专有的 Stalwart Enterprise License（SEL）代码已移除。每个源文件头部均按 [REUSE](https://reuse.software/) 规范标注许可。

## 版权

Copyright (C) 2024, Stalwart Labs LLC（上游代码）
Copyright (C) 2026, UUMail 悠邮贡献者（fork、本地化与企业功能移除）
