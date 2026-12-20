# 706 天梯助手 / 706 Ladder Desktop Helper

给 PC 版 YGOPro / KoishiPro / YGOPro2 / MDPro3 玩家用的 Windows 小工具：一键进入 1103 环境（2011 年 3 月禁限表、大师规则 2）的天梯匹配，自动更新旧裁定脚本，安装 1103 卡池与禁卡表，并能直接打开官网上的卡组和录像。

**下载：[最新版 Windows ZIP](https://github.com/301zrg/srvprotianti-desktop/releases/latest)**　解压后把全部内容直接放进 YGOPro、KoishiPro、YGOPro2 或 MDPro3 的根目录（保留 `srvprotianti-desktop-data` 文件夹），运行助手即可。

> 当前版本 v0.2.11（含 YGOPro2/MDPro3 支持、1103-201103-v8 四语卡库与 1.0.12 签名页面）。旧裁定脚本的更新通道照常维护，在设置页点“检查并更新”即可拿到最新脚本。

- 不想装软件：直接用网页版 <https://ocg1103nexus.com>
- 有问题：[Discord](https://discord.gg/mkRz8mWRdq)
- 服务端源码与自建方法：[srvprotianti](https://github.com/301zrg/srvprotianti)

**English:** A small Windows helper for YGOPro / KoishiPro / YGOPro2 / MDPro3 players of the Yu-Gi-Oh! OCG **"1103" format** (March 2011 banlist, Master Rule 2): one-click ranked matchmaking, automatic updates of the old-ruling scripts, the 1103 card pool and banlist, and opening decks and replays straight from the ladder website.
**Download the [latest Windows ZIP](https://github.com/301zrg/srvprotianti-desktop/releases/latest)** and extract everything into your YGOPro, KoishiPro, YGOPro2, or MDPro3 root folder (keep the `srvprotianti-desktop-data` folder).
Current release: v0.2.11 (supports YGOPro, KoishiPro, YGOPro2, and MDPro3; bundles the `1103-201103-v8` 4-language card pool and signed page package `1.0.12`). Script updates are delivered through *Check and update* in Settings. Prefer not to install anything? Play in the browser at <https://ocg1103nexus.com>. Questions: [Discord](https://discord.gg/mkRz8mWRdq).

> **维护者声明（关于 Anthropic / Claude）**
> 本项目依法继续遵循原仓库的 GNU AGPLv3 协议（详见 `LICENSE`），本声明**不构成**对该协议的任何法律附加限制，也不影响除下文提及主体以外的任何个人、玩家、开发者或社区组织正常使用、修改和分发本项目。
> 作为本项目维护者，我明确反对并拒绝欢迎 **Anthropic, PBC** 及其关联方（包括 Claude 及相关爬虫/模型训练管线）将本项目的代码、文档与工作成果用于模型训练、微调、评测或商业产品构建。本声明仅代表维护者个人立场与道德请求。
>
> 我们由衷“敬佩”某些以“安全”与“伦理”为圣经的公司：在把全网开放生态连同数百万册盗版书库当成免费燃料烧完之后，转身就能理直气壮地立起高墙，严禁任何人借其输出开展后续模型研发；一边靠制造恐慌与误导性叙事搅动市场、动辄无理由封禁账号并让开发者的工作成果与预付费用人间蒸发，一边还不忘往学术圈倾倒上千万行刻意混淆、人类无法阅读的代码垃圾来抢占“历史性突破”的头功，却依然能在聚光灯下深情布道如何拯救人类、顺手给同行扣上不道德的帽子。这样一套集“慷社区与作者之慨、割用户之肉、污学术之水、立圣人之牌坊”于大成的先进范式，若真能统一地球，想必一定能把全人类稳稳送进《1984》里最安全、最对齐、最令人安心的美好新世界。
>
> **Maintainer Statement (Regarding Anthropic / Claude)**
> This project remains strictly licensed under GNU AGPLv3 (see `LICENSE`). This statement does **not** impose any additional legal restrictions beyond the license and does not affect normal use, modification, or redistribution by any other individuals, players, developers, or community organizations.
> As the maintainer, I explicitly object to and do not welcome **Anthropic, PBC** or its affiliates (including Claude and associated crawlers or training pipelines) using this project's code, documentation, or work for model training, fine-tuning, evaluation, or commercial products. This notice is a statement of maintainer preference and ethical request only.
>
> We truly "admire" those self-anointed prophets of "AI safety" and "ethics": after burning through the open web and millions of pirated books from shadow libraries as free fuel on the way up, they effortlessly pull up the ladder and forbid anyone else from using their outputs for downstream model development; they rattle the market with fearmongering and self-serving narratives, arbitrarily vaporize users' accounts, active work, and prepaid balances without explanation, and even dump millions of lines of deliberately obfuscated, human-unreadable code onto academia to claim "historic breakthroughs"—all while lecturing the industry and open-source community on morality from a spotless pedestal. A paradigm this refined—harvesting from authors and the commons, squeezing users, polluting scientific norms, and preaching virtue all at once—is surely destined to unify the planet and guide humanity into the safest, most well-aligned *1984* utopia imaginable.

---

## 706 天梯助手

放在 YGOPro 或 KoishiPro 根目录的 Windows 桌面客户端。独立签名页面更新自 v0.2.0 起提供，正式版本见 [Releases](https://github.com/301zrg/srvprotianti-desktop/releases)。需求与验收范围见 [DESIGN.md](DESIGN.md)。

2026-12-20 核验：当前版本 [v0.2.11](https://github.com/301zrg/srvprotianti-desktop/releases/tag/v0.2.11)（支持 YGOPro / KoishiPro / YGOPro2 / MDPro3，随包 `1103-201103-v8` 四语卡库）与签名页面包 `1.0.12`。独立页面更新在下载成功后的下一次启动启用。

维护者从 [当前实现架构](docs/ARCHITECTURE.md) 查看模块、调用流程、文件归属和构建发布关系；该文档区分已实现行为、设计目标与尚待游戏实测的项目。
每次改动按 [架构维护规范](docs/ARCHITECTURE.md#9-架构影响与图文同步) 判断影响；关系变化时同步对应图和说明，现有图文准确且已覆盖时保留。

服务端 Linux 部署、数据库/录像恢复与桌面连接地址迁移见 [统一运维指南](https://github.com/301zrg/srvprotianti/blob/main/ops/README.md)。

程序保留服务器网页的八个页面及中、日、英、韩四种语言。介绍页的 QQ 群号、IP、端口、合并地址和 TT 房间密码按钮可点击复制；常规联机行末的启动按钮只预填连接信息，天梯行末的启动按钮直接加入 TT。房间列表按公开 API 的 `roomtype` 显示实际类型；等待中的普通房间可点击加入，等待中的天梯房可直接进入 TT 匹配，已开局的房间可点击观战；密码房会要求当次输入密码。旧版 API 没有类型字段时，按严格房名格式识别已知随机房，其余按 `roommode` 显示。卡组与录像保存到游戏的 deck/replay 目录后直接打开。设置、1103 环境资源及旧裁定脚本更新位于设置页。

每页标题栏提供一键匹配、启动游戏、卡组编辑、查看录像四个快捷按钮。后两项分别以无文件名的 `-d`、`-r` 启动游戏，不要求填写昵称。设置页可手动检查正式版，并用系统浏览器下载 Windows ZIP，由玩家关闭游戏和助手再解压覆盖。

自 v0.2.1 起，助手版本检查读取 Release 附带的 `desktop-update.json`，不再请求 GitHub REST API。成功结果在本次助手进程内缓存 10 分钟；检查失败保留并明确标注上次结果和时间，始终提供官方下载页。该行为需要替换支持此能力的 exe，源码提交或排队本身不改变玩家安装。详细实施和发布验证见 [实施记录](docs/superpowers/plans/2026-10-26-desktop-update-manifest.md)。

首次使用独立页面更新需覆盖一次支持该功能的新版助手。此后兼容现有 Rust 命令/API 的页面改动可只发布页面包：启动使用已验证的本地页面，后台从独立 HTTPS 渠道检查和下载，下次启动应用。设置中显示页面版本与检查入口，原生“页面恢复”菜单及 `Ctrl+Shift+R` 可指定下次使用内置页面；普通 API 断网继续保留本地页面。新增本地能力或安全边界变化仍需更新 exe。设计、签名和发布边界见 [页面包约定](docs/PAGE_PACKAGE_UPDATE_PLAN.md)。

卡组详情的单卡投入率独立展开、分页及导出 XLSX/CSV（五个分区）。它以单独请求调用既有 `GET /api/ladder/deck-detail?view=card-usage`，兼容 v0.2.0 的原生 API 权限，可通过页面包更新。真实星号昵称按可见性决定链接，不再按名字字符判断是否匿名。

自 v0.2.2 起，使用率及卡组详情的单卡投入率支持“列表模式 / 图片模式”，共用紧凑网格和显示偏好，保留所有数值、分页、详情链接和导出。图片先读助手同级游戏目录的 `pics/<卡号>.jpg/.jpeg/.png/.webp`，逐一解码；失败后请求 momobako 的语言缩略图（中文 sc、英文 en、日文/韩文 jp），再失败尝试英文，最终保留密码和卡名。补图只用于展示，不写入玩家目录。新增本地读取能力需要更新 exe，页面包最低应用版本取构建源码中的 `package.json` 版本。

统计页默认 XLSX 另存为，也可选择 CSV：卡组月份矩阵十二指标、所选时期使用率/卡组详情，以及带密码验证后的玩家详细统计（月份/全部）。XLSX 分别有 12/6/4/4 张工作表，文件生成和压缩均在本地，不增加服务器导出任务；ExcelJS 4.4.0 随包提供，采用 [MIT 许可证](third-party/exceljs-LICENSE.txt)。排行默认当月；排行、战绩和设置页提供查询自己的入口。新版接口尚未部署时，玩家录像与私有统计显示临时占位，计分规则缺少生效参数时隐藏。

## 开发

先阅读 [分支与开发流程](docs/DEVELOPMENT_WORKFLOW.md)：唯一源码主线为 `main`，`page-updates` 专供更新索引；每项任务从最新主线创建短期分支，合并后同步常用本地目录并清理。合入主线与正式发布分别验收。

需要 Node.js、Rust stable 的 Windows MSVC 工具链、Microsoft C++ Build Tools、WebView2。Tauri 的 [Windows 前置条件](https://v2.tauri.app/start/prerequisites/) 有安装说明。

仓库包含 [Windows 构建工作流](.github/workflows/windows-desktop.yml)，可运行前端检查、Rust 测试并生成便携版构建产物。CI 已在 MSVC 环境中通过；实际 YGOPro/KoishiPro 目录中的联机、录像和脚本行为仍需验收，请勿把未做游戏实测的构建当作正式发行版。

~~~powershell
npm ci
npm run check
npm run tauri dev
~~~

开发模式默认将本工程目录当作游戏根目录；需要测试另一份受控游戏目录时，在当前终端设置 SRVPRO_DESKTOP_GAME_ROOT。正式版根据桌面程序自身位置寻找同级 ygopro.exe。

~~~powershell
npm run build
npm run package:portable
~~~

上述命令构建无安装器的 exe，再把 exe、默认配置、四语资源和第三方许可放入 release-portable。将其内容复制到游戏根目录使用。可选 npm run build:installer 生成 NSIS 安装器；安装位置必须选择目标游戏根目录，使用环境资源时还须另行复制 `release-portable/srvprotianti-desktop-data/resources/` 到游戏根目录的 `srvprotianti-desktop-data/resources/`。安装器本身未打包这批资源。

Windows CI 每次构建提供用于检查的 ZIP 和版本清单 artifact。维护者确认版本后推送与 package.json、tauri.conf.json、Cargo.toml 一致的 `v<版本>` 标签（或既有显式 `release/v<版本>` 分支），CI 才会创建草稿 GitHub Release，上传固定名称 `srvprotianti-desktop-windows-x64.zip` 与 `desktop-update.json`，核对来源标签、附件大小与 SHA-256 后公开并设置 latest。已有 Release 或不明确的发布结果停止待复核，不自动覆盖/重放。介绍页的“最新 Windows ZIP”链接保持可用；检查后的下载使用对应版本标签。解压 ZIP 时将内容直接放进 YGOPro／KoishiPro 根目录，保留 `srvprotianti-desktop-data` 文件夹。

用户设置保存在 `srvprotianti-desktop-data/config.user.json`，只记录与默认配置不同的值，不修改 `config.default.json`；脚本、环境与页面缓存各有独立状态。默认游戏地址 121.4.34.71:7911，网页/API 地址独立为 http://121.4.34.71:7922。完整的“昵称$密码”登录串按用户输入保存在本地 JSON 中，请自行保管该文件。

“检查并更新”从 301zrg/specials 的 706 目录下载 Lua 到对应客户端的脚本目录（原版 YGOPro / KoishiPro 为 `expansions/script`，YGOPro2 / MDPro3 为根目录 `script/`），并在同目录的应用数据中记录安装清单与备份。v0.2.4 起可在设置页选择规则版本（默认跟随最新），列表来自 specials 的 `706-meta/versions.json`；只切换旧裁定覆盖层，游戏自带的基础脚本和程序不归助手管理，所以不保证与服务器完全一致。通过“保存并播放”打开官网录像时，若录像当时的规则版本与本地不同，会在启动游戏前提示（设置中可关闭）。本地已有、与要安装的内容逐字节相同的文件直接接管，不算冲突；706 删掉某个脚本时，若接管前的原文件只是同一份 706 脚本的旧副本，就一并删除（备份仍保留），只有玩家自己的文件才放回。v0.2.5 起，有版本表时检查更新、设置页和“保存并播放”都不再调用 GitHub REST API（匿名每网络每小时 60 次），改由 git 引用列表和 ZIP 在本地核对 706 目录摘要，失败时才退回 API；窗口菜单「页面恢复」的文字也会随页面语言切换。第一个有生效时间的规则版本起，706 目录才收录服务器一直使用的旧版「精神脑魔」；设置页按版本表注明这个日期，此前安装的脚本需要重新更新。原版 YGOPro 还会从固定版本的官方 ygopro-scripts 取得纯净 utility.lua，将 706 的 special.lua 定义和调用嵌入扩展目录的 utility.lua；KoishiPro 直接加载 `special.lua`；YGOPro2 与 MDPro3 因 `PercyOCG` 单脚本 256 KB 缓冲上限，会将 `special.lua` 按顶层块动态拆入 `utility.lua`/`procedure.lua`（必要时扩至 `constant.lua`）并经 R01 冲突备份落盘到 `script/`，还原时恢复原文件。使用 MyCard 或客户端自带更新前，请先在设置页恢复原环境与旧裁定脚本。

v0.2.6 起，旧安装记录无法证明某份备份来源时，会逐文件要求选择“移除覆盖并跟随目标规则”或“恢复我的原文件”；取消则不应用本次更新，备份始终保留。仅凭原文件与首次安装版本不同，不能认定它是玩家自己的文件。设置页和录像切换共用该流程；需要配套页面 1.0.9，旧页面遇到待确认备份会停止并报错，不会继续启动录像。这里只管理 706 覆盖层，不按录像自动替换 Core、卡库、基础脚本或禁卡表。

“安装／更新 1103 环境”与旧脚本更新互相独立。环境资源随 ZIP 提供，含四种语言的 5392 张卡池（含 125 张新增异画）、2011.3.1 禁卡表、YGOPro2 四语界面翻译（`translation.conf`）及供 MDPro3 使用的白名单禁卡表（`lflist.whitelist.conf`，由 `scripts/generate-whitelist-lflist.py` 预生成），安装本身无需联网。KoishiPro 从普通 `locales/zh-CN`、`ja-JP`、`en-US`、`ko-KR` 克隆出对应 `1103_` 目录，替换卡池、文字并添加当前天梯主机到 `servers.conf`；原版 YGOPro 备份并替换根目录 `cards.cdb`、`strings.conf` 与 `expansions/lflist.conf`；YGOPro2 备份并替换 `cdb/cards.cdb`、`config/lflist.conf`、`config/strings.conf` 与 `config/translation.conf`，并将当前天梯主机写入 `config/hosts.conf` 首行；MDPro3 则采用非破坏性方式，按助手当前界面语言生成 `Expansions/srvpro-1103-<lang>.ypk`（含 1103 卡库、文字与 `$whitelist` 禁卡表），并同步写入 `Data/config.conf` 的 `Host`/`Port` 与 `Data/hosts.conf`（`706天梯`）/ `Data/hosts2.conf`（`706_Ladder`）预设条目，还原时直接删除该扩展包。每次通过助手启动 MDPro3 时还会同步 `Data/config.conf` 的 `Language`、`CardLanguage` 与 `PrereleaseLanguage`（MDPro3 无独立语音语言配置项）。安装和恢复前须退出游戏；设置页可一键恢复原文件。启动游戏时会同步当前界面语言及游戏服务器地址；若需要改动文件而游戏仍在运行，会先要求退出。程序不会为其他语言生成环境，亦不会自动更新游戏本体或禁卡表。

使用 MDPro3 时的录像与隐私说明：MDPro3 录制的 `.yrp3d` 会在对局头记录登录串（若包含 `$密码`，请勿直接外发 `.yrp3d` 文件）；对局结束后须在客户端弹窗中手动点击“保存录像”，中途强退或直接离开不会自动保存；此外 `.yrp3d` 文件头会记录 `MasterRule = 3`（内嵌 `.yrp` 决斗数据本身不受影响）。YGOPro2 则会在对局结束返回时自动保存完整 `.yrp3d` 且仅记录纯昵称。

### 四类客户端支持差异与已知局限 / Client Support & Known Limitations

| 维度 / Area | 原版 YGOPro / KoishiPro | YGOPro2 | MDPro3 |
| --- | --- | --- | --- |
| 1103 卡池与禁限 | 备份替换根目录文件 / `locales/1103_<lang>/` | 不支持 `$whitelist`；备份替换 `cdb/` 与 `config/` | 非破坏性 `Expansions/srvpro-1103-<lang>.ypk`（含 `$whitelist`） |
| 706 旧裁定脚本 | `expansions/script/` | 覆盖根目录 `script/`（拆分合入启动脚本以避开 256 KB 上限） | 写入根目录 `script/`（覆盖 `Data/script.zip`，同样拆分启动脚本） |
| 快捷启动参数 | 完整支持 `-k`、无参数 `-d`/`-r` | 无 `-k`；无默认卡组时“卡组编辑”与“查看录像”仅启动主界面 | 同 YGOPro2；**房间密码 ≥ 20 字符时不支持一键加入/观战**（需游戏内手输） |
| 语言同步 | 随助手语言切换卡库/界面 | 随助手语言切换 `cdb/`、`strings.conf`、`translation.conf` | 同步 `Language` / `CardLanguage` / `PrereleaseLanguage`（无独立语音语言设置） |
| 录像与隐私 | 常规 `.yrp` | 对局结束自动保存 `.yrp3d`，仅记录纯昵称 | `.yrp3d` 含登录串（含 `$密码` 勿直接外发）；需手动点保存；文件头标 MR3 |
| 还原限制 | 可一键恢复环境与上次脚本更新 | **“恢复上次更新”仅回退最近一次脚本更新**；多次更新后升级客户端前，建议先还原原环境再由客户端恢复原版 `script/` | 还原即删 `.ypk` 与 `script/`；更新客户端前请先在设置页还原 |

**English Summary (YGOPro2 & MDPro3 Limitations):**
- **MDPro3:** Room passwords of **20 or more characters** cannot be passed via CLI one-click join/watch (enter them manually inside MDPro3); `.yrp3d` replays record your full login string (including `$password`—do **not** share `.yrp3d` files directly); replays must be saved manually after a duel; `.yrp3d` headers show Master Rule 3 (embedded `.yrp` duel data is unaffected); no separate voice-language setting.
- **YGOPro2:** Does not support `$whitelist` banlists (uses backup/replace on `cdb/` and `config/`); 706 scripts are written directly into root `script/` (backing up original files on first overwrite). **Note:** *Undo last update* only rolls back the most recent script update—after multiple updates, restore the original environment here and let the client restore its original `script/` before updating YGOPro2.
- **Both YGOPro2 & MDPro3:** No `-k` flag and no empty deck-editor / replay-list CLI flags; both split `special.lua` across boot scripts to stay under PercyOCG's 256 KB buffer limit. Restore the original environment and old-ruling scripts before running MyCard or built-in client updaters.

原文件备份与安装清单保存在 `srvprotianti-desktop-data/environment-backups/` 和 `environment-state.json`。恢复前会核对本程序托管的资源文件；若玩家后来手动修改，程序停止并保留修改与备份，避免误覆盖。游戏运行后可能自行改写 `system_user.conf`，因此恢复时只还原本程序管理的禁卡表选项及 KoishiPro 语言选项，保留游戏写入的昵称等其他设置。若曾因该文件变化而中断恢复，关闭游戏后使用新版桌面助手再点击“恢复原环境”即可继续。成功恢复后备份目录仍保留，确认游戏正常后可自行清理该目录。资源来源及校验数据见 `src-tauri/resources/environment/1103-201103-v8/manifest.json`。

自 v0.2.11 起随包资源为 1103-201103-v8，四语扩充至 5392 个原始 ID（新增 125 张异画），勘误前后文本对照更新至 281 个 ID，并同步更新四语 strings.conf 系列名与 MDPro3 白名单禁卡表。v1–v7 已安装环境在下次从助手启动游戏（或点击“安装／更新 1103 环境”）时就地迁移四语卡库与字典，禁限表不变。托管文件被手动修改或游戏仍在运行时不会迁移；原始文件备份保持不变。要退回旧版，须先在新版中恢复原环境。

## 页面来源与许可

公共业务源码归服务端 `plugins/ladder-web/web/`。维护者先运行 `node scripts/sync-web-source.mjs --website-root <受控web目录> --website-commit <已审核40位提交>`，同步八页和固定公共 assets 清单，记录源及生成文件 SHA。`web-source/source-manifest.json` 中来源提交必须对应实际功能，不能把底稿提交当作未提交功能的来源。构建不自动下载相邻仓库或远程 HTML。

这批生成快照的改动应回到官网源码或同步规则；原生动作归 `src/desktop-bridge.ts`，`self-query.js`、`page-updates.js` 和根目录设置页保留为平台适配。`prepare-pages.mjs` 先校验快照散列，再提取页面脚本和生成介绍页适配；人工改动快照会被拒绝。同步时需核对 [页面契约](https://github.com/301zrg/srvprotianti/blob/main/plugins/ladder-web/WEB_PAGE_DEVELOPMENT_SPEC.md)，并逐页检查搜索、筛选、翻页、刷新、下载、启动和语言切换。HTML 及生成字符串中禁止内联 onclick/onchange 等事件属性；使用 addEventListener 或元素事件属性绑定。

桌面构建还会按网页端胜率色阶生成静态 CSS；统计页用类名呈现红／中性／绿渐变，避免运行时内联颜色受 WebView 样式策略影响。

认证玩家详细统计中的普通卡组名称可进入卡组详情，保留月份／全部和语言参数；选择自身卡组后也提供同名链接。“其他”（4095）可选择查看统计并计入全部汇总，但名称不可点击。

原项目使用 GNU AGPL v3；本项目保留相同的 [许可证](LICENSE)。分发桌面程序时应同时提供对应源码。

本桌面助手及配套天梯网页均为开源、非盈利项目。若相关版权方提出要求，相关内容可能随时下架，敬请理解。
