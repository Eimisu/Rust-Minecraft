# 内容与兼容性矩阵

M2 签名包已与本机 Java 26.3 配对验证指定场景的水源及两格流动水、沙子支撑移除和落点。两组 Rust 保存与独立重开均通过。流体边界、含水方块、物品分类及完整原版界面仍需逐项验证。 [配对记录](dist/m2-package.1ATUuj/paired/result.json) · [M2 验收](docs/history/M2-REPORT.md)

M3 水流存档修复复用了本机 Java 26.3 的四条含水箱线路、每条 27 刻的已归档采样。新存档与旧绝对刻 v26 副本均在 M5 独立进程恢复，并与连续运行匹配。本轮另验证了重开后首次出水的 Rust 存档一致性。 [原版采样](dist/m3-chest-flow.1TbqsW/java-reference/result.json) · [M5 记录](docs/history/M3-REPORT.md#新水流任务的存档时钟)

v46 修复后，M5 回归匹配已归档的 Java 26.3 发射器雪球六条逐刻线路，以及普通熔炉整点经验的玩家取出、自动化与拆炉用例。玩家投掷散布和普通熔炉小数经验已有 Rust 重开对照，原版对应分布待实测。 [验证范围](docs/history/M3-REPORT.md#熔炉经验与玩家雪球的随机重开)

参考基准为 Minecraft Java Edition 26.3。版本锁定以 Mojang 正式发布清单为准。此矩阵描述待验证的目标，覆盖率根据逐项夹具结果计算。

| 能力 | 当前证据 | 第一可验范围 | 独立测试 |
| --- | --- | --- | --- |
| 创造模式与方块交互 | M5 已验证 RustCraft 的移动与跨区块编辑。原版 26.3 和 RustCraft 在指定场景的玻璃放置和逐次破坏结果一致。石墙和玻璃墙均能阻挡玩家。[放置对照](dist/m1-vanilla-boot.dEKOrY/glass-placement.json) · [玻璃墙对照](dist/m1-vanilla-boot.dEKOrY/glass-wall.json) | 移动、放置、破坏、方块形状和跨区块交互 | 可重复输入、点击边界、视线与碰撞 |
| 生存与物品 | M5 已验证单箱物品栈、掉落、拾取和保存重开。 创造模式在水源中放箱、普通开箱和潜行用空桶取水已通过 Java 26.3 与 M5 对照。 [含水箱操作记录](docs/history/M3-REPORT.md#创造模式下放置打开含水箱与取水)本机 Java 26.3 创造模式破坏夹具存在箱内物品掉落差异。[M3 记录](docs/history/M3-REPORT.md#箱子掉落拾取与保存) | 核心生存循环、配方、更多容器、掉落轨迹和附近掉落物合并 | 玩法回放、物品守恒、保存后恢复 |
| 26.3 内容与地形 | M3 新世界和 Java 26.3 的主世界建设高度范围均为 Y=-64 至 319。深板岩、深层铁矿和深层红石的指定采掘、混材合成和熔炼用例已对照。M3 使用独立的地形生成算法。 [负坐标验收](docs/history/M3-REPORT.md#负-y-地形深层采掘与-v53-存档) | 地形分布、洞穴和结构、其余深层物品与原版地图导入 | 同种子选区、结构、方块交互和升级结果 |
| 红石 | 红石块、灯、红石粉、拉杆、中继器、火把、比较器、箱子、漏斗、石头与橡木按钮、四种压力板、侦测器、两种活塞、黏液块与蜂蜜块粘连、发射器与投掷器的指定场景通过 Java 26.3 对照。发射器放水、收水、受阻抛出、满槽回收、一级流动水、给单箱与双箱放水并回收、含水箱侧流和下泄、投掷器抛出水桶、发射器箭矢触发橡木按钮和投掷器运送箭均有逐刻记录。九格装填、拆墙后箭垂直下落及玩家拾取已在签名窗口验证。普通箭与四类压力板共 12 路通过 Java 26.3 逐刻对照。六路雪球对照覆盖压力板反馈、石墙碰撞及投掷器送入箱子。 [M3 对照](docs/history/M3-REPORT.md#发射器装填拆墙与拾箭) | 压力板的生物与其他投射物触发、箭对实体的命中、发射器其他投射物、雪球的实体碰撞和含水边界、复杂漏斗网络、其他组件、充能规则边界、卸载重载 | 26.3 逐 tick 轨迹、更新顺序、不同方向与规模测试 |
| 生物与 AI | 温带成年牛的草地条件、碰撞体尺寸与平地小麦吸引有 Java 26.3 对照。M5 验证自然生成和 v55 重开、成年牛挤奶和 v56 奶桶重开。首批喂养结果、幼牛生长和繁殖已有 Java 26.3 对照，M5 验证 v57 配对重开后继续。 [自然生成](docs/history/M3-REPORT.md#温带成年牛与小麦吸引) · [挤奶与存档](docs/history/M3-REPORT.md#成年牛挤奶与-v56-存档) · [喂养与繁殖](docs/history/M3-REPORT.md#牛的喂养繁殖与-v57-存档) | 群系分布、避障寻路、繁殖反馈、奶桶饮用及交互距离的精确对照 | 固定出生与目标、碰撞、路径、密集场景 |
| RustCraft 存档 | v2 测试副本已验证重启、备份恢复和跨区块编辑。M1 新增与生成方块相同的显式编辑往返验证 | 原生格式、校验、备份和版本迁移 | 正常往返、损坏恢复、迁移、未知版本保护 |
| 奶桶与玩家状态效果 | 奶桶 32 刻饮用、松手打断、两种模式的容器结果、清除速度和缓慢及七次饮用音效触发已有 Java 26.3 对照。M5 另验收换格、v58 剩余时间续跑、音源进度和音量设置。 [奶桶与状态效果](docs/history/M3-REPORT.md#奶桶饮用与-v58-状态效果) · [音效](docs/history/M3-REPORT.md#奶桶饮用音效) | 其他效果、精确移动属性、饮用动画、扬声器录音与延迟 | 赋予、叠加、清除、到期及旧档读取 |
| 单人指令与效果 HUD | `/effect` 的两种效果、时长参数、隐藏、清除及权限拒绝有 Java 26.3 首批对照。M5 验证设置权限、原版图标、效果叠加及 v60 重开后的图标恢复。 [指令与 HUD](docs/history/M3-REPORT.md#单人效果指令与-v59) · [效果叠加](docs/history/M3-REPORT.md#同种效果叠加与-v60-存档) | 到期图标闪烁、完整目标语法、更多指令与效果 | 参数边界、权限、重开、逐刻过期与视觉对照 |
| 普通药水 | Java 26.3 验证迅捷酿造、两种药水饮用、玻璃瓶和保留行为。M5 从隔离档验收迅捷和迟缓的饮用、打断、换格、音效事件及 v61 重开。低位第一人称和自定义第三人称饮用是用户指定的画面效果，均有窗口截图。 [药水记录](docs/history/M3-REPORT.md#迅捷与迟缓药水及-v61-存档) · [姿态记录](docs/history/M3-REPORT.md#低位药水姿态与第三人称持瓶) | 酿造原料获取和其他药水 | 生存获取到饮用、酿造中断、重开和更多配方 |
| 玻璃瓶与水瓶 | Java 26.3 和 M5 覆盖工作台合成、装水、满背包掉落、含水树叶、炼药锅进出水和饮用。M5 另验收 v62 独立重开。 [水瓶对照](docs/history/M3-REPORT.md#玻璃瓶取水与-v62-存档) | 取水与倒水音效、更多含水目标和交互距离边界 | 含水方块、流动水、有限炼药锅水量、保存和恢复 |
| 酿造台 | Java 26.3 验证燃料、三瓶、重开、取消、比较器、漏斗方向及烈焰粉两条配方。M5 验证自动装料、底面抽瓶、v74 重开、平凡与力量药水、力量饮用和 v75 效果恢复。 [酿造记录](docs/history/M3-REPORT.md#酿造台与-v63-存档) · [比较器记录](docs/history/M3-REPORT.md#酿造台比较器输出) · [漏斗记录](docs/history/M3-REPORT.md#酿造台漏斗联动与-v74-存档) · [力量记录](docs/history/M3-REPORT.md#烈焰粉配方与力量药水-v75) | 酿造音效、容器返还及跨区块自动化 | 补配方和密集线路的实测 |
| 甘蔗与糖 | Java 26.3 九项行为参考。M5 验证临水种植、干地拒绝、采收、背包合成与 v64 重开，并用采收所得的糖把三瓶粗制药水酿成迅捷药水。 [甘蔗记录](docs/history/M3-REPORT.md#甘蔗制糖与-v64-存档) · [酿造实测](docs/history/M3-REPORT.md#采收所得的糖酿成迅捷药水) | 原版其他支持地块、失去支撑的计划刻、酿造其余材料的生存获取 | 继续对照甘蔗与自动采收、酿造的边界交互 |
| 棕色蘑菇与发酵蛛眼 | Java 26.3 棕色蘑菇采收与无序配方六项。M5 验证采收、背包合成、v65 重开及用实际合成的发酵蛛眼酿造和饮用迟缓药水。 [检验记录](docs/history/M3-REPORT.md#棕色蘑菇发酵蛛眼与-v65-存档) · [酿造实测](docs/history/M3-REPORT.md#发酵蛛眼酿成迟缓药水) | 蘑菇蔓延与巨型蘑菇 | 对照蘑菇生长 |
| 普通蜘蛛与蜘蛛眼 | Java 26.3 对照尺寸、生命、攻击属性及双条件掉落。M5 验证暗室生成、近战、隔墙、击杀拾取、背包合成及 v66 重开。 [记录](docs/history/M3-REPORT.md#普通蜘蛛蜘蛛眼与-v66-存档) | 自然地形生成分布和日夜行为、攀爬、跳扑、环境死亡与音效 | 对照完整生活周期、路径与密集实体场景 |
| 沙砾、燧石与打火石 | Java 26.3 对照无附魔掉落、重力、无序配方和耐久上限。M5 验证沙砾及燧石采掘、背包合成、v67 重开和下落恢复。 [记录](docs/history/M3-REPORT.md#沙砾燧石打火石与-v67-存档) | 铲类、时运与精准采集、原版地形分布、点火 | 继续对照岩浆、黑曜石和下界门户 |
| 岩浆与黑曜石 | 原版六项覆盖三种产物、上方与侧面接水及工具资格。M5 验证取倒、混合、岩浆伤害与 v68 重开。 [记录](docs/history/M3-REPORT.md#岩浆黑曜石与-v68-存档) | 持续燃烧、动画、原版深层分布和更多混合边界 | 对照下界门户 |
| 钻石矿与钻石镐 | Java 26.3 七项对照覆盖两种矿石、采掘资格、工作台配方与耐久耗尽。M5 验证掉落、三颗实测钻石合成、回收黑曜石和 v69 重开。 [记录](docs/history/M3-REPORT.md#钻石镐黑曜石采掘与-v69-存档) | 原版矿脉分布、附魔、下界合金工具、同条件采掘耗时 | 补齐采掘和矿脉对照 |
| 下界门户框架 | Java 26.3 八项、M5 九组，覆盖两轴点火、省角、破坏框架、超宽框架和打火石耗尽。M5 验证 v70 重开和越界门户的备份恢复。 [记录](docs/history/M3-REPORT.md#打火石下界门户框架与-v70-存档) | 维度传送与落点 | 接通往返和跨维度保存 |
| 下界往返 | Java 26.3 有 11 项原版参考。M5 六组窗口验证生存等待、创造快速进入、安全平台、原门返回和在两维度分别重开。v71 单个原子快照包含两侧。 [记录](docs/history/M3-REPORT.md#双维度往返与-v71-存档) | 原版地形、生态、结构、落点细节、环境亮度与不同轴 | 从下界正常取得生存酿造原料，并扩展单独对照 |
| 下界疣与灵魂沙 | Java 26.3 八项覆盖种植、年龄、无时运掉落、骨粉和灵魂沙物理属性。M5 验证自然采收、重种和 v72 重开，并用实际收获酿出三瓶粗制药水。 [记录](docs/history/M3-REPORT.md#下界疣采收种植酿造与-v72-存档) | 原版堡垒布局与分布、时运 | 对照不同采收条件 |
| 烈焰人及烈焰棒 | Java 26.3 六项对照。M5 验证生成、火球伤害和遮挡、击杀拾取、v73 燃烧重开，以及从拾得的烈焰棒合成燃料并在独立重开后酿成三瓶粗制药水。 [记录](docs/history/M3-REPORT.md#烈焰人与烈焰棒首批行为) | 原版堡垒与自然生成分布、时运、音效 | 对照生成条件和战斗反馈 |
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

物品图标已用本机 Java 26.3 的两组快捷栏截图核对，覆盖立体方块、透明玻璃、层架蘑菇及平面图标。RustCraft 的单页背包显示 66 个储物格，10 格快捷栏居中于储物区下方。小箱和大箱各自保有 27 或 54 格，玩家物品区按同一布局显示 33 格储物和 10 格快捷栏。左侧目录按建筑、装备、物品、自然及搜索分类，各内置项目的 Java 26.3 标识从本机 JAR 核对。Mod 条目排序规则有自动测试，真实 Mod 加载待实现。 [图标实测](docs/history/M3-REPORT.md#物品图标与扩展背包) · [当前背包](docs/history/M3-REPORT.md#66-格单页背包与-10-格快捷栏)

每条声明包含项目提交、参考版本、平台、适用范围、已通过的夹具与已知差异。对存档或扩展的未知内容明确识别，在导入报告标注是否保留、映射、跳过或导致停止。首轮使用的原始用户存档放在独立只读测试来源中。

玩法增强采用单独开启的选项或模组。若会改变保存内容或联网规则，世界与服务端记录其配置，并定义客户端版本和关闭后的处理方法。

### 创造模式地面跳跃

M5 上运行本机 Mojang Java 26.3 客户端，分别采集平地轻按、平地长按和低顶轻按的 20 Hz 跳跃轨迹。RustCraft 签名包重放相同的跳跃状态，三组各 33 个位置均落在 0.00005 格误差阈值内。持续按住时，两端都在第 13、25 tick 再次起跳。潜行起跳和其他方块接触面的跳跃表现仍待验证。 [Java 原始记录](dist/m2-ground-jump.ZUhI2z/java-retry/result.json) · [Rust 前后对照](docs/history/M2-REPORT.md#地面跳跃) · [M3 回归](dist/m3-sneak-verified.OS5nRg/jump/result.json)

### 潜行和低顶通行

Java 26.3 与 M5 本地包对照覆盖平地步行、潜行减速、单块平台边缘保护、松键后的下落和 1.5 格通道。267 个姿态样本一致，最大水平差约 0.00030 格。站立眼高 1.62 格，潜行眼高 1.27 格。潜行角色能进入 1.5 格通道，松键后维持潜行直至头顶有站立空间。第三人称弯腰已通过 Rust 截帧，存档重开会按周边碰撞恢复姿态。实体按键及逐帧动画对照待验证。 [原版样本](dist/m3-sneak.ald6AM/java-final/result.json) · [M5 验收](dist/m3-sneak-verified.OS5nRg/runtime/result.json)

### 冲刺、涉水与第三人称

M5 上的 Java 26.3 客户端和 RustCraft 签名包逐 tick 对照了石面冲刺起跳、浅水走停、深水上浮、下潜和出水后落回水中。五种场景共 125 个位置样本，最大观测误差低于 0.00004 格。水流推力、游泳姿态及贴岸攀出还需独立验证。 [Java 回放](dist/m2-controls-movement.IwW2DV/java-surface/result.json) · [Rust 对照](dist/m2-controls-movement.IwW2DV/verified/movement/comparison.json)

浅水与深水中按住 Shift 会进入 1.27 格眼高的潜行姿态，浅水前进输入相应减弱。创造飞行按住 Shift 会保持站姿并加速下降，松键后逐渐停止，按空格切换为上升。Java 26.3 与 M5 本地包对照 75 刻，姿态和飞行状态逐刻一致，最大位置差低于 0.00004 格。飞行落地和撞顶已另做逐刻对照。触地当刻退出飞行，按住 Shift 会立即进入潜行。碰到顶棚维持飞行。狭窄水道切换姿态待验证。 [原版样本](dist/m3-descend.77RSKw/java/result.json) · [M5 验收](dist/m3-descend.77RSKw/runtime/result.json) · [飞行碰撞对照](dist/m3-flight-contact.SjaxB8/runtime/result.json)

第三人称使用宽版六部件模型和双层皮肤 UV，头部随俯仰转动，步行动画按实际水平位移计算。M5 前后视角均完成截图验收。步态与攻击摆动仍有待逐帧对照。 [截图与校验](dist/m2-controls-movement.IwW2DV/verified/avatar/result.json)

## Java 26.3 方块贴图

RustCraft 在启动时从本机 Java 26.3 客户端 JAR 或 RustCraft 资源目录里的 `java-26.3.zip` 读取方块 PNG。自选 Java 资源包可以放在 `~/Library/Application Support/RustCraft/resourcepacks/selected.zip`，或通过 `--resource-pack` 指定 ZIP、JAR 或目录。区块和快捷栏共用同一个纹理图集。纹理按最近邻采样，草方块叠加草叶颜色。水按 Java 26.3 默认的帧间隔播放静水和流水贴图，海晶灯取首帧。层架蘑菇从原版 UV 图抽取菌盖和侧面，合成为适配当前模型的透明图。地形、方块模型和光照由 RustCraft 渲染。 [材质哈希与画面验证](docs/history/M3-REPORT.md#箱盖天空水面与物品文字)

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

RustCraft 游戏输入使用 Option → Win、Control → Ctrl、Command → Alt。左右侧均有回归，M5 窗口自动化复验了三种组合键的逻辑结果。默认 Ctrl 用于地面冲刺，左 Shift 用于潜行和飞行下降。Win 和 Alt 为游戏逻辑修饰键，当前原型暂无对应的单键动作。[映射源码](src/keyboard.rs) · [M5 签名包测试](dist/m1-windows-keys/final/native/result.json)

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

### 普通熔炉

本机 Java 26.3 与 Rust 在四个测试场景对齐熔炼产物、燃料消耗、熄灭与满格行为。Rust v31 在接近产出时成功独立重开。漏斗分面进料、产物与桶的取出已在六个指定布局对齐。玩家取出部分产物、漏斗出料后领取累计经验和拆炉结算的指定圆石场景已对照。设备放置与区块重载顺序、经验球运动和其他配方的随机舍入仍待验证。 [普通熔炉](docs/history/M3-REPORT.md#生存熔炉) · [漏斗自动化](docs/history/M3-REPORT.md#漏斗与熔炉自动化) · [熔炉经验](docs/history/M3-REPORT.md#熔炉经验与-v32-存档)

## 饥饿、饱和度与粒子

本机 Java 26.3 客户端已测得面包、苹果的进食时间、营养、饱和度及七次碎屑的发生刻和数量。实体粒子的精确轨迹与光照仍待原版画面对照。M5 以实机截图确认两种食物纹理可见。石头破坏的 64 片碎屑与挥空结果沿用已对照的 Java 夹具，并在本轮包上通过复验。金色饱和度描边是按用户要求增加的 HUD 显示。 [Java 原始结果](dist/m3-food-particles.ZN4avT/java/result.json) · [Rust 粒子截图与记录](dist/m3-food-particles.ZN4avT/food/result.json) · [石头破坏结果](dist/m3-food-particles.ZN4avT/break/result.json)

## 小麦和耕地

Java 26.3 实测木锄开垦、播种、湿度、成熟阶段、幼株与成熟掉落，以及木锄和面包成品。M5 独立回放验证三株的生长与重开，也完成玩家落地踩踏、幼苗和成熟作物掉落及伤害开关对照。随机时序和分布、其他实体踩踏、骨粉、雨水和完整光照待验证。资源取自本机客户端或所选资源包，本机 Java 参考文件的路径和 SHA-256 保存在验收产物。 [小麦实测](docs/history/M3-REPORT.md#小麦种植面包与-v34-存档) · [踩踏实测](docs/history/M3-REPORT.md#耕地踩踏与落地恢复) · [资源清单](dist/m3-wheat.bvdiOE/final/runtime/result.json)

Java 26.3 与 M5 验证三种配方、手工堆肥、20 刻等待、取出骨粉、小麦催熟及成熟后继续使用的边界。自动堆肥的方向、锁定、满槽保护和四个比较器读数已逐刻对照。骨粉支持小麦、草方块和矮草，绿色粒子已在 M5 截取。生成花采用三种花的通用组合，分生物群系权重、其余催熟目标与投掷器联动待补或验证。 [手工堆肥验收](docs/history/M3-REPORT.md#堆肥桶骨粉与-v35-存档) · [自动化验收](docs/history/M3-REPORT.md#自动堆肥与比较器) · [草与粒子](docs/history/M3-REPORT.md#骨粉扩散草种与生长粒子)

## 橡树、树苗和苹果

Java 26.3 的叶子掉落抽样和橡木木板配方有运行日志。M5 通过生成器 3 的地形、徒手采集、吃苹果及 v38 连续执行与重开对照。剪刀、时运与精准采集在 Rust 待覆盖。 [橡树与苹果](docs/history/M3-REPORT.md#橡树与苹果)

Java 26.3 与 M5 的对照覆盖泥土上放置、两阶段生长、固体顶盖阻挡时消耗骨粉和解除阻挡后的生长。M5 还验证自然生长及跨区块树冠。具体树形、出生与生长概率分布、光照、树叶的持久与距离属性均待完整对照。参考文件取自本机版本 26.3 客户端 JAR，结果记录其中的路径和 SHA-256。 [橡树苗验收](docs/history/M3-REPORT.md#橡树苗与-v39-存档) · [参考清单](dist/m3-oak-growth.NhmHx0/runtime/result.json)

Rust 的掉落序列从 v40 起随存档恢复。此轮验证了 M5 连续运行和重开的一致性，以及旧包拒读 v40。Java 的掉落轨迹与随机序列仍待单独对照。 [v40 回放与迁移](docs/history/M3-REPORT.md#重开后的掉落与-v40-存档)

放置的橡树叶与杨树叶记录持久和含水状态。Java 26.3 运行对照覆盖橡树叶，M5 在两种树叶的组合夹具中验证放置、取水、回填、拆叶留水与重开。Java 的自然叶距离逐刻记录和随机衰减已采集，Rust 自然叶配对验收待执行。 [树叶状态对照](docs/history/M3-REPORT.md#树叶持久含水与-v41-存档)

跨区块的自然橡树叶链通过 Java 26.3 的 48 个距离值对照和 M5 的衰减与重开测试。复杂分支、远区块重新进入、自然叶随机衰减时刻的分布和杨树完整掉落表仍待对照。 [自然树叶对照](docs/history/M3-REPORT.md#自然树叶衰减与-v42-存档)

新增三维分支夹具对齐 Java 26.3 的 104 个距离值，覆盖双支撑、相继移除、补回及增加上方原木。夹具含一片手动放置叶，参与距离传播。 [多支撑对照](docs/history/M3-REPORT.md#多支撑树叶与-v43-队列)

Rust 签名窗口已验证远处区块卸载和返回时的候选保留与衰减恢复。此轮远处回放与重开均为 Rust 实测。Java 的区块激活范围与回访时序仍待对照。 [M5 回访原始记录](dist/m3-leaf-revisit.8vqznW/revisit/result.json)

Java 26.3 和 M5 实测覆盖黄色杨树叶获得树苗、两阶段骨粉生长、受阻及黄橙红三种树冠。Java 的黄色叶掉落类别、剪刀、木板有独立证据。Rust 的原版树形、剪刀及附魔仍待配对，颜色和掉落频率均未声称统计一致。每项本机参考记录 JAR 版本、文件路径和 SHA-256。 [杨树对照与范围](docs/history/M3-REPORT.md#杨树采集三色树冠与-v44-存档)

Java 26.3 与 M5 对照覆盖木镐和石镐采铁、粗铁熔炼的四个采样刻、剪刀合成及四种树叶采集。Java 两种镜像配方均有实测，Rust 窗口回放覆盖其中一种。Rust 的矿脉使用独立生成规则。 [采铁与剪刀对照](docs/history/M3-REPORT.md#采铁剪刀与-v45-存档)

Java 26.3 与 M5 对照覆盖普通红石矿的木、石、铁镐挖掘速度、掉落与经验。Rust 生成器 5 使用独立的浅层世界坐标与矿脉分布。Java 点亮和随机熄灭已实测，Rust 对应行为及原版矿脉分布待验证。参考记录含本机 JAR 版本、条目路径和 SHA-256。 [原版与 M5 对照](docs/history/M3-REPORT.md#红石矿采掘与-v49-存档)

普通红石矿的接触点亮、潜行踏过、攻击、使用与随机熄灭已在 Java 26.3 和 Rust 回放核验。Java 光照值实测为 9，Rust 当前提供矿石表面与接触火花的表现，邻格光照传播和环境火花待实现。 [交互与存档](docs/history/M3-REPORT.md#红石矿点亮与-v50-存档)

普通熔炉熔炼红石矿的 200 刻进度、产物和十块矿共 7 点经验通过 Java 26.3 与 M5 对照。源配方路径与 SHA-256 随回放记录。 [熔炼验收](docs/history/M3-REPORT.md#红石矿熔炼与-v51-存档)

Java 26.3 与 M5 对照覆盖高炉配方、100 刻加工、半时长燃料、沙子拒绝加工、普通熔炉烧平滑石头，以及高炉的铁锭、红石粉和铁粒产物。侧面燃料、顶部进料、底部出料、满槽以及直接和隔块读取的比较器通过六组自动化对照。深层矿和尚未加入的原版金属物品仍待对照。 [高炉实测](docs/history/M3-REPORT.md#高炉与-v52-存档) · [高炉自动化](docs/history/M3-REPORT.md#高炉漏斗与比较器)

红石矿的等级 9 方块光已覆盖独立取样与同一光源的跨区块动态更新。Java 26.3 和 Rust 均验证空气、石头遮挡、玻璃透光及熄灭后的三个位置光照值。半透明衰减、其他光源和天空光待对照。 [光照原始结果与覆盖范围](docs/history/M3-REPORT.md#红石矿远距离随机刻与动态光照复验)

### 潜行使用方块

Java 26.3 和 macOS 本地包对照了创造模式下的四种潜行右键操作。持玻璃对准拉杆或箱子时，玻璃放在所点面的邻格。空手时，拉杆切换状态，箱子打开 27 格界面。Rust 窗口使用合成 AppKit Shift 和鼠标事件。其他交互方块、副手及生存道具消耗仍待专项逐项对照。 [Java 记录](dist/m3-sneak-use.GeQqPe/java-verified/result.json) · [M5 记录](dist/m3-sneak-use.GeQqPe/runtime/result.json)

Java 26.3 和 M5 对照了默认按住、键盘切换及关闭背包后恢复潜行。改绑鼠标中键后，打开背包会解除切换状态，面板内点击无效，关闭后站立，下一次中键可重新潜行。M5 使用进程内合成 AppKit 事件，实体设备待验证。 [键盘对照](docs/history/M3-REPORT.md#潜行按住与切换) · [鼠标对照](docs/history/M3-REPORT.md#鼠标绑定与潜行切换)

深板岩六面放置、普通熔炉回炉、高炉拒绝加工以及两次取产物时的经验发放已通过 Java 26.3 与 M5 对照。纹理检查覆盖轴端与侧面的贴图选择。Java 的镜像和随机旋转模型变体仍待对照。 [深板岩原始记录](docs/history/M3-REPORT.md#深板岩轴向回炉与-v54-存档)

地下天空光对照覆盖竖井开合、玻璃、半砖、橡树叶和静止水。Java 26.3 与 M5 实机的跨区块横向测试覆盖四种半砖朝向组合，天空光和红石灯光读数一致。上下半砖的表面亮度均随灯开关变化，亮处灰度仍有差异。单格竖井中，跨区块水流推进、退水、天空光恢复和独立重开已对照。开放河流及含水方块取光继续待测。 [地下天空光](docs/history/M3-REPORT.md#地下天空光) · [材料遮光](docs/history/M3-REPORT.md#半砖树叶与水的天空光) · [半砖侧向遮光](docs/history/M3-REPORT.md#跨区块半砖的侧向遮光) · [半砖表面](docs/history/M3-REPORT.md#半砖表面的环境光) · [流动水](docs/history/M3-REPORT.md#跨区块水流与天空光)

地下方块光对照覆盖红石灯、地面红石火把、空气、石头、玻璃、光源重叠和跨区块传播。普通熔炉与高炉的 13 级照明通过跨区块点亮、燃料耗尽及存档重开对照。墙上红石火把的亮态转换有 Rust 回归，原版对应场景仍待实测。其余发光方块和专用模型继续单独核对。 [红石照明](docs/history/M3-REPORT.md#红石灯与红石火把照明) · [熔炉照明](docs/history/M3-REPORT.md#普通熔炉与高炉照明)
