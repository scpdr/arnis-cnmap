#!/usr/bin/env python
"""Re-run verify_world.py for the scenes in an existing acceptance run and copy
the verifier-rendered (legend) map into docs/verification/accept-<id>-legend.png.

Used to refresh verifier artifacts after verify_world.py renderer fixes, without
re-running world generation. Same code path as acceptance.ps1's verify step.

Usage: python rerun_verify.py [--tag baseline] [--scenes forbidden-city,west-lake]
"""
import argparse
import json
import os
import shutil
import subprocess
import sys

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SCRIPTS = os.path.join(REPO, "_tmp_acceptance", "scripts")


def find_world(worlds_dir):
    for name in sorted(os.listdir(worlds_dir)):
        d = os.path.join(worlds_dir, name)
        if os.path.isdir(d) and os.path.exists(os.path.join(d, "level.dat")):
            return d
    raise SystemExit("no world folder with level.dat under " + worlds_dir)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--tag", default="baseline")
    ap.add_argument("--scenes", default="")
    args = ap.parse_args()
    with open(os.path.join(REPO, "_tmp_acceptance", "scenes.json"), encoding="utf-8-sig") as f:
        cfg = json.load(f)
    selected = [s for s in cfg["scenes"] if not args.scenes or s["id"] in args.scenes.split(",")]
    if not selected:
        raise SystemExit("no scenes selected")
    for s in selected:
        sid = s["id"]
        world = find_world(os.path.join(REPO, "_tmp_acceptance", "worlds", sid))
        label = s["label"] + " [" + args.tag + "]"
        out_json = os.path.join(REPO, "_tmp_acceptance", "reports", "verify-%s-%s.json" % (sid, args.tag))
        out_png = os.path.join(REPO, "_tmp_acceptance", "reports", "verify-%s-%s-map.png" % (sid, args.tag))
        print("verify %s -> %s" % (sid, world))
        r = subprocess.run([sys.executable, os.path.join(SCRIPTS, "verify_world.py"),
                            "--world", world, "--out-json", out_json,
                            "--out-png", out_png, "--label", label])
        if r.returncode != 0:
            raise SystemExit("verify_world failed for %s (exit %d)" % (sid, r.returncode))
        legend = os.path.join(REPO, "docs", "verification", "accept-%s-legend.png" % sid)
        shutil.copyfile(out_png, legend)
        print("legend map -> %s" % legend)
    return 0


if __name__ == "__main__":
    sys.exit(main())
