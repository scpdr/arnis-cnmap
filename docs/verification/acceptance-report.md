# Arnis acceptance report — 故宫 / 西湖 / 三峡大坝

Acceptance pipeline run: **postmerge (final)**, tag `postmerge`, generated 2026-12-06 19:02:09 +08:00
from the fork feature tree (`fad27ce` on top of upstream `ee467c5`, plus the default-AMap change committed
alongside this report). The phase-1 **baseline** run from the pre-merge binary is retained as the comparison
reference in [Appendix A](#appendix-a-phase-1-baseline-details).

This report is the evidence bundle for the user-required scenes **故宫 (Forbidden City)**, **西湖 (West Lake)** and
**三峡大坝 (Three Gorges Dam)**, generated with the Arnis CLI into Minecraft Java worlds and validated with an
independent NBT / Anvil reader. The machine-generated companion summary is
[`acceptance/reports/acceptance-summary-postmerge.md`](acceptance/reports/acceptance-summary-postmerge.md);
raw metrics are in [`acceptance/reports/acceptance-run-postmerge.json`](acceptance/reports/acceptance-run-postmerge.json);
the frozen baseline run is in [`acceptance-run-baseline.json`](acceptance/reports/acceptance-run-baseline.json).

## Scope of the final run

**Covered by the final postmerge run (rebuilt binary from the tree at fork commit `fad27ce` on top of upstream
`ee467c5`, plus the four-file default-AMap change that the commit accompanying this report also lands):**

- Java world generation through all seven CLI phases (tile archive/elevation/land-cover fetch → parse →
  OSM/Overture/AMap objects → transform → area → ground → save) for all three scene bboxes.
- Arnis **Chinese architecture generation**: glazed-terracotta roof family, red terracotta walls, stone-brick
  platforms/terraces, temple/vernacular presets, inside the real Forbidden City geometry (evidence: 46,152 glazed
  blocks, 31,251 yellow glazed, 13,009 orange glazed, 34,673 red terracotta, 910,495 stone bricks, moat water
  340,157).
- **AMap (高德) generation data source, now default-on for mainland China**: building-footprint enrichment
  (`--amap-data auto|off|on`, default **auto**; OSM/Overture keep priority; only the AMap building layer is decoded;
  see [`docs/amap-data.md`](../amap-data.md)). The acceptance worlds genuinely exercised it: the CLI logs added
  **331 / 377 / 225 AMap buildings** for 故宫 / 西湖 / 三峡 on top of Overture, after GCJ-02→WGS-84 alignment.
- **Civil structures generation** (merged this milestone): the Three Gorges world contains a dam body across the
  Yangtze (concrete family 513,151 blocks vs 73,149 baseline; crest, stepped downstream face, spillway and railing
  components located — see [Final post-merge run](#final-post-merge-run-2026-12-06-19001902)).
- Terrain/elevation, water bodies, land cover/trees, OSM roads, buildings (visible in every scene).
- `--map-preview` rendering, world metadata (`metadata.json`), Java `level.dat`/region `.mca` output, DataVersion 4189.
- Postmerge performance: 1.42–1.58 M columns per scene generated in 13.3–15.8 s (warm caches, canopy fetch
  disabled).

**Out of scope for this run (not regressions):**

- **Minecraft 1.21.10 client runtime verification** — no client launch/screenshot; 4189→4556 datafixer upgrade is
  evidenced indirectly by the user's six existing saves that already read back DataVersion 4556.
- **Other CLI output modes** — Bedrock/Luanti/Hytale, `--one-world`, interiors, caves, winter/post-apocalyptic
  themes were not exercised (Java worlds are the acceptance target).
- **AMap GUI basemap themes** — validated separately in the previous milestone (screenshots
  `amap-road-beijing.png` / `amap-satellite-beijing.png`); they are raster basemaps for the GUI and are independent
  from the vector data source used for world generation.

## Deliverable summary

| Scene | bbox (min_lat,min_lng,max_lat,max_lng) | scale | generation | columns | DataVersion | verdict |
|---|---|---|---|---|---|---|
| 故宫 Forbidden City | `39.9108,116.3843,39.9227,116.3973` | 1.0 | 15.8 s | 1,468,316 | 4189 (1.21.4) | **PASS** (8/8 criteria) |
| 西湖 West Lake | `30.2275,120.1185,30.2645,120.1585` | 0.3 | 13.4 s | 1,423,955 | 4189 (1.21.4) | **PASS** (5/5 criteria) |
| 三峡大坝 Three Gorges Dam | `30.8090,110.9880,30.8420,111.0380` | 0.3 | 13.3 s | 1,577,733 | 4189 (1.21.4) | **PASS** (5/5 criteria; dam body present) |

All three worlds parse cleanly (0 chunk errors, 0 skipped region chunks) and contain the scene-defining terrain and
structures. The target Minecraft client is **1.21.10-Fabric 0.18.3**; Arnis writes Java **1.21.4** worlds
(DataVersion 4189) which 1.21.10 upgrades through the vanilla datafixer on load — see
[Minecraft compatibility](#minecraft-12110-compatibility).

### Evidence images

| Scene | Arnis `arnis_world_map.png` (copied) | Verifier map with block-family legend |
|---|---|---|
| 故宫 | [accept-forbidden-city.png](accept-forbidden-city.png) (1109×1324) | [accept-forbidden-city-legend.png](accept-forbidden-city-legend.png) (1420×1336) |
| 西湖 | [accept-west-lake.png](accept-west-lake.png) (1153×1235) | [accept-west-lake-legend.png](accept-west-lake-legend.png) (1468×1256) |
| 三峡大坝 | [accept-three-gorges.png](accept-three-gorges.png) (1433×1101) | [accept-three-gorges-legend.png](accept-three-gorges-legend.png) (1740×1112) |

The left column is the image Arnis itself writes when `--map-preview` is passed; the right column is rendered from
the decoded world blocks by `acceptance/scripts/verify_world.py` and includes a legend panel (water, vegetation,
roads, roofs/terracotta, buildings/concrete, …). Existing AMap screenshots `amap-road-beijing.png` and
`amap-satellite-beijing.png` are untouched.

## Environment and build state (final postmerge run)

| Item | Value |
|---|---|
| Repo | `E:\dsh-workplace\projects\arnis-cnmap` |
| git HEAD / state | `fad27ce12875945cc4f50e55b56ede5eb5ef0859` (fork commit on top of upstream `ee467c5`) + the default-AMap change in the working tree; run captured `gitDirtyCount = 4`, and that change is committed by the follow-up commit accompanying this report |
| Binary | `target/debug/arnis.exe` (rebuilt by `acceptance.ps1` from the current tree; not a frozen copy) |
| Binary SHA-256 | `F778F9CDE0D517AD95464E6741B7BAF6217F74D8622FA81FBC25BDFFFDA046B7`, 137,588,224 B, mtime 2026-12-06 19:00:42 |
| Build | `cargo build --bin arnis` from the current tree (`buildSkipped: false`), finished 19:00:42 |
| Pre-build checks (same tree) | `cargo fmt --check` clean; `cargo test --bin arnis` 3,372 passed / 0 failed (after the default-AMap change); `cargo clippy --all-targets --all-features -- -D warnings` clean |
| Python | bundled `C:/Users/Thomas/.dsh/dsh-runtimes/dsh-primary-runtime/dependencies/python/python.exe` |
| Target client | `C:/Users/Thomas/Documents/minecraft/.minecraft/versions/1.21.10-Fabric 0.18.3` |
| Test machine | Windows, 2026-12-06 ~19:00–19:02 local time; warm Arnis disk caches |

**Phase-1 baseline environment (for comparison):** frozen `_tmp_acceptance/bin/arnis-baseline.exe`,
SHA-256 `0653BD713932CBC1855621BAC860BB0017FA22CEC709029FE79FA98165FA5A39`, 134,254,592 B, built 2026-12-06
16:51:10 from the pre-merge working tree; run tag `baseline` at 17:24–17:27.

## How to reproduce

The whole pipeline (build → generate → verify → probes → summary) is one command. The committed script resolves the
repo root from its own location and uses the shared Rust toolchain when present; on this machine only Windows
PowerShell 5.1 (`powershell.exe`) exists — `pwsh` is not installed:

```powershell
# Final post-merge acceptance (rebuilds target/debug/arnis.exe from the current tree):
powershell.exe -NoProfile -ExecutionPolicy Bypass -File docs/verification/acceptance/scripts/acceptance.ps1 -Tag postmerge

# Re-run the frozen phase-1 baseline binary (no rebuild), archived numbers tagged "baseline":
powershell.exe -NoProfile -ExecutionPolicy Bypass -File docs/verification/acceptance/scripts/acceptance.ps1 -ExePath _tmp_acceptance/bin/arnis-baseline.exe -SkipBuild -Tag baseline

# Re-run one scene only, or skip the Python verification:
powershell.exe -NoProfile -ExecutionPolicy Bypass -File docs/verification/acceptance/scripts/acceptance.ps1 -Scenes forbidden-city -SkipVerify
```

The script exits non-zero if any criterion fails. Static config (`scenes.json`, per-scene probe definitions) and all
pipeline scripts are committed under `docs/verification/acceptance/`; regenerable outputs go to `_tmp_acceptance/`
(git-ignored):

- `_tmp_acceptance/worlds/<scene>/Arnis World 1/` — generated Java world (deletes only that scene directory first),
- `_tmp_acceptance/logs/accept-<scene>-<tag>.log` — timestamped CLI output,
- `_tmp_acceptance/reports/verify-<scene>-<tag>.json` + `...-map.png` — decoded world statistics / legend map,
- `_tmp_acceptance/reports/probes-<scene>-<tag>.json` — landmark/transect surface probes,
- `_tmp_acceptance/reports/acceptance-run-<tag>.json` + `acceptance-summary-<tag>.md` — machine-readable / Markdown summary,
- `docs/verification/accept-<scene>.png`, `docs/verification/accept-<scene>-legend.png` — the two scene maps archived for review.

The JSON / Markdown artifacts of both runs are archived in `docs/verification/acceptance/reports/` so the numbers in
this report can be audited without regenerating the worlds.

Optionally copy the generated worlds into the target Minecraft version's saves folder as **new** save folders
(existing saves are never touched or overwritten):

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File docs/verification/acceptance/scripts/copy_to_saves.ps1            # skip if present
powershell.exe -NoProfile -ExecutionPolicy Bypass -File docs/verification/acceptance/scripts/copy_to_saves.ps1 -Force     # refresh post-merge copies only
```

Per-scene CLI commands (exactly as executed by `acceptance.ps1` for the final run; default flags — AMap generation
data now defaults to `auto`, so these mainland-China bboxes add AMap building footprints on top of OSM/Overture;
pass `--amap-data=off` to reproduce the earlier OSM/Overture-only block counts):

```
target/debug/arnis.exe --bbox 39.9108,116.3843,39.9227,116.3973 --output-dir _tmp_acceptance/worlds/forbidden-city --scale 1 --canopy-height=false --map-preview --no-update-check --no-cache-sweep
target/debug/arnis.exe --bbox 30.2275,120.1185,30.2645,120.1585 --output-dir _tmp_acceptance/worlds/west-lake --scale 0.3 --canopy-height=false --map-preview --no-update-check --no-cache-sweep
target/debug/arnis.exe --bbox 30.8090,110.9880,30.8420,111.0380 --output-dir _tmp_acceptance/worlds/three-gorges --scale 0.3 --canopy-height=false --map-preview --no-update-check --no-cache-sweep
```

Flags that matter for the acceptance runs:

- `--canopy-height=false` — the Meta/WRI canopy endpoint currently fails with `132100103: error decoding response body`;
  left enabled, every run waits ~90 s for the retry and then falls back to the same land-cover trees. Disabling it
  produces the identical world in seconds. All generation timings above use this flag.
- `--map-preview` — required; `arnis_world_map.png` is **not** written by default. The acceptance script always
  passes it.
- `--scale` — blocks per real-world metre. Scene bboxes were tuned so each world stays ~1.4–1.6 M columns
  (≈ 5.7–6.2 k chunks, 23–26 MB) and generates in 13–16 s on this machine (post-merge run). The CLI rejects
  OSM/Overture object loading below scale 0.3 (terrain/land-cover only), so 0.3 is the minimum usable scale for
  these large extents.
- `--no-update-check --no-cache-sweep` — keep the acceptance runs offline/deterministic.

## Verification methodology

1. **World generation** — Arnis CLI writes a Java world plus `metadata.json` with the geographic extent
   (min/max lat/lng → min/max Minecraft X/Z; mc x=0 is the west edge, mc z=0 is the north edge,
   `src/coordinate_system/transformation.rs:193-211`).
2. **`level.dat` check** — `verify_world.py` reads `level.dat` with a minimal pure-Python gzip+NBT parser and
   asserts `DataVersion` (this build writes **4189 / 1.21.4**), `Version.Name`, `LevelName`, spawn and GameType.
3. **Region check** — a minimal Anvil `.mca` reader (zlib / gzip / raw chunk streams, palette bit-width
   `max(4, (len(palette)-1).bit_length())`, 16×16×16 section arrays) counts chunks, decodes every block state,
   builds whole-volume and top-surface block histograms, and reports `chunk_errors` (must be 0).
4. **Block statistics / scene evidence** — whole-volume block-family counts plus per-column top block, aggregated into
   families (water, glazed terracotta, terracotta, stone bricks, concrete, leaves, roads …). Expected Chinese
   architecture evidence: glazed-terracotta roof family + red terracotta + stone-brick palace platforms near
   `故宫`; large water mass + causeways/island surfaces at `西湖`; large Yangtze water mass plus the generated dam body
   at `三峡`.
5. **Landmark probes** — `scene_probes.py` maps OSM landmark lat/lng (extracted from the `--save-json-file` OSM
   discovery dumps via `find_landmarks.py`) into Minecraft coordinates and samples the top surface block, a
   3×3/5×5/9×9 window around the point, and cross-section transects across the scene.
6. **Map previews** — the Arnis-rendered preview PNG is copied into `docs/verification/` and cross-checked against
   the verifier-rendered legend map (which decodes block states directly).

> PowerShell 5.1 on this machine turns native stderr into `NativeCommandError` under `$ErrorActionPreference=Stop`;
> `acceptance.ps1` therefore uses `Continue` + explicit exit-code checks. `Set-Content -Encoding UTF8` writes a BOM
> in 5.1, so Python readers use `utf-8-sig`. `arnis_world_map.png` is the only official preview (1,109 px wide for
> 故宫 etc.), and the verifier PNGs add the 300 px legend panel. All numbers in this report are from the stored JSON
> artifacts, not from screenshots.

## Appendix A: Phase-1 baseline details

Sections 1–3 below are the detailed tables from the phase-1 **baseline** run (frozen 16:51 binary built from the
pre-merge tree). They document how each scene bbox was derived, what the world contains, and the probe evidence;
absolute block counts differ from the final run because of the upstream merge and the now-default AMap data source
(compare with [Final post-merge run](#final-post-merge-run-2026-12-06-19001902) and the comparison table there).

## 1. 故宫 — Forbidden City

### Bounding box and derivation

`39.9108,116.3843,39.9227,116.3973` (scale 1.0, i.e. 1 block per metre).

Derived from the OSM discovery dump, **not** from memory. OSM relation `9511883` (故宫, `boundary=...`,
`historic=castle`) spans (39.911621,116.386202)–(39.921191,116.395390), centre (39.914053,116.390827); the moat
way `4845030` (筒子河) spans (39.911529,116.385279)–(39.921864,116.396280). The bbox is that envelope plus ~10–20 m
margin, i.e. the full palace rectangle and its moat ring, with 太和殿, 午门, 神武门, 东/西华门 inside.

> Correction recorded for future runs: the often-remembered centre `39.9163,116.3972` is wrong (it is ~550 m east of
> the real centre) and caught only the eastern moat arm. An earlier probe run showed moat water plus palace roofs but
> mis-attributed the geography until the OSM shapes were measured. Always derive scene bboxes from
> `find_landmarks.py` output.

### Exact command and runtime

```
_tmp_acceptance/bin/arnis-baseline.exe --bbox 39.9108,116.3843,39.9227,116.3973 --output-dir _tmp_acceptance/worlds/forbidden-city --scale 1 --canopy-height=false --map-preview --no-update-check --no-cache-sweep
```

- CLI exit 0, **generation 16.9 s** (phases 1–7, OSM/Overture/trees/ground/save; no canopy fetch).
- World: `_tmp_acceptance/worlds/forbidden-city/Arnis World 1`, **43 files / 24,738,607 B**, 9 regions.
- Verification: **11.1 s**, 5,810 chunks, 1,468,316 columns, 0 chunk errors, 10,751,343 non-air blocks.

### World structure

| Region file | Bytes | Chunks |
|---|---|---|
| r.0.0.mca | 4,210,688 | 1,024 |
| r.0.1.mca | 4,214,784 | 1,024 |
| r.0.2.mca | 2,502,656 | 608 |
| r.1.0.mca | 4,210,688 | 1,024 |
| r.1.1.mca | 4,227,072 | 1,024 |
| r.1.2.mca | 2,510,848 | 608 |
| r.2.0.mca | 794,624 | 192 |
| r.2.1.mca | 794,624 | 192 |
| r.2.2.mca | 475,136 | 114 |

- `level.dat`: 2,378 B, `DataVersion=4189`, `Version={Name: 1.21.4, Id: 4189, Snapshot: false}`,
  `LevelName="Arnis World 1"`, spawn (1, −54, 1), GameType 1, 42 keys (normal vanilla level.dat).
- Chunk bounds X 0–69, Z 0–82; metadata: minMcX 0 maxMcX 1108, minMcZ 0 maxMcZ 1323,
  minGeoLat 39.9108 maxGeoLat 39.9227, minGeoLon 116.3843 maxGeoLon 116.3973, projection `local`, scale 1.
- Preview: `arnis_world_map.png`, 1109×1324, 743,741 B → [docs/verification/accept-forbidden-city.png](accept-forbidden-city.png).

### Block statistics (whole volume)

| Family | Blocks | | Family | Blocks |
|---|---:|---|---|---:|
| water | 340,352 | | stone_bricks | 508,468 |
| glazed_terracotta | **45,716** | | bricks | 86,032 |
| — yellow_glazed_terracotta | **31,077** | | grass_block | 324,406 |
| — orange_glazed_terracotta | 12,872 | | leaves | 980,450 |
| terracotta | 392,940 | | logs | 199,739 |
| red_terracotta | 31,432 | | sand / gravel | 102,062 / 132,494 |
| concrete | 639,540 | | copper / iron_blocks | 3,011 / 1,434 |
| concrete_powder | 31,443 | | roads_paving | 31,443 |
| flowers_plants | 415,765 | | snow | 2 |

Chinese imperial architecture is clearly present: **45,716 glazed-terracotta blocks** (31,077 yellow + 12,872
orange) plus 392,940 terracotta and 31,432 red terracotta form the imperial yellow-tile roofs and red walls, and
508,468 stone bricks form the terrace/platform mass. Top-surface glazed terracotta is only 1,288 cells because
Chinese roofs' uppermost layer uses **stair/slab proxies** — vanilla Minecraft has no glazed stairs/slabs, so
`src/block_definitions.rs:1935-1947` maps yellow/orange glazed roofs to `smooth_sandstone_stairs` and
`cut_sandstone_slab` (top surface shows 7,558 smooth sandstone stairs + 18,545 cut sandstone slabs). The
whole-volume glazed count is therefore the authoritative roof-family metric.

Top-surface families (first-match classifier, sums to 1,468,316 columns): other 368,922; stone 242,744;
leaves 211,252; **water 178,955**; stone_bricks 131,427; grass_block 121,250; concrete 67,535; terracotta 54,009;
dirt 49,169; concrete_powder 25,685; red_terracotta 10,271; gravel 2,685; sand 1,975; glazed_terracotta 1,288;
bricks 1,033; logs 116.

### Landmark / transect evidence

Probes were sampled at OSM coordinates in the generated world (mc mapping from metadata; 5×5 window unless noted):

| Landmark (OSM) | lat, lon | top block | surface y | window |
|---|---|---|---:|---|
| 太和殿 (way 638449347) | 39.915821, 116.390784 | granite_stairs | −13 | granite_stairs 81/81 (terrace/platform under the hall) |
| 午门 (relation 8849989) | 39.912234, 116.390998 | smooth_stone | −50 | polished_andesite 29, smooth_stone 12, stone_bricks 5 |
| 神武门 (relation 8858781) | 39.920919, 116.390575 | granite_stairs | −23 | polished_granite_slab 35, granite_stairs 14 |
| 东华门 (relation 8858938) | 39.913697, 116.395181 | polished_granite_slab | −23 | polished_granite_slab 49/49 |
| 西华门 (relation 8858912) | 39.913395, 116.386688 | polished_granite_slab | −21 | polished_granite_slab 48, granite 1 |
| 宫城中心 (39.9141, 116.3908) | — | stone_bricks | −45 | terracotta 44, smooth_stone 25, polished_andesite_stairs 22 |
| 筒子河 moat east | 39.9160, 116.3959 | water | −57 | **water 25/25** |
| 筒子河 moat north | 39.9216, 116.3908 | birch_leaves | −37 | birch_leaves 25/25 (tree canopy over the bank) |
| 筒子河 moat south | 39.9118, 116.3908 | stone_bricks | −52 | stone_bricks 18, cracked_stone_bricks 5, cobblestone 2 (午门 bridge deck) |
| 筒子河 moat west | 39.9160, 116.3855 | stone_bricks | −54 | stone_bricks 10, quartz_slab 5, gray_wool 5 |

Transects: west→east through the palace at lat 39.9160 (40 steps): other 16, leaves 6, stone_bricks 4, **water 4**
(two moat crossings), stone 4, grass 3, concrete 3, red_terracotta 1. North→south along the central axis at lon
116.3908 (45 steps): stone 24, other 9, leaves 4, stone_bricks 3, grass 3, concrete_powder 2, sand 1.

Visual check of [accept-forbidden-city.png](accept-forbidden-city.png): rectangular 筒子河 moat ring encloses the
palace, yellow roof clusters and red building rows run along the central axis (太和殿 / 中和殿 / 保和殿), gates at the
south and north ends — the scene is recognizably the Forbidden City.

### Pass/fail criteria

| Metric | Expected | Observed | Result |
|---|---|---|---|
| `level_dat.DataVersion` | == 4189 (1.21.4) | 4189 | PASS |
| `chunk_errors` | == 0 | 0 | PASS |
| `families.glazed_terracotta` | ≥ 5,000 | 45,716 | PASS |
| `families.yellow_glazed_terracotta` | ≥ 3,000 | 31,077 | PASS |
| `families.red_terracotta` | ≥ 5,000 | 31,432 | PASS |
| `families.stone_bricks` | ≥ 150,000 | 508,468 | PASS |
| `families.water` | ≥ 50,000 | 340,352 | PASS |
| `preview_exists` | true | true | PASS |

**Verdict: PASS (8/8).**

## 2. 西湖 — West Lake

### Bounding box and derivation

`30.2275,120.1185,30.2645,120.1585` (scale 0.3, i.e. ~3.3 blocks per 10 m).

Derived from OSM relation `2308774` (西湖, `natural=water` multipolygon) bbox
(30.229279,120.118993)–(30.262679,120.157907), plus the 断桥 north tip (30.2608,120.1469), 雷峰塔
(30.2339,120.1450), 花港观鱼 (30.2332,120.1344) and 三潭印月 (30.2412,120.1404) landmarks with ~200 m margin.
Scale 0.3 keeps the world at ~1.42 M columns while preserving the whole lake outline plus causeways and islands.

### Exact command and runtime

```
_tmp_acceptance/bin/arnis-baseline.exe --bbox 30.2275,120.1185,30.2645,120.1585 --output-dir _tmp_acceptance/worlds/west-lake --scale 0.3 --canopy-height=false --map-preview --no-update-check --no-cache-sweep
```

- CLI exit 0, **generation 22.4 s**.
- World: `_tmp_acceptance/worlds/west-lake/Arnis World 1`, **87 files / 24,649,633 B**, 9 regions.
- Verification: **9.8 s**, 5,694 chunks, 1,423,955 columns, 0 chunk errors, 15,341,094 non-air blocks.

### World structure

Region chunks: r.0.0 1,024 (4,214,784 B), r.0.1 1,024 (4,202,496 B), r.0.2 448 (1,847,296 B),
r.1.0 1,024 (4,222,976 B), r.1.1 1,024 (4,210,688 B), r.1.2 448 (1,843,200 B), r.2.0 288 (1,191,936 B),
r.2.1 288 (1,187,840 B), r.2.2 126 (524,288 B).

- `level.dat`: 2,370 B, `DataVersion=4189`, `LevelName="Arnis World 1"`, spawn (1, −40, 1), GameType 1.
- Chunk bounds X 0–72, Z 0–77; metadata maxMcX 1152, maxMcZ 1234, minGeoLat 30.2275 maxGeoLat 30.2645,
  minGeoLon 120.1185 maxGeoLon 120.1585, projection `local`, scale 0.3.
- Preview: `arnis_world_map.png`, 1153×1235, 1,043,444 B → [docs/verification/accept-west-lake.png](accept-west-lake.png).

### Block statistics (whole volume)

| Family | Blocks | | Family | Blocks |
|---|---:|---|---|---:|
| water | **1,992,811** | | stone_bricks | 156,947 |
| glazed_terracotta | 1,562 | | bricks | 40,076 |
| terracotta | 78,195 | | grass_block | 398,128 |
| red_terracotta | 5,007 | | leaves | 464,333 |
| concrete | 228,019 | | logs | 709,853 |
| concrete_powder | 33,767 | | sand / gravel | 138,887 / 937,628 |
| copper / iron_blocks | 101 / 19 | | rails | 198 |
| roads_paving | 33,767 | | flowers_plants | 563,799 |

Top-surface families (sums to 1,423,955 columns): **water 542,989 (38.1%)**; leaves 341,886; other 168,048;
stone 97,148; grass_block 78,811; concrete 71,136; stone_bricks 36,511; terracotta 34,357; concrete_powder 27,493;
dirt 18,397; red_terracotta 4,349; bricks 1,006; sand 730; gravel 692; logs 335; glazed_terracotta 67 (雷峰塔
cyan glaze). The lake water volume plus concrete causeway/shore surfaces are the scene's core evidence.

### Landmark / transect evidence

| Landmark (OSM) | lat, lon | top block | surface y | window |
|---|---|---|---:|---|
| 西湖 centre (relation 2308774) | 30.244238, 120.1362 | water | −46 | **water 169/169** |
| 三潭印月 (way 975360503) | 30.241217, 120.140397 | polished_andesite | −45 | polished_andesite 25, water 15, grass_block 6 (island paths) |
| 雷峰塔 (way 229726934) | 30.233859, 120.1450 | dark_prismarine_slab | −12 | dark_prismarine_slab 38, cyan_glazed_terracotta 11 |
| 断桥 (way 1466925249) | 30.260758, 120.146893 | gray_concrete | −43 | gray_concrete 29, iron_bars 13, water 6 (bridge) |
| 花港观鱼 (way 975340430) | 30.233152, 120.134396 | dirt_path | −44 | dirt_path 25, oak_leaves 13, spruce_leaves 4 |
| 柳浪闻莺 (relation 13132005) | 30.242159, 120.151122 | grass_block | −43 | grass_block 19, spruce_leaves 16, oak_leaves 9 |
| 苏堤 (way node) | 30.244008, 120.134046 | gray_concrete | −46 | gray_concrete 16, oak_leaves 6, short_grass 2 (causeway) |
| 孤山 (relation 20083679) | 30.254, 120.1378 | polished_andesite | −38 | polished_andesite 27, oak_leaves 8, spruce_leaves 6 |
| 白堤 probe | 30.259, 120.144 | water | −46 | water 25/25 (point landed beside the narrow causeway) |
| 湖东岸 | 30.244, 120.152 | polished_andesite | −43 | gray_concrete 17, oak_leaves 12, polished_andesite 11 |
| 湖西岸 | 30.242, 120.122 | water | −46 | water 49/49 |

Transects: north→south at lon 120.1362 (50 steps): water 28, leaves 12, other 4, grass 3, stone 2, concrete 1,
red_terracotta 1. West→east at lat 30.2460 (50 steps): water 33, leaves 5, concrete 4, other 4, stone_bricks 3,
terracotta 2.

Visual check of [accept-west-lake.png](accept-west-lake.png): complete lake outline, 苏堤 diagonal causeway,
白堤 northern causeway, 小瀛洲/三潭印月 island with ring paths near the south-centre plus two small islands,
孤山 peninsula, urban edges — recognizably West Lake.

### Pass/fail criteria

| Metric | Expected | Observed | Result |
|---|---|---|---|
| `level_dat.DataVersion` | == 4189 (1.21.4) | 4189 | PASS |
| `chunk_errors` | == 0 | 0 | PASS |
| `families.water` | ≥ 200,000 | 1,992,811 | PASS |
| `column_count` | ≥ 1,000,000 | 1,423,955 | PASS |
| `preview_exists` | true | true | PASS |

Manual visual criterion ("recognizable lake outline + islands in arnis_world_map.png"): **observed in
visual review** as described above (not machine-enforced).

**Verdict: PASS (5/5).**

## 3. 三峡大坝 — Three Gorges Dam

### Bounding box and derivation

`30.8090,110.9880,30.8420,111.0380` (scale 0.3).

Derived from OSM discovery: 三峡大坝 `waterway=dam` way `894098127` spans (30.816569,110.996190)–
(30.832699,111.012814) with centre (30.824053,111.007661); 三峡大坝电站 relation `10397272`;
三峡升船机 (30.8304,111.0128); 坛子岭景区 (relation `11246110`); upstream 三峡水库, and a downstream Yangtze
reach. The bbox covers the dam line, both banks, the reservoir and the river downstream. (三峡副坝 way `43075622`
at lon 110.978–110.985 lies just west of this bbox and is not covered.)

### Exact command and runtime

```
_tmp_acceptance/bin/arnis-baseline.exe --bbox 30.8090,110.9880,30.8420,111.0380 --output-dir _tmp_acceptance/worlds/three-gorges --scale 0.3 --canopy-height=false --map-preview --no-update-check --no-cache-sweep
```

- CLI exit 0, **generation 14.2 s**.
- World: `_tmp_acceptance/worlds/three-gorges/Arnis World 1`, **23 files / 26,228,539 B**, 9 regions.
- Verification: **10.6 s**, 6,210 chunks, 1,577,733 columns, 0 chunk errors, 16,972,468 non-air blocks.

### World structure

Region chunks: r.0.0 1,024 (4,202,496 B), r.0.1 1,024 (4,202,496 B), r.0.2 160 (663,552 B),
r.1.0 1,024 (4,202,496 B), r.1.1 1,024 (4,202,496 B), r.1.2 160 (663,552 B), r.2.0 832 (3,416,064 B),
r.2.1 832 (3,416,064 B), r.2.2 130 (540,672 B).

- `level.dat`: 2,358 B, `DataVersion=4189`, `LevelName="Arnis World 1"`, spawn (1, −25, 1), GameType 1.
- Chunk bounds X 0–89, Z 0–68; metadata maxMcX 1432, maxMcZ 1100, minGeoLat 30.809 maxGeoLat 30.842,
  minGeoLon 110.988 maxGeoLon 111.038, projection `local`, scale 0.3.
- Preview: `arnis_world_map.png`, 1433×1101, 698,833 B → [docs/verification/accept-three-gorges.png](accept-three-gorges.png).

### Block statistics (whole volume)

| Family | Blocks | | Family | Blocks |
|---|---:|---|---|---:|
| water | **3,239,662** | | stone_bricks | 65,455 |
| glazed_terracotta | 0 | | bricks | 6,627 |
| terracotta | 19,736 | | grass_block | 443,311 |
| red_terracotta | 461 | | leaves | 348,055 |
| concrete | **73,149** | | logs | 531,345 |
| concrete_powder | 13,430 | | sand / gravel | 331,534 / 1,694,537 |
| iron_blocks | 10,017 | | roads_paving | 13,430 |
| flowers_plants | 686,973 | | copper | 0 |

Top-surface families (sums to 1,577,733 columns): **water 799,546 (50.7%)**; leaves 246,359; other 236,594;
grass_block 115,119; stone_bricks 43,866; concrete 37,630; stone 28,588; sand 19,665; dirt 18,964;
terracotta 12,826; concrete_powder 12,103; gravel 5,903; red_terracotta 461; bricks 109.

The Yangtze reservoir and downstream reach dominate the world (3.24 M water blocks, half the top surface). The
73,149 concrete blocks are ordinary road/building surfaces — **baseline Arnis has no dam-structure generator**, so
this scene currently proves terrain + water only. That is expected for phase 1.

### Landmark / transect evidence (baseline)

| Landmark (OSM) | lat, lon | top block | surface y | window |
|---|---|---|---:|---|
| 三峡大坝 dam centre (way 894098127) | 30.824053, 111.007661 | water | −56 | **water 49/49** (no dam body) |
| 水库上游 | 30.828, 111.000 | water | −28 | water 81/81 |
| 大坝下游 | 30.818, 111.015 | water | −56 | water 81/81 |
| 大坝左岸 | 30.824, 110.998 | water | −28 | water 49/49 |
| 大坝右岸 | 30.824, 111.017 | podzol | −48 | oak_leaves 19, gray_concrete 15, podzol 4 |
| 坛子岭景区 (relation 11246110) | 30.829772, 111.017948 | grass_block | −34 | oak_leaves 23, chain 13, grass_block 9 |
| 三峡大坝电站 (relation 10397272) | 30.820055, 111.001325 | deepslate_tiles | −32 | deepslate_tiles 49/49 |
| 三峡升船机 | 30.830395, 111.012824 | white_concrete | −27 | diorite 26, white_concrete 23 |
| 长江南岸 | 30.813, 111.007 | chain | −26 | chain 31, sunflower 5, oak_leaves 4 |
| 长江北岸 | 30.838, 111.020 | short_grass | −12 | short_grass 27, grass_block 12, oak_leaves 4 |

Transects: cross-river at dam lon 111.007661 (60 steps): **water 47, other 6, leaves 3, grass 2, concrete 1,
gravel 1, stone 1** — no continuous barrier. Approximate dam-axis diagonal (40 steps): water 14, stone_bricks 12,
stone 10, sand 2, leaves 1, gravel 1, other 1 — the stone is bank/road material, not a dam wall.

Visual check of [accept-three-gorges.png](accept-three-gorges.png): wide Yangtze/reservoir water, river banks,
roads/trails, and only a thin dark crest line where the OSM dam way lies — **no massive concrete dam body**.
This is the expected baseline gap.

### Pass/fail criteria

| Metric | Expected | Observed | Result |
|---|---|---|---|
| `level_dat.DataVersion` | == 4189 (1.21.4) | 4189 | PASS |
| `chunk_errors` | == 0 | 0 | PASS |
| `families.water` | ≥ 100,000 | 3,239,554 | PASS |
| `column_count` | ≥ 1,000,000 | 1,577,733 | PASS |
| `preview_exists` | true | true | PASS |

The dam-body criterion was checked outside the automated pass/fail and **PASSES in the final post-merge run**
(concrete family 513,151 blocks vs 73,149 baseline; crest, stepped face, spillway and railing components located —
see [Final post-merge run](#final-post-merge-run-2026-12-06-19001902)).

## Minecraft 1.21.10 compatibility

| Item | Value |
|---|---|
| Target version folder | `C:/Users/Thomas/Documents/minecraft/.minecraft/versions/1.21.10-Fabric 0.18.3` |
| Version JSON | `id: 1.21.10`, `world_version: 4556`, protocol 773, pack data major 88, built 2025-10-07, Java 21 |
| Client jar | `1.21.10-Fabric 0.18.3.jar`, 30,592,168 B; Fabric Knot client, version-isolated game dir (mods/config/saves) |
| Arnis output | `DataVersion 4189`, `Version.Name 1.21.4` (this build; declared Java 1.21.4+ in README) |
| Upgrade path | Minecraft datafixer upgrades 4189 → 4556 on world load; expected to succeed silently |

Read-only evidence that the upgrade path works for Arnis worlds: all six pre-existing saves in that version folder
— `Arnis World 1` (LevelName "Arnis World 1"), `Arnis World 2` (LevelName "Arnis World 1"), 学校地图,
新的世界, 新的世界 (1), 红石音乐 — read back `DataVersion 4556` / `Version.Name 1.21.10`
(`acceptance/reports/existing-saves-mc-target.json`, produced by
`acceptance/scripts/check_existing_saves.py`; the file now also lists the three new `Arnis Acceptance -*` copies,
still at 4189 because they have not been loaded). Earlier Arnis worlds were therefore already opened and re-saved
by the real 1.21.10 client, confirming 4189 → 4556 works in this exact installation.

### Final worlds placed in the target saves folder

The three final post-merge worlds were copied into the target version's saves folder as **new** save folders
(`copy_to_saves.ps1 -Force`, run 2026-12-06 after the final acceptance rerun; the six pre-existing saves were not modified):

| New save folder | Source world | Bytes | On-disk DataVersion |
|---|---|---:|---|
| `.../versions/1.21.10-Fabric 0.18.3/saves/Arnis Acceptance - Forbidden City` | `_tmp_acceptance/worlds/forbidden-city/Arnis World 1` | 25,035,611 | 4189 (not loaded yet) |
| `.../versions/1.21.10-Fabric 0.18.3/saves/Arnis Acceptance - West Lake` | `_tmp_acceptance/worlds/west-lake/Arnis World 1` | 24,750,972 | 4189 (not loaded yet) |
| `.../versions/1.21.10-Fabric 0.18.3/saves/Arnis Acceptance - Three Gorges Dam` | `_tmp_acceptance/worlds/three-gorges/Arnis World 1` | 26,272,804 | 4189 (not loaded yet) |

Because the client has not been launched, these copies still carry Arnis' DataVersion 4189 on disk; 1.21.10 will
upgrade them to 4556 through the datafixer when they are first opened, exactly as it already did for the older Arnis
saves. The Three Gorges copy now contains the generated dam body (see [Final post-merge run](#final-post-merge-run-2026-12-06-19001902)).

**Client launch/screenshot was deliberately not attempted by the pipeline** (the target dir is a PCL2
version-isolated game dir whose Java runtime is managed by PCL2 — no vanilla `.minecraft/runtime`). No screenshot is
claimed. Manual check steps for the user:

1. The three final worlds are already present under the target version's `saves/` as new folders (table above).
2. Launch the 1.21.10-Fabric profile via PCL2 (`C:/Users/Thomas/Documents/minecraft/PCL2启动器.exe`), open a world,
   accept/serve the datafixer upgrade, and press F3 to confirm the running client/data version.
3. The 三峡大坝 world shows the dam across the Yangtze; 故宫 shows glazed-roof palace buildings inside the moat;
   西湖 shows the lake, causeways and islands.

## Final post-merge run (2026-12-06 19:00–19:02, AMap default-on)

The merged tree plus the default-AMap change was executed end-to-end: `acceptance.ps1 -Tag postmerge` rebuilt
`target/debug/arnis.exe` (binary SHA-256 `F778F9CDE0D517AD95464E6741B7BAF6217F74D8622FA81FBC25BDFFFDA046B7`)
and regenerated all three worlds with AMap vector footprints fetched automatically (mainland-China bboxes):
the CLI logs show 331 / 377 / 225 AMap buildings added for 故宫 / 西湖 / 三峡 alongside the Overture buildings.

| Scene | generation | chunks / columns | non-air blocks | world size | automated criteria |
|---|---|---:|---:|---:|---|
| 故宫 Forbidden City | 15.8 s | 5,810 / 1,468,316 | 12,651,109 | 23.9 MB (43 files) | **PASS 8/8** |
| 西湖 West Lake | 13.4 s | 5,694 / 1,423,955 | 15,386,713 | 23.6 MB (87 files) | **PASS 5/5** |
| 三峡大坝 Three Gorges Dam | 13.3 s | 6,210 / 1,577,733 | 17,408,476 | 25.1 MB (23 files) | **PASS 5/5** |

**Verdict: 3/3 scenes PASS; the Three Gorges dam-body criterion also PASSES.**

### Block-family comparison (baseline → postmerge)

| Family | 故宫 baseline | 故宫 postmerge | 西湖 baseline | 西湖 postmerge | 三峡 baseline | 三峡 postmerge |
|---|---:|---:|---:|---:|---:|---:|
| water | 340,352 | 340,157 | 1,992,811 | 1,992,692 | 3,239,662 | 3,239,387 |
| glazed_terracotta | 45,716 | 46,152 | 1,562 | 136 | 0 | 0 |
| red_terracotta | 31,432 | 34,673 | 5,007 | 5,062 | 461 | 629 |
| stone_bricks | 508,468 | 910,495 | 156,947 | 175,080 | 65,455 | 61,630 |
| concrete | 639,540 | 899,188 | 228,019 | 188,473 | 73,149 | **513,151** |

Scene-defining Chinese-architecture criteria are unchanged or better (故宫 glazed roof family +436 blocks,
yellow glazed 31,251 / orange glazed 13,009). Building-mass families shifted after the upstream merge and with AMap
footprint enrichment now on by default (e.g. 故宫 stone_bricks 508,468→910,495 as the 331 extra AMap buildings join the
Overture/OSM set, 西湖 concrete 228,019→188,473); the criteria use broad thresholds and all still pass — these shifts
reflect the updated data source, not missing geometry. 三峡 concrete grew **7.0×** over baseline (+440,002 blocks,
513,151 total), which is the dam body.

### 三峡 dam-body evidence

`acceptance/scripts/scan_dam2.py` component analysis of `_tmp_acceptance/worlds/three-gorges/Arnis World 1`
(connected-component scan of the generated blocks; the scene's dam axis runs diagonally across the Yangtze). The
scan was re-run against the new AMap-default world and returned the same dam components as the previous postmerge
world, below:

- **Dam crest:** two smooth-stone components of 1,155 and 1,153 top cells at surface y = −6, bounding boxes
  x[235,430] z[630,831] and x[532,724] z[324,526] — the two abutment segments of the same axis, interrupted only by
  the central spillway notch.
- **Stepped downstream face:** gray-concrete tiers at y −17..−12 (999 / 995 cells), y −29..−24 (962 / 946 cells) and
  y −40..−36 (461 / 342 cells) — three benches of the stepped gravity-dam face.
- **Upstream facing:** a 2,642-cell light-gray-concrete component spanning x[245,732] z[334,839] y −37..−18.
- **Crest railings:** iron-bars components of 143 / 142 cells along x[224,245] z[732,834] y −26..−18.
- **Spillway / powerhouse block:** a 993-cell white-concrete component at x[426,539] z[523,638] y −29..−4.
- The pre-existing dam-centre probe at (30.824053,111.007661) still returns water because that point falls inside the
  central spillway/river notch, i.e. it is a genuine gap in the dam crest rather than missing dam geometry.

The visual cross-check is the legend map [accept-three-gorges-legend.png](accept-three-gorges-legend.png): the gray
dam line crosses the blue Yangtze diagonally, with the lighter upstream face and the downstream stepped benches
visible (see also [accept-three-gorges.png](accept-three-gorges.png)).

### Remaining manual step

Only the Minecraft-client launch remains (see [Minecraft compatibility](#minecraft-12110-compatibility)); the three
final worlds are already copied into the target version's saves folder. No client screenshot is claimed by the
pipeline.

## Evidence index

| Artifact | Path | Notes |
|---|---|---|
| Acceptance run JSON (final) | [`acceptance/reports/acceptance-run-postmerge.json`](acceptance/reports/acceptance-run-postmerge.json) | environment, per-scene criteria, families, regions |
| Acceptance summary (final) | [`acceptance/reports/acceptance-summary-postmerge.md`](acceptance/reports/acceptance-summary-postmerge.md) | machine-generated Markdown by `report_builder.py` |
| Baseline run JSON | [`acceptance/reports/acceptance-run-baseline.json`](acceptance/reports/acceptance-run-baseline.json) | phase-1 comparison (Appendix A) |
| Baseline summary | [`acceptance/reports/acceptance-summary-baseline.md`](acceptance/reports/acceptance-summary-baseline.md) | phase-1 machine summary |
| World verify JSONs (final) | `acceptance/reports/verify-<scene>-postmerge.json` | level.dat, regions, chunk/block histograms |
| Landmark probes (final) | `acceptance/reports/probes-<scene>-postmerge.json` | per-landmark and transect surface blocks |
| Baseline verify/probe JSONs | `acceptance/reports/verify-<scene>-baseline.json`, `probes-<scene>-baseline.json` | phase-1 detail |
| Legend maps | `docs/verification/accept-<scene>-legend.png` | verifier-rendered maps (source maps regenerated in `_tmp_acceptance/reports/`, git-ignored) |
| CLI logs / worlds | `_tmp_acceptance/logs/`, `_tmp_acceptance/worlds/<scene>/Arnis World 1/` | regenerated by the script; `_tmp_acceptance/` is git-ignored |
| Existing saves audit | [`acceptance/reports/existing-saves-mc-target.json`](acceptance/reports/existing-saves-mc-target.json) | DataVersion 4556 evidence for the 1.21.10 upgrade path |
| Pipeline scripts | `docs/verification/acceptance/scripts/`: `acceptance.ps1`, `verify_world.py`, `scene_probes.py`, `find_landmarks.py`, `rerun_verify.py`, `check_existing_saves.py`, `report_builder.py`, `nbt_probe.py`, `landmark_probe.py`, `probe_world.py`, `scan_dam.py`, `scan_dam2.py` | reproducible tooling; `scan_dam2.py` produced the 三峡 component evidence |
| Saves copy script | `docs/verification/acceptance/scripts/copy_to_saves.ps1` | copies worlds into version-folder saves as new folders; skips existing, `-Force` refreshes `Arnis Acceptance -*` only |
| Minecraft saves copies | `.../versions/1.21.10-Fabric 0.18.3/saves/Arnis Acceptance - {Forbidden City,West Lake,Three Gorges Dam}` | 3 final folders, 6 existing saves untouched (DataVersion 4189 until first client load) |
| Scene config | [`acceptance/scenes.json`](acceptance/scenes.json) | bboxes, scale, criteria, bbox derivation, landmarks |
| Probe configs | `acceptance/probes/<scene>.json` | named landmark/transect sample definitions |
| Acceptance PNGs | `docs/verification/accept-<scene>.png`, `docs/verification/accept-<scene>-legend.png` | sizes/SHA-256 below |

PNG checksums (SHA-256, final run):

| File | Bytes | SHA-256 |
|---|---:|---|
| `accept-forbidden-city.png` | 800,504 | `984014dea9510a9426e75e57a0c74973451c60ef31542ba1a249fb69a0043ce5` |
| `accept-forbidden-city-legend.png` | 530,636 | `0da8b04d8b9445c91e067723523f29e96873f857920905735e5bb0a07ac68272` |
| `accept-west-lake.png` | 1,118,713 | `ee75f72d72310d2446d608dce4be8f35e1256697cfabfa0c0b42ede9562502a9` |
| `accept-west-lake-legend.png` | 681,494 | `d328babe0a7aad656c794b9c1bbdf4c1e80a92bfb3b2c173c0e455266042dab3` |
| `accept-three-gorges.png` | 743,089 | `349e2a3f4a24bd3ccbf03c3630b97bc57f372f28f33963a1db4eca82db96170e` |
| `accept-three-gorges-legend.png` | 503,709 | `2f50f7342a4a4d2504b39bce9409c583d22ec299b347a9adf0f47f92daad1b0b` |

## Known gaps and risks

- **AMap generation data is now default-on for mainland China** — the AMap building-footprint source
  ([`docs/amap-data.md`](../amap-data.md)) defaults to `--amap-data=auto`: inside a mainland-China bbox it adds
  AMap vector-tile buildings that OSM/Overture do not cover (only the building layer is decoded, after
  GCJ-02→WGS-84 alignment; OSM/Overture keep priority and AMap only fills gaps). The acceptance worlds were
  generated with defaults and the enrichment is visibly exercised (331 / 377 / 225 AMap buildings added for 故宫 /
  西湖 / 三峡). `--amap-data=off` restores the earlier OSM/Overture-only counts. Roads, water, terrain and elevation
  still come from OSM/elevation/land-cover sources — AMap is enrichment, not a full replacement. The GUI exposes no
  toggle, but GUI generation runs use the same `auto` default. The fetch uses the public AMap web-map endpoint with
  its embedded key, not an official developer API; that endpoint and tile version can change without notice, and
  cached tile versions are the only reproducibility anchor.
- **DataVersion** — Arnis worlds are 1.21.4 / 4189 and rely on the vanilla datafixer for 1.21.10 / 4556; verified
  indirectly via the user's existing upgraded saves, not by opening these three new worlds in the client.
- **Merged-tree differences vs baseline** — building-mass families shifted substantially after the upstream merge
  and with AMap enrichment on by default (e.g. 故宫 stone_bricks 508,468→910,495, 西湖 concrete 228,019→188,473,
  三峡 stone_bricks 65,455→61,630) while all scene criteria still pass; the criteria use broad thresholds, so a
  future data refresh can change counts without failing.
- **Reproducibility** — generation depends on cached OSM/Overture/elevation/land-cover data and the network sources
  behind them; reruns may differ in building detail/counts (criteria use broad thresholds).
- **Client launch** — the three final worlds are copied into the target version's saves folder but were not opened
  by the 1.21.10 client (PCL2-managed Java runtime, no automated launcher); the 4189→4556 upgrade is evidenced
  indirectly. No client screenshot is claimed.
- **Preview rendering** — `arnis_world_map.png` requires `--map-preview`; the Arnis-preview and verifier-legend maps
  are two independent renderings and are both archived for cross-checking.
