# AI Native 邮件系统 · Bot 邮箱与反垃圾设计（草案 v0.3）

> 目标域名：`freelamp.com`（wpad-02）、`yj777.cn`（mail2）
> 状态：待确认后实施

## 1. 名词

| 名词 | 含义 |
|---|---|
| **human mailbox** | 真实人类账号，如 `albertxu@freelamp.com`、`admin@yj777.cn` |
| **bot mailbox** | `bot-<username>-<nickname>@domain`，如 `bot-albertxu-editor@freelamp.com` |
| **owner** | bot 邮箱归属的人类账号，由名字第二段决定 |
| **AI Provider** | 某个域名的 LLM 接入配置（kind/host/key/models/limits） |
| **Bot Profile** | 某个 bot 的提示词 + 能力开关 |

## 2. 命名与归属规则

```
bot-<username>-<nickname>@<domain>
      └─ 必须对应已存在的 <username>@<domain>
```

- `<username>` 取 human 邮箱的 local part，必须精确匹配（大小写不敏感、归一化）
- `<nickname>` 用户自定义，`[a-z0-9][a-z0-9-]{0,30}`，同一 owner 内唯一
- 一个 human 最多 **5** 个 bot
- bot 邮箱**不能**自己登录：不设密码，`AccountType::Bot`，禁止 IMAP/SMTP/JMAP 认证
- bot 邮箱**不能**改 owner；只能由 owner 或管理员删除
- 删除 owner 时，其 bot 一并删除（或先转交，见 §8）

## 3. 权限矩阵（硬约束，服务端强制）

| 路径 | 允许 | 拒绝 |
|---|---|---|
| 外部 → `bot-*` | 仅当 `From` 的地址 == owner 地址 | 其余一律 `550 5.7.1 bot mailbox accepts mail from its owner only` |
| `bot-*` → 外部 | 仅当 `RCPT TO` == owner 地址 | 其余一律拒绝（bot 不能对世界发信） |
| `bot-*` → 同域其它 human | 拒绝 | — |
| `bot-*` → 同 owner 的其它 bot | 拒绝（避免 bot 互相刷 token） | — |
| human → 自己的 `bot-*` | 允许 | — |
| human A → human B 的 `bot-*` | 拒绝 | — |

补充：

- 校验点在 **SMTP 投递/提交阶段**（`crates/smtp/src/inbound` 的 RCPT 处理 + outbound 的 MAIL FROM 检查），不依赖 Sieve

### 实现落点（P2 进度）

| 规则 | 位置 | 状态 |
|---|---|---|
| 外部 → `bot-*` 仅 owner | `crates/email/src/message/delivery.rs` `deliver_message()` 收件人循环开头，返回 `550 5.7.1` | ✅ |
| owner 判定不依赖配置文件 | `common::ai::bot_owner()`，纯按地址解析 | ✅ |
| bot 账号不得登录（IMAP/SMTP/JMAP/POP3） | `crates/common/src/auth/authentication.rs` `authenticate()` 开头直接拒绝 | ✅ |
| `bot-*` 建号时校验格式/owner 存在/≤5 | `crates/jmap/src/registry/set.rs` 的 `ObjectInner::Account` 分支 → `validate_bot_account()` | ✅ |

“bot 不得登录”这条同时把“bot 只能发给 owner”堵上了：bot 无法提交邮件，唯一产出路径是服务端自己的 P3 生成器。

### P3 实现落点

| 环节 | 位置 |
|---|---|
| 投递成功后 spawn 后台任务（不阻塞 SMTP） | `crates/email/src/message/delivery.rs` |
| 读 profile / provider、拒环路、裁指令、调模型、造回信、投递 | `crates/email/src/message/bot.rs` |
| 回信构造 | `mail-builder`：`From: <nickname> <bot-…>`、`To: <owner>`、`In-Reply-To`、`Auto-Submitted: auto-replied`、`X-UUMail-Bot`、`X-UUMail-Bot-Owner` |
| 投递方式 | `email_ingest` 直投 owner 的 INBOX（不过 SMTP、不过 DKIM/spam） |

环路防护：输入带 `X-UUMail-Bot` 或 `Auto-Submitted` 则不回复 —— 两个 bot 不会对轰，out-of-office 不会被当成指令。

指令长度上限 12k 字符，回答上限 64k 字符（防止模型一次把邮箱填满）。

`replyMode` 现状：`reply` 已实现；`silent` 只记日志；`draft` 暂时等同 `reply`（草稿需要 owner 侧的可见邮箱列表，见 §8）。

建号校验降为低优先级的原因：即使存在一个没有 owner 的 `bot-x-y@domain`，投递规则仍要求发件人恰好是 `x@domain`，安全面不因此打开；剩下的只是命名/数量规范。
- bot 发出的邮件加头：`X-UUMail-Bot: bot-albertxu-editor`，便于审计与环路检测
- bot 自动回复不得再触发 bot（`Auto-Submitted: auto-replied` 且投递侧检测到自身 `X-UUMail-Bot` 即丢弃），防无限对轰

## 4. AI Provider（按域名）

**存储位置：`/var/lib/uumail/ai-bots.json`（`axu:axu 600`，服务需要可写；`UUMAIL_AI_CONFIG` 可改路径），不新增 registry 对象。**

原因：仓库里没有 schema 生成器（`crates/registry/src/schema/*.rs` 是上游外部工具生成后提交的，文件头写明 auto-generated）。手写新对象的 `Pickle`/`VERSION`/bitmap 有静默写坏 store 的风险，这台机器上跑着真实邮件，不值得赌。JSON 文件改动文件即生效（按 mtime 热加载），无重启。

字段（`providers[]`）：

| 字段 | 说明 |
|---|---|
| `id` | 唯一标识，bot 用 `providerId` 引用 |
| `description` | 显示名 |
| `domain` | 归属域名；空 = 全局可用 |
| `kind` | `openAi` / `anthropic` / `gemini` / `mistral` / `openRouter` / `openAiCompatible` / `ollama` |
| `host` | API base（省略则用 kind 的默认地址） |
| `apiKey` | 密钥；`ollama` / 本机服务可留空 |
| `modelChat` / `modelCheap` | 两个 model id |
| `maxTokens` | 单次回答上限 |
| `dailyRequests` / `dailyTokens` | 每 bot 上限，0 = 不限 |
| `showCost` | 是否对用户展示费用 |
| `enable` | 开关 |
| `allowHttp` | 允许 http（仅本机/内网服务） |

继承顺序：`bot.providerId` → 同域第一个启用项 → 全局启用项。

**为什么不复用客户端那套 `AssistProvider`**：客户端那套是"给人类用的写作/摘要助手"，协议面很大（`Assist/compose|summarize|spamCheck|extractEvents|usage` + `AssistLabel/*` + 流式 SSE + token 估算 + 同意管理）。bot 只需要"给一段提示词 + 一封邮件，拿回一段文本"，先把这条路打通，再回头兼容客户端协议。

## 5. Bot Profile

`bots[]`（同样在 `ai-bots.json` 里），一条记录对应一个 bot 账号：

| 字段 | 说明 |
|---|---|
| `address` | `bot-<owner>-<nickname>@domain` |
| `owner` | 归属人类邮箱，必须与 address 中的 `<owner>` 一致 |
| `nickname` | 与 address 中的 `<nickname>` 一致 |
| `providerId` | 覆盖域名默认 provider（可空） |
| `prompt` | 系统提示词 |
| `features` | 允许的动作集合（见 §6） |
| `contextLimit` | 附带多少历史邮件作为上下文（0-10，默认 3） |
| `enable` | 开关 |
| `replyMode` | `reply`（直接回信给 owner）/ `draft`（存草稿）/ `silent`（只记录） |

## 6. Bot 能力位（features）

| 位 | 行为 | 默认 |
|---|---|---|
| `reply` | 生成回信 | on |
| `summarize` | 总结收到的邮件/会话 | off |
| `extractTasks` | 从邮件里抽任务/日程 | off |
| `forward` | 把内容转发给 owner 指定的第三方 | **off，且需 owner 显式开启** |
| `label` | 给 owner 邮箱打标签（需要跨账号写权限，见 §8） | off |
| `webSearch` | 允许调用外部检索（需要额外 provider） | off |

**永远禁止**（即使开了 features）：删除邮件、修改 owner 的密码/设置、代表 owner 给第三方发信（除 `forward` 且 owner 显式允许的目标白名单外）、读取 owner 其它 bot 的内容。

## 7. 触发流程（最小可用闭环）

```
human --(指令)--> bot-albertxu-editor@freelamp.com
      |
      [SMTP 投递: 校验 From == owner]
      |
      存入 bot 的 Inbox
      |
      [投递后钩子] bot profile 命中 & enabled & 有 provider
      |
      组装: system=prompt, context=最近 N 封, user=本次指令正文
      |
      调 LLM (stream off, 一次性)
      |
      replyMode:
        reply  -> bot 以 bot-...@domain 身份回信给 owner
        draft  -> 存入 bot 的 Drafts，owner 通过共享邮箱可见（§8）
        silent -> 只落库
      |
      写用量: requests+1, tokens+=n
```

失败策略：provider 超时/报错 → 不重试超过 2 次，回一封说明失败的邮件给 owner（`X-UUMail-Bot-Error`），并计数熔断（同 bot 连续 3 次失败则 `enabled=false` 并通知 owner）。

## 8. 需要拍板的点

1. **bot 邮件 owner 怎么看到？**
   - (a) owner 收 bot 的回信（简单，零改动）
   - (b) 共享邮箱：bot 的 Inbox 挂到 owner 的 JMAP 会话（要动 `x:Account` 共享模型）
   - 建议先 (a)，(b) 二期

2. **bot 要不要能读 owner 的邮件？**
   - 若要 `summarize`/`label` 就要跨账号读权限，安全面明显变大
   - 建议一期只让 bot 看"owner 主动转发给它的内容"，不开跨账号读

3. **管理入口**
   - 一期：JMAP `x:AiProvider` / `x:BotProfile` 直接走管理 API（我可以给 CLI 脚本）
   - 二期：WebUI 加两个页面（工作量与后端相当）

4. **是否同时实现客户端那套 `urn:uumail:jmap:assist`**
   - 建议分开：先 bot（自研协议），再兼容客户端（实现 `docs/jmap-assist.md` 那套）

5. **域名边界**：`banka.internal` 这类演示域要不要也允许建 bot？（建议默认关，按域开关）

## 9. 分阶段实施

| 阶段 | 内容 | 风险 | 预估 |
|---|---|---|---|
| **P1** | `ai-bots.json` 配置模型 + 热加载 + LLM 客户端（`crates/common/src/ai/`） | 低 | ✅ 已完成 |
| **P2** | 命名/数量校验 + 权限矩阵（SMTP 拦截，最高风险，重点测） | 高 | ✅ 完成 |
| **P3** | `llm_prompt` 真正实现 + 投递后钩子 + 三种 replyMode | 中 | ✅ 已端到端验证 |
| **P4** | 用量/配额/熔断 + 审计头 + 环路防护 | 中 | ✅ 完成 |
| **P5** | WebUI 管理页（域名 provider、bot 列表、提示词编辑） | 低 | 2-3 天 |
| **P6** | 兼容 `urn:uumail:jmap:assist`（客户端写作/摘要助手） | 中 | provider 管理 + `Assist/compose` 已完成 |

P1-P3 就能跑通"给 bot 发指令、bot 回信"的端到端演示。

## 10. 安全红线

- bot 提示词里注入的邮件内容必须包裹在不可闭合的标签里（和客户端一样的做法）
- 模型**不获得任何工具**，只返回文本；所有动作由服务端按 `features` 执行
- API key 只存密文，日志与导出中脱敏
- 所有 bot 收发留审计：`X-UUMail-Bot`、`X-UUMail-Bot-Owner`
- 配额是硬闸：单 bot 日请求数、域名级总请求数都要有上限，防止提示词注入导致的成本爆炸

## 11. 首次端到端实测（wpad-02，2026-12-06）

配置：`/var/lib/uumail/ai-bots.json`（`root:axu 640`，服务以 `User=axu` 运行必须可读），
provider `wpad-local` → `http://127.0.0.1:7863/v1`（WorkBuddy2API），
`modelChat = cn:deepseek-v4.1-flash`、`modelCheap = cn:hy4flash-free`；
bot 账号 `bot-albertxu-editor@freelamp.com`（id `j`，无凭据）。

测试全部通过 LMTP（`127.0.0.1:24`）注入，因为它允许指定任意信封发件人：

| 用例 | 结果 |
|---|---|
| `albertxu@` → bot，正文"请写一封改期邮件…" | bot 回信进 albertxu 收件箱，英文正文正确，带 `Auto-Submitted: auto-replied` / `X-UUMail-Bot` / `In-Reply-To` ✅ |
| `simon@` → bot | 投递阶段拒绝，bot 收件箱 6→6 不变 ✅ |
| bot 账号 IMAP 登录 | `AUTHENTICATIONFAILED` ✅ |
| 带 `X-UUMail-Bot` 头的信 → bot | bot 收件箱 +1，**不产生回复**（环路防护）✅ |

排查中修掉两个真实 bug：

1. `email_ingest` 必须收 `message: Some(&parsed)`，传 `None` 会 `550 Failed to parse e-mail message`。
2. `ProviderKind` 的 serde camelCase 生成 `openAiCompatible`（大写 A），而按业界习惯写成
   `openaiCompatible` 会**静默**解析失败并回落成空配置 —— 表现为"发了指令没反应"。
   已给 `openai` / `openrouter` / `openaiCompatible` 三个变体加 `alias`，两种写法都接受。

## 12. 第二轮实测（2026-12-07）

**建号校验**（`x:Account/set`）：

| 输入 | 结果 |
|---|---|
| `bot-nobody-editor` | 拒绝：`A bot mailbox needs its owner, and nobody@freelamp.com does not exist.` ✅ |
| `bot-badname` | 拒绝：`A bot mailbox has to be named bot-<owner>-<nickname>@freelamp.com, not bot-badname.` ✅ |
| `bot-albertxu-second`（owner 存在、数量未满） | 创建成功 ✅ |

**用量与配额**（把 `dailyRequests` 临时设为 1）：

```
发送第 1 封 → 正常回信，/var/lib/uumail/ai-usage.json:
  {"bots":{"bot-albertxu-editor@freelamp.com":{"day":20793,"requests":1,"tokens":354,"failures":0}}}
发送第 3、4 封 → 均被拦，usage 保持 requests=1
服务端日志: "Bot bot-albertxu-editor@freelamp.com is not answering: it reached its daily request limit."
```

计数按 UTC 日切分（文件里 `day` 是自 epoch 起的天数），连续失败 3 次当天熔断。

## 13. P6 第一阶段：客户端 provider 管理（2026-12-07）

服务端现在宣告 JMAP capability `urn:uumail:jmap:assist`，并实现三个方法，桌面客户端自带的
「服务器 → AI 助手」页面因此可以直接增删改 provider：

| 方法 | 作用 |
|---|---|
| `AssistProvider/get` | 返回 `{id, name, kind, scope, baseUrl, hasKey, keyHint, model, fastModel, features, quota, connected}` |
| `AssistProvider/set` | `create`/`update`/`destroy`，写回 `ai-bots.json`（原子替换），删除 provider 时引用它的 bot 回退到域名默认 |
| `AssistProvider/models` | 实时列出该 provider 的模型（OpenAI 兼容 / Anthropic / Gemini 三种地址形态） |

session 里的 options：`{"features": {}, "mayAddProviders": true, "maxProviders": 10,
"maxInstructionChars": 2000, "maxTextChars": 20000}`。`features` 故意留空 —— 写作/摘要这些
页面按钮还没实现，但 provider 管理已经可用。

实测：`get` 返回 wpad-local（`hasKey=true`、`keyHint=…0d51`、quota 100/200000）；
`models` 列出 55 个模型；`set` 建/改名/删都成功且落盘，密钥提示只显示后 4 位。

配置随之搬到 `/var/lib/uumail/ai-bots.json`（`axu:axu 600`），因为服务以 `User=axu` 运行、
必须能写；路径由 `UUMAIL_AI_CONFIG` 指定（已写入 `/etc/uumail/uumail.env`）。

**已实现**：`Assist/compose`（非流式）。

客户端在 session 里没有 `streamUrl` 时会退回普通方法调用（它在 `assist/server.rs` 的
`stream_or_call` 里就是这么写的），所以先不做 SSE：一次请求、一次回答，页面只是少了逐字
出现的动画。`options.features` 现在只开 `{"compose": true}`；某个功能没开，客户端就不显示
对应按钮，所以没实现的按钮不会是个坏掉的陷阱。

`Assist/compose` 接受：`mode`(write|rewrite|adjust)、`instruction`、`preset`、`text`、
`subject`、`wantSubject`、`language`、`replyToEmailId`；返回
`{text, subject, providerId, providerName, model, usage:{tokens}}`。实测 write 写出完整英文
催款信、rewrite 把口语改成正式短句。`subject` 目前恒为 null（还没让模型生成标题）。

**尚未实现**（客户端会因此不显示这些按钮）：`Assist/summarize`、
`Assist/spamCheck`、`Assist/extractEvents`、`Assist/usage`、`AssistLabel/*`、`AssistSettings/*`、
SSE 流式回答。它们要的规范 `docs/jmap-assist.md` 不在此仓库，形状需从客户端反推。

## 14. 架构修正：服务端 AI 默认**不**接管客户端（2026-12-07）

第一版把 `urn:uumail:jmap:assist` 无条件宣告了，这是错的。客户端 `assist_ops.rs` 的判定是：

```rust
async fn assist_target(&self, account_id: &str) -> Result<Target> {
    if server::options(&client).is_some() {
        return Ok(Target::Server(client));   // 宣告即接管，没有中间态
    }
    Ok(Target::Device)
}
```

也就是说**宣告 capability 就等于把客户端自己配的 AI 全部废掉**。而客户端的 device 模式比服务端强：

- 每个功能（撰写/摘要/垃圾邮件/日程/标签）可以用不同的 provider 和模型
- 昂贵模型与廉价模型分开
- 自己设价格、自己算费用、token 估算与"今日剩余"
- 本地模型一键连接、按目的地保存同意

服务端目前只有一个 provider + 一个 model，且只实现了 `compose`。所以无条件宣告是**双重降级**：既抢走了配置自由，又给不出等价功能。

### 改成显式开关

`/var/lib/uumail/ai-bots.json` 顶层新增：

```json
{ "assistForHumans": false, "providers": [...], "bots": [...] }
```

| 值 | 行为 |
|---|---|
| `false`（默认） | 不宣告 `urn:uumail:jmap:assist`。客户端继续用它自己配的 AI provider，一切照旧。**bot 邮箱不受影响** —— bot 没有客户端，永远由服务端处理 |
| `true` | 宣告 capability。**从此该账号的客户端 AI 全部走服务端**：撰写、摘要、垃圾邮件检查、日程、标签都由服务端的 provider 回答，客户端里配的 key / 模型 / 价格不再生效 |

开关在**启动时**读取（配置构建阶段），改了要重启服务。

### 为什么 bot 不需要这个开关

`bot-*` 邮箱的整条链路（收信 → 校验发件人 → 调模型 → 回信）都在服务端，和客户端没有任何交集。它用的是服务端 provider 配置里属于该域名的那一份，用户根本感知不到。所以"启用 Bot 邮箱"和"服务端接管人类 AI"是两件事，不该共用一个开关。

### 下一步方向（需要客户端配合）

真正理想的形态是让客户端支持"按账号选择 AI 后端"（device / server），而不是"有 capability 就接管"。那需要改客户端，且服务端必须先把 `summarize` / `spamCheck` / `extractEvents` / 标签补齐到与 device 模式等价，否则切过去就是功能减少。当前阶段维持：**服务端 AI 默认关闭**。

## 15. 能力对等（推进中）

服务端的 AI 配置现在与客户端 device 模式对齐：

- provider 可以声明 `features: ["compose"]`（空 = 不限制），`provider_for_feature()` 按功能挑 provider
- `inputPricePerMillion` / `outputPricePerMillion`（USD / 百万 token），会出现在 `AssistProvider/get`
  里，客户端据此算费用
- session 的 `options.features` 不再写死，而是 **已实现 ∩ 该部署有可用 provider**；
  `AssistFeature::IMPLEMENTED` 目前只有 `compose`，所以 summarize/spamCheck/extractEvents/autoLabels
  会如实报 `false`，客户端就不会显示会失败的按钮

实测（`assistForHumans=true` 时）：
```
options.features: {"compose": true, "summarize": false, "spamCheck": false,
                   "extractEvents": false, "autoLabels": false}
provider: features=['compose']  in=0.14  out=0.28
```

### 还缺什么才算真正对等

| 项 | 状态 | 备注 |
|---|---|---|
| `Assist/compose` | ✅ | 非流式 |
| `Assist/summarize` | ⬜ | 需按 `emailId`/`threadId` 读库里正文 |
| `Assist/spamCheck` | ⬜ | 需读邮件 + 垃圾判定上下文 |
| `Assist/extractEvents` | ⬜ | 需读邮件正文（+图片文字） |
| `AssistLabel/*` | ⬜ | 最大的一块：建议、日志、应用、撤销 |
| `Assist/estimate` | ⬜ | 客户端悬停时的 token/费用预估 |
| 每功能独立 provider | 🟡 | 配置已支持，只有 compose 在用 |
| 快/慢双模型 | 🟡 | `modelChat` / `modelCheap` 已有，调用方还没按功能区分 |
| SSE 流式 | ⬜ | 客户端没有 `streamUrl` 时优雅降级为单次调用 |

## 16. AI 反垃圾第二道判定（2026-12-07 定案）

方向确认：**服务端不做客户端的摘要/翻译/标签**，那些留在客户端自己的 AI 里。服务端 AI 只用在
一件事上 —— **入站反垃圾的加强**，作为贝叶斯/规则打分之后的第二道判定。

### 位置

`crates/smtp/src/inbound/data.rs`，`SpamFilterAction::Allow(score)` 里、分数还没决定进 Junk 之前：

```
spam_classify()  →  score  →  [AI 第二道判定]  →  spam_result / RCPT_SPAM flag  →  投递到 Inbox 或 Junk
```

### 配置（`ai-bots.json` 顶层 `spam`）

```json
"spam": {
  "enable": false,
  "providerId": null,
  "minScore": 2.0,
  "maxScore": 12.0,
  "escalateAt": 0.75,
  "maxChars": 3000,
  "dailyRequests": 500
}
```

| 字段 | 含义 |
|---|---|
| `enable` | 默认 **false** |
| `minScore` | 低于此分的邮件不问模型（干净邮件不花钱） |
| `maxScore` | 高于此分贝叶斯已经确定，问了也没用 |
| `escalateAt` | `spam` 判决至少到这个置信度才动手 |
| `maxChars` | 模型读多少正文 |
| `dailyRequests` | 全部署每日请求上限（共用 `ai/usage.rs` 的计数，键 `spam-guard`） |

### 判定逻辑

1. 分数不在 `[minScore, maxScore)` 区间 → 不问
2. 超预算 → 不问
3. 问模型：系统提示要求**只回一个 JSON 对象** `{verdict, confidence, reason}`；解析时只要含 JSON
   对象就接受（模型偶尔会加客套话），非法/超范围一律当作没答
4. `verdict == "spam"` 且 `confidence >= escalateAt` → 把分数抬到 `spam_threshold + 0.5`，并加头
   `X-UUMail-AI-Spam: spam; confidence=0.87; reason=...`
5. 其余情况（含 `ham`）→ 分数与投递结果不变

### 硬约束（为什么这么设计）

- **只能抬高分数，不能降低**：AI 说 ham 不会把贝叶斯已判定的垃圾放回收件箱 —— 一期只做"抓漏"，
  不做"救误判"，因为漏放的垃圾代价远大于漏抓
- **永不删除、永不拒收**：最坏结果是邮件进了 Junk，用户拖回收件箱即可
- **默认关闭**，按域名/部署显式开启，且日请求上限硬性封顶
- 每次判定都写审计日志（`spam.classify` 事件带 `ai-spam`/`ai-ham` 与理由）

### 还没做

- **few-shot 历史样本**：用户在前端标记的 spam/ham 已经存成 `SpamTrainingSample`（贝叶斯在用），
  下一步可以把最近 N 条作为"这个用户认为什么是垃圾"的例子放进提示词，让判定贴合个人口味
- **把用户纠正反馈回去**：用户把 AI 判定的垃圾拖回收件箱，这条信号目前只喂贝叶斯，还没喂提示词
