"""Read committed templates from a local XWUID checkout, including sparse clones."""
import argparse
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
SNAPSHOT = ROOT / "scripts/convert_weights/sources/xwuid.json"


def extract(repo):
    def git(*args):
        return subprocess.check_output(["git", "-C", repo, *args]).decode().strip()

    old = json.loads(SNAPSHOT.read_text(encoding="utf-8"))
    source = old["source"].copy()
    origin = git("remote", "get-url", "origin").rstrip("/").removesuffix(".git")
    if origin != source["resourceRepository"]:
        raise ValueError(f"Unexpected XWUID origin: {origin}")
    commit = source["resourceCommit"] = git("rev-parse", "HEAD")
    root = source["resourcePath"]
    files = git("ls-tree", "-r", "--name-only", commit, "--", root)
    templates, conditions = {}, {}
    for path in files.splitlines():
        parts = Path(path).relative_to(root).parts
        if len(parts) != 2:
            continue
        role, name = parts
        if name == "condition.json":
            target, key = conditions, role
        elif name == "calc.json" or (name.startswith("calc-") and name.endswith(".json")):
            target = templates.setdefault(role, {})
            key = "default" if name == "calc.json" else name[5:-5]
        else:
            continue
        if not key or key in target:
            raise ValueError(f"Invalid or duplicate mode: {path}")
        value = json.loads(git("show", f"{commit}:{path}"))
        target[key] = json.loads(json.dumps(value, sort_keys=True))
    if not templates:
        raise ValueError(f"No scoring templates under {root}")
    for role, modes in templates.items():
        order = dict.fromkeys([*old["templates"].get(role, {}), "default", *modes])
        templates[role] = {m: modes[m] for m in order if m in modes}
    return {"source": source, "conditions": conditions, "templates": templates}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    snapshot = extract(args.checkout)
    args.output.write_text(json.dumps(snapshot, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(snapshot["source"]["resourceCommit"], len(snapshot["templates"]), "source roles")
