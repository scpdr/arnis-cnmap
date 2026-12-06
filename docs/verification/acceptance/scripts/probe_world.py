
import sys, os, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from verify_world import analyze_world

world = sys.argv[1]
result, top_map = analyze_world(world)
meta = result["metadata"]

def geo_of(mx, mz):
    minLat=meta["minGeoLat"]; maxLat=meta["maxGeoLat"]
    minLng=meta["minGeoLon"]; maxLng=meta["maxGeoLon"]
    # x: rel_x = (lng-minLng)/span ; x scaled to maxMcX range
    xr = meta["maxMcX"] - meta["minMcX"]
    zr = meta["maxMcZ"] - meta["minMcZ"]
    fx = (mx - meta["minMcX"]) / max(1, xr)
    fz = 1.0 - (mz - meta["minMcZ"]) / max(1, zr)   # z=0 -> maxLat
    lng = minLng + fx * (maxLng - minLng)
    lat = minLat + fz * (maxLat - minLat)
    return lat, lng

def mc_of(lat, lng):
    minLat=meta["minGeoLat"]; maxLat=meta["maxGeoLat"]
    minLng=meta["minGeoLon"]; maxLng=meta["maxGeoLon"]
    xr = meta["maxMcX"] - meta["minMcX"]; zr = meta["maxMcZ"] - meta["minMcZ"]
    fx = (lng - minLng) / (maxLng - minLng)
    fz = 1.0 - (lat - minLat) / (maxLat - minLat)
    return meta["minMcX"] + fx * xr, meta["minMcZ"] + fz * zr

names = sorted(set(n for (_y, n) in top_map.values()))
from collections import Counter
# bounds for given top-block predicates
def bounds(pred):
    pts = [(gx,gz, n) for (gx,gz), (_y,n) in top_map.items() if pred(n)]
    if not pts: return None
    xs=[p[0] for p in pts]; zs=[p[1] for p in pts]
    lat1,lng1 = geo_of(min(xs), max(zs))  # min x=west, max z=south -> min lat
    lat2,lng2 = geo_of(max(xs), min(zs))
    return {"count": len(pts), "mc_x": (min(xs), max(xs)), "mc_z": (min(zs), max(zs)),
            "geo_lat": (min(lat1,lat2), max(lat1,lat2)), "geo_lng": (min(lng1,lng2), max(lng1,lng2)),
            "sample_items": [key for key,_ in Counter(p[2] for p in pts).most_common(5)]}

print("TOP BOUNDS:")
print(json.dumps({
  "water": bounds(lambda n: "water" in n),
  "yellow_glazed": bounds(lambda n: n in ("yellow_glazed_terracotta","orange_glazed_terracotta")),
  "any_glazed": bounds(lambda n: "glazed_terracotta" in n),
  "red_terracotta": bounds(lambda n: n == "red_terracotta"),
  "terracotta": bounds(lambda n: n == "terracotta"),
  "leaves": bounds(lambda n: n.endswith("_leaves")),
}, indent=1))

print("\nTOP NAME COUNTS:")
tc = Counter(n for (_y,n) in top_map.values())
for n,c in tc.most_common(30):
    print("  %8d  %s" % (c, n))

print("\nPROBES:")
pts = {
 "tiananmen": (39.9087,116.3975),
 "gugong-center": (39.9163,116.3972),
 "taihedian": (39.9166,116.3972),
 "jingshan": (39.9241,116.3964),
 "north-moat?": (39.9210,116.3950),
 "palace-west-moat?": (39.9160,116.3930),
 "palace-east-moat?": (39.9160,116.4015),
 "zhongnanhai-east?": (39.9130,116.3900),
 "south-edge": (39.9112,116.3960),
}
for label,(lat,lng) in pts.items():
    mx, mz = mc_of(lat,lng)
    ix, iz = int(round(mx)), int(round(mz))
    found = []
    for dx in range(-2,3):
        for dz in range(-2,3):
            t = top_map.get((ix+dx, iz+dz))
            if t: found.append(t[1])
    print("  %-20s lat=%.5f lng=%.5f -> mc(%d,%d) %s" % (label, lat, lng, ix, iz, Counter(found).most_common(4)))

# water pixel sampling: list a few water columns with geo
wpts = [(gx,gz) for (gx,gz),(_y,n) in top_map.items() if "water" in n]
from collections import OrderedDict
outs = []
for (gx,gz) in wpts[::max(1,len(wpts)//8)][:8]:
    lat,lng = geo_of(gx,gz)
    outs.append((round(lat,5),round(lng,5)))
print("\nWATER SAMPLES geo:", json.dumps(outs))
