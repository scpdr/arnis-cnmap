# Acceptance run: postmerge

Generated: 2026-12-06 18:39:11 +08:00
Scenes passed: **3 / 3**

## Environment

| item | value |
| --- | --- |
| repository | E:\dsh-workplace\projects\arnis-cnmap |
| git HEAD | ee467c5ff03a28aa8598de62ebc67d21454ea040 |
| uncommitted changes (git status --porcelain lines) | 59 |
| arnis binary | E:\dsh-workplace\projects\arnis-cnmap\target\debug\arnis.exe |
| binary sha256 | 8EC57CA341D958E4A8E0216CEBEF10BC439417648B5EE2CB41B1F6C568BC083F |
| binary size / mtime | 131.2 MB / 2026-12-06 18:37:44 |
| cargo build skipped | False |
| verify skipped | False |
| python | C:/Users/Thomas/.dsh/dsh-runtimes/dsh-primary-runtime/dependencies/python/python.exe |
| Minecraft target | C:/Users/Thomas/Documents/minecraft/.minecraft/versions/1.21.10-Fabric 0.18.3 (version id 1.21.10, level.dat DataVersion 4556) |
| Arnis expected level.dat | DataVersion 4189 / version name 1.21.4 |

> Minecraft target note: Target client is Minecraft 1.21.10 (DataVersion 4556). Arnis writes Java 1.21.4 worlds (DataVersion 4189); 1.21.10 upgrades them through the vanilla datafixer on load. Existing saves of earlier Arnis worlds in this version folder already read at 4556, confirming the upgrade path.

## 故宫 Forbidden City (forbidden-city)

**Result: PASS**

| item | value |
| --- | --- |
| bbox (min_lat,min_lng,max_lat,max_lng) | 39.9108,116.3843,39.9227,116.3973 |
| scale | 1 |
| exit code | 0 |
| generation runtime | 14.5 s |
| world directory | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\forbidden-city\Arnis World 1 |
| world size | 23.7 MB (43 files) |
| level.dat DataVersion | 4189 (version name 1.21.4) |
| chunks parsed / columns | 5,810 / 1,468,316 |
| chunk parse errors | 0 |
| non-air blocks | 11,284,869 |
| map preview | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\forbidden-city\Arnis World 1\arnis_world_map.png (exists: True, 761.8 KB) |
| copied preview | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-forbidden-city.png |

Command:

    arnis --bbox 39.9108,116.3843,39.9227,116.3973 --output-dir E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\forbidden-city --scale 1 --canopy-height=false --map-preview --no-update-check --no-cache-sweep

### Pass/fail criteria

| metric | op | expected | observed | pass | note |
| --- | --- | --- | --- | --- | --- |
| level_dat.DataVersion | == | 4189 | 4189 | PASS | Arnis writes Java 1.21.4 / DataVersion 4189 |
| chunk_errors | == | 0 | 0 | PASS | all region chunks parse |
| families.glazed_terracotta | >= | 5000 | 45778 | PASS | Chinese glazed tile roofs (buildings.rs:5895-5946 CHINESE_IMPERIAL_NAMES -> RoofType::Chinese) were generated |
| families.yellow_glazed_terracotta | >= | 3000 | 30931 | PASS | imperial yellow-glaze roof family present |
| families.red_terracotta | >= | 5000 | 30823 | PASS | red palace walls / accents present |
| families.stone_bricks | >= | 150000 | 475292 | PASS | stone-brick palace platform/terrace mass present |
| families.water | >= | 50000 | 340352 | PASS | 筒子河 moat water present |
| preview_exists | exists | True | True | PASS | world/arnis_world_map.png written by --map-preview |

### Block families (whole volume)

| family | blocks |
| --- | --- |
| water | 340,352 |
| glazed_terracotta | 45,778 |
| yellow_glazed_terracotta | 30,931 |
| orange_glazed_terracotta | 12,954 |
| red_glazed_terracotta | 0 |
| terracotta | 373,422 |
| red_terracotta | 30,823 |
| concrete | 605,309 |
| concrete_powder | 63,409 |
| stone_bricks | 475,292 |
| bricks | 82,406 |
| grass_block | 321,660 |
| leaves | 968,364 |
| logs | 196,372 |
| sand | 103,653 |
| gravel | 132,494 |
| roads_paving | 63,409 |
| snow | 2 |
| ice | 0 |
| flowers_plants | 412,196 |

### Region files

| file | bytes | chunks |
| --- | --- | --- |
| r.0.0.mca | 4,222,976 | 1,024 |
| r.0.1.mca | 4,231,168 | 1,024 |
| r.0.2.mca | 2,510,848 | 608 |
| r.1.0.mca | 4,218,880 | 1,024 |
| r.1.1.mca | 4,239,360 | 1,024 |
| r.1.2.mca | 2,535,424 | 608 |
| r.2.0.mca | 802,816 | 192 |
| r.2.1.mca | 794,624 | 192 |
| r.2.2.mca | 475,136 | 114 |

### BBox derivation

Derived from OSM discovery JSON: relation 9511883 故宫 boundary/historic ring (39.911621,116.386202)-(39.921191,116.395390) and moat way 4845030 筒子河 (39.911529,116.385279)-(39.921864,116.396280); bbox adds ~10-20 m margin. (The remembered 39.9163,116.3972 is WRONG: 故宫 center from OSM is 39.9141,116.3908; a bbox around the remembered longitude only caught the east moat.)

### Landmarks checked (OSM)

- 太和殿 (OSM way 638449347): 39.915821, 116.390784
- 午门 (OSM relation 8849989): 39.912234, 116.390998
- 神武门 (OSM relation 8858781): 39.920919, 116.390575
- 东华门 (OSM relation 8858938): 39.913697, 116.395181
- 西华门 (OSM relation 8858912): 39.913395, 116.386688
- 筒子河 moat ring (OSM way 4845030): 39.916700, 116.390800

### Scene probes (top-surface evidence at OSM landmarks)

Surface block families (top cell per column): other 374,766, stone 249,850, leaves 208,903, water 178,921, grass_block 120,683, stone_bricks 109,332, terracotta 59,075, concrete 56,672

| probe | lat, lon | top block | surface y | 5x5 window top blocks |
| --- | --- | --- | --- | --- |
| taihedian | 39.915821, 116.390784 | granite_stairs | -9 | granite_stairs x81 |
| wumen | 39.912234, 116.390998 | andesite | -46 | polished_andesite x29, light_gray_concrete_powder x7, andesite x5, stone_bricks x5, cobblestone x2, stone x1 |
| shenwumen | 39.920919, 116.390575 | granite_stairs | -19 | polished_granite_slab x35, granite_stairs x14 |
| donghuamen | 39.913697, 116.395181 | polished_granite_slab | -19 | polished_granite_slab x49 |
| xihuamen | 39.913395, 116.386688 | polished_granite_slab | -17 | polished_granite_slab x48, granite x1 |
| palace-center | 39.914100, 116.390800 | stone_bricks | -41 | terracotta x40, smooth_stone x24, polished_andesite_stairs x22, polished_diorite_slab x13, stone x12, stone_bricks x10 |
| moat-north | 39.921600, 116.390800 | birch_leaves | -33 | birch_leaves x25 |
| moat-east | 39.916000, 116.395900 | water | -53 | water x25 |
| moat-south | 39.911800, 116.390800 | stone_bricks | -48 | stone_bricks x18, cracked_stone_bricks x5, cobblestone x2 |
| moat-west | 39.916000, 116.385500 | stone_bricks | -50 | stone_bricks x10, quartz_slab x5, gray_wool x5, cracked_stone_bricks x4, cobblestone x1 |

- line west-east through palace lat 39.9160 (41 samples): families other 14, stone 6, leaves 6, stone_bricks 4, water 4, grass_block 3, concrete 2, terracotta 1, red_terracotta 1
- line north-south through axis lon 116.3908 (46 samples): families stone 24, other 9, grass_block 4, leaves 4, stone_bricks 2, concrete_powder 2, sand 1

## 西湖 West Lake (west-lake)

**Result: PASS**

| item | value |
| --- | --- |
| bbox (min_lat,min_lng,max_lat,max_lng) | 30.2275,120.1185,30.2645,120.1585 |
| scale | 0.3 |
| exit code | 0 |
| generation runtime | 13.2 s |
| world directory | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\west-lake\Arnis World 1 |
| world size | 23.6 MB (87 files) |
| level.dat DataVersion | 4189 (version name 1.21.4) |
| chunks parsed / columns | 5,694 / 1,423,955 |
| chunk parse errors | 0 |
| non-air blocks | 15,336,669 |
| map preview | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\west-lake\Arnis World 1\arnis_world_map.png (exists: True, 1.1 MB) |
| copied preview | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-west-lake.png |

Command:

    arnis --bbox 30.2275,120.1185,30.2645,120.1585 --output-dir E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\west-lake --scale 0.3 --canopy-height=false --map-preview --no-update-check --no-cache-sweep

### Pass/fail criteria

| metric | op | expected | observed | pass | note |
| --- | --- | --- | --- | --- | --- |
| level_dat.DataVersion | == | 4189 | 4189 | PASS | Arnis writes Java 1.21.4 / DataVersion 4189 |
| chunk_errors | == | 0 | 0 | PASS | all region chunks parse |
| families.water | >= | 200000 | 1992833 | PASS | West Lake water volume generated (lake is ~6.4 km²; at scale 0.3 that is >500k top cells) |
| column_count | >= | 1000000 | 1423955 | PASS | world covers the planned bbox at scale 0.3 |
| preview_exists | exists | True | True | PASS | world/arnis_world_map.png written by --map-preview |

### Block families (whole volume)

| family | blocks |
| --- | --- |
| water | 1,992,833 |
| glazed_terracotta | 136 |
| yellow_glazed_terracotta | 0 |
| orange_glazed_terracotta | 0 |
| red_glazed_terracotta | 0 |
| terracotta | 93,056 |
| red_terracotta | 4,818 |
| concrete | 168,291 |
| concrete_powder | 71,296 |
| stone_bricks | 169,366 |
| bricks | 34,861 |
| grass_block | 395,292 |
| leaves | 462,275 |
| logs | 706,564 |
| sand | 136,805 |
| gravel | 937,623 |
| roads_paving | 71,296 |
| snow | 0 |
| ice | 0 |
| flowers_plants | 559,948 |

### Region files

| file | bytes | chunks |
| --- | --- | --- |
| r.0.0.mca | 4,222,976 | 1,024 |
| r.0.1.mca | 4,202,496 | 1,024 |
| r.0.2.mca | 1,843,200 | 448 |
| r.1.0.mca | 4,222,976 | 1,024 |
| r.1.1.mca | 4,218,880 | 1,024 |
| r.1.2.mca | 1,843,200 | 448 |
| r.2.0.mca | 1,191,936 | 288 |
| r.2.1.mca | 1,187,840 | 288 |
| r.2.2.mca | 524,288 | 126 |

### BBox derivation

Derived from OSM discovery JSON: relation 2308774 西湖 water multipolygon bbox (30.229279,120.118993)-(30.262679,120.157907) plus 断桥 30.2608 / 雷峰塔 30.2339 / 花港观鱼 30.2289 landmarks and margin. scale 0.3 keeps ~1.4 M columns.

### Landmarks checked (OSM)

- 西湖 water body (OSM relation 2308774): 30.244238, 120.136200
- 三潭印月 (OSM way 975360503): 30.241217, 120.140397
- 雷峰塔 (OSM way 229726934): 30.233859, 120.145000
- 断桥 (OSM way 1466925249): 30.260758, 120.146893
- 花港观鱼 (OSM way 975340430): 30.233152, 120.134396
- 柳浪闻莺 (OSM relation 13132005): 30.242159, 120.151122
- 苏堤 (OSM ways 30072131 etc.): 30.244008, 120.134046

### Scene probes (top-surface evidence at OSM landmarks)

Surface block families (top cell per column): water 543,045, leaves 340,213, other 173,277, stone 97,017, grass_block 77,653, concrete_powder 55,059, terracotta 49,884, concrete 40,229

| probe | lat, lon | top block | surface y | 5x5 window top blocks |
| --- | --- | --- | --- | --- |
| lake-center | 30.244238, 120.136200 | water | -46 | water x169 |
| santan-yinyue | 30.241217, 120.140397 | polished_andesite | -45 | polished_andesite x25, water x15, grass_block x6, short_grass x3 |
| leifengta | 30.233859, 120.145000 | smooth_stone | -13 | smooth_stone x48, iron_trapdoor x1 |
| duanqiao | 30.260758, 120.146893 | gray_concrete | -43 | gray_concrete x29, iron_bars x13, water x6, iron_trapdoor x1 |
| huagang | 30.233152, 120.134396 | dirt_path | -44 | dirt_path x25, oak_leaves x13, spruce_leaves x4, short_grass x2, grass_block x2, coarse_dirt x1 |
| liulang | 30.242159, 120.151122 | grass_block | -43 | grass_block x20, spruce_leaves x12, oak_leaves x12, dark_oak_leaves x3, short_grass x2 |
| sudi | 30.244008, 120.134046 | gray_concrete | -46 | gray_concrete x16, oak_leaves x6, short_grass x2, light_gray_concrete_powder x1 |
| baidi | 30.259000, 120.144000 | water | -46 | water x25 |
| gushan | 30.254000, 120.137800 | polished_andesite | -38 | polished_andesite x27, oak_leaves x11, spruce_leaves x6, grass_block x2, podzol x2, oak_stairs x1 |
| lake-east-shore | 30.244000, 120.152000 | polished_andesite | -43 | oak_leaves x12, polished_andesite x11, cyan_terracotta x9, gray_concrete_powder x8, spruce_leaves x4, grass_block x4 |
| lake-west-shore | 30.242000, 120.122000 | water | -46 | water x49 |

- line lake north-south lon 120.1362 (51 samples): families water 28, leaves 12, other 4, grass_block 3, stone 2, concrete 1, red_terracotta 1
- line lake west-east lat 30.2460 (51 samples): families water 33, leaves 5, other 4, stone_bricks 3, concrete_powder 2, concrete 2, terracotta 2

### Phase 2 criteria (civil structures / merge re-run)

- recognizable lake outline + islands (三潭印月/湖心岛) in arnis_world_map.png: **visual review pending**

## 三峡大坝 Three Gorges Dam (three-gorges)

**Result: PASS**

| item | value |
| --- | --- |
| bbox (min_lat,min_lng,max_lat,max_lng) | 30.8090,110.9880,30.8420,111.0380 |
| scale | 0.3 |
| exit code | 0 |
| generation runtime | 15.8 s |
| world directory | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\three-gorges\Arnis World 1 |
| world size | 25.0 MB (23 files) |
| level.dat DataVersion | 4189 (version name 1.21.4) |
| chunks parsed / columns | 6,210 / 1,577,733 |
| chunk parse errors | 0 |
| non-air blocks | 17,386,355 |
| map preview | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\three-gorges\Arnis World 1\arnis_world_map.png (exists: True, 717.3 KB) |
| copied preview | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-three-gorges.png |

Command:

    arnis --bbox 30.8090,110.9880,30.8420,111.0380 --output-dir E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\three-gorges --scale 0.3 --canopy-height=false --map-preview --no-update-check --no-cache-sweep

### Pass/fail criteria

| metric | op | expected | observed | pass | note |
| --- | --- | --- | --- | --- | --- |
| level_dat.DataVersion | == | 4189 | 4189 | PASS | Arnis writes Java 1.21.4 / DataVersion 4189 |
| chunk_errors | == | 0 | 0 | PASS | all region chunks parse |
| families.water | >= | 100000 | 3239554 | PASS | Yangtze / Three Gorges reservoir water generated |
| column_count | >= | 1000000 | 1577733 | PASS | world covers the planned bbox at scale 0.3 |
| preview_exists | exists | True | True | PASS | world/arnis_world_map.png written by --map-preview |

### Block families (whole volume)

| family | blocks |
| --- | --- |
| water | 3,239,554 |
| glazed_terracotta | 0 |
| yellow_glazed_terracotta | 0 |
| orange_glazed_terracotta | 0 |
| red_glazed_terracotta | 0 |
| terracotta | 34,853 |
| red_terracotta | 461 |
| concrete | 506,524 |
| concrete_powder | 32,652 |
| stone_bricks | 60,203 |
| bricks | 5,164 |
| grass_block | 441,729 |
| leaves | 346,675 |
| logs | 529,422 |
| sand | 329,021 |
| gravel | 1,691,798 |
| roads_paving | 32,652 |
| snow | 0 |
| ice | 0 |
| flowers_plants | 684,707 |

### Region files

| file | bytes | chunks |
| --- | --- | --- |
| r.0.0.mca | 4,202,496 | 1,024 |
| r.0.1.mca | 4,202,496 | 1,024 |
| r.0.2.mca | 663,552 | 160 |
| r.1.0.mca | 4,202,496 | 1,024 |
| r.1.1.mca | 4,202,496 | 1,024 |
| r.1.2.mca | 663,552 | 160 |
| r.2.0.mca | 3,416,064 | 832 |
| r.2.1.mca | 3,416,064 | 832 |
| r.2.2.mca | 540,672 | 130 |

### BBox derivation

Derived from OSM discovery JSON: 三峡大坝 waterway=dam way 894098127 (30.816569,110.996190)-(30.832699,111.012814), 三峡大坝电站 relation 10397272, 三峡升船机 30.8304,111.0128, 坛子岭景区 30.8298,111.0179, upstream 三峡水库; bbox covers dam + reservoir + downstream river reach.

### Landmarks checked (OSM)

- 三峡大坝 dam line (OSM way 894098127 waterway=dam): 30.824053, 111.007661
- 三峡大坝电站 (OSM relation 10397272): 30.820055, 111.001325
- 三峡副坝 (OSM way 43075622): 30.818865, 110.981070
- 三峡升船机 (OSM way 820099709): 30.830395, 111.012824
- 坛子岭景区 (OSM relation 11246110): 30.829772, 111.017948

### Scene probes (top-surface evidence at OSM landmarks)

Surface block families (top cell per column): water 799,295, leaves 245,386, other 236,893, grass_block 114,601, stone_bricks 34,069, concrete_powder 29,181, stone 28,884, terracotta 27,454

| probe | lat, lon | top block | surface y | 5x5 window top blocks |
| --- | --- | --- | --- | --- |
| dam-center | 30.824053, 111.007661 | water | -56 | water x49 |
| reservoir-upstream | 30.828000, 111.000000 | water | -28 | water x81 |
| downstream | 30.818000, 111.015000 | water | -56 | water x81 |
| dam-left-bank | 30.824000, 110.998000 | water | -28 | water x49 |
| dam-right-bank | 30.824000, 111.017000 | podzol | -48 | oak_leaves x19, cyan_terracotta x8, gray_concrete_powder x7, podzol x4, stone_bricks x3, coarse_dirt x2 |
| tanzi-ling | 30.829772, 111.017948 | grass_block | -34 | oak_leaves x23, chain x13, grass_block x9, short_grass x3, lilac x1 |
| powerplant | 30.820055, 111.001325 | deepslate_tiles | -32 | deepslate_tiles x49 |
| ship-lift | 30.830395, 111.012824 | white_concrete | -27 | diorite x26, white_concrete x23 |
| yangtze-south | 30.813000, 111.007000 | chain | -26 | chain x31, sunflower x5, oak_leaves x4, coarse_dirt x4, grass_block x2, stone_bricks x2 |
| yangtze-north | 30.838000, 111.020000 | short_grass | -12 | short_grass x27, grass_block x12, oak_leaves x4, spruce_leaves x4, oxeye_daisy x1, stone x1 |

- line cross-river at dam lon 111.007661 (61 samples): families water 47, other 6, leaves 3, grass_block 2, concrete 2, stone 1
- line dam-axis approx bbox diagonal (41 samples): families water 14, concrete 12, stone 7, other 3, sand 2, stone_bricks 2, leaves 1

### Phase 2 criteria (civil structures / merge re-run)

- dam wall mass (concrete/stone) across the Yangtze at (30.8241,111.0077): **EXPECTED MISSING in baseline: civil structures (dam/bridge generation) are being added by a concurrent agent (building-opt2). Re-run acceptance.ps1 after the final merge and verify this criterion then.**

## Evidence files

| kind | path |
| --- | --- |
| acceptance run JSON | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\reports\acceptance-run-postmerge.json |
| forbidden-city run log | _tmp_acceptance/logs/accept-forbidden-city-postmerge.log |
| forbidden-city verify JSON | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\reports\verify-forbidden-city-postmerge.json |
| forbidden-city verify PNG | _tmp_acceptance/reports/verify-forbidden-city-postmerge-map.png |
| forbidden-city published preview | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-forbidden-city.png |
| forbidden-city published legend map | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-forbidden-city-legend.png |
| forbidden-city scene probes JSON | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\reports\probes-forbidden-city-postmerge.json |
| west-lake run log | _tmp_acceptance/logs/accept-west-lake-postmerge.log |
| west-lake verify JSON | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\reports\verify-west-lake-postmerge.json |
| west-lake verify PNG | _tmp_acceptance/reports/verify-west-lake-postmerge-map.png |
| west-lake published preview | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-west-lake.png |
| west-lake published legend map | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-west-lake-legend.png |
| west-lake scene probes JSON | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\reports\probes-west-lake-postmerge.json |
| three-gorges run log | _tmp_acceptance/logs/accept-three-gorges-postmerge.log |
| three-gorges verify JSON | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\reports\verify-three-gorges-postmerge.json |
| three-gorges verify PNG | _tmp_acceptance/reports/verify-three-gorges-postmerge-map.png |
| three-gorges published preview | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-three-gorges.png |
| three-gorges published legend map | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-three-gorges-legend.png |
| three-gorges scene probes JSON | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\reports\probes-three-gorges-postmerge.json |

