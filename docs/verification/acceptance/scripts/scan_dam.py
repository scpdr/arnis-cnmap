import sys, json, collections
sys.path.insert(0, r"E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\scripts")
import verify_world as vw
world = r"E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\three-gorges\Arnis World 1"
result, top = vw.analyze_world(world, "three-gorges-scan")
mats = {
  "smooth_stone": lambda n: n == "minecraft:smooth_stone",
  "gray_concrete": lambda n: n == "minecraft:gray_concrete",
  "light_gray_concrete": lambda n: n == "minecraft:light_gray_concrete",
  "white_concrete": lambda n: n == "minecraft:white_concrete",
  "iron_bars": lambda n: n == "minecraft:iron_bars",
  "chain": lambda n: n == "minecraft:chain",
  "stone_bricks": lambda n: n.startswith("minecraft:stone_brick"),
  "polished_blackstone": lambda n: n == "minecraft:polished_blackstone",
}
out = {}
for label, pred in mats.items():
    cells = [(x, z, y) for (x, z), (y, n) in top.items() if pred(n)]
    if not cells:
        out[label] = {"count": 0}
        continue
    xs = [c[0] for c in cells]; zs = [c[1] for c in cells]; ys = [c[2] for c in cells]
    out[label] = {"count": len(cells), "x": [min(xs), max(xs)], "z": [min(zs), max(zs)], "y": [min(ys), max(ys)]}
# dam crest chain: cells where top is smooth_stone and iron_bars neighbours? just print bbox rows
print(json.dumps(out, indent=1))
# find the longest straight-ish run of smooth_stone along one diagonal
ss = [(x, z) for (x, z), (y, n) in top.items() if n == "minecraft:smooth_stone"]
# bucket by z and x to see extent
for axis, key in (("x", lambda c: c[0]), ("z", lambda c: c[1])):
    pass
# report cells adjacent to water on both sides (crest crossing river): for each smooth_stone cell check z/x neighbours water at same-ish y
water = {(x, z) for (x, z) in top if top[(x, z)][1] == "minecraft:water"}
cross = []
for (x, z) in ss:
    left = (x-3, z) in water; right = (x+3, z) in water; up = (x, z-3) in water; down = (x, z+3) in water
    if (left and right) or (up and down):
        cross.append((x, z))
print("crest cells spanning water:", len(cross))
if cross:
    print("cross bbox x", min(c[0] for c in cross), max(c[0] for c in cross), "z", min(c[1] for c in cross), max(c[1] for c in cross))