<img src="assets/git/banner.png" width="100%" alt="Banner">

# Arnis [![CI Build Status](https://github.com/louis-e/arnis/actions/workflows/ci-build.yml/badge.svg)](https://github.com/louis-e/arnis/actions) [<img alt="GitHub Release" src="https://img.shields.io/github/v/release/louis-e/arnis" />](https://github.com/louis-e/arnis/releases) [<img alt="GitHub Downloads (all assets, all releases" src="https://img.shields.io/github/downloads/louis-e/arnis/total" />](https://github.com/louis-e/arnis/releases) [![Download here](https://img.shields.io/badge/Download-here-green)](https://github.com/louis-e/arnis/releases) [![Discord](https://img.shields.io/discord/1326192999738249267?label=Discord&color=%237289da)](https://discord.gg/mA2g69Fhxq)

Arnis creates complex and accurate Minecraft Java Edition (1.21.4+), Bedrock Edition, Luanti (Minetest) and Hytale worlds that reflect real-world geography, topography, and architecture.

This free and open source project is designed to handle large-scale geographic data from the real world and generate detailed Minecraft worlds. The algorithm processes geospatial data from OpenStreetMap as well as elevation data to create an accurate Minecraft representation of terrain and architecture.
Generate your hometown, big cities, and natural landscapes with ease!

_**Want mobile generation or larger map sizes?** [MapSmith](https://arnismc.com/mapsmith/) generates worlds in your browser, no install required._

![Minecraft Preview](assets/git/preview.jpg)
<i>This GitHub page and [arnismc.com](https://arnismc.com) are the only official project websites. Do not download Arnis from any other website.</i>

## :keyboard: Usage
<img width="60%" src="assets/git/gui.png"><br>
Download the [latest release](https://github.com/louis-e/arnis/releases/) or [compile](#trophy-open-source) the project on your own.

Choose your area on the map using the rectangle tool, then simply click on <i>Start Generation</i>!
Additionally, you can customize various generation settings, such as world scale, spawn point, or building interior generation.

## :cn: Chinese map support (this fork)

This fork extends upstream Arnis 3.5 with Chinese map sources and Chinese architecture.

- **Amap (高德) basemaps** — the Map Theme picker offers *Amap Road* and *Amap Satellite*, served from Amap's public tile endpoints without an API key. Amap publishes GCJ-02 tiles, so the layer converts every WGS-84 tile slot to the matching GCJ-02 tile: the imagery lines up with OSM, Esri and the elevation data instead of showing the usual several-hundred-metre shift.
- **Amap (高德) generation data** — generation now defaults to AMap's fresh vector-tile building footprints for mainland-China bounding boxes (`--amap-data=auto`, the default; `off`/`on` override), filling gaps OpenStreetMap/Overture leave: fetch, decode, GCJ-02 to WGS-84, merge (OSM wins on overlap). Keyless, cached per tile version, falls back to OSM when offline. See [docs/amap-data.md](docs/amap-data.md).
- **Chinese architecture** — buildings are recognised from `building:architecture=chinese`, Chinese name keywords (palaces 宫/殿/坛, temples 寺/庙/祠/塔, courtyard houses 四合院/民居/老街 and more), and `building=temple|shrine|pagoda` inside the East Asia material region. Imperial halls get red walls under yellow glazed-tile roofs with lifted eave corners (RoofType::Chinese, also selectable with `roof:shape=chinese`), temples get grey and green glaze, and courtyard houses grey tile with plain gable roofs. The new glazed-tile blocks are mapped for the Java, Bedrock, Luanti and Hytale exporters.
- **Civil structures** — `waterway=dam|weir`, `man_made=dam|embankment|dyke|levee|cooling_tower` and `aeroway=control_tower` now build their real shapes from the OSM geometry: concrete gravity dams with a crest road, stepped downstream face, spillway piers and gates, outlet towers and a powerhouse, earth-fill dams, weirs, levees, hyperbolic cooling towers and airport control towers (see `src/element_processing/civil.rs`).
- **Acceptance** — the 故宫 (Forbidden City), 西湖 (West Lake) and 三峡大坝 (Three Gorges Dam) scenes are generated and verified against the Minecraft **1.21.10-Fabric 0.18.3** client; evidence and metrics are in [docs/verification/acceptance-report.md](docs/verification/acceptance-report.md).

Screenshots: [Amap Road basemap over Beijing](docs/verification/amap-road-beijing.png) · [Amap Satellite basemap aligned to WGS-84](docs/verification/amap-satellite-beijing.png).

中文摘要：地图主题内置高德道路/卫星底图（自动纠偏 GCJ-02），中国区域生成默认使用高德矢量建筑数据（`--amap-data=auto` 默认，`off` 关闭）；中式建筑按标签与名称识别——宫殿红墙黄琉璃瓦飞檐、寺庙灰绿琉璃瓦、民居青灰瓦硬山，并在各导出格式中映射为对应方块；同时按 OSM 几何生成大坝、堰、堤防、冷却塔、塔台等土木结构，故宫/西湖/三峡大坝场景已用 1.21.10-Fabric 客户端验证。

## 📚 Documentation

<img src="assets/git/documentation.png" width="100%" alt="Banner">

Full documentation is available in the [GitHub Wiki](https://github.com/louis-e/arnis/wiki/), covering topics such as generation settings, command line usage, technical explanations, FAQs and contribution guidelines.

[backgroundvid.webm](https://github.com/user-attachments/assets/420acc19-a850-418e-8397-1a45b05582ab)

## :trophy: Open Source
#### Key objectives of this project
- **Modularity**: Ensure that all components (e.g., data fetching, processing, and world generation) are cleanly separated into distinct modules for better maintainability and scalability.
- **Performance Optimization**: We aim to maintain strong performance and fast world generation.
- **Comprehensive Documentation**: Detailed in-code documentation for a clear structure and logic.
- **User-Friendly Experience**: Focus on making the project easy to use for end users.
- **Cross-Platform Support**: We want this project to run smoothly on Windows, macOS, and Linux.

#### How to contribute
This project is open source and welcomes contributions from everyone! Whether you're interested in fixing bugs, improving performance, adding new features, or enhancing documentation, your input is valuable. Simply fork the repository, make your changes, and submit a pull request. Please respect the above-mentioned key objectives. Contributions of all levels are appreciated, and your efforts help improve this tool for everyone.

Command line Build: ```cargo run --release --no-default-features -- --output-dir="C:/YOUR_PATH/.minecraft/saves" --bbox="min_lat,min_lng,max_lat,max_lng"```<br>
GUI Build: ```cargo run --release```<br>

All command line options, like the generation modes, winter and One World, are explained on the [Command Line Usage](https://github.com/louis-e/arnis/wiki/Command-Line-Usage) wiki page.

After your pull request is merged, I will take care of regularly creating update releases which will include your changes.

If you are using Nix, you can run the program directly with `nix run github:louis-e/arnis -- --output-dir=YOUR_PATH/.minecraft/saves --bbox="min_lat,min_lng,max_lat,max_lng"`

## :star: Star History

<a href="https://star-history.com/#louis-e/arnis&Date">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=louis-e/arnis&Date&theme=dark" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=louis-e/arnis&Date&type=Date" />
   <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=louis-e/arnis&Date&type=Date" />
 </picture>
</a>

## :newspaper: Academic & Press Recognition

<img src="assets/git/recognition.png" width="100%" alt="Banner">

Arnis has been recognized in various academic and press publications after gaining more attention in December 2024.

[Building realistic Minecraft worlds with Open Data on AWS: How Arnis uses elevation datasets at scale](https://aws.amazon.com/de/blogs/publicsector/building-realistic-minecraft-worlds-with-open-data-on-aws-how-arnis-uses-elevation-datasets-at-scale/)

[Floodcraft: Game-based Interactive Learning Environment using Minecraft for Flood Mitigation and Preparedness for K-12 Education](https://www.researchgate.net/publication/384644535_Floodcraft_Game-based_Interactive_Learning_Environment_using_Minecraft_for_Flood_Mitigation_and_Preparedness_for_K-12_Education)

[Hackaday: Bringing OpenStreetMap Data into Minecraft](https://hackaday.com/2024/12/30/bringing-openstreetmap-data-into-minecraft/)

[TomsHardware: Minecraft Tool Lets You Create Scale Replicas of Real-World Locations](https://www.tomshardware.com/video-games/pc-gaming/minecraft-tool-lets-you-create-scale-replicas-of-real-world-locations-arnis-uses-geospatial-data-from-openstreetmap-to-generate-minecraft-maps)

[XDA Developers: Hometown Minecraft Map: Arnis](https://www.xda-developers.com/hometown-minecraft-map-arnis/)

Free to use press assets, including screenshots and logos, can be found [here](https://arnismc.com/presskit/).

## :lock: Code Signing Policy

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

The Windows executable is built from this repository by the [release workflow](.github/workflows/release.yml) on GitHub-hosted runners and is only signed after a maintainer approves the signing request. All roles (committer, reviewer and approver) are held by [louis-&#8288;e](https://github.com/louis-e).

Privacy policy: https://arnismc.com/privacypolicy.html

## :copyright: License Information
Copyright (c) 2022-2026 Louis Erbkamm (louis-e)

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.[^3]

The Luanti block-name mapping in `src/luanti_block_map.rs` is derived from [MC2MT](https://github.com/rollerozxa/MC2MT) by rollerozxa and is licensed under the GNU Lesser General Public License v2.1 or later. The full attribution and license header are preserved in that file.

Hytale is a trademark of Hypixel Studios. Arnis is not affiliated with or endorsed by Hypixel Studios.

Download Arnis only from the official source https://arnismc.com or https://github.com/louis-e/arnis/. Every other website providing a download and claiming to be affiliated with the project is unofficial and may be malicious.

The logo was made by @nxfx21.

NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.


[^1]: https://en.wikipedia.org/wiki/OpenStreetMap

[^2]: https://en.wikipedia.org/wiki/Arnis,_Germany

[^3]: https://github.com/louis-e/arnis/blob/main/LICENSE
