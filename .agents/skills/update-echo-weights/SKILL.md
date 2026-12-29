---
name: update-echo-weights
description: 在本项目定期检查或更新鸣潮声骸内置评分权重。支持 XutheringWavesUID、Wuwa Echo Tool 和微信小程序漂泊者强化助手，可按来源单独同步、从截图补录、生成并校验角色数据包。用于预设数据维护，不用于修改求解算法或用户自定义权重。
---

# 更新声骸评分权重

从仓库根目录执行命令。用户点名来源时仅处理指定来源，泛指内置权重时检查三套。仅检查时在临时目录生成候选文件，保持工作区不变。先看 `git status --short` 和相关 diff，保留本地未提交的修改。阅读 [快照与转换规则](../../../scripts/convert_weights/sources/README.md) 和 [数据包发布说明](../../../data/README.md)。

```sh
skill=.agents/skills/update-echo-weights
conv=scripts/convert_weights
src="$conv/sources"
presets=crates/echo_app/presets
work=$(mktemp -d)
cp data/echo-data.json "$work/before.json"
```

下文沿用这些变量。脚本使用 Python 3.9+。保留旧包供生成器复用 ID。两套 Git 来源先与快照的 `source` 比较，已是目标提交可跳过抓取。上游只改了无关文件时避免空更新。若仓库迁移，核实历史提交及原文件内容后再变更来源。

## XutheringWavesUID

```sh
git clone --depth 1 --filter=blob:none --sparse https://cnb.cool/loping151/XutheringWavesUID-Resources.git "$work/xw"
git -C "$work/xw" sparse-checkout set XutheringWavesUID/resource/map/character
python3 "$skill/scripts/extract_xwuid.py" "$work/xw" "$work/xwuid.json"
python3 "$conv/generate_qq_bot_presets.py" "$work/xwuid.json" "$work/qq_bot.json"
```

[提取脚本](scripts/extract_xwuid.py) 从本地仓库 HEAD 读取模板和条件，沿用已有模式顺序。对比候选和同名旧文件，核实新增、消失的角色及模式，尤其检查条件文件、漂泊者合并、主词条组合与技能权重。确认后将快照复制到 `$src/xwuid.json`，将预设复制到 `$presets/qq_bot.json`。保留内部名称 `qq_bot`。

## Wuwa Echo Tool

```sh
git clone --depth 1 --filter=blob:none --sparse https://github.com/GQin404/WuwaEchoTool.git "$work/wuwa"
git -C "$work/wuwa" sparse-checkout set js
```

先审阅 `js/base.js` 中提取器选取的评分代码和 `js/i18n-dictionaries.js` 中的模式名称。Node VM 不能隔离不可信代码。检查新增模式、提取边界、运行时系数和默认参数是否仍适用，再执行以下命令。

```sh
node "$conv/extract_wuwa_echo_tool.cjs" "$work/wuwa" "$work/wuwa_echo_tool.json"
python3 "$conv/generate_wuwa_echo_tool_presets.py" "$work/wuwa_echo_tool.json" "$work/wuwa-presets.json"
```

核对各模式 0–6 链覆盖、连续同权合并和首变体继承。确认后将上述两个输出依次复制到 `$src/wuwa_echo_tool.json` 和 `$presets/wuwa_echo_tool.json`。遇到上游结构变化时先检查提取器，避免把缺失系数当成零。

## 漂泊者强化助手

用 Computer Use 操作 iPhone Mirroring 中的微信小程序，或根据用户提供的清晰截图补录。入口见 [项目致谢](../../../README.md)。若镜像需要用户解锁或连接，先完成可独立进行的来源，说明尚缺的步骤。没有证据的角色保留原值。

1. 在「养成 → 角色 → 网格」记录演示角色名单。长列表滚动回弹时，按冷凝、热熔、导电、气动、衍射、湮灭分别筛选。切换时清除上一属性，核实高亮、角色名与实际结果。记住初始筛选并在结束时恢复。
2. 逐张进入「演示角色 → 综合评价 → 声骸词条评价」。根据实时画面定位，等待角色名和模式加载。读取「副词条」整行及全部折行，排除 C4/C3/C1 收益、核心词条、下方收益百分比。遇到悬浮按钮遮挡则滚动复查。每组记录角色、属性、模式和数值，按名单续查，避免漏卡或重复。只记录权重相关内容。
3. 将演示默认模式写入 `$presets/mc_boost_assistant.json` 的「默认」变体。沿用已有 13 个字段，直接抄录小数。百分比攻击、防御、生命对应 Attack、Defence、HP，数值对应各自的 _Flat。暴击和暴伤分别为 Crit_Rate、Crit_Damage，共鸣效率为 ER，普攻、重击、技能、解放分别为 Basic_Attack_Damage、Heavy_Attack_Damage、Skill_Damage、Ult_Damage。仅在完整读到该角色后把未列出的项置零。
4. 同属性男女漂泊者逐项相同才合并到光主、暗主、风主或雷主。截图可补充演示名单外的角色。核对本轮名单与采集记录的差集，保留来源中暂时未展示的既有条目。未完成的来源或角色在结果中标明，不能宣称已全量同步。

## 合并与验证

补齐 `data/catalog.json` 中角色英文名、首次可玩日期、变体翻译和说明。用官方公告等核实新日期，区分复刻和首发。核查同名别称和改名，避免无意更换 ID。保留未涉及的评分体系、算法、schema 和自定义预设。无需在测试或文档维护当前总数、最新角色名单或快照提交号。

若发布数据无变化，保留当前版本。否则按本地日期和当天递增序号确定 `version`（YYYY.MM.DD.N），先生成候选包并用 [对比脚本](scripts/compare_packs.py) 核实变化。脚本展开继承权重，按评分体系、角色、变体核对 ID。遇到删除、改名、ID 改变或复用时查明原因，确认同一预设改名时显式迁移旧 ID，再检查差异。

```sh
python3 scripts/build-data-pack.py --version "$version" --output "$work/next.json"
python3 "$skill/scripts/compare_packs.py" "$work/before.json" "$work/next.json"
cargo build --release -p echo_server
target/release/echo_server validate-data "$work/next.json"
```

核实候选包通过后再替换工作区数据包，运行回归检查。任一步失败先定位原因，避免放宽断言掩盖缺失数据。

```sh
cp "$work/next.json" data/echo-data.json
python3 scripts/build-data-pack.py --check --version "$version"
python3 "$conv/test_xwuid_presets.py"
python3 "$conv/test_wuwa_echo_tool_presets.py"
python3 scripts/test-data-pack.py
node scripts/test-presets.mjs
node scripts/test-i18n.mjs
cargo test -p echo_app --lib
git diff --check
git diff --stat
```

有 Playwright 和 Chromium 时，用空闲本地端口启动临时 release 服务，设置 `ECHO_DATA_FILE` 指向新包、`ECHO_BIND` 指向本机端口。用对应的 `ECHO_URL` 运行 `node scripts/test-ui.mjs`，结束后关闭本次服务。汇报各来源变化、未核实项、版本和测试结果。仅按本次请求的授权范围提交、推送或部署。
