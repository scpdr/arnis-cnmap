#!/usr/bin/env python
"""Scene-level evidence probe for generated Arnis Java worlds.

Loads a world through verify_world.analyze_world (same Anvil reader as the
acceptance verifier), then samples the top-surface block at named OSM
landmark coordinates and along transects, and reports surface block-family
counts. Output JSON is consumed by the acceptance report.

Usage:
  python scene_probes.py --world WORLD_DIR --probes PROBES_JSON --out-json OUT.json [--label LABEL]

PROBES_JSON shape:
{
  "scene": "forbidden-city",
  "probes": [{"name": "...", "lat": ..., "lon": ..., "radius": 4}],
  "lines":  [{"name": "...", "start_lat":..., "start_lon":..., "end_lat":..., "end_lon":..., "steps": 25}]
}
"""
import sys, os, json, argparse
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from verify_world import analyze_world

FAMILY_PREDS = [
    ("water", lambda n: n == "minecraft:water"),
    ("glazed_terracotta", lambda n: "glazed_terracotta" in n),
    ("yellow_glazed_terracotta", lambda n: n == "minecraft:yellow_glazed_terracotta"),
    ("orange_glazed_terracotta", lambda n: n == "minecraft:orange_glazed_terracotta"),
    ("red_glazed_terracotta", lambda n: n == "minecraft:red_glazed_terracotta"),
    ("red_terracotta", lambda n: n == "minecraft:red_terracotta"),
    ("terracotta", lambda n: n.endswith("_terracotta") or n == "minecraft:terracotta"),
    ("concrete", lambda n: n.endswith("_concrete") and "powder" not in n),
    ("concrete_powder", lambda n: n.endswith("_concrete_powder")),
    ("stone_bricks", lambda n: n in ("minecraft:stone_bricks", "minecraft:chiseled_stone_bricks",
                                     "minecraft:cracked_stone_bricks", "minecraft:mossy_stone_bricks")),
    ("bricks", lambda n: n == "minecraft:bricks"),
    ("stone", lambda n: n in ("minecraft:stone", "minecraft:smooth_stone", "minecraft:andesite",
                              "minecraft:polished_andesite", "minecraft:granite", "minecraft:diorite",
                              "minecraft:deepslate", "minecraft:tuff")),
    ("grass_block", lambda n: n == "minecraft:grass_block"),
    ("leaves", lambda n: n.endswith("_leaves")),
    ("logs", lambda n: n.endswith("_log") or n.endswith("_wood")),
    ("sand", lambda n: n in ("minecraft:sand", "minecraft:red_sand", "minecraft:sandstone",
                             "minecraft:smooth_sandstone")),
    ("gravel", lambda n: n == "minecraft:gravel"),
    ("dirt", lambda n: n in ("minecraft:dirt", "minecraft:coarse_dirt", "minecraft:rooted_dirt",
                             "minecraft:podzol", "minecraft:farmland")),
]


def classify(name):
    for fam, pred in FAMILY_PREDS:
        if pred(name):
            return fam
    return "other"


class GeoMapper(object):
    def __init__(self, meta):
        self.meta = meta
        self.min_lat = meta["minGeoLat"]
        self.max_lat = meta["maxGeoLat"]
        self.min_lng = meta["minGeoLon"]
        self.max_lng = meta["maxGeoLon"]
        self.min_x = meta["minMcX"]
        self.max_x = meta["maxMcX"]
        self.min_z = meta["minMcZ"]
        self.max_z = meta["maxMcZ"]

    def geo_of(self, mx, mz):
        xr = self.max_x - self.min_x
        zr = self.max_z - self.min_z
        fx = (mx - self.min_x) / max(1, xr)
        fz = 1.0 - (mz - self.min_z) / max(1, zr)  # x=west=min_lng, z=0=north=max_lat
        lng = self.min_lng + fx * (self.max_lng - self.min_lng)
        lat = self.min_lat + fz * (self.max_lat - self.min_lat)
        return lat, lng

    def mc_of(self, lat, lng):
        xr = self.max_x - self.min_x
        zr = self.max_z - self.min_z
        fx = (lng - self.min_lng) / (self.max_lng - self.min_lng)
        fz = 1.0 - (lat - self.min_lat) / (self.max_lat - self.min_lat)
        return self.min_x + fx * xr, self.min_z + fz * zr

    def in_bounds(self, mx, mz):
        return self.min_x <= mx <= self.max_x and self.min_z <= mz <= self.max_z


def surface_at(top_map, mx, mz, radius=0):
    """Most common top block in a square window; center value highlighted."""
    cnt = Counter()
    center = None
    for dx in range(-radius, radius + 1):
        for dz in range(-radius, radius + 1):
            t = top_map.get((int(round(mx)) + dx, int(round(mz)) + dz))
            if t is not None:
                cnt[t[1]] += 1
                if dx == 0 and dz == 0:
                    center = t
    return center, cnt


def probe_point(top_map, mapper, p):
    default_r = 4 if "radius" not in p else int(p["radius"])
    mx, mz = mapper.mc_of(p["lat"], p["lon"])
    ix, iz = int(round(mx)), int(round(mz))
    center, window = surface_at(top_map, mx, mz, default_r)
    wfam = Counter()
    for name, c in window.items():
        wfam[classify(name)] += c
    rec = {
        "name": p["name"],
        "lat": p["lat"],
        "lon": p["lon"],
        "mc_x": round(mx, 2),
        "mc_z": round(mz, 2),
        "in_bounds": mapper.in_bounds(ix, iz),
        "center_top_block": center[1] if center else None,
        "center_surface_y": center[0] if center else None,
        "window_radius": default_r,
        "window_top_blocks": dict(window.most_common(6)),
        "window_families": dict(wfam.most_common(8)),
    }
    # exact single cell (no window) for unambiguous assertions
    t = top_map.get((ix, iz))
    rec["single_cell_top_block"] = t[1] if t else None
    rec["single_cell_surface_y"] = t[0] if t else None
    return rec


def probe_line(top_map, mapper, line):
    steps = max(2, int(line.get("steps", 25)))
    rows = []
    fams = Counter()
    for i in range(steps + 1):
        f = float(i) / steps
        lat = line["start_lat"] + f * (line["end_lat"] - line["start_lat"])
        lon = line["start_lon"] + f * (line["end_lon"] - line["start_lon"])
        mx, mz = mapper.mc_of(lat, lon)
        ix, iz = int(round(mx)), int(round(mz))
        t = top_map.get((ix, iz))
        block = t[1] if t else None
        fam = classify(block) if block else None
        if fam:
            fams[fam] += 1
        rows.append({
            "step": i,
            "lat": round(lat, 6),
            "lon": round(lon, 6),
            "mc_x": round(mx, 1),
            "mc_z": round(mz, 1),
            "in_bounds": mapper.in_bounds(ix, iz),
            "surface_y": t[0] if t else None,
            "top_block": block,
        })
    return {"name": line["name"], "start": [line["start_lat"], line["start_lon"]],
            "end": [line["end_lat"], line["end_lon"]], "steps": steps,
            "family_counts": dict(fams.most_common()), "rows": rows}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--world", required=True)
    ap.add_argument("--probes", required=True)
    ap.add_argument("--out-json", required=True)
    ap.add_argument("--label", default=None)
    args = ap.parse_args()

    with open(args.probes, "r", encoding="utf-8") as f:
        cfg = json.load(f)
    scene = cfg.get("scene") or args.label or "scene"

    result, top_map = analyze_world(args.world, label=scene)
    mapper = GeoMapper(result["metadata"])

    surface_hist = Counter(name for (_y, name) in top_map.values())
    surface_families = Counter()
    for name, c in surface_hist.items():
        surface_families[classify(name)] += c

    out = {
        "scene": scene,
        "label": args.label or scene,
        "world_dir": os.path.abspath(args.world),
        "parse_seconds": result.get("parse_seconds"),
        "level_dat": {
            "DataVersion": result["level_dat"].get("DataVersion"),
            "version_name": result["level_dat"].get("version_name"),
            "LevelName": result["level_dat"].get("LevelName"),
        },
        "metadata": result["metadata"],
        "chunk_count": result["chunk_count"],
        "column_count": result["column_count"],
        "chunk_errors": result["chunk_errors"],
        "total_non_air_blocks": result["total_non_air_blocks"],
        "surface_top_block_histogram_top40": dict(surface_hist.most_common(40)),
        "surface_families": dict(surface_families.most_common()),
        "volume_families": {k: v for k, v in result["families"].items() if v},
        "probes": [],
        "lines": [],
    }
    for p in cfg.get("probes", []):
        out["probes"].append(probe_point(top_map, mapper, p))
    for ln in cfg.get("lines", []):
        out["lines"].append(probe_line(top_map, mapper, ln))

    os.makedirs(os.path.dirname(os.path.abspath(args.out_json)), exist_ok=True)
    with open(args.out_json, "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)

    # compact human-readable report to stdout (ASCII-only to survive GBK console)
    print("SCENE %s  world=%s" % (scene, args.world))
    print("  DataVersion=%s version=%s chunks=%s columns=%s errors=%s" % (
        out["level_dat"]["DataVersion"], out["level_dat"]["version_name"],
        out["chunk_count"], out["column_count"], out["chunk_errors"]))
    fams_txt = ", ".join("%s=%d" % (k, v) for k, v in sorted(surface_families.items(), key=lambda kv: -kv[1]))
    print("  surface families: " + fams_txt)
    for p in out["probes"]:
        wb = p["window_top_blocks"]
        print("  PROBE %-14s mc=(%.1f,%.1f) in_bounds=%s center=%s y=%s window=%s" % (
            p["name"], p["mc_x"], p["mc_z"], p["in_bounds"], p["single_cell_top_block"],
            p["single_cell_surface_y"], json.dumps(wb, ensure_ascii=True, sort_keys=True)))
    for ln in out["lines"]:
        blocks = [r["top_block"] for r in ln["rows"]]
        print("  LINE %-18s fams=%s" % (ln["name"], json.dumps(ln["family_counts"], sort_keys=True)))
        print("       blocks=" + json.dumps(blocks, ensure_ascii=True))
    print("  wrote %s" % os.path.abspath(args.out_json))
    return 0


if __name__ == "__main__":
    sys.exit(main())
