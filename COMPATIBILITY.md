# 内容与兼容性矩阵

M2 签名包已与本机 Java 26.3 配对验证指定场景的水源及两格流动水、沙子支撑移除和落点。两组 Rust 保存与独立重开均通过。流体边界、含水方块、物品分类及完整原版界面仍需逐项验证。 [配对记录](dist/m2-package.1ATUuj/paired/result.json) · [M2 验收](docs/history/M2-REPORT.md)

参考基准为 Minecraft Java Edition 26.3。版本锁定以 Mojang 正式发布清单为准。此矩阵描述待验证的目标，覆盖率根据逐项夹具结果计算。

| 能力 | 当前证据 | 第一可验范围 | 独立测试 |
| --- | --- | --- | --- |
| 创造模式与方块交互 | M5 已验证 RustCraft 的移动与跨区块编辑。原版 26.3 和 RustCraft 在指定场景的玻璃放置和逐次破坏结果一致。石墙和玻璃墙均能阻挡玩家。[放置对照](dist/m1-vanilla-boot.dEKOrY/glass-placement.json) · [玻璃墙对照](dist/m1-vanilla-boot.dEKOrY/glass-wall.json) | 移动、放置、破坏、方块形状和跨区块交互 | 可重复输入、点击边界、视线与碰撞 |
| 生存与物品 | 待验证 | 核心生存循环、堆叠、配方、掉落、箱子与容器状态 | 玩法回放、物品守恒、保存后恢复 |
| 26.3 内容与地形 | 原型采用主题元素 | 注册表中列出新增项，逐项实现行为，指定种子验证生成 | 同种子选区、高度与结构、方块交互和升级结果 |
| 红石 | 待验证 | 信号、定时、活塞、观察者及卸载重载 | 26.3 逐 tick 轨迹、更新顺序、不同方向与并发回放 |
| 生物与 AI | 待验证 | 常用实体的生成、碰撞、寻路与交互 | 固定出生与目标、碰撞、路径、密集场景 |
| RustCraft 存档 | v2 测试副本已验证重启、备份恢复和跨区块编辑。M1 新增与生成方块相同的显式编辑往返验证 | 原生格式、校验、备份和版本迁移 | 正常往返、损坏恢复、迁移、未知版本保护 |
| Minecraft 存档 | 待验证 | 指定 DataVersion 的 Anvil/NBT 只读导入到新世界。登记维度、方块和实体支持范围 | 原件校验值、矩阵内数据往返、未知项告警、负坐标和实体边界 |
| 原版 Java 联机 | 可行性研究 | 独立研究协议版本、认证和互操作。RustCraft 联机先使用项目的服务端与协议 | 连接、权限、同步、重连、版本协商和实机延迟 |
| 资源包 | 待验证 | 26.3 支持清单内的纹理、模型、方块状态、语言与声音 | 包顺序、覆盖规则、缺文件、解析错误、热更回退 |
| 数据包 | 待验证 | 配方、标签、掉落及列入矩阵的命令和生成扩展 | 依赖、注册顺序、同名覆盖、旧包版本 |
| WASM Mod | 待验证 | 能力受限和版本化 API，优先实现事件、只读查询和合法命令 | API 协商、事件顺序、超限、崩溃与重放 |
| Lua | 待验证 | 受限脚本环境，可中断逻辑，受控的文件与网络能力 | 资源限制、调用返回、重新加载、确定性 |
| 原生 Rust Mod | 可行性研究 | 版本化进程间协议和权限隔离，验证双方发布与故障处理 | ABI/IPC 协商、权限边界、子进程退出、状态迁移 |
| Java Mod | 可行性研究 | 单个 Mod 移植、数据适配或具体桥接场景 | 每项列出 Java、Loader、Mod 版本和受支持用例 |
| 外部光影 | 可行性研究 | RustCraft Shader API 加指定外部子集适配 | 编译错误回退、图像试验、显存峰值、帧时间 |
| macOS | Apple M5、16 GB、macOS 26.5.1 已确认 | 先验证当前 Apple Silicon 设备，再按硬件矩阵扩展 | 原生 Intel 与 Apple Silicon 分别运行。构建产物、签名、公证和升级各有结论 |

## 兼容声明的粒度

每条声明包含项目提交、参考版本、平台、适用范围、已通过的夹具与已知差异。对存档或扩展的未知内容明确识别，在导入报告标注是否保留、映射、跳过或导致停止。首轮使用的原始用户存档放在独立只读测试来源中。

玩法增强采用单独开启的选项或模组。若会改变保存内容或联网规则，世界与服务端记录其配置，并定义客户端版本和关闭后的处理方法。

### 创造模式地面跳跃

M5 上运行本机 Mojang Java 26.3 客户端，分别采集平地轻按、平地长按和低顶轻按的 20 Hz 跳跃轨迹。RustCraft 签名包重放相同的跳跃状态，三组各 33 个位置均落在 0.00005 格误差阈值内。持续按住时，两端都在第 13、25 tick 再次起跳。实测范围为站立、无水平位移且未飞行的隔离场景。冲刺起跳的水平影响、涉水跳跃、潜行碰撞高度和其他方块接触面的跳跃表现仍待验证。 [Java 原始记录](dist/m2-ground-jump.ZUhI2z/java-retry/result.json) · [Rust 前后对照](docs/history/M2-REPORT.md#地面跳跃) · [Rust 采样和代码版本](dist/m2-ground-jump.ZUhI2z/final/run/result.json)

## Java 26.3 方块贴图

RustCraft 在启动时从本机 Java 26.3 客户端 JAR 或 RustCraft 资源目录里的 `java-26.3.zip` 读取方块 PNG。自选 Java 资源包可以放在 `~/Library/Application Support/RustCraft/resourcepacks/selected.zip`，或通过 `--resource-pack` 指定 ZIP、JAR 或目录。区块和快捷栏共用同一个纹理图集。纹理按最近邻采样，草方块叠加草叶颜色，水与海晶灯取首帧。层架蘑菇从原版 UV 图抽取菌盖和侧面，合成为适配当前模型的透明图。地形、方块模型和光照由 RustCraft 渲染。

本机 Java 26.3 缓存的原版 PNG 位于应用程序支持目录。应用压缩包内包含 RustCraft 自有回退贴图。原始 PNG 的版本、提交、路径及 SHA-256 记录在本仓库的 [来源清单](assets/java-26.3-textures.json)。[固定版本素材目录](https://github.com/misode/mcmeta/tree/79962f2b091fb6213b425b277a8725d737f3def8/assets/minecraft/textures/block)

M1 复核中，清单的 20 张 PNG 均与本机 ZIP 条目及用户提供的 26.3 客户端 JAR 条目 SHA-256 一致。最新签名包分别从本机 ZIP 和指定的客户端 JAR 实际载入 20 张。原版模型加载、完整方块状态、动画、群系染色、光照和整体画面一致性待验证。当前画面使用 RustCraft 的方块几何、环境遮蔽、天空、云和雾，原版贴图用于其中部分方块。[缓存贴图校验](dist/m1-desktop-input.VNiZDC/final/texture-verification.json) · [客户端贴图校验](dist/m1-local-minecraft.LgQfun/verification.json) · [客户端贴图运行日志](dist/m1-local-minecraft.LgQfun/rustcraft/process.log)

macOS 图标由 Java 26.3 的草方块顶面、侧面和侧面覆盖层合成。草色取自该物品定义指定的色表位置，立体投影和透明边距由 RustCraft 绘制。生成脚本从本机纹理包读取素材并比对来源清单的 SHA-256。[图标生成脚本](scripts/draw_grass_icon.py)

本地测试包内嵌草方块图标。实测从素材包生成的 PNG 与仓库源图字节一致，解包 `.icns` 的 1024 像素图与源图逐像素一致。公开分发前需核实原版贴图衍生图标的使用许可。[PNG 校验](dist/m1-verify.Cv0BFF/icon-source-sha256.txt) · [应用图标校验](dist/m1-verify.Cv0BFF/icon-verification.log)

| 染色参考 | 固定 commit | 原始 SHA-256 |
| --- | --- | --- |
| [assets/minecraft/items/grass_block.json](https://github.com/misode/mcmeta/blob/4ea7e5424848e1bed4e8c059986950bdd0acfb22/assets/minecraft/items/grass_block.json) | `4ea7e5424848e1bed4e8c059986950bdd0acfb22` | `90f0396883aac33237938af6063cbead9df853db87558d8d27c00568f96822fc` |
| [assets/minecraft/textures/colormap/grass.png](https://github.com/misode/mcmeta/blob/79962f2b091fb6213b425b277a8725d737f3def8/assets/minecraft/textures/colormap/grass.png) | `79962f2b091fb6213b425b277a8725d737f3def8` | `6a7da1db5e76cdd74ba5c837afffc1f4ffa32442d7d087f3e1b414e590eb7486` |

## Java 26.3 基线

| 字段 | 值 | 证据 |
|---|---|---|
| Minecraft Java Edition | 26.3 | Mojang 发布清单与 26.3 JSON |
| 最低 Java | 25 | Mojang 26.3 JSON 的 javaVersion.majorVersion |
| DataVersion | 5023 | 客户端 JAR 内的 `version.json`，与固定提交的 mcmeta 和 Wiki 26.3 一致 |
| Protocol | 777 | 同上 |
| Resource Pack Format | 97.1 | 同上 |
| Data Pack Format | 121.0 | 同上 |

Mojang 26.3 JSON 的 SHA-1 为 `1b9e8c024b5f63994b6fe842d1adec0ea25bc264`，和发布清单一致。实测 SHA-256 为 `e2584eb4e9a7b5244b2b89ca2aee76c025e2474c1e44832a7e6f3bebc66d0070`。启动器元数据提供发行版本与 Java 版本。客户端内的 `version.json` 提供存档、协议和资源包版本。[发布清单](https://piston-meta.mojang.com/mc/game/version_manifest_v2.json) · [官方 26.3 JSON](https://piston-meta.mojang.com/v1/packages/1b9e8c024b5f63994b6fe842d1adec0ea25bc264/26.3.json) · [客户端 version.json](dist/m1-local-minecraft.LgQfun/client-version.json) · [Wiki 26.3](https://minecraft.wiki/w/Java_Edition_26.3)

### 官方下载来源复核

| 内容 | 查证结果 |
|---|---|
| 客户端 | 26.3 JAR 由 `piston-data.mojang.com` 提供，清单标明 41,483,720 字节，HTTP HEAD 返回 200。[客户端条目](dist/m1-java-resources.E40Q2T/verification.json) |
| 依赖库 | 26.3 JSON 的 114 个条目均指向 `libraries.minecraft.net`，包含其他平台的依赖。抽查 macOS arm64 的 `jtracy` 返回 200。[版本 JSON](dist/m1-java-resources.E40Q2T/26.3.json) |
| 资源 | 索引 `34` 的 SHA-1 和大小与版本清单一致。索引包含 5,149 个对象，共 487,896,637 字节。按 `resources.download.minecraft.net/<SHA-1 前两位>/<完整 SHA-1>` 抽查草地脚步声返回 200。草方块顶面未列入该索引，下载客户端后可核对其 `assets/minecraft/textures/block/` 目录。[原始索引](dist/m1-java-resources.E40Q2T/assets-34.json) |
| 启动器和 Java | Mojang 启动器清单给出 `mac-os-arm64` 的 Java 25 `java-runtime-epsilon`，版本 `25.0.5.1-1`。运行时清单的 SHA-1 和大小校验通过，Java 可执行文件与官方 macOS 启动器 DMG 的 HTTP HEAD 均返回 200。[运行时清单](dist/m1-java-resources.E40Q2T/java-25-arm64-manifest.json) · [官方启动器](https://launcher.mojang.com/download/Minecraft.dmg) |

这轮来源复核在 Apple M5、macOS 26.5.1、arm64 上用 `python3 verify.py` 执行，保存了原始官方 JSON、HTTP 响应头和 SHA-256。之后对已有本机客户端、运行库、资源对象与官方清单做了逐项校验，并进行了下文的隔离实测。[来源复核](dist/m1-java-resources.E40Q2T/verification.json) · [本机复核](dist/m1-local-minecraft.LgQfun/verification.json)

### 用户提供的本机资源

`~/Downloads/.minecraft/versions/26.3-Forge-OptiFine/26.3-Forge-OptiFine.jar` 与 Mojang 26.3 客户端清单的大小和 SHA-1 一致，实测 SHA-256 为 `4508d006323f24fa02876310c192d739af56516eb259000ac50f0909a68c9a2d`。其中包含 1,300 张方块 PNG，以及物品和实体贴图、方块状态、模型、着色器和数据包定义。资源索引 `34` 和全部 5,149 个资源对象逐个通过大小与 SHA-1 校验，其中 4,961 个是 OGG 音频。80 个符合 macOS 规则的库也全部通过校验，包括其中 67 个通用或 ARM64 库。[本机校验](dist/m1-local-minecraft.LgQfun/verification.json) · [复核脚本](dist/m1-local-minecraft.LgQfun/audit.py)

RustCraft 用 `RUSTCRAFT_JAVA_CLIENT` 直接读取 JAR，并在隔离存档中正常保存退出。2026 年 12 月 5 日，用户通过 HMCL 在 M5 上启动了 26.3 原版配置。进程使用 `net.minecraft.client.main.Main` 和 arm64 Java `25.0.5.1`，客户端 JAR 的大小和 SHA-1 与 Mojang 清单一致，资源重载日志只列出 `vanilla`。从默认目录启动成功后，又从隔离目录启动并进入 `RustCraft-M1` 测试世界。[RustCraft 实测](dist/m1-local-minecraft.LgQfun/rustcraft/result.json) · [原版启动证据](dist/m1-vanilla-boot.dEKOrY/startup.json) · [隔离复验](dist/m1-vanilla-boot.dEKOrY/isolated-world.json)

## 参考文件

来源仓库均为 `misode/mcmeta`，版本均为 26.3。本次逐一核对了版本标签所指向的 commit，并从固定 commit 重新取得八份原始文件。SHA-256 只用于验证字节完整性。数据含义通过查看文件和其他带版本的证据交叉核对。 `summary` 的 `blocks/` 是方块属性和值域，`registries` 是注册名，`data` 是数据包定义，`assets-json` 是客户端资源和模型定义。[元数据与文件校验记录](dist/m1-audit.FUZXFE/reference-curl/verification.json) · [版本标签记录](dist/m1-audit.FUZXFE/mcmeta-tag-refs.json)

| 类别 | 完整 commit | 原始文件 | SHA-256 |
|---|---|---|---|
| 版本 | `d96c75fec200c4580dd75e033a76341521165461` | [version.json](https://github.com/misode/mcmeta/blob/d96c75fec200c4580dd75e033a76341521165461/version.json) | `88bec449ce0f0d2eae011c004bd0f6f0c2487111759bf7773f5231e7257a1f67` |
| 方块状态 | `d96c75fec200c4580dd75e033a76341521165461` | [blocks/data.min.json](https://github.com/misode/mcmeta/blob/d96c75fec200c4580dd75e033a76341521165461/blocks/data.min.json) | `7095ffef447fd37fd4442a3d3d4293008d7b079093486a036ad53dcbc28ffa2d` |
| 方块注册表 | `2240df2376509bfaf12becbb36e156e29f8ecb4d` | [block/data.min.json](https://github.com/misode/mcmeta/blob/2240df2376509bfaf12becbb36e156e29f8ecb4d/block/data.min.json) | `c1130734f73dbce44ff2b095c7792fae7c09df5e3e3c95f8870f5b3bbefdb58e` |
| 生物注册表 | `2240df2376509bfaf12becbb36e156e29f8ecb4d` | [entity_type/data.min.json](https://github.com/misode/mcmeta/blob/2240df2376509bfaf12becbb36e156e29f8ecb4d/entity_type/data.min.json) | `6c17b4905cc532b0ec9fa08d0e21587c059846b68209803e3d716b6670fb718f` |
| 配方 | `538b2b167248c648b2198f2c0d56eced10dfc0cf` | [data/minecraft/recipe/poplar_planks.json](https://github.com/misode/mcmeta/blob/538b2b167248c648b2198f2c0d56eced10dfc0cf/data/minecraft/recipe/poplar_planks.json) | `f660edc7c9a6c8e5035fec710dc4157811daa19127779ef1b4fd318ecc7be288` |
| 掉落表 | `538b2b167248c648b2198f2c0d56eced10dfc0cf` | [data/minecraft/loot_table/blocks/poplar_log.json](https://github.com/misode/mcmeta/blob/538b2b167248c648b2198f2c0d56eced10dfc0cf/data/minecraft/loot_table/blocks/poplar_log.json) | `74724b62a39a2b54a21f97d01f4e7ead7d80696004706ee724a8732898822860` |
| 资源方块状态 | `4ea7e5424848e1bed4e8c059986950bdd0acfb22` | [assets/minecraft/blockstates/poplar_log.json](https://github.com/misode/mcmeta/blob/4ea7e5424848e1bed4e8c059986950bdd0acfb22/assets/minecraft/blockstates/poplar_log.json) | `15a72f0f12d06458a815473ceb2f18af7a6cf38c6b2bfb3c850a5211d271db38` |
| 模型 | `4ea7e5424848e1bed4e8c059986950bdd0acfb22` | [assets/minecraft/models/block/poplar_log.json](https://github.com/misode/mcmeta/blob/4ea7e5424848e1bed4e8c059986950bdd0acfb22/assets/minecraft/models/block/poplar_log.json) | `3f5ad86f90a5bff3f09a9731f13d9c0e0d1e37c568592ba8b447246f1c67d95c` |

## 原版行为早期对照

本节保留早期版本的判定。水面修补包的当前验收覆盖鼠标边界、原木状态、红灌木支撑和新放置的层架蘑菇。[当前包复验](#水面修补包与-java-263-复验)

| 项目 | 数据或 RustCraft 证据 | 官方 Java 实测 |
|---|---|---|
| 方块命中与相邻面 | 以原版客户端记录的眼睛坐标和射线在 RustCraft 核心中重放，两边同用 5 格时 8 项全匹配。按各自默认距离运行时，5.01 格用例存在差异 | 客户端实测覆盖方块北侧、南侧和顶边内外各 0.01 格，以及 4.99、5.01 格的距离边界。[客户端取样与两端对照](dist/m1-pick-comparison/result.json) |
| 实体占位与点击放置 | RustCraft 签名包的跨区块点击通过。对照夹具中，明显重叠和明显留空的结果相同，侧向窄缝结果不同 | 原版客户端通过游戏内放置接口复验了重叠拒绝和窄缝放置成功。客户端真实右键事件的占位用例仍待验证。[跨区块放置](dist/m1-vanilla-boot.dEKOrY/glass-placement.json) · [占位几何](dist/m01-autonomous.KUSDoT/geometry/comparison.json) · [客户端放置](dist/m1-vanilla-native-attempt-5/result.json) |
| 杨木原木 | Rust 放置核心按命中面选择轴向，三个轴向已在 M5 实绘及重开。[当前复验](#杨木原木轴向复验) | 原版客户端对西面、顶面和北面放置，服务端状态分别为 `axis=x`、`axis=y` 和 `axis=z`。[窗口回放](dist/m1-vanilla-round-trip-2/result.json) |
| 层架蘑菇和红灌木 | 红灌木可穿过，与原版一致。移除支撑后 RustCraft 红灌木仍在。层架蘑菇的碰撞、状态和支撑更新仍有缺口 | 原版回放验证红灌木可放在泥土上，能穿过，泥土被破坏后自动移除。层架蘑菇有碰撞，放到西面后为 `age=0,facing=west`，失去支撑后移除。自然生长待验证。[原版回放](dist/m1-vanilla-block-states-1/result.json) · [两端对照](dist/m1-block-behavior-comparison/result.json) · [蘑菇碰撞](dist/m01-autonomous.KUSDoT/behavior-comparison.json) |
| 水 | RustCraft 保存单一水方块类型，用于地形、绘制和涉水移动。直接放置水方块并运行 120 个模拟 tick 后，下方和侧下方仍为空气 | 原版用水桶放置的水源为 `level=0`。下方和邻近的侧下方均出现非水源的 `level=8` 水方块。此夹具观察格位变化，水流完整路线及回收待验证。[原版回放](dist/m1-vanilla-block-states-1/result.json) · [两端对照](dist/m1-block-behavior-comparison/result.json) |
| 杨木产物 | 数据确认无序配方的输入标签和四块木板输出，掉落表含爆炸存活条件 | 合成和掉落实测待验证 |
| 生物 | 注册表确认猪与苦力怕的 ID | 生成、AI 与交互待验证 |
| RustCraft 存档 | RustCraft 单元测试验证校验失败后备份恢复、损坏文件保留、旧格式迁移和较新格式拒写 | 属于 RustCraft 原生格式 |

### 官方客户端首轮复验

原版 26.3 在工作区隔离目录启动，集成服务端加载了超平坦创造世界 `RustCraft-M1`。同进程首次重进时，测试格、玩家位置和快捷栏匹配，俯仰角变化约 2.85°。随后单独记录跨区块玻璃放置，再完整退出客户端。新进程重开时，测试格、位置、朝向和快捷栏全部匹配。[隔离配置](dist/m1-vanilla-boot.dEKOrY/isolated-world.json) · [首轮交互](dist/m1-vanilla-boot.dEKOrY/first-interaction.json) · [首次重进](dist/m1-vanilla-boot.dEKOrY/first-reopen.json) · [完整重启](dist/m1-vanilla-boot.dEKOrY/full-restart.json) · [只读核验脚本](dist/m1-vanilla-boot.dEKOrY/read-world.py)

在 `RustCraft-M1` 世界的聊天栏每次输入一条，下列布置命令已用于首轮测试。石台、起点和石块坐标来自 RustCraft M5 隔离测试。Java 的 `-90` 度对应朝东。[RustCraft 初始存档](dist/m1-desktop-input.VNiZDC/final/initial.json) · [原版布置日志](dist/m1-vanilla-boot.dEKOrY/first-interaction.log)

```mcfunction
/fill 75 44 77 84 44 82 minecraft:stone
/setblock 80 46 79 minecraft:stone
/item replace entity @s hotbar.7 with minecraft:glass
/tp @s 77.5 45 79.5 -90 0
```

把玻璃放到快捷栏第 8 格。放置和破坏由鼠标执行，以截图和暂停保存后读取的方块状态取证。记录初始 `空气 / 石头`、放置后 `玻璃 / 石头`、破坏玻璃后 `空气 / 石头`、破坏石块后 `空气 / 空气`。射线距离先按双方默认值测试，再按统一范围复验并记录设置。[RustCraft 操作日志](dist/m1-desktop-input.VNiZDC/final/result.json)

| 用例 | 操作与观测 |
| --- | --- |
| 放置和破坏 | 通过。放置后 [79, 46, 79] 为玻璃，[80, 46, 79] 为石块。第一次左键只移除玻璃，第二次左键移除石块。各步快照和画面与 RustCraft 的方块编辑事件匹配。[放置](dist/m1-vanilla-boot.dEKOrY/glass-placement.json) · [玻璃破坏](dist/m1-vanilla-boot.dEKOrY/glass-break.json) · [石块破坏](dist/m1-vanilla-boot.dEKOrY/stone-break.json) |
| 方块碰撞和玩家占位 | 新夹具在相同起点和阻挡坐标验证两端都会被石墙与玻璃墙挡住，且能穿过红灌木。原版用集成服务器的实体移动接口请求 2.25 格位移，RustCraft 用十个固定移动 tick。这三个用例判定通过或阻挡，停步坐标仅供定位。原版窗口的交互接口通过占位用例，原生鼠标路径及层架蘑菇的实地碰撞待验证。[新对照结果](dist/m1-block-behavior-comparison/result.json) · [原版占位回放](dist/m1-vanilla-round-trip-2/result.json) |
| 射线拾取与交互距离 | 用原版客户端默认的放置、攻击绑定执行操作。4.99 格处双方均能放置玻璃、破坏石块。5.01 格处原版保持原状，RustCraft 仍可放置及破坏。自动化从游戏绑定和固定步长操作入口驱动，原版的原生鼠标事件路径仍待验证。[原版回放](dist/m1-vanilla-reach-actions-1/result.json) · [操作对照](dist/m1-reach-action-comparison/result.json) |
| 区块边界 | x = 79/80 两格分别位于区块列 4 和 5，跨界放置和逐次破坏已验证。原版窗口回放也通过了同区块放置和破坏，以及两侧区块卸载后重返并恢复精确方块状态的用例。同区块原生鼠标事件待验证。[跨区块证据](dist/m1-vanilla-boot.dEKOrY/stone-break.json) · [原版回访](dist/m1-vanilla-round-trip-2/result.json) · [RustCraft 回访回归](dist/m1-windows-keys/final/tests.log) |
| 保存重开 | 通过。原版自动化在两个独立进程中比对退出前后的玻璃、石头、原木轴向、玩家位置和朝向及快捷栏。重开时成功拾取跨区块的玻璃。RustCraft 用其原生存档完成相应的独立重开测试。[原版重启](dist/m1-vanilla-restart-2/result.json) · [RustCraft 重开](dist/m1-windows-keys/final/native-play/result.json) |
| 已实现方块的状态和交互 | 官方类验证了相邻玻璃隐藏共面。窗口回放验证原木三轴、蘑菇放置与支撑移除、水桶放置和向下传播。蘑菇自然生长、水流横向与回收、其余方块交互待验证。[官方类记录](dist/m01-autonomous.KUSDoT/vanilla-headless.json) · [窗口回放](dist/m1-vanilla-round-trip-2/result.json) |

### M5 自动定点对照

通过已有 arm64 Java 25 运行 Mojang 26.3 JAR 中的原始类。脚本核验了版本清单和 67 项类路径库，使用内存中的固定区块。射线测试覆盖中心、边缘内外、两组统一距离、玻璃遮挡、水忽略和同区块控制，十项匹配。用原版的属性实现和服务端玩家创造模式修饰符测得基础距离 4.5 格、创造模式 5.0 格。RustCraft 配置为 6 格。客户端窗口的实际点击截止距离待验证。[命令与 SHA-256](dist/m01-autonomous.KUSDoT/vanilla-headless.json) · [两端射线结果](dist/m01-autonomous.KUSDoT/behavior-comparison.json) · [创造距离原始日志](dist/m01-autonomous.KUSDoT/range/java.log)

占位测试用相同的玻璃格及玩家脚部位置调用 Mojang 站立角色和方块碰撞体积，以及 RustCraft 放置判定。明显重叠和有余量两项通过。脚部 x = 78.695 时原版几何仍留有间隙，RustCraft 拒绝放置。原版窗口回放将场景平移一格，验证了同样间隙下在客户端放置成功，且方块状态已同步到集成服务器。[放置几何](dist/m01-autonomous.KUSDoT/geometry/comparison.json) · [原版窗口回放](dist/m1-vanilla-native-attempt-5/result.json)

### 原版客户端自动回放

在 M5 上使用已核验 SHA-256 的 Mojang 26.3 JAR 和本机 Java 25，在隔离目录启动原版渲染窗口和内置服务器。回放读取客户端实际拾取结果，调用原版交互接口，42 项原版侧断言通过。区块用例从 x = 82.5 传送至 x = 1,032.5，分别检查客户端缓存、服务器完整区块和服务器更新中的区块表，确认 (4, 4) 与 (5, 4) 均已离开这三张表。回到 x = 77.5 后，两端的蘑菇、石头和玻璃状态一致。区块回访期间停用随机刻以固定蘑菇年龄。加强判据后，x = 408.5 的首次复测在服务器更新表等待超时，记录已保留。源测试世界逐文件哈希一致。原生鼠标路径继续待测。[回放脚本](scripts/m1/run-vanilla-client.py) · [超时](dist/m1-vanilla-round-trip-3/result.json) · [命令、版本和结果](dist/m1-vanilla-round-trip-4/result.json) · [原始日志](dist/m1-vanilla-round-trip-4/process.log)

### macOS 的 Windows 键位

RustCraft 游戏输入使用 Option → Win、Control → Ctrl、Command → Alt。左右侧均有回归，M5 窗口自动化复验了三种组合键的逻辑结果。Ctrl 可用于地面冲刺，Shift 仍用于地面冲刺和飞行下降。Win 和 Alt 为游戏逻辑修饰键，当前原型暂无对应的单键动作。[映射源码](src/keyboard.rs) · [M5 签名包测试](dist/m1-windows-keys/final/native/result.json)

## Java 26.3 实际界面对照

本机官方 26.3 客户端用独立运行目录生成标题、世界列表、选项、按键控制、鼠标设置、按键绑定和视频设置七张 PNG。实际渲染分辨率 2280 × 1440，GUI 比例 6。截图、客户端、资源索引及每份全景、字体和语言资源的 SHA-256 已登记。Rust 版采用独立字标和应用图标，菜单和 HUD 读取本机资源。截图中的 Java 内容为验证证据。[界面与资源清单](dist/m1-vanilla-ui/result.json)

界面对照涵盖简体中文单人世界入口、暂停返回、选项层级和部分游戏控件。原版菜单键盘导航、完整创造物品栏、视频及其他子页仍有差距。针对最新包显示路径的原生测试覆盖改绑和鼠标设置落盘。默认 5 格的拾取与交互分别匹配 8/8 和 4/4，官方原生边界事件待验证。[原生记录](dist/m1-ui-final/result.json) · [射线复验](dist/m1-pick-comparison-ui/result.json) · [操作复验](dist/m1-reach-action-comparison-ui/result.json)

## Java 26.3 鼠标回调与当前代码的行为对照

官方客户端和集成服务器在隔离世界中通过 74 项断言，另一个进程重开后通过 3 项。回放中的六次点击实际进入原版 MouseHandler.onButton 并检查按下与释放状态，之后验证 4.99 与 5.01 格的操作以及玩家占位。macOS/SDL 系统输入事件仍待验证。Rust 当前 5 格距离配合固定步长回放，四项放置与破坏结果匹配。当前代码确认红灌木支撑和水的两个传播方向仍有差异。源夹具与真实世界目录哈希一致。[官方回放](dist/m1-vanilla-mouse-callbacks/result.json) · [距离对照](dist/m1-ui-callback-comparison/reach-result.json) · [区块及方块状态](dist/m1-ui-callback-comparison/states-result.json)

## 当前签名包与 Java 26.3 对照

本机安装的 Java 26.3 客户端 JAR 与已保存的 Mojang 元数据中的客户端 SHA-1 匹配，回放记录另保存其 SHA-256。隔离目录中的客户端窗口和集成服务器完成 115 项首进程断言及 3 项独立重启断言，源测试世界及真实世界目录的逐文件哈希一致。[启动命令、版本与结果](dist/m1-vanilla-palette/result.json)

| 状态 | 对照项目 | 证据范围 |
| --- | --- | --- |
| 通过 | 十种方块的基础交互 | 草方块、泥土、沙子、杨木木板、黄色杨树树叶、圆石、青色羊毛、橙色混凝土、砖块和海晶灯均匹配定点石质平台上的四步用例。原版从运行中客户端读取拾取结果并调用游戏交互接口，Rust 侧用当前签名源码运行固定步长。共 40 项判定匹配。[配对记录](dist/m1-palette-acceptance.LfqUTG/result.json) |
| 通过 | 射线拾取与交互距离 | 已有两端默认 5 格下的 8 项射线与 4 项操作结果对照。原版鼠标回调覆盖 4.99 和 5.01 格。[拾取](dist/m1-pick-comparison-ui/result.json) · [操作](dist/m1-ui-callback-comparison/reach-result.json) |
| 通过 | 石墙、玻璃墙与贴身玻璃放置 | 石墙和玻璃墙的阻挡判定匹配。玻璃占位三个用例分别覆盖重叠、可放置和侧向窄缝，当前签名源码均与官方 JAR 的站立角色和玻璃形状结果匹配。原版窄缝右键落地方块待验证，Rust 窄缝放置已有窗口证据。[碰撞](dist/m1-ui-callback-comparison/states-result.json) · [占位对照](dist/m1-palette-acceptance.LfqUTG/geometry-result.json) · [Rust 实机](dist/m1-native-acceptance.2ljjKo/play/result.json) |
| 通过 | 跨区块与重启 | Java 用真实客户端和集成服务器记录跨区块操作及重开，Rust 用原生存档实测跨区块玻璃的放置、破坏和独立重开。[原版运行](dist/m1-vanilla-palette/result.json) · [Rust 实机](dist/m1-native-acceptance.2ljjKo/result.json) |
| 存在差异 | 方块和玩家状态 | Java 放置的黄色杨树树叶带有 `persistent=true`、`distance=7` 和 `waterlogged=false`。Rust 的对应变体无这些属性。红灌木支撑、水流、层架蘑菇形状和支撑、原木轴向及快捷栏持久化仍有差距。[树叶和方块配对](dist/m1-palette-acceptance.LfqUTG/result.json) · [支撑与水流](dist/m1-ui-callback-comparison/states-result.json) |
| 失败与待验证 | SDL 回放及原版原生鼠标边界 | 首轮标记 SDL 测试在回调阶段失败，复验在游戏场景前置检查失败，均无成功 SDL 点击记录。原版实际系统鼠标的边界项目待验证。[首轮](dist/m1-vanilla-sdl-events/result.json) · [复验](dist/m1-vanilla-sdl-events-retest/result.json) |

贴身放置修补包实际启动时载入 20 张来自本机 26.3 的方块贴图、14 个界面精灵和六面全景，并导入字形。保持 Rust 版草方块应用图标与字标。菜单层级已覆盖单人世界、暂停及部分设置，完整设置、创造物品栏和键盘导航仍有差距。方块模型、动画、光照与染色还需单独验收。[当前包日志](dist/m1-native-acceptance.2ljjKo/play/process.log) · [官方界面实绘](dist/m1-vanilla-ui/result.json)

## 红灌木支撑复验

使用已校验的本机 Java 26.3 客户端和集成服务器。当前实测支持草方块和泥土，拒绝石头和沙子。泥土被破坏后红灌木移除，既有穿行用例继续通过。土地类型引用本机原版 JAR 的 `data/minecraft/tags/block/supports_vegetation.json` 及关联标签，每份提取文件均保存 SHA-256。[官方实测](dist/m1-vanilla-shrub-support-retest/result.json) · [本机 JAR SHA-256](dist/m1-shrub-support/java-client.sha256) · [提取标签 SHA-256](dist/m1-shrub-support/java-tags.sha256)

Rust 当前注册表承载草方块和泥土两种原版支持类型。M5 当前签名包通过泥土放置、石头拒绝、失去支撑移除及存档重开。草方块、沙子和原版对照有 Rust 固定步长回归。加载已有存档时保留原有方块状态，支撑由实际方块操作触发检查。新增覆盖针对红灌木的放置与支撑，层架蘑菇、流体与其他状态缺口继续按各自用例验收。[Rust 核心回归](dist/m1-shrub-support/tests.log) · [Rust 窗口证据](dist/m1-shrub-support/result.json)

## 杨木原木轴向复验

本机 Java 26.3 客户端对西面、顶面和北面放置，分别观察到 X、Y 和 Z 轴。Rust 放置回归覆盖正负六个面。快捷栏和中键拾取均将原木作为同一个物品，下次放置重新由命中面确定轴向。三份预置存档经最新签名包实绘、保存和校验。相同材质由现有图集读取，轴向面显示年轮，侧面树皮纹理沿轴排列。原生点击用例在标题窗口中止，中键拾取朝向状态也待实机补测。[原版日志](dist/m1-vanilla-shrub-support-retest/process.log) · [Rust 证据](dist/m1-poplar-axis/result.json)

当前签名包的三组原生右键用例直接生成 X、Y、Z 轴存档。三组并列核对 Java 26.3 客户端返回的 `[axis=x]`、`[axis=y]`、`[axis=z]`。各组只修改目标格，独立重开后状态及 SHA-256 一致。[最新包与 Java 对照](dist/m1-native-poplar-current/result.json)

## 层架蘑菇幼株复验

本机 Java 26.3 客户端实测西向幼株放置、区块卸载回访和失去支撑后移除。官方 JAR 探针读取四向幼株的碰撞和拾取形状，观察到玻璃和石头提供稳固侧面，树叶和水不提供。西向探针的三条水平射线分别在格内高度 0.30、0.60 和 0.80 产生未命中、命中西面和未命中。Rust 回归覆盖对应的高度、跨区块支撑移除和放置规则。[Java 客户端](dist/m1-vanilla-shrub-support-retest/result.json) · [Java 探针](dist/m1-shelf-mushroom/java-probe.log) · [Rust 回归](dist/m1-shelf-mushroom/tests.log)

新放置的幼株使用本机原版阶段 0 纹理和模型尺寸。种子原有的蘑菇仍按旧版状态渲染，生成状态转换及视觉逐像素对照待验证。最新签名包已实测合成 v1 隔离夹具可迁移为 v2，保留旧 `ShelfMushroom` 记录和原始 v1 备份，独立重开后逐字节一致。[模型来源](dist/m1-shelf-mushroom/java-stage0.json) · [签名包迁移与重开](dist/m1-legacy-shelf-reopen/result.json)

Java 26.3 客户端和集成服务端在 M5 通过九项断言。新放置的西向幼株不参与随机 tick，在 `randomTickSpeed=128` 下过了 40 个服务端 tick 仍为 `age=0`。骨粉将两端同步到 `age=1,facing=west`，再次使用返回 `Pass`。当前 Rust 版只保存朝向，骨粉配对未执行。[运行日志](dist/m1-java-shelf-growth-1/process.log) · [版本、源代码哈希与命令](dist/m1-java-shelf-growth-1/result.json)

当前 Rust 签名窗口的七号位和右键放置复现了 Java 的西向幼株。石质支撑位于 x=80，幼株位于 x=79。从东侧机位重开隔离副本并左键击破支撑时，日志依次记录两格变为空气。最后一次独立重开保留了这两项编辑。[最新窗口输入与保存](dist/m1-native-shelf-current/result.json)

## 水面遮挡复验

当前包从实心墙后分别加入水和玻璃，固定机位实拍的墙面区域与干墙逐像素相等。前置水仍在该区域可见。以灰墙作背板的树叶夹具中，水只在排除纹理边缘后的透明区域产生变化。记录覆盖 Rust 版的渲染回归。原版水流、透明几何的完整排序与光照一致性待验证。[前后实拍](dist/m1-water-occlusion/comparison.png) · [像素检测](dist/m1-water-occlusion/result.json)

## 水面修补包与 Java 26.3 复验

使用 `python3 scripts/m1/run-vanilla-client.py dist/m1-water-java --mouse-callbacks` 在 M5 上复验本机 `versions/26.3/26.3.jar`，其 SHA-1 与保存的 Mojang 清单一致。隔离运行的 86 项首进程和 3 项独立重启断言均通过。客户端、运行时、脚本、输出日志和世界文件哈希已归档，原始夹具及原版真实世界目录通过逐文件复核。[原版 26.3 复验](dist/m1-water-java/result.json)

| 项目 | 验证状态 |
| --- | --- |
| 方块放置、破坏与拾取 | Rust 最新包的原生三步编辑通过。Java 的 4.99/5.01 格、玩家占位及窄缝已有进程内回调和独立 macOS 窗口输入证据。原版窗口观察到六次真实的按下、释放及客户端和服务端方块结果。当前签名源码固定步长回放的六项拾取与六项最终方块均匹配。[Rust 窗口](dist/m1-water-native.RUzYt3/play/result.json) · [原版回调](dist/m1-water-java/result.json) · [窗口配对](dist/m1-java-window-pair/result.json) |
| 碰撞、跨区块和重开 | Java 复验覆盖石墙和玻璃墙阻挡、卸载回访和进程重启。Rust 最新包的隔离重开恢复跨区块玻璃、石头和玩家位置。重开窗口的后续朝向发生变化。[原版复验](dist/m1-water-java/result.json) · [Rust 重开](dist/m1-water-native.RUzYt3/restart/result.json) |
| 状态与传播 | 原版复验观察到原木三轴、幼株侧面支撑、红灌木基底规则及水向下、侧向传播。当前 Rust 源码复验中，石墙和玻璃墙阻挡、红灌木通行及击破支撑后的移除四项匹配。水源下方和侧下方在 Rust 运行 120 个 tick 后仍为空气，原版对应位置为流动水。树叶状态及快捷栏持久化存在差异。原版蘑菇骨粉行为已有客户端证据，Rust 配对未执行。[四项匹配与两项差异](dist/m1-java-current-states-pair/result.json) · [原版骨粉](dist/m1-java-shelf-growth-1/result.json) |
| 本机原版材质 | 最新 Rust 包记录载入 20 张方块 PNG、14 个界面精灵和六面全景。完整方块模型、流体动画、光照、群系染色以及界面操作仍待对齐。[资源加载日志](dist/m1-water-native.RUzYt3/play/process.log) |

独立窗口测试使用本地测试宿主载入原版 JAR。运行时的 `lib` 和 `conf` 逐文件核对，客户端驱动通过游戏接口布置场景，并等待 macOS 窗口点击。4.99 格成功放置玻璃和破坏石头，5.01 格时玻璃格保持空气且石头保留。玩家重叠时保持空气，窄缝时放置玻璃。两次早期运行均在等待第一个按钮时超时，第三次完成。直接写入 SDL 队列的旧回放结果仍各自为失败。[操作日志](dist/m1-java-window-mouse-3/process.log) · [第一次](dist/m1-java-window-mouse-1/result.json) · [第二次](dist/m1-java-window-mouse-2/result.json) · [源码与运行命令](dist/m1-java-window-pair/result.json)

十种基础方块按当前签名包源码和 Cargo.lock 重建无窗口探针，与重新启动的原版客户端配对。40 项支撑面拾取、放置、再拾取与击破结果一致。原版首轮放置青色羊毛后，拾取射线偏离夹具。复验在拾取前恢复同一预设机位，原判据不变，127 项首进程断言和 3 项独立重启断言通过。树叶的持久、距离及含水属性差异单独保留。[首轮记录](dist/m1-java-current-palette/result.json) · [复验记录](dist/m1-java-current-palette-retest/result.json) · [逐项配对](dist/m1-java-current-palette-pair/result.json)

沙子和基岩另用原版 26.3 客户端的创造模式交互接口验证。原版放置沙子并破坏支撑后，沙子落到下方原支撑格。Rust 固定步长回放在 120 tick 后保留原沙子格。两边都拾取了 [79, 0, 79] 的基岩。原版破坏后为原位空气，Rust 仍为基岩，源码禁止对 y=0 写入。首轮 Rust 夹具尝试在 y=46 还原基岩，恢复规则丢弃了这份编辑，该失败保留在配对记录中。[原版窗口结果](dist/m1-java-block-edges-2/result.json) · [两端逐项证据](dist/m1-java-block-edges-retest/result.json)

Rust 最新签名包使用实际窗口中键拾取原快捷栏里没有的琥珀混凝土。玩家穿过 x=80 接缝后放下该方块，隔离存档重开后位置与编辑一致。[Rust 窗口用例](dist/m1-native-pick-and-cross/result.json)

用原版客户端鼠标回调与 Rust 签名包窗口输入对照三种快捷栏初始条件。已有石头时两端切换到第 2 格。填满快捷栏且选中第 1 格时，两端选第 1 格，Java 还把替换的草方块移到背包第 10 格。Rust 的拾取路径直接写入目标快捷格。第 2、7 格为空、当前选中第 5 格时，Java 选择从当前格向后查到的第 7 格，Rust 选择从快捷栏开头查到的第 2 格。Java 首轮夹具引用了无法编译的静态字段，改用注册表读取同一橙色混凝土状态后通过 13 项断言。[首轮日志](dist/m1-java-pick-1/process.log) · [原版实测](dist/m1-java-pick-2/result.json) · [逐项对照](dist/m1-pick-slot-pair/result.json)

共用房间的实际帧显示，两端的两块海晶灯与三块玻璃构图一致。原版呈现更暗的角落、不同的玻璃明暗和右下角手持方块。Rust 当前版本的面光照和界面绘制仍有差距。[两端画面对照](dist/m1-java-rust-room-30s/room-comparison.png)

## 地面冲刺视野

本机 Java 26.3 的 `Camera` 在每个 tick 更新视野乘数并对相邻状态做帧间插值。`AbstractClientPlayer` 按移动速度属性计算视野变化，`LivingEntity` 的冲刺速度属性增幅为 30%，对应默认地面冲刺视野增幅 15%。Rust 签名包的模拟回放、实绘和独立重开已通过。原版客户端直接操作复验、飞行冲刺、步态和辅助功能中的视场角强度仍待覆盖。 [原版类文件与哈希](dist/m2-sprint-camera.0OXNbd/reference.sha256) · [Rust 签名包实测](dist/m2-sprint-camera-retry/result.json)

## 创造模式攻击挥动

Java 26.3 客户端的攻击入口在定点场景验证了石头立即移除和空气挥动。`SwingState` 实测轨迹用于核对 Rust 签名包。第一人称主手方块复用当前地形贴图，空手和水桶优先读取本机原版资源包内的纹理。 [原版客户端数据](dist/m2-creative-swing.srpotU/java-verified/result.json) · [Rust 帧采样](dist/m2-creative-swing.srpotU/rust-verified/result.json)

后续在本机 Java 26.3 与 Rust 签名包核对了右手空手、持石轮廓和颜色。两组朝向在关闭 Java 屏幕暗角后通过像素对照。石头碎屑的数量与挥空行为已做原版对照。Rust 端另验证了碎屑消退、前置实心方块遮挡和存档重开。皮肤变体、世界光照衰减、其他手持物品、挥动全过程的像素对照和碎屑精确轨迹待覆盖。 [第一人称颜色与轮廓](dist/m2-held-block.GnmXkh/hand/result.json) · [原版碎屑](dist/m2-break-particles.XitlMy/java/result.json) · [Rust 碎屑](dist/m2-break-audio.IxDNRA/final/particles/result.json)

破坏声音使用 Mojang 官方 26.3 版本元数据所指的资产索引 34。测试核对索引及对象的 SHA-1，并记录各文件路径、版本和原始 SHA-256。十类素材读取自本机安装，发行包仅含 Rust 播放逻辑。Java 客户端验证石头与玻璃的事件、音量、音高和方块中心源位置。Rust 的实际输出检查覆盖解码、播放进度、结束和挥空静音。其余材质已核对 Java 声音类型和本地素材，逐项破坏播放、外部资源包音频、音量设置和原版空间混音待验证。 [原版事件](dist/m2-break-audio.IxDNRA/java-retry/result.json) · [素材清单](dist/m2-break-audio.IxDNRA/final/rust/assets.json) · [Core Audio 日志](dist/m2-break-audio.IxDNRA/final/rust/replay/process.log)

## macOS 触控板视角

这是本项目的独立设置。当前 Miniquad 视角输入提供合并的指针位移，玩家通过游戏菜单手动选择鼠标或触控板。两个设备分别保存垂直方向偏好。合成 AppKit 相对事件通过签名窗口回放，实体设备分别验证待完成。 [M5 回放](dist/m2-trackpad.Jiw7Rn/window/result.json)

## macOS 声音设置

主音量与方块音量在独立界面中控制现有方块破坏音效。旧配置缺少音量字段时使用 100% 默认值，恢复默认会将两个音量设为 100%。界面使用 Google Fonts 提供的 Noto Sans SC 字符子集，压缩包随带 SIL Open Font License。其他声音类别和输出设备选择尚待实现。 [实机窗口结果](dist/m2-audio-settings.yeyNf4/verified/retest/result.json) · [字体来源](dist/m2-audio-settings.yeyNf4/font.css) · [字体许可证](assets/OFL.txt)

## 落沙与层架蘑菇支撑

Java 26.3 和 Rust 签名包均实测跨区块的沙块侧面支撑在下落时失效，层架蘑菇脱落，沙块落入下一格。Rust 回放还核对了更新顺序和重开后的持久状态。既有存档中悬空方块的迁移修复待研究。 [原版](dist/m2-falling-support.6pa376/java-no-vsync/result.json) · [Rust 对照](dist/m2-falling-support.6pa376/final/result.json)

## 创造模式背包拾取

Java 26.3 与 Rust 在隔离世界中验证了两种状态。背包已有方块时交换原槽位和选中快捷格。全部槽位占用且缺少目标方块时，替换当前选中的物品。Rust 当前存档只存方块类型，物品堆叠数、装备和附魔等状态待支持。 [原版事件](dist/m2-creative-pick.XSesk5/java-retest/result.json) · [Rust 窗口对照](dist/m2-creative-pick.XSesk5/final/window/result.json)
