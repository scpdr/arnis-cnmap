# AMap (高德地图) generation data

Arnis generates worlds from OpenStreetMap geometry, optionally enriched with Overture Maps, laser
scan heights and survey data. In China the freshest building footprints usually live in AMap
(高德地图); its public web map serves them as vector tiles. This fork can pull those footprints
for the requested bounding box and use them as a generation data source, filling gaps that
OSM/Overture leave. AMap is an enrichment layer, not a replacement: OSM and Overture keep
priority, and without a network, with the feature off, or when the area is too large the run
continues with OSM data exactly as before.

The AMap basemap shown in the GUI map picker is a separate, already-present feature; this
document covers the generation data source only.

## Enabling it

`--amap-data` has three modes and defaults to `auto`: a mainland-China bounding box adds AMap
footprints automatically, while runs everywhere else stay on the unchanged OSM/Overture path.
The acceptance scenes in `docs/verification/acceptance-report.md` were generated with this default
(see the scope note there).

```bash
# Mainland China bounding box: auto (the default) fetches AMap footprints and fills the gaps.
cargo run --release -- --output-dir C:/saves --bbox=39.900,116.380,39.920,116.410

# Keep the pure OSM/Overture path, e.g. to reproduce an older acceptance world:
cargo run --release -- --output-dir C:/saves --bbox=39.900,116.380,39.920,116.410 --amap-data=off

# Always try AMap (elsewhere it simply decodes no buildings):
cargo run --release -- --output-dir C:/saves --bbox=... --amap-data=on
```

- `--amap-data auto|off|on` - `auto` (default) fetches only for bounding boxes inside mainland
  China (lng 72.004..137.8347, lat 0.8293..55.8271); `off` never fetches; `on` always tries.
- `--amap-max-tiles N` - most z14 tiles one run may download (default 64). A larger area is
  refused with a warning rather than fetching for a long time; raise it deliberately.
- `--amap-cache-dir DIR` - where downloaded tile versions are cached; defaults to
  `arnis-tile-cache/amap` inside the Arnis cache directory (`ARNIS_CACHE_ROOT` or the OS cache
  directory).
- `--amap-key KEY` or env `AMAP_WEB_KEY` - overrides the public web-map key embedded in the
  AMap web page. This is not an official developer key; see Licensing below.
- `--no-buildings` (and non-Earth bodies) force AMap off: there is nothing to add.
- The GUI has no AMap generation-data toggle yet, but its generation runs use the same default:
  a China bounding box fetches AMap footprints automatically, and elsewhere nothing changes.
  The GUI's AMap basemap is a separate data path (tiles painted on the map, not world data).

Log lines when enabled:

```text
  [+] Fetching AMap vector data...
  Added 123 buildings from AMap
```

With `--debug` the run prints the decoded footprint count, downloads/cache hits/failures and
the tile version used, and the number of AMap footprints skipped because OSM/Overture already
mapped them.

## What is added and how it is merged

Only the building layer of the vector tiles is decoded. Each footprint becomes a
`ProcessedWay` with these tags:

- `building=yes` (AMap's own building-type codes are not mapped yet),
- `source=amap`, so provenance is visible in debug output and downstream tooling,
- `height=<metres>` when AMap carries a height of 10 m or more (same convention as Overture),
- `name` and `name:zh` when the tile carries a name (most tiles have none; names enable the
  fork's Chinese landmark styling heuristics).

Footprints are converted from GCJ-02 to WGS-84, projected with the run's projection, closed as
rings, clipped to the projection bounding box, and degenerate rings (fewer than 3 distinct block
coordinates or area <= 1 block) are dropped. Synthetic ids set the high bit
`0x4000_0000_0000_0000`; this is distinct from the Overture high bit, so passes that recognise
Overture buildings do not treat AMap ones as Overture data.

The fetch runs in parallel with the OSM, Overture and terrain fetches. The merge happens after
`building_sources::merge` (OSM + laser + Overture): `amap::merge_into` runs
`overture::deduplicate_against_osm`, which drops any AMap footprint whose centroid falls inside
the bounding box of an existing OSM/Overture building. Remaining footprints are appended, so
they take part in sorting, water/footprint passes and mode filters like OSM buildings.

## How the keyless fetch works

This is the same undocumented endpoint the public AMap web map uses; no official developer key
is involved. The flow:

1. `GET https://jsapi.amap.com/web/init?key=<web key>` with `Referer: https://ditu.amap.com/`
   returns JSON whose `tile` field is a JSON string; its `v` member is the current tile version
   (a date/hour stamp such as `26_10_26_00`, updated about daily).
2. `POST https://jsapi.amap.com/web_map/get_tile?key=<web key>` with a form body containing
   `version=<v>`, `pbf_version=v2`, `access_oversea=0`, `data_source=1`, `multi_lang=0` and
   `tiles=[{"id":"x_y_z","type":1,"contain_range":2}, ...]` (up to 4 tiles per request).
   The response lists short-lived signed URLs, one per tile. A changed version answers with
   infocode 20000 (`param version not valid`); the client refreshes the version once and retries.
3. `GET` each signed URL immediately (the `auth_key` expires quickly); the response is
   `application/x-protobuf`.

### Tile format

A response is one or more frames of `[4-byte big-endian length][one gzip member]`; decompress
each member and parse the custom protobuf inside:

- top-level repeated field 1 = tile: z, x, y and repeated layer field 4;
- layer: z, x, y, type (0 POI, 1 roads, 2 regions, 3 building, 4 transit) and the body;
- building body: repeated style groups (main key 55001, sub key, resolution) each with a
  ShapeFeatureMulti that holds ShapeFeatures; a ShapeFeature has an optional localized name, a
  packed-zigzag polygon, a rank and a main building height in metres;
- polygon decoding: the first zigzag pair is absolute tile-inner coordinates, every later pair
  is a cumulative delta; each pair is mapped through AMap's Web-Mercator-like coordinate
  helper exactly as the web map's JavaScript does it (32-bit shifts included), yielding GCJ-02
  lon/lat.

Building footprints exist only at z14 with `contain_range=2`: the response embeds the four z15
child building layers covering that z14 tile. Standalone z15/z16 requests return only the
region layer, so the normal z14 parent request is what this provider uses. Each z14 tile covers
`360/2^14 = 0.02197` degrees of longitude and `180/2^14 = 0.01099` degrees of latitude on
AMap's equirectangular tile grid (`x = floor((lng+180)/360*2^14)`, `y = floor((90-lat)/180*2^14)`),
roughly 1.2 km N-S and up to 1.9 km E-W at Chinese latitudes.

The decoded data is in GCJ-02 (the Chinese national coordinate obfuscation), so
`src/amap/gcj.rs` applies the standard WGS-84<->GCJ-02 transform in reverse (six fixed-point
iterations) before projecting. Tile selection pads the bounding box by 0.01 degree so tiles
covering the GCJ-shifted area are included; the offset is about 0.002-0.007 degree.

## Cache and freshness

Decoded tile payloads are cached per tile version:
`<cache>/<sanitized version>/<x>_<y>_<z>.bin` holds the raw downloaded response. A version
string identifies fixed content, so there is no TTL: repeat runs on the same version are free,
and the next day's version is a new directory (old versions are left for the user to prune).
Cache hits, downloads and failures are counted and reported with `--debug`.

## Limits and failure modes

- No network (`--offline` or detached) skips AMap with a warning; the cache is not used as an
  offline fallback for this source yet.
- A bounding box over the tile budget, an unreachable endpoint, a rejected key or malformed
  tiles produce warnings; the run continues with OSM/Overture data. Tiles that do decode are
  still used.
- Footprints crossing a z14 parent tile border can be clipped at the tile edge because the
  embedding is per-parent. The 0.01 degree tile padding keeps the requested area covered, but
  metadata at the exact border of a parent tile can be clipped. This is enrichment-quality data,
  not a cadastral source.
- Names are usually absent; heights are the web map's metres and block well, but floor counts
  are not available.
- The endpoint is not an official API: it can change, rate-limit or block at any time, and the
  embedded web key can be rotated. `--amap-key`/`AMAP_WEB_KEY` exists for that case.
- AMap road lines, water areas and POIs are not decoded yet; the module is ready to grow
  another layer decoder but only the building layer is implemented.

## Licensing and legal notes

The endpoint is the public AMap web map's internal vector-tile service, called with the same
embedded web key a browser would use. It is not a licensed developer API, there is no SLA and
no documented quota. The code is designed to be polite: it fetches only the tiles for one
user-requested bounding box, batches at most four tiles per request, requests them sequentially,
and caches responses so repeat work is free. Do not use it to bulk-harvest map data, and do not
expect it to keep working forever.

AMap map data is copyright AutoNavi (高德地图). Generating a private Minecraft world from a
user-selected area is analogous to viewing that area on the map, but nothing here grants
redistribution or commercial rights to AMap data. If a world is shared publicly, credit the map
data (高德地图 / AutoNavi) as you would for any map-derived work. For guaranteed licensing,
quotas and support, use AMap's official Web Service API with your own key instead: its
`place/text` with `extensions=all` returns AOI polygons and `place/around` returns nearby POIs.
That path is intentionally not implemented here because it needs a per-user official key and its
terms vary by account; `--amap-key`/`AMAP_WEB_KEY` overrides the web-map key only, not a Web
Service key.

## Architecture

| File | Purpose |
| --- | --- |
| `src/amap/mod.rs` | options, fetch orchestration, tile budget, GCJ->WGS->block conversion, merge |
| `src/amap/client.rs` | web/init version discovery, batched get_tile POST, signed-url download |
| `src/amap/decode.rs` | gzip frame splitter and custom protobuf decoder (tiles -> footprints) |
| `src/amap/gcj.rs` | WGS-84<->GCJ-02 transform and inverse |
| `src/amap/protobuf.rs` | minimal protobuf reader used by the tile decoder |
| `src/amap/cache.rs` | version-keyed tile cache |
| `src/amap/testdata/tile_z14_13489_4559.bin` | captured Beijing tile (746 footprints) for offline tests |

The CLI wiring lives in `src/args.rs` (`--amap-data`, `--amap-key`, `--amap-cache-dir`,
`--amap-max-tiles`, `AmapMode`); the parallel fetch and merge are in `src/main.rs`.

## Tests

All tests are offline; the fixture tile is decoded and converted to block coordinates in memory:

```bash
cargo test --bin arnis amap
```

Covered: gzip frame splitting, protobuf reader error paths, known GCJ/WGS pairs and roundtrip,
fixture decode (746 footprints, bbox, heights, no names), cumulative polygon reconstruction,
tile selection and budget, cache write/read, conversion to closed building ways with the AMap id
bit and tags, and the merge/dedupe rules. The full suite (`cargo test --bin arnis`) stays green
with AMap off by default.

## A real smoke test

With network access, a small Beijing bbox proves the path end to end:

```bash
cargo run --release -- --output-dir C:/tmp/amap-test --bbox=39.900,116.380,39.920,116.410 --amap-data=on --amap-max-tiles=2 --debug
```

Expect `Fetching AMap vector data...`, a decoded/tile-count debug line, `Added N buildings from
AMap`, and a generated world. The fixture used by the tests was captured from tile
`13489_4559_14`, the same area.
