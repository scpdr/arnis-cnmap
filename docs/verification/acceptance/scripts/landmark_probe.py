#!/usr/bin/env python3
"""Probe OSM for the three acceptance landmarks: bbox extent + Chinese building tags."""
import json
import sys
import urllib.parse
import urllib.request

UA = {"User-Agent": "arnis-acceptance-probe/1.0 (local acceptance testing)"}


def http_get(url, data=None, headers=None):
    req = urllib.request.Request(url, data=data, headers=headers or UA)
    with urllib.request.urlopen(req, timeout=120) as r:
        return r.read().decode("utf-8")


def nominatim(q):
    url = "https://nominatim.openstreetmap.org/search?format=jsonv2&limit=3&q=" + urllib.parse.quote(q)
    try:
        js = json.loads(http_get(url))
        return [{"name": e.get("display_name"), "type": e.get("type"), "lat": e.get("lat"), "lon": e.get("lon"),
                 "bbox": e.get("boundingbox")} for e in js]
    except Exception as exc:  # noqa: BLE001
        return [{"error": repr(exc)}]


def overpass(query, name):
    data = urllib.parse.urlencode({"data": query}).encode()
    try:
        js = json.loads(http_get("https://overpass-api.de/api/interpreter", data=data))
    except Exception as exc:  # noqa: BLE001
        print(f"OVERPASS {name} ERROR: {exc!r}")
        return
    print(f"OVERPASS {name}: {len(js.get('elements', []))} elements")
    for e in js.get("elements", []):
        tags = e.get("tags", {})
        name_v = tags.get("name") or tags.get("name:zh") or tags.get("name:en")
        kind = e.get("type")
        center = e.get("center")
        geom = e.get("geometry")
        extent = None
        if geom:
            lats = [p["lat"] for p in geom]
            lons = [p["lon"] for p in geom]
            extent = (round(min(lats), 6), round(min(lons), 6), round(max(lats), 6), round(max(lons), 6))
        keep = {k: v for k, v in tags.items() if k in ("name", "name:zh", "name:en", "building", "building:architecture", "historic", "man_made", "waterway", "natural", "water", "landuse", "height")}
        print(json.dumps({"type": kind, "id": e.get("id"), "name": name_v, "center": center, "extent": extent, "tags": keep}, ensure_ascii=False))


if __name__ == "__main__":
    for q in ("故宫博物院", "西湖 杭州", "三峡大坝"):
        print("NOMINATIM", q, json.dumps(nominatim(q), ensure_ascii=False))
        if q == "故宫博物院":
            overpass("""[out:json][timeout:120];
(
  way["building"]["name:zh"~"太和殿|乾清宫|保和殿|中和殿|午门|神武门|太和门|交泰殿|坤宁宫|文华殿|武英殿"](39.90,116.38,39.93,116.41);
  relation["building"]["name:zh"~"太和殿|乾清宫|保和殿|中和殿|午门|神武门|太和门|交泰殿|坤宁宫|文华殿|武英殿"](39.90,116.38,39.93,116.41);
);
out tags center;""", "palace")
        if q == "西湖 杭州":
            overpass("""[out:json][timeout:120];
(
  relation["natural"="water"]["name"~"西湖"](30.18,120.08,30.32,120.22);
  way["natural"="water"]["name"~"西湖"](30.18,120.08,30.32,120.22);
);
out tags geom;""", "westlake")
        if q == "三峡大坝":
            overpass("""[out:json][timeout:120];
(
  way["man_made"~"dam|water_works"](30.78,110.95,30.88,111.06);
  way["waterway"~"dam"](30.78,110.95,30.88,111.06);
  relation["man_made"~"dam"](30.78,110.95,30.88,111.06);
);
out tags geom;""", "threegorges")
