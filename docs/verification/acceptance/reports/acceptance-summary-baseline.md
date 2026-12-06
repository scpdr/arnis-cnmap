# Acceptance run: baseline

Generated: 2026-12-06 17:27:03 +08:00
Scenes passed: **3 / 3**

## Environment

| item | value |
| --- | --- |
| repository | E:\dsh-workplace\projects\arnis-cnmap |
| git HEAD | ee467c5ff03a28aa8598de62ebc67d21454ea040 |
| uncommitted changes (git status --porcelain lines) | 158 |
| arnis binary | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\bin\arnis-baseline.exe |
| binary sha256 | 0653BD713932CBC1855621BAC860BB0017FA22CEC709029FE79FA98165FA5A39 |
| binary size / mtime | 128.0 MB / 2026-12-06 16:51:10 |
| cargo build skipped | True |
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
| generation runtime | 16.9 s |
| world directory | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\forbidden-city\Arnis World 1 |
| world size | 23.6 MB (43 files) |
| level.dat DataVersion | 4189 (version name 1.21.4) |
| chunks parsed / columns | 5,810 / 1,468,316 |
| chunk parse errors | 0 |
| non-air blocks | 10,751,343 |
| map preview | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\forbidden-city\Arnis World 1\arnis_world_map.png (exists: True, 726.3 KB) |
| copied preview | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-forbidden-city.png |

Command:

    arnis --bbox 39.9108,116.3843,39.9227,116.3973 --output-dir E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\forbidden-city --scale 1 --canopy-height=false --map-preview --no-update-check --no-cache-sweep

### Pass/fail criteria

| metric | op | expected | observed | pass | note |
| --- | --- | --- | --- | --- | --- |
| level_dat.DataVersion | == | 4189 | 4189 | PASS | Arnis writes Java 1.21.4 / DataVersion 4189 |
| chunk_errors | == | 0 | 0 | PASS | all region chunks parse |
| families.glazed_terracotta | >= | 5000 | 45716 | PASS | Chinese glazed tile roofs (buildings.rs:5895-5946 CHINESE_IMPERIAL_NAMES -> RoofType::Chinese) were generated |
| families.yellow_glazed_terracotta | >= | 3000 | 31077 | PASS | imperial yellow-glaze roof family present |
| families.red_terracotta | >= | 5000 | 31432 | PASS | red palace walls / accents present |
| families.stone_bricks | >= | 150000 | 508468 | PASS | stone-brick palace platform/terrace mass present |
| families.water | >= | 50000 | 340352 | PASS | 筒子河 moat water present |
| preview_exists | exists | True | True | PASS | world/arnis_world_map.png written by --map-preview |

### Block families (whole volume)

| family | blocks |
| --- | --- |
| water | 340,352 |
| glazed_terracotta | 45,716 |
| yellow_glazed_terracotta | 31,077 |
| orange_glazed_terracotta | 12,872 |
| red_glazed_terracotta | 0 |
| terracotta | 392,940 |
| red_terracotta | 31,432 |
| concrete | 639,540 |
| concrete_powder | 31,443 |
| stone_bricks | 508,468 |
| bricks | 86,032 |
| grass_block | 324,406 |
| leaves | 980,450 |
| logs | 199,739 |
| sand | 102,062 |
| gravel | 132,494 |
| roads_paving | 31,443 |
| snow | 2 |
| ice | 0 |
| flowers_plants | 415,765 |

### Region files

| file | bytes | chunks |
| --- | --- | --- |
| r.0.0.mca | 4,210,688 | 1,024 |
| r.0.1.mca | 4,214,784 | 1,024 |
| r.0.2.mca | 2,502,656 | 608 |
| r.1.0.mca | 4,210,688 | 1,024 |
| r.1.1.mca | 4,227,072 | 1,024 |
| r.1.2.mca | 2,510,848 | 608 |
| r.2.0.mca | 794,624 | 192 |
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

## 西湖 West Lake (west-lake)

**Result: PASS**

| item | value |
| --- | --- |
| bbox (min_lat,min_lng,max_lat,max_lng) | 30.2275,120.1185,30.2645,120.1585 |
| scale | 0.3 |
| exit code | 0 |
| generation runtime | 22.4 s |
| world directory | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\west-lake\Arnis World 1 |
| world size | 23.5 MB (87 files) |
| level.dat DataVersion | 4189 (version name 1.21.4) |
| chunks parsed / columns | 5,694 / 1,423,955 |
| chunk parse errors | 0 |
| non-air blocks | 15,341,094 |
| map preview | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\west-lake\Arnis World 1\arnis_world_map.png (exists: True, 1019.0 KB) |
| copied preview | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-west-lake.png |

Command:

    arnis --bbox 30.2275,120.1185,30.2645,120.1585 --output-dir E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\west-lake --scale 0.3 --canopy-height=false --map-preview --no-update-check --no-cache-sweep

### Pass/fail criteria

| metric | op | expected | observed | pass | note |
| --- | --- | --- | --- | --- | --- |
| level_dat.DataVersion | == | 4189 | 4189 | PASS | Arnis writes Java 1.21.4 / DataVersion 4189 |
| chunk_errors | == | 0 | 0 | PASS | all region chunks parse |
| families.water | >= | 200000 | 1992811 | PASS | West Lake water volume generated (lake is ~6.4 km²; at scale 0.3 that is >500k top cells) |
| column_count | >= | 1000000 | 1423955 | PASS | world covers the planned bbox at scale 0.3 |
| preview_exists | exists | True | True | PASS | world/arnis_world_map.png written by --map-preview |

### Block families (whole volume)

| family | blocks |
| --- | --- |
| water | 1,992,811 |
| glazed_terracotta | 1,562 |
| yellow_glazed_terracotta | 0 |
| orange_glazed_terracotta | 0 |
| red_glazed_terracotta | 0 |
| terracotta | 78,195 |
| red_terracotta | 5,007 |
| concrete | 228,019 |
| concrete_powder | 33,767 |
| stone_bricks | 156,947 |
| bricks | 40,076 |
| grass_block | 398,128 |
| leaves | 464,333 |
| logs | 709,853 |
| sand | 138,887 |
| gravel | 937,628 |
| roads_paving | 33,767 |
| snow | 0 |
| ice | 0 |
| flowers_plants | 563,799 |

### Region files

| file | bytes | chunks |
| --- | --- | --- |
| r.0.0.mca | 4,214,784 | 1,024 |
| r.0.1.mca | 4,202,496 | 1,024 |
| r.0.2.mca | 1,847,296 | 448 |
| r.1.0.mca | 4,222,976 | 1,024 |
| r.1.1.mca | 4,210,688 | 1,024 |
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

### Phase 2 criteria (civil structures / merge re-run)

- recognizable lake outline + islands (三潭印月/湖心岛) in arnis_world_map.png: **visual review pending**

## 三峡大坝 Three Gorges Dam (three-gorges)

**Result: PASS**

| item | value |
| --- | --- |
| bbox (min_lat,min_lng,max_lat,max_lng) | 30.8090,110.9880,30.8420,111.0380 |
| scale | 0.3 |
| exit code | 0 |
| generation runtime | 14.2 s |
| world directory | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\three-gorges\Arnis World 1 |
| world size | 25.0 MB (23 files) |
| level.dat DataVersion | 4189 (version name 1.21.4) |
| chunks parsed / columns | 6,210 / 1,577,733 |
| chunk parse errors | 0 |
| non-air blocks | 16,972,468 |
| map preview | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\three-gorges\Arnis World 1\arnis_world_map.png (exists: True, 682.5 KB) |
| copied preview | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-three-gorges.png |

Command:

    arnis --bbox 30.8090,110.9880,30.8420,111.0380 --output-dir E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\worlds\three-gorges --scale 0.3 --canopy-height=false --map-preview --no-update-check --no-cache-sweep

### Pass/fail criteria

| metric | op | expected | observed | pass | note |
| --- | --- | --- | --- | --- | --- |
| level_dat.DataVersion | == | 4189 | 4189 | PASS | Arnis writes Java 1.21.4 / DataVersion 4189 |
| chunk_errors | == | 0 | 0 | PASS | all region chunks parse |
| families.water | >= | 100000 | 3239662 | PASS | Yangtze / Three Gorges reservoir water generated |
| column_count | >= | 1000000 | 1577733 | PASS | world covers the planned bbox at scale 0.3 |
| preview_exists | exists | True | True | PASS | world/arnis_world_map.png written by --map-preview |

### Block families (whole volume)

| family | blocks |
| --- | --- |
| water | 3,239,662 |
| glazed_terracotta | 0 |
| yellow_glazed_terracotta | 0 |
| orange_glazed_terracotta | 0 |
| red_glazed_terracotta | 0 |
| terracotta | 19,736 |
| red_terracotta | 461 |
| concrete | 73,149 |
| concrete_powder | 13,430 |
| stone_bricks | 65,455 |
| bricks | 6,627 |
| grass_block | 443,311 |
| leaves | 348,055 |
| logs | 531,345 |
| sand | 331,534 |
| gravel | 1,694,537 |
| roads_paving | 13,430 |
| snow | 0 |
| ice | 0 |
| flowers_plants | 686,973 |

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

### Phase 2 criteria (civil structures / merge re-run)

- dam wall mass (concrete/stone) across the Yangtze at (30.8241,111.0077): **EXPECTED MISSING in baseline: civil structures (dam/bridge generation) are being added by a concurrent agent (building-opt2). Re-run acceptance.ps1 after the final merge and verify this criterion then.**

## Evidence files

| kind | path |
| --- | --- |
| acceptance run JSON | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\reports\acceptance-run-baseline.json |
| forbidden-city run log | _tmp_acceptance/logs/accept-forbidden-city-baseline.log |
| forbidden-city verify JSON | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\reports\verify-forbidden-city-baseline.json |
| forbidden-city verify PNG | _tmp_acceptance/reports/verify-forbidden-city-baseline-map.png |
| forbidden-city published preview | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-forbidden-city.png |
| west-lake run log | _tmp_acceptance/logs/accept-west-lake-baseline.log |
| west-lake verify JSON | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\reports\verify-west-lake-baseline.json |
| west-lake verify PNG | _tmp_acceptance/reports/verify-west-lake-baseline-map.png |
| west-lake published preview | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-west-lake.png |
| three-gorges run log | _tmp_acceptance/logs/accept-three-gorges-baseline.log |
| three-gorges verify JSON | E:\dsh-workplace\projects\arnis-cnmap\_tmp_acceptance\reports\verify-three-gorges-baseline.json |
| three-gorges verify PNG | _tmp_acceptance/reports/verify-three-gorges-baseline-map.png |
| three-gorges published preview | E:\dsh-workplace\projects\arnis-cnmap\docs\verification\accept-three-gorges.png |

