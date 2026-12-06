#!/usr/bin/env python3
"""Build a Markdown acceptance summary from scenes.json + acceptance-run JSON."""
import argparse
import json
import os


def human_bytes(n):
    try:
        n = float(n)
    except (TypeError, ValueError):
        return "-"
    for unit in ("B", "KB", "MB", "GB"):
        if n < 1024.0 or unit == "GB":
            return ("%.1f %s" % (n, unit)) if unit != "B" else ("%d B" % n)
        n /= 1024.0
    return "-"


def num(n):
    try:
        return format(int(n), ",")
    except (TypeError, ValueError):
        return "-"


INTERESTING_FAMILIES = [
    "water", "glazed_terracotta", "yellow_glazed_terracotta",
    "orange_glazed_terracotta", "red_glazed_terracotta", "terracotta",
    "red_terracotta", "concrete", "concrete_powder", "stone_bricks",
    "bricks", "grass_block", "leaves", "logs", "sand", "gravel",
    "roads_paving", "snow", "ice", "flowers_plants",
]


def main():
    ap = argparse.ArgumentParser(description="Build Markdown acceptance summary")
    ap.add_argument("--scenes", required=True)
    ap.add_argument("--run", required=True)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    # Windows PowerShell 5.1 writes UTF-8 with BOM; utf-8-sig accepts both.
    with open(args.scenes, encoding="utf-8-sig") as f:
        cfg = json.load(f)
    with open(args.run, encoding="utf-8-sig") as f:
        run = json.load(f)
    # normalize the run JSON to plain UTF-8 (no BOM) so downstream readers can use utf-8
    try:
        with open(args.run, "w", encoding="utf-8") as f:
            json.dump(run, f, ensure_ascii=False, indent=2)
            f.write("\n")
    except Exception:
        pass

    cfg_by_id = {s.get("id"): s for s in (cfg.get("scenes") or [])}
    env = run.get("environment") or {}
    exe = env.get("exe") or {}
    mc = cfg.get("minecraftTarget") or {}
    arnis_exp = cfg.get("expectedArnis") or {}

    lines = []
    add = lines.append
    tag = run.get("tag", "?")
    scenes = run.get("scenes") or []
    npass = sum(1 for s in scenes if s.get("passed"))
    add("# Acceptance run: " + tag)
    add("")
    add("Generated: %s" % run.get("generatedAt", "-"))
    add("Scenes passed: **%d / %d**" % (npass, len(scenes)))
    add("")
    add("## Environment")
    add("")
    add("| item | value |")
    add("| --- | --- |")
    add("| repository | %s |" % env.get("repo", "-"))
    add("| git HEAD | %s |" % env.get("gitHead", "-"))
    add("| uncommitted changes (git status --porcelain lines) | %s |" % env.get("gitDirtyCount", "-"))
    add("| arnis binary | %s |" % exe.get("path", "-"))
    add("| binary sha256 | %s |" % exe.get("sha256", "-"))
    add("| binary size / mtime | %s / %s |" % (human_bytes(exe.get("sizeBytes")), exe.get("lastWriteTime", "-")))
    add("| cargo build skipped | %s |" % env.get("buildSkipped", "-"))
    add("| verify skipped | %s |" % env.get("verifySkipped", "-"))
    add("| python | %s |" % env.get("python", "-"))
    add("| Minecraft target | %s (version id %s, level.dat DataVersion %s) |" % (mc.get("versionFolder", "-"), mc.get("versionId", "-"), mc.get("worldVersionExpected", "-")))
    add("| Arnis expected level.dat | DataVersion %s / version name %s |" % (arnis_exp.get("DataVersion", "-"), arnis_exp.get("versionName", "-")))
    add("")
    if mc.get("note"):
        add("> Minecraft target note: %s" % mc["note"])
        add("")

    for s in scenes:
        sid = s.get("id", "?")
        c = cfg_by_id.get(sid, {})
        add("## %s (%s)" % (s.get("label", sid), sid))
        add("")
        add("**Result: %s**" % ("PASS" if s.get("passed") else "FAIL"))
        add("")
        add("| item | value |")
        add("| --- | --- |")
        add("| bbox (min_lat,min_lng,max_lat,max_lng) | %s |" % s.get("bbox", "-"))
        add("| scale | %s |" % s.get("scale", "-"))
        add("| exit code | %s |" % s.get("exitCode", "-"))
        add("| generation runtime | %s s |" % s.get("generationSeconds", "-"))
        add("| world directory | %s |" % s.get("worldDir", "-"))
        add("| world size | %s (%s files) |" % (human_bytes(s.get("worldBytes")), num(s.get("worldFileCount"))))
        ver = s.get("verify") or {}
        add("| level.dat DataVersion | %s (version name %s) |" % (ver.get("dataVersion", "-"), ver.get("versionName", "-")))
        add("| chunks parsed / columns | %s / %s |" % (num(ver.get("chunkCount")), num(ver.get("columnCount"))))
        add("| chunk parse errors | %s |" % ver.get("chunkErrors", "-"))
        add("| non-air blocks | %s |" % num(ver.get("totalNonAirBlocks")))
        prev = s.get("preview") or {}
        add("| map preview | %s (exists: %s, %s) |" % (prev.get("path", "-"), prev.get("exists", "-"), human_bytes(prev.get("bytes"))))
        add("| copied preview | %s |" % (prev.get("copiedTo") or "-"))
        add("")
        add("Command:")
        add("")
        add("    arnis " + s.get("cliArgs", ""))
        add("")
        criteria = s.get("criteria") or []
        if criteria:
            add("### Pass/fail criteria")
            add("")
            add("| metric | op | expected | observed | pass | note |")
            add("| --- | --- | --- | --- | --- | --- |")
            for cr in criteria:
                add("| %s | %s | %s | %s | %s | %s |" % (
                    cr.get("metric", "-"), cr.get("op", "-"), cr.get("expected", "-"),
                    cr.get("observed", "-"), "PASS" if cr.get("pass") else "FAIL", cr.get("note", "") or ""))
            add("")
        fam = ver.get("families") or {}
        if fam:
            add("### Block families (whole volume)")
            add("")
            add("| family | blocks |")
            add("| --- | --- |")
            for key in INTERESTING_FAMILIES:
                if key in fam:
                    add("| %s | %s |" % (key, num(fam.get(key))))
            add("")
        regions = None
        if ver.get("jsonPath") and os.path.exists(ver["jsonPath"]):
            try:
                with open(ver["jsonPath"], encoding="utf-8") as f:
                    vj = json.load(f)
                regions = vj.get("region_files")
            except Exception:
                regions = None
        if regions:
            add("### Region files")
            add("")
            add("| file | bytes | chunks |")
            add("| --- | --- | --- |")
            for rf in regions:
                add("| %s | %s | %s |" % (rf.get("file", "-"), num(rf.get("bytes")), num(rf.get("chunks"))))
            add("")
        if c.get("bboxSource"):
            add("### BBox derivation")
            add("")
            add(str(c["bboxSource"]))
            add("")
        if c.get("landmarks"):
            add("### Landmarks checked (OSM)")
            add("")
            for lm in c["landmarks"]:
                if isinstance(lm, dict):
                    ident = lm.get("id") or lm.get("source") or "-"
                    lat = lm.get("lat", lm.get("latitude"))
                    lon = lm.get("lon", lm.get("longitude"))
                    if lat is not None and lon is not None:
                        add("- %s (%s): %.6f, %.6f%s" % (
                            lm.get("name", ""), ident, float(lat), float(lon),
                            (" - " + lm["source"]) if (lm.get("id") and lm.get("source")) else ""))
                    else:
                        add("- %s (%s)" % (lm.get("name", ""), ident))
                else:
                    add("- %s" % lm)
            add("")
        probes = s.get("probes") or {}
        probe_json = probes.get("jsonPath")
        if probe_json and os.path.exists(probe_json):
            try:
                with open(probe_json, encoding="utf-8") as f:
                    pj = json.load(f)
            except Exception:
                pj = None
            if pj:
                add("### Scene probes (top-surface evidence at OSM landmarks)")
                add("")
                sf = pj.get("surface_families") or {}
                add("Surface block families (top cell per column): " + ", ".join(
                    "%s %s" % (k, num(v)) for k, v in sorted(sf.items(), key=lambda kv: -kv[1])[:8]))
                add("")
                add("| probe | lat, lon | top block | surface y | 5x5 window top blocks |")
                add("| --- | --- | --- | --- | --- |")
                for p in pj.get("probes") or []:
                    wb = ", ".join("%s x%d" % (k.replace("minecraft:", ""), v)
                                   for k, v in (p.get("window_top_blocks") or {}).items())
                    add("| %s | %.6f, %.6f | %s | %s | %s |" % (
                        p.get("name", "-"), float(p.get("lat", 0)), float(p.get("lon", 0)),
                        (p.get("single_cell_top_block") or p.get("center_top_block") or "-").replace("minecraft:", ""),
                        p.get("single_cell_surface_y", p.get("center_surface_y", "-")), wb))
                add("")
                for ln in pj.get("lines") or []:
                    blocks = [r.get("top_block") for r in ln.get("rows") or []]
                    count = len(blocks)
                    add("- line %s (%d samples): families %s" % (
                        ln.get("name", "-"), count,
                        ", ".join("%s %d" % (k, v) for k, v in (ln.get("family_counts") or {}).items())))
                add("")
        if c.get("phase2Criteria"):
            add("### Phase 2 criteria (civil structures / merge re-run)")
            add("")
            for item in c["phase2Criteria"]:
                if isinstance(item, dict):
                    add("- %s: **%s**" % (item.get("name", ""), item.get("status", "")))
                else:
                    add("- %s" % item)
            add("")

    add("## Evidence files")
    add("")
    add("| kind | path |")
    add("| --- | --- |")
    add("| acceptance run JSON | %s |" % os.path.abspath(args.run))
    for s in scenes:
        ver = s.get("verify") or {}
        prev = s.get("preview") or {}
        add("| %s run log | _tmp_acceptance/logs/accept-%s-%s.log |" % (s.get("id"), s.get("id"), tag))
        add("| %s verify JSON | %s |" % (s.get("id"), ver.get("jsonPath", "-")))
        add("| %s verify PNG | _tmp_acceptance/reports/verify-%s-%s-map.png |" % (s.get("id"), s.get("id"), tag))
        if prev.get("copiedTo"):
            add("| %s published preview | %s |" % (s.get("id"), prev.get("copiedTo")))
        if prev.get("legendCopiedTo"):
            add("| %s published legend map | %s |" % (s.get("id"), prev.get("legendCopiedTo")))
        probes2 = s.get("probes") or {}
        if probes2.get("jsonPath"):
            add("| %s scene probes JSON | %s |" % (s.get("id"), probes2.get("jsonPath")))
    add("")

    with open(args.out, "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    print("wrote %s (%d lines)" % (args.out, len(lines)))


if __name__ == "__main__":
    main()
