# YGOPro2 与 MDPro3 客户端支持实施方案

> 创建日期：2026-12-19 · 基线：`main` (`4cadb51`) · 任务分支：`feat/ygopro2-mdpro3-support`
> 遵循规范：[DEVELOPMENT_WORKFLOW.md](../../DEVELOPMENT_WORKFLOW.md)、[ARCHITECTURE.md](../../ARCHITECTURE.md)。本文只做施工方案与验收门禁，不自动触发版本升级或正式发布。

**Goal:** 在完全保持现有原版 YGOPro 与 KoishiPro 行为零回归的前提下，让 `srvprotianti-desktop` 支持将 EXE 直接放入 **YGOPro2** 或 **MDPro3** 根目录使用，覆盖自动识别、启动联机/组卡/录像、本地卡图读取、706 旧裁定脚本安装与还原、以及 1103 卡池/禁限环境切换与还原。

**Tech Stack:** 现有 Rust/Tauri 2（`zip 0.6.6` 等现有依赖，**不新增 `rusqlite` 或任何新的 Cargo/npm 依赖**）、TypeScript、plain HTML/JS。

---

## 1. 已验证的客户端底层差异与硬约束

以下结论均已在本地实机（`F:\MyCardLibrary\ygopro2` 与 `F:\MyCardLibrary\mdpro3` v1.4.2）通过程序集检查及 `ocgcore.dll` 实测验证：

| 维度 | 原版 YGOPro | KoishiPro | YGOPro2 | MDPro3 (v1.4.2) |
| --- | --- | --- | --- | --- |
| 默认可执行文件 | `ygopro.exe` | `ygopro.exe` | `YGOPro2.exe` | `MDPro3.exe` |
| 目录特征 | `ygopro.exe` | `locales/` | `YGOPro2.exe` / `YGOPro2_Data/` + `config/config.conf` | `MDPro3.exe` / `MDPro3_Data/` + `Data/config.conf` |
| 命令行参数 | `-n -h -p -w -j -d -r -s -k` | 同左 | `-n -h -p -w -j -d -r -s`（**无 `-k`**） | `-n -h -p -w -j -d -r -s`（**无 `-k`**） |
| 本地卡图目录 | `pics/`、`expansions/pics/` | 同左 | `picture/card/`、`expansions/pics/` | `Picture/Art/` |
| 卡组 / 录像目录 | `deck/`、`replay/` | 同左 | `deck/`、`replay/` | `Deck/`、`Replay/`（Windows 不区分大小写） |
| 禁卡表白名单 `$whitelist` | 不支持 | 不支持 | **不支持**（`Assembly-CSharp.dll` 无 whitelist 实现） | **原生支持**（组卡器按 `$whitelist` 过滤卡池，实机已验） |
| 1103 环境切换方式 | 备份并替换根目录 `cards.cdb` / `lflist.conf` / `strings.conf` | `locales/1103_<lang>/` + 切 `system.conf` | 备份并替换 `cdb/cards.cdb`、`config/lflist.conf`、`config/strings.conf` | **非破坏性 `Expansions/` `.ypk`**：生成 `Expansions/srvpro-1103-<lang>.ypk`（含 1103 `cards.cdb`、`strings.conf`、`$whitelist` 版 `lflist.conf`）；还原直接删包 |
| 706 脚本加载与覆盖 | `expansions/script/` + 合并 `utility.lua` | `expansions/script/` + 原生加载 `special.lua` | 待 Task 0 实机核验 `expansions/script/` 优先级，否则走 `script/`（带备份） | **必须走根目录散装 `script/`**（`ZipManager` 先载 `Data/script.zip` 且 first-in-wins，`.ypk` 无法覆盖已有脚本） |
| `ocgcore.dll` + `PercyOCG` 脚本硬约束 | 无 256 KB 限制 | 原生加载 `special.lua` | **256 KB (`262,144 B`) 单脚本缓冲上限**；初始化期间禁用 `Duel.LoadScript` | **256 KB (`262,144 B`) 单脚本缓冲上限**；`create_duel` 期间调用 `Duel.LoadScript` 会直接崩溃；仅原生加载 `constant.lua` → `utility.lua` → `procedure.lua` |

**核心已验证方案（MDPro3 实机录像零报错通过）：**
- 对于 `PercyOCG` 引擎客户端（MDPro3，以及 YGOPro2），**不调用 `Duel.LoadScript`**，将 `special.lua` 按顶层 `do ... end` 块边界自动拆分合入 `utility.lua`（前半段 + `Auxiliary.EP`）和 `procedure.lua`（`rawCatalog` 段 + `Auxiliary.PreloadUds()`），并在必要时去除基础 `procedure.lua` 的纯整行注释与空行，确保写入的每一个 `.lua` 文件严格 `< 262,144` 字节（设置安全告警/硬失败阈值 `<= 260,000` 字节，防止静默引入闪退）。

---

## 2. 全局约束与不变量

1. **原版 YGOPro 与 KoishiPro 零回归**：既有路径、状态文件（`environment-state.json`、`scripts-state.json`、`config.user.json`）、备份恢复与单测行为完全保留，不破坏已有玩家数据。
2. **不新增外部依赖**：MDPro3 的 `$whitelist` 禁卡表由构建/维护脚本从 `1103-201103-v7/cards.cdb` + `lflist.conf` 预生成静态资源 `src-tauri/resources/environment/1103-201103-v7/lflist.whitelist.conf`（约 75 KB），打包 `.ypk` 直接复用现有 `zip` crate，不引入 `rusqlite`。
3. **非破坏性优先与可逆还原**：
   - MDPro3 环境切换只操作 `Expansions/srvpro-1103-<lang>.ypk`，不改 `Data/locales/`；脚本安装到 `script/` 时严格复用既有 R01 清单与冲突备份机制，还原后 `script/` 恢复到安装前状态。
   - YGOPro2 环境切换复用既有原版备份/还原状态机，仅映射目标路径为 `cdb/cards.cdb`、`config/lflist.conf`、`config/strings.conf`。
   - 文档与设置页明确提示：**通过 MyCard / 客户端自带更新前，请先在天梯助手中还原 1103 环境与脚本**（与原版 YGOPro / KoishiPro 策略一致）。
4. **不在本任务中发版**：不改 `Cargo.toml` / `package.json` / `tauri.conf.json` 版本号，不创建 `v*` / `release/*` 标签，不触发正式发布或推送页面包。

---

## 3. 分阶段实施任务

### Task 0: YGOPro2 实机脚本覆盖路径核验（开工前 5 分钟核对）

**目的：** 确认 `F:\MyCardLibrary\ygopro2` 播放 706 录像时，`expansions/script/` 能否覆盖 `script/`，以及其 `PercyOCG` 对 `utility.lua` + `procedure.lua` 拆分方案是否同样零报错通过。

- [x] 用本地 `F:\MyCardLibrary\ygopro2\YGOPro2_Data\Plugins\x86_64\ocgcore.dll` 验证拆分后的 `utility.lua` + `procedure.lua` 可通过 `create_duel` / `end_duel`。（已实测：`constant.lua` 48,987 B、`utility.lua` 182,819 B、去注释合并后 `procedure.lua` 254,917 B，均 `< 260,000` B；`create_duel(12345)` 与 `end_duel` 零报错通过，`errors: []`。）
- [x] 核实 YGOPro2 的 `OnScriptHandler` 是优先读 `expansions/script/` 还是直接读 `script/`；据此确定 YGOPro2 的 `script_target_dir`。（已反汇编 `YGOPro2_Data\Managed\Assembly-CSharp.dll` 中 `Program::initialize` 与 `PrecyOcg::scriptHandler`：`Zips` 仅加载 `expansions/*.ypk` 与 `data/*.zip`，未命中时直接 `File.Exists(filename)` 读根目录 `./script/...`，不读散装 `expansions/script/`；因此确定 YGOPro2 的 `script_target_dir` 为 `script/`，走 R01 冲突备份与还原。）

### Task 1: 新增客户端识别与能力抽象层 (`src-tauri/src/client.rs`)

**Files:** `src-tauri/src/client.rs` (new), `src-tauri/src/lib.rs`, `src-tauri/src/settings.rs`

- [x] 定义 `ClientKind`：`VanillaYgoPro`、`KoishiPro`、`YgoPro2`、`MdPro3`。
- [x] 实现 `detect_client(root: &Path) -> ClientKind`：
  - 优先识别 `MDPro3.exe` / `MDPro3_Data` → `MdPro3`；
  - 其次 `YGOPro2.exe` / `YGOPro2_Data` → `YgoPro2`；
  - 其次沿用现有 KoishiPro 判定（`locales/` 等）→ `KoishiPro`；
  - 默认回退 `VanillaYgoPro`。
- [x] 实现默认可执行文件自动解析：当 `settings.game.executable` 仍为默认 `"ygopro.exe"` 且根目录不存在 `ygopro.exe` 时，按检测结果自动解析为 `MDPro3.exe` 或 `YGOPro2.exe`（玩家手动填了自定义 exe 名则始终尊重用户设置）。
- [x] 集中提供路径与能力表（CLI 是否支持 `-k`、卡图目录列表、卡组/录像目录、脚本策略、环境策略、语言配置文件读取）。
- [x] 为 4 种目录布局编写 Rust 单元测试。

### Task 2: 启动器、卡图与下载路径适配 (`game.rs`, `card_images.rs`, `downloads.rs`)

**Files:** `src-tauri/src/game.rs`, `src-tauri/src/card_images.rs`, `src-tauri/src/downloads.rs`

- [x] `game.rs`：接入 `client::resolve_executable` 与 `client::detect_client`；对 `YgoPro2` / `MdPro3` 启动参数按实测支持集合拼装（不传 `-k`），保留 `-n -h -p -w -j -d -r -s` 全部能力。
- [x] `card_images.rs`：按 `ClientKind` 增加 `picture/card/{id}.jpg`（YGOPro2）和 `Picture/Art/{id}.jpg`（MDPro3）查找路径，保留原有 `pics/` 与 `expansions/pics/` 回退。
- [x] `downloads.rs`：通过 `ClientProfile` 解析卡组与录像保存目录（MDPro3 兼容 `Deck/`、`Replay/`；其余 `deck/`、`replay/`），保持路径穿越校验与原子写不变。
- [x] 补齐对应 Rust 单元测试。

### Task 3: `PercyOCG` 双文件拆分脚本安装器 (`scripts.rs`)

**Files:** `src-tauri/src/scripts.rs`

- [x] 新增 `ScriptInstallMode::SplitBootScripts`（供 MDPro3 与 YGOPro2 使用），与现有 `MergedUtility`（原版）和 `DirectSpecial`（KoishiPro）并列：
  - 按 Lua 5.1/5.3 词法嵌套深度动态切分 `special.lua` 顶层块，并贪心装箱到 `utility.lua` + `procedure.lua`（优先两桶；若 `procedure.lua` 接近上限则自动裁剪基础 `procedure.lua` 的纯整行注释与空行；若仍超限则自动扩展到 `constant.lua` 第三桶，并为 `constant.lua`/`utility.lua` 注入 `Auxiliary=Auxiliary or {}` 保护）。
  - 基础 `constant.lua` / `utility.lua` / `procedure.lua` 来源：MDPro3 从 `Data/script.zip` 读取；YGOPro2 从原版 `script/`（或 `original_backup`）读取。
  - 最终写入前强制校验所有输出 `.lua` 文件严格 `< 262,144` 字节（安全阈值 `<= 260,000` 字节），超限直接返回明确错误而不是写入会致闪退的文件。
- [x] MDPro3 与 YGOPro2 目标目录设为 `script/`，完整接入既有 R01 清单记录、安装前冲突备份、校验与还原（还原后删除助手写入文件并恢复原有用户文件）。
- [x] 单元测试覆盖：拆分边界准确性、两桶装箱与注释裁剪、三桶扩展与 `Auxiliary` 保护及 256 KB 硬上限校验、MDPro3 `Data/script.zip` 读取与安装/覆盖/还原闭环、YGOPro2 升级复用原始备份与还原闭环。

### Task 4: YGOPro2 路径映射与 MDPro3 `$whitelist` `.ypk` 环境切换 (`environment.rs` + 静态白名单资源)

**Files:** `scripts/generate-whitelist-lflist.py`, `src-tauri/resources/environment/1103-201103-v7/lflist.whitelist.conf`, `src-tauri/resources/environment/1103-201103-v7/manifest.json`, `src-tauri/src/environment.rs`

- [x] 编写零依赖确定性生成脚本 `scripts/generate-whitelist-lflist.py`，从 `1103-201103-v7/lflist.conf` + `1103-201103-v7/zh-CN/cards.cdb` 生成 `lflist.whitelist.conf`（顶部加 `$whitelist`，保留原禁限条目，其余 1103 卡池条目补齐为 `3`），校验 5,267 张卡全覆盖、无重复 ID，并将 `whitelistBanlistSha256` 写入 `manifest.json`。
- [x] `environment.rs` 接入 `YgoPro2`：复用原版备份/切换/校验/还原状态机，目标路径映射为 `cdb/cards.cdb`、`config/lflist.conf`、`config/strings.conf`（同步暂存 `expansions/*.cdb`，不写 `system_user.conf`）。
- [x] `environment.rs` 接入 `MdPro3`：
  - 读取 `Data/config.conf` 中的 `CardLanguage->...`（缺省回退 `Language->...` 再回退助手 UI 语言），映射到四语 `cards.cdb` / `strings.conf`。
  - 使用现有 `zip` crate 确定性原子写入 `Expansions/srvpro-1103-<lang>.ypk`（内含 `cards.cdb`、`strings.conf`、白名单版 `lflist.conf`）。
  - 状态校验检查 `.ypk` 存在且 SHA-256 匹配；若玩家误删扩展包则识别为未激活且可直接重新切换（不卡脏状态）；还原时删除 `Expansions/srvpro-1103-*.ypk` 并清理状态。
- [x] 单元测试覆盖：YGOPro2 备份/切换/还原、MDPro3 `.ypk` 内容与白名单校验/语种跟随/误删自恢复/还原、原有原版/KoishiPro 回归测试全通过。

### Task 5: 设置页与前端桥接适配 (`src/desktop-bridge.ts`, `settings.html`)

**Files:** `src/desktop-bridge.ts`, `settings.html`, `src-tauri/src/lib.rs`, `src-tauri/src/environment.rs`

- [x] 在 `environment::StateView` 透出可选 `clientKind` 并在 `lib.rs` 注册 `client_kind` 命令；`src/desktop-bridge.ts` 增加可选 `clientKind` 字段/方法，设置页以四语（zh/ja/en/ko）展示当前识别的客户端类型。
- [x] 在设置页与说明文案中补充：MDPro3 使用白名单禁卡表扩展包（`Expansions/srvpro-1103-*.ypk`）与根目录散装 `script/` 脚本；使用 MyCard 或客户端自带更新前请先还原原环境与旧裁定脚本。
- [x] 保持旧页面包与桥接协议向后兼容（新增字段与方法均为可选，旧 EXE 缺少该字段时优雅隐藏识别标签）。

### Task 6: 文档更新与验证收尾

**Files:** `docs/ARCHITECTURE.md`, `README.md`, 本文执行记录

- [x] 更新 `docs/ARCHITECTURE.md`（源码入口表、文件所有权表、维护修改入口表）与 `README.md` 中的四类客户端适配说明。
- [x] 前端验证：`npm run check`（`tsc --noEmit`、`build:web`、12 组测试共 92 项全部通过）。
- [x] 原生验证：`cargo fmt --check`、`git diff --check`、以及本机 `rustc --test` 单元测试全通过（本机 `cargo test --lib` 仍受历史 `vswhom-sys`/`_wcsdup` 链接环境限制，完整 EXE 构建与全量 `cargo test` 需由 GitHub Actions Windows `build` CI 完成）。
- [ ] 实机验收（真实客户端目录冒烟，待 CI 产出便携 EXE 后由用户执行）：
  - MDPro3：组卡器白名单生效、1103 CDB 生效、706 录像零报错播放、一键还原后 `Expansions/` 与 `script/` 干净。
  - YGOPro2：启动/卡图/1103 环境切换与还原、706 录像播放验证。
- [x] 清理此前手工留在 `F:\MyCardLibrary\mdpro3\` 的测试脚本（`script/`）与测试录像（`replay/srvpro_test_*.yrp`）并确认复原干净。

---

## 4. 风险与审查重点

1. **未来 `special.lua` 继续增长导致只切一刀不够**：已在 Task 3 中设计为按顶层块序列动态贪心装箱（优先 `utility.lua` + `procedure.lua` 两桶，合计可用约 366 KB；超量自动扩到 `constant.lua` 第三桶，三桶合计可用约 573 KB，且做好 `Auxiliary = Auxiliary or {}` 防覆盖），并在写入前强制校验所有 `.lua` 严格 `< 262,144` 字节。
2. **玩家在 MDPro3 内误点“删除扩展”**：会清空 `Expansions/srvpro-1103-*.ypk`，但不会清 `script/`；环境状态校验应把 `.ypk` 缺失识别为“未激活/需重新切换”，提示用户一键重新切换即可恢复，而不是卡死在脏状态。
3. **YGOPro2 脚本目录优先级**：必须先在 Task 0 实机确认 `expansions/script/` 是否生效，避免盲猜导致脚本不覆盖或误覆写原版 `script/`。

---

## 5. 执行记录

- **2026-12-19（Task 0 + Task 1 + Task 2）：**
  - **Task 0 实机核验（`F:\MyCardLibrary\ygopro2`）：**
    - 反汇编 `YGOPro2_Data\Managed\Assembly-CSharp.dll`：`Program::initialize` 将 `expansions/*.ypk` 与 `data/*.zip` 依次加入 `Zips`；`PrecyOcg::scriptHandler` 去掉 `./` 前缀后遍历 `Zips`，未命中时回退 `File.Exists(filename)` 读取根目录 `script/`，**不读取散装 `expansions/script/`**。确定 YGOPro2 的 `script_target_dir` 为 `script/`（带 R01 备份）。
    - 使用 Python `ctypes` 加载 `YGOPro2_Data\Plugins\x86_64\ocgcore.dll` 实测：`constant.lua`（48,987 B）、合并后 `utility.lua`（182,819 B）、去整行注释/空行后合并的 `procedure.lua`（254,917 B，均 `< 260,000` B）调用 `create_duel(12345)` 加载 `['./script/constant.lua', './script/utility.lua', './script/procedure.lua']` 并调用 `end_duel`，**`errors: []` 零报错通过**。
  - **Task 1 实现：** 新增 `src-tauri/src/client.rs`（`ClientKind`、`ClientProfile`、`ScriptStrategy`、`EnvironmentStrategy`、`detect_client`、`detect_client_with_executable`、`has_koishi_marker`、`resolve_executable_name`、`resolve_executable`、`read_client_language` 及 6 项单测）；在 `src-tauri/src/settings.rs` 导出 `DEFAULT_EXECUTABLE`；在 `src-tauri/src/lib.rs` 注册 `mod client`。
  - **Task 2 实现：** 改造 `src-tauri/src/game.rs`（接入 `client::resolve_executable` 与 `client::detect_client`，新增 `args_for_client`，对 `YgoPro2`/`MdPro3` 天梯启动省略 `-k`，`launch_saved` 改用 `ClientProfile` 目录，新增 2 项单测）、`src-tauri/src/card_images.rs`（按 `ClientProfile::card_image_dirs` 逐级防重解析/目录固定校验并支持 `picture/card/`、`Picture/Art/` 及回退，新增 2 项单测）、`src-tauri/src/downloads.rs`（`allowed_directory` 改用 `ClientProfile::deck_dir` / `replay_dir`，新增 1 项单测）。
  - **本地检查结果：**
    - `cargo fmt --check`：通过（0 差异）。
    - `git diff --check`：通过（0 问题）。
    - 本机 `cargo test --lib` 仍受历史记录的 `vswhom-sys` / `_wcsdup` MSVC+LLVM 混编链接限制阻断在 `build_script_build`（需由 GitHub Actions Windows `build` CI 完成完整 EXE 与全量 `cargo test` 构建）；使用本机 `rustc --test` 针对本次涉及的 5 个模块（`settings`、`client`、`card_images`、`game`、`downloads`）编译并执行单元测试：**25 passed; 0 failed**（含 Windows 目录固定与 junction 拒绝测试），零代码警告。
    - 尚未进入 Task 3–6，尚未推送/合入 `main`，未触发发布。
- **2026-12-19（Task 3 + Task 4）：**
  - **Task 3 实现（`src-tauri/src/scripts.rs`）：**
    - 新增 `ScriptInstallMode::SplitBootScripts`（`PERCY_SCRIPT_HARD_LIMIT = 262,144 B`、`PERCY_SCRIPT_SAFE_LIMIT = 260,000 B`），实现基于 Lua 5.1/5.3 词法嵌套深度的顶层块切分器 `split_lua_top_level_blocks`、纯整行注释/空行裁剪 `strip_lua_full_line_comments_and_blanks`、`Auxiliary=Auxiliary or {}` 防覆盖保护 `protect_auxiliary_init`、动态贪心装箱 `pack_blocks_into_buckets`（优先 `utility.lua` + `procedure.lua` 两桶，超限自动裁剪基础 `procedure.lua` 注释，仍超限自动扩至 `constant.lua` 第三桶）及硬上限校验 `verify_split_boot_outputs`。
    - `script_root` 与 `ensure_game_stopped` 接入 `client::profile_for` / `client::resolve_executable_name`；MDPro3 从 `Data/script.zip` 读取基础启动脚本，YGOPro2 从根目录 `script/`（升级/重装时优先 `original_backup`）读取基础启动脚本，均写入根目录 `script/`（不落盘独立 `special.lua`），完整走 R01 清单记录、冲突备份、校验与还原闭环。
    - 补齐 5 项新单元测试（顶层块切分、两桶装箱+注释裁剪、三桶扩展+`Auxiliary` 保护+超限拒绝、MDPro3 `Data/script.zip` 读写与安装/覆盖/还原、YGOPro2 升级复用原始备份与还原）。
  - **Task 4 实现（`scripts/generate-whitelist-lflist.py`、`lflist.whitelist.conf`、`manifest.json`、`src-tauri/src/environment.rs`）：**
    - 新增零依赖 Python 脚本 `scripts/generate-whitelist-lflist.py` 并生成 `src-tauri/resources/environment/1103-201103-v7/lflist.whitelist.conf`（57,436 B，5,267 张卡全覆盖、无重复 ID，SHA-256：`95d152cfd1de24d552bb0808d0e0816cd5804e02ecd88b05ee6c1a8ddc805cae`），同步写入 `manifest.json` 的 `whitelistBanlistSha256` 字段；不新增任何 Cargo/npm 依赖。
    - `environment.rs` 接入 `YgoPro2`（目标路径映射 `cdb/cards.cdb`、`config/lflist.conf`、`config/strings.conf`，暂存 `expansions/*.cdb`，不写 `system_user.conf`，完整备份/语种同步/还原）与 `MdPro3`（按 `Data/config.conf` `CardLanguage->` → `Language->` → UI 语言解析语种，使用现有 `zip` crate 确定性原子写入 `Expansions/srvpro-1103-<lang>.ypk`；将玩家误删 `.ypk` 识别为未激活且可直接重新切换；还原直接清理 `Expansions/srvpro-1103-*.ypk` 与状态文件）。
    - 补齐 3 项新单元测试（YGOPro2 路径映射与还原、MDPro3 白名单 `.ypk` 安装/语种切换/误删自恢复/还原、MDPro3 配置缺失回退 UI 语言）。
  - **本地检查结果：**
    - `cargo fmt --check` 与 `git diff --check`：通过（0 差异 / 0 问题）。
    - 使用本机 `rustc --test` 针对 6 个模块（`settings`、`client`、`card_images`、`game`、`scripts`、`environment`）编译并执行全量单元测试：**71 passed; 0 failed; 2 ignored**（2 项 ignored 为既有的联网 GitHub 实测用例），零代码警告。
    - 尚未进入 Task 5–6，未修改版本号，未推送或触发发布。
- **2026-12-19（Task 5 + Task 6）：**
  - **Task 5 实现（`src-tauri/src/environment.rs`、`src-tauri/src/lib.rs`、`src/desktop-bridge.ts`、`settings.html`）：**
    - 在 `environment::StateView` 新增可选字段 `clientKind`（`#[serde(skip_serializing_if = "Option::is_none")]`），并在 `lib.rs` 新增 `client_kind` 命令（底层调用 `environment::detected_client_kind`）。
    - 在 `src/desktop-bridge.ts` 增加 `ClientKind` 类型、`EnvironmentState.clientKind?` 以及可选 `DesktopBridge.clientKind?()`；旧页面包与旧 EXE 均保持向后兼容。
    - 在 `settings.html` 增加四语（zh/ja/en/ko）当前识别客户端展示（`#detectedClient`，旧 EXE 缺字段时自动隐藏）、MDPro3 白名单扩展包与根目录散装 `script/` 说明，以及全客户端通用的“使用 MyCard 或客户端自带更新前请先还原原环境与旧裁定脚本”提示；保存/恢复默认设置后自动刷新识别状态。
  - **Task 6 文档与清理：**
    - 更新 `docs/ARCHITECTURE.md`（源码入口表、文件所有权表、维护修改入口表，按 §9 核对图文一致）与 `README.md`（四类客户端脚本/环境说明与更新前还原提示）。
    - 清理此前手工留在 `F:\MyCardLibrary\mdpro3\` 的测试目录 `script/` 与 3 份测试录像 `replay/srvpro_test_*.yrp`，确认 `Expansions/` 为空、`Data/script.zip` 与原安装文件未受影响。
  - **本地检查结果：**
    - `npm run check`：`tsc --noEmit`、`build:web`（`prepare:pages` + `esbuild` + `vite build`）与 12 组测试 **92 passed; 0 failed**。
    - `cargo fmt --check` 与 `git diff --check`：通过（0 差异 / 0 问题）。
    - 本机 `rustc --test`（覆盖 `settings`、`client`、`card_images`、`game`、`scripts`、`environment`）：**71 passed; 0 failed; 2 ignored**（本机 `cargo test --lib` 仍受历史 `vswhom-sys`/`_wcsdup` 链接环境限制，完整 EXE 与全量 `cargo test` 待 GitHub Actions Windows `build` CI）。
    - 未修改版本号、未发版、未推送/未开 PR，待用户确认后推进合入与实机验收。
