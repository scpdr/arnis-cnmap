#!/usr/bin/env python3
"""Search landmark features in an arnis --save-json-file Overpass JSON dump.

Usage: python find_landmarks.py <osm.json> <out-prefix> <keyword1> [<keyword2> ...]
Writes <out-prefix>.json and <out-prefix>.summary.txt (UTF-8).
"""
import json, sys, math

osm_path, out_prefix = sys.argv[1], sys.argv[2]
keywords = sys.argv[3:]

d = json.load(open(osm_path, encoding="utf-8"))
els = d.get("elements", [])
nodes = {}
for e in els:
    if e.get("type") == "node":
        nodes[e["id"]] = (e.get("lat"), e.get("lon"))

ways = {e["id"]: e for e in els if e.get("type") == "way"}
rels = {e["id"]: e for e in els if e.get("type") == "relation"}

missing_way_nodes = 0
way_coords = {}
for wid, w in ways.items():
    c = [nodes[n] for n in w.get("nodes", []) if n in nodes and nodes[n][0] is not None]
    missing_way_nodes += len(w.get("nodes", [])) - len(c)
    way_coords[wid] = c

NAME_KEYS = ["name", "name:zh", "name:en", "official_name", "alt_name", "old_name", "short_name", "loc_name", "ref"]

def names_of(tag):
    out = []
    for k in NAME_KEYS:
        v = (tag or {}).get(k)
        if v and v not in out:
            out.append(v)
    return out

def coords_of(e):
    t = e.get("type")
    if t == "node":
        if e.get("lat") is not None:
            return [(e.get("lat"), e.get("lon"))]
        return []
    if t == "way":
        return way_coords.get(e["id"], [])
    if t == "relation":
        pts = []
        for m in e.get("members") or []:
            if m.get("type") == "node":
                n = nodes.get(m.get("ref"))
                if n and n[0] is not None:
                    pts.append(n)
            elif m.get("type") == "way":
                pts.extend(way_coords.get(m.get("ref"), []))
        return pts
    return []

def bbox(pts):
    if not pts:
        return None
    lats = [p[0] for p in pts]; lons = [p[1] for p in pts]
    return {"min_lat": round(min(lats), 7), "min_lon": round(min(lons), 7),
            "max_lat": round(max(lats), 7), "max_lon": round(max(lons), 7),
            "center_lat": round(sum(lats) / len(lats), 7), "center_lon": round(sum(lons) / len(lons), 7)}

IMPORTANT = ["building", "building:part", "historic", "water", "waterway", "natural", "landuse",
             "leisure", "man_made", "power", "highway", "route", "amenity", "tourism", "bridge",
             "tunnel", "place", "boundary", "railway", "aeroway", "dam", "wall", "barrier"]

def tag_summary(tag):
    tag = tag or {}
    return {k: v for k, v in tag.items() if k in IMPORTANT or k.startswith("name") or k in ("type", "layer")}

def describe(e, pts):
    return {
        "type": e.get("type"), "id": e.get("id"), "names": names_of(e.get("tags")),
        "bbox": bbox(pts), "n_coords": len(pts), "tags": tag_summary(e.get("tags")),
    }

report = {"osm_json": osm_path, "bounds": d.get("bounds"), "counts": {"elements": len(els)}}
for t, lst in (("node", nodes), ("way", ways), ("relation", rels)):
    report["counts"][t] = len(lst)
report["counts"]["missing_way_node_refs"] = missing_way_nodes

all_named = []
water_feats = []
for e in els:
    if e.get("type") == "node":
        continue
    tag = e.get("tags") or {}
    nm = names_of(tag)
    if not nm:
        continue
    pts = coords_of(e)
    bb = bbox(pts)
    rec = describe(e, pts)
    all_named.append(rec)
    if any(k in tag for k in ("water", "waterway", "natural")) or tag.get("landuse") in ("reservoir", "basin"):
        water_feats.append(rec)
    if len(all_named) > 20000:
        pass

matches = {}
for kw in keywords:
    hits = []
    for e in els:
        if e.get("type") == "node":
            continue
        tag = e.get("tags") or {}
        nm = names_of(tag)
        if not nm:
            continue
        if any(kw.casefold() in n.casefold() for n in nm):
            pts = coords_of(e)
            rec = describe(e, pts)
            rec["matched_names"] = [n for n in nm if kw.casefold() in n.casefold()]
            hits.append(rec)
    matches[kw] = hits[:60]

report["matches"] = matches
report["water_features"] = [w for w in water_feats if w["bbox"]][:120]
report["named_non_node_count"] = len(all_named)

json.dump(report, open(out_prefix + ".json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)

lines = []
lines.append("OSM json: %s" % osm_path)
lines.append("bounds: %s" % d.get("bounds"))
lines.append("counts: %s" % report["counts"])
lines.append("")
for kw, hits in matches.items():
    lines.append("== KEYWORD %s : %d hit(s) ==" % (kw, len(hits)))
    for h in hits:
        bb = h["bbox"] or {}
        lines.append("  [%s %s] names=%s bbox=(%.6f,%.6f)-(%.6f,%.6f) center=(%.6f,%.6f) tags=%s" % (
            h["type"], h["id"], "/".join(h["names"]), bb.get("min_lat", 0), bb.get("min_lon", 0),
            bb.get("max_lat", 0), bb.get("max_lon", 0), bb.get("center_lat", 0), bb.get("center_lon", 0),
            json.dumps(h["tags"], ensure_ascii=False)))
    lines.append("")
lines.append("== WATER/WATERWAY FEATURES (named, %d) ==" % len(water_feats))
for w in report["water_features"]:
    bb = w["bbox"]
    lines.append("  [%s %s] names=%s bbox=(%.6f,%.6f)-(%.6f,%.6f) center=(%.6f,%.6f) tags=%s" % (
        w["type"], w["id"], "/".join(w["names"]), bb["min_lat"], bb["min_lon"], bb["max_lat"], bb["max_lon"],
        bb["center_lat"], bb["center_lon"], json.dumps(w["tags"], ensure_ascii=False)))
open(out_prefix + ".summary.txt", "w", encoding="utf-8").write("\n".join(lines))
print("wrote", out_prefix + ".json", "and", out_prefix + ".summary.txt", "matches:", {k: len(v) for k, v in matches.items()})
