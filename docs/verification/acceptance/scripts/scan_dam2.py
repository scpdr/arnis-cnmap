import sys, json, collections
sys.path.insert(0, r"E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\scripts")
import verify_world as vw
world = r"E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\three-gorges\Arnis World 1"
result, top = vw.analyze_world(world, "three-gorges-scan")
def components(cells):
    cells = set(cells); comps=[]
    while cells:
        seed = cells.pop(); stack=[seed]; comp=[seed]
        while stack:
            x,z = stack.pop()
            for nx,nz in ((x+1,z),(x-1,z),(x,z+1),(x,z-1)):
                if (nx,nz) in cells:
                    cells.discard((nx,nz)); stack.append((nx,nz)); comp.append((nx,nz))
        comps.append(comp)
    return comps
def summarize(label, pred, maxn=6):
    cells = [(x,z) for (x,z),(y,n) in top.items() if pred(n)]
    comps = components(cells)
    comps.sort(key=len, reverse=True)
    out=[]
    for c in comps[:maxn]:
        ys=[top[p][0] for p in c]
        out.append({"cells":len(c), "x":[min(p[0] for p in c),max(p[0] for p in c)], "z":[min(p[1] for p in c),max(p[1] for p in c)], "y":[min(ys),max(ys)]})
    print(label, json.dumps(out))
summarize("smooth_stone", lambda n: n=="minecraft:smooth_stone")
summarize("gray_concrete", lambda n: n=="minecraft:gray_concrete")
summarize("light_gray_concrete", lambda n: n=="minecraft:light_gray_concrete")
summarize("white_concrete", lambda n: n=="minecraft:white_concrete")
summarize("iron_bars", lambda n: n=="minecraft:iron_bars")
summarize("diorite", lambda n: n=="minecraft:diorite")
# tall concrete columns relative to local surface: find columns where concrete top y is high vs median
concrete_top = [(x,z,top[(x,z)][0]) for (x,z),(y,n) in top.items() if ("_concrete" in n and "powder" not in n)]
ys = [c[2] for c in concrete_top]
print("concrete top cells", len(concrete_top), "y percentiles", sorted(ys)[0], sorted(ys)[len(ys)//10], sorted(ys)[len(ys)//2], sorted(ys)[len(ys)//4], sorted(ys)[3*len(ys)//4], sorted(ys)[-1])