# XutheringWavesUID weight snapshot

`xwuid.json` contains the role templates and conditions from
[XutheringWavesUID-Resources](https://cnb.cool/loping151/XutheringWavesUID-Resources).
The `source` object records the repository, commit and resource directory.
The previous snapshot came from
[IceHe/okww-xwuid-echo-score](https://github.com/IceHe/okww-xwuid-echo-score/blob/843cd0783af7ba2230b01f910d97de3e93d4e027/echo-score/xwuid_echo_data.py);
its GPL-3.0 license is retained in `LICENSE-XWUID`.

Generate and verify the app presets offline from the repository root:

```sh
python3 scripts/convert_weights/generate_qq_bot_presets.py
python3 scripts/convert_weights/test_xwuid_presets.py
```

The generator also accepts `input_snapshot.json [output_presets.json]` arguments.
To refresh the snapshot, read the JSON files under
`XutheringWavesUID/resource/map/character` at the chosen commit. For each directory,
key `templates` by the directory name, `calc.json` by `default`, and
`calc-<mode>.json` by its mode suffix. Include `condition.json` under
`conditions` when present. Keep existing mode order, sort keys within each
template, and record the new commit before regenerating and testing.

All 13 per-unit weights are stored on every generated variant. Skill damage weights
are `sub_props[技能伤害加成] * skill_weight[index]`. Raw main scores include both main
stats at +25, retaining decimal precision. Equal-score main choices are grouped only
within the same cost and modal template. IDs use the upstream character/modal and
main-stat identity, rather than list positions.

This is a weight refresh, not an implementation of upstream score calculation.
The application keeps `qq_bot` internally for saved-preset compatibility and displays
`XutheringWavesUID`. Its scorer normalizes the chosen main stat plus the best five
substats to 50 using solver quantization. Upstream uses its own per-cost `score_max`
and truncates each contribution, so exact displayed scores can differ. The upstream
maximum remains available in each generated variant as `sourceScoreMax`.

# Wuwa Echo Tool weight snapshot

`wuwa_echo_tool.json` records the runtime scoring coefficients from
[Wuwa Echo Tool](https://github.com/GQin404/WuwaEchoTool).
The `source` object records the commit, source-file SHA-256 and model defaults.
Mode labels come from that checkout's `js/i18n-dictionaries.js`.
The generator merges identical Rover pairs.

Refresh and verify from the repository root:

```sh
node scripts/convert_weights/extract_wuwa_echo_tool.cjs /path/to/WuwaEchoTool
python3 scripts/convert_weights/generate_wuwa_echo_tool_presets.py
python3 scripts/convert_weights/test_wuwa_echo_tool_presets.py
```

Review the upstream scoring definitions before extraction. The extractor evaluates
only selected scoring definitions, without page/UI code. Node's VM is not a
security boundary for untrusted code. Subsequent generation uses the checked-in
JSON offline and needs only Python.

Runtime coefficient lookup is required: newer characters use computed models,
mode-specific profiles and explicit damage-type coefficients. Reading only the
literal role arrays or damage shares would miss those weights. Each per-unit
coefficient is multiplied by its maximum substat roll, display-unit scale and 10,
then rounded half up to two decimals. Consecutive equal sequence profiles merge
within a mode; sparse variants inherit from the group's first variant.

The existing linear Wuwa Echo Tool scorer is preserved. This import does not add
upstream full-loadout normalization, total Energy Regen thresholds or live HP
inputs. Models are sampled with upstream defaults: zero extra Energy Regen and
40,000 reference HP.

After refreshing source weights, regenerate the independently deployable data pack
with `python3 scripts/build-data-pack.py --version <new-version>`. Add any new
character/variant translations to `data/catalog.json` first. See
[publication instructions](../../../data/README.md).

# MC Boost Assistant

Update [mc_boost_assistant.json](../../../crates/echo_app/presets/mc_boost_assistant.json)
directly from the 漂泊者强化助手 WeChat mini program. In 养成 → 角色 → 网格,
filter 演示角色 by element, open each card and tap 综合评价. Copy the numeric
副词条 row under 声骸词条评价 for the demo's selected mode into the 默认 variant.
Use the displayed decimals unchanged, set unlisted substats to zero and keep
percentage and flat stats separate. Merge male and female Rover entries only
when their weights match for that element. Rebuild and validate the
[data pack](../../../data/README.md) after editing.
