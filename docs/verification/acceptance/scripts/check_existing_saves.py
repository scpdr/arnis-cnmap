#!/usr/bin/env python3
"""Read-only check of existing Minecraft saves in the target 1.21.10-Fabric game dir.

Evidence for the accepted Arnis -> 1.21.10 datafixer upgrade path: Arnis writes Java
1.21.4 / DataVersion 4189 worlds; the target client's own save folder contains worlds
that were already opened and re-saved by 1.21.10 (DataVersion 4556). This script never
writes inside the game dir.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from nbt_probe import read_nbt  # noqa: E402

SAVES = "C:/Users/Thomas/Documents/minecraft/.minecraft/versions/1.21.10-Fabric 0.18.3/saves"
OUT = "_tmp_acceptance/reports/existing-saves-mc-target.json"


def main():
    result = {"savesDir": SAVES, "exists": os.path.isdir(SAVES), "saves": []}
    errors = []
    if os.path.isdir(SAVES):
        for name in sorted(os.listdir(SAVES)):
            world = os.path.join(SAVES, name)
            level = os.path.join(world, "level.dat")
            if not os.path.isfile(level):
                continue
            rec = {"name": name, "path": world, "levelDatBytes": os.path.getsize(level)}
            try:
                with open(level, "rb") as fh:
                    root = read_nbt(fh)
                data = root.get("Data", root)
                rec["DataVersion"] = data.get("DataVersion")
                rec["LevelName"] = data.get("LevelName")
                rec["Version"] = data.get("Version")
                rec["lastOpenedWithVersion"] = data.get("lastOpenedWithVersion")
                rec["GameType"] = data.get("GameType")
                rec["readable"] = True
            except Exception as exc:  # noqa: BLE001
                rec["readable"] = False
                rec["error"] = "%s: %s" % (type(exc).__name__, exc)
                errors.append(rec)
            result["saves"].append(rec)
    result["errors"] = errors
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w", encoding="utf-8") as fh:
        json.dump(result, fh, ensure_ascii=False, indent=2, default=str)
    print("wrote " + OUT)
    for rec in result["saves"]:
        print("%-14s DataVersion=%s LevelName=%s lastOpened=%s" % (
            rec["name"], rec.get("DataVersion"), rec.get("LevelName"),
            (rec.get("lastOpenedWithVersion") or {}).get("Name") if isinstance(rec.get("lastOpenedWithVersion"), dict) else rec.get("lastOpenedWithVersion")))
    return 0 if result["saves"] and not errors else 1


if __name__ == "__main__":
    sys.exit(main())
