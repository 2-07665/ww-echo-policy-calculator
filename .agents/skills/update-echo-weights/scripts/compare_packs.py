"""Compare two Echo Studio packs and flag ID drift or reuse."""
import argparse
import json
from pathlib import Path


def index(pack):
    variants, ids = {}, {}
    for scoring, source in pack["presets"].items():
        for group in source["presets"]:
            base = group["variants"][0]
            for variant in group["variants"]:
                key = (scoring, group["presetName"], variant["variantName"])
                identity = (scoring, variant["id"])
                if key in variants or identity in ids:
                    raise ValueError(f"Duplicate preset or ID: {key}, {identity}")
                ids[identity] = key
                variants[key] = {**variant, "weights": base["weights"] | variant["weights"]}
    return variants, ids


def compare(before, after):
    old, old_ids = index(before)
    new, new_ids = index(after)
    shared = old.keys() & new.keys()
    changed = {k for k in shared if old[k]["weights"] != new[k]["weights"]}
    other = {k for k in shared - changed if old[k] != new[k]}
    for label, keys in [("新增", new.keys() - old.keys()), ("移除", old.keys() - new.keys()),
                        ("权重变化", changed), ("其他变体变化", other)]:
        print(f"{label} {len(keys)}")
        for key in sorted(keys):
            print("  ", *key)
    if before["presets"] == after["presets"]:
        print("预设无变化，另行检查翻译、日期和来源快照。")
    problems = [("ID changed", k) for k in shared if old[k]["id"] != new[k]["id"]]
    for i in old_ids.keys() & new_ids.keys():
        if old_ids[i] != new_ids[i]:
            problems.append(("Review ID reuse or rename", i, old_ids[i], new_ids[i]))
    if problems:
        raise SystemExit("\n".join(map(str, problems)))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    args = parser.parse_args()
    compare(*(json.loads(p.read_text(encoding="utf-8")) for p in (args.before, args.after)))
