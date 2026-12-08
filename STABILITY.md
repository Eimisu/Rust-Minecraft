# 稳定性、存档和验证

M2 的 v5 存档记录生成器版本、九格快捷栏、背包和正在下落的沙子。四方向实机回放完成区块卸载、回访和独立重开。旧档副本迁移保留姿态、种子与编辑，且备份与原副本逐字节一致。未来版本、截断校验、提交中断及下落沙子重开另有 Release 回归。 [当前实测](docs/history/M2-REPORT.md) · [回归日志](dist/m2-package.1ATUuj/tests.log)

以下合同和发布门槛用于后续验收。已执行的首批 M1 验证见本页末尾。

## 存档合同

v63 保存酿造台五个槽位、剩余燃料和进度。M5 窗口在三瓶酿造期间正常退出，独立重开后收到三瓶粗制药水。读盘拒绝不合法的燃料、计时、重复位置和槽位数据。 [酿造台存档验证](docs/history/M3-REPORT.md#酿造台与-v63-存档)

酿造台比较器沿用已有的输出和红石延迟队列字段。离线测试核对旧 v63 档重新调度与延迟途中重开。M5 核对直接和隔实心块的两个比较器在酿造重开后从 4 更新到 3。 [比较器回放](docs/history/M3-REPORT.md#酿造台比较器输出)

材料槽含烈焰粉的快照使用 v74。v63 及其他旧格式继续接受原有酿造数据，低版本头里的新材料状态会被拒绝。M5 通过 v63 自动装料后的关窗重开，并从 v74 隔离档恢复材料粉。 [漏斗与重开记录](docs/history/M3-REPORT.md#酿造台漏斗联动与-v74-存档)

v75 保存平凡药水、力量药水和力量状态。M5 验证 v74 酿造中途独立重开后写入 v75，以及力量状态独立重开后继续计时。 [力量药水记录](docs/history/M3-REPORT.md#烈焰粉配方与力量药水-v75)

v64 保存甘蔗状态。M5 验证了制糖退出后的独立重开、备份和 CRC。新世界使用生成器 7，已有存档读取其原有生成器。 [甘蔗存档记录](docs/history/M3-REPORT.md#甘蔗制糖与-v64-存档)

v66 保存普通蜘蛛的生命、位置、追击及冷却状态，并支持线物品。旧档缺少蜘蛛字段时按空列表读取。M5 验证活体与击杀拾取后的两类独立重开，核对存档 CRC、备份及真实测试机的主档哈希。 [蜘蛛存档记录](docs/history/M3-REPORT.md#普通蜘蛛蜘蛛眼与-v66-存档)

v67 保存沙砾、燧石和打火石，区分正在下落的沙子与沙砾。旧落沙快照缺省材质为沙子。M5 验证打火石重开、空中沙砾重开落地，以及生成器 9 的创造和生存重开。 [沙砾存档记录](docs/history/M3-REPORT.md#沙砾燧石打火石与-v67-存档)

v68 支持岩浆及黑曜石，保存岩浆的计划更新和接触伤害冷却。隔离存档在岩浆即将下落时关窗，独立重开继续更新并生成石头。旧版流体队列仍按其原保存范围校验。 [岩浆存档记录](docs/history/M3-REPORT.md#岩浆黑曜石与-v68-存档)

v69 支持钻石矿、钻石和钻石镐。耐久字段扩为 16 位，沿用原有 JSON 整数格式。离线回归覆盖快捷栏、三组背包储物格和箱子，拒绝已耗尽耐久的物品。M5 隔离存档在磨损达到 1560 后关窗，独立重开恢复同一个磨损值。 [钻石镐存档记录](docs/history/M3-REPORT.md#钻石镐黑曜石采掘与-v69-存档)

v70 保存普通火和两个轴向的门户方块。读档先检查编辑坐标，再验证门户框架。M5 从隔离档独立重开，确认六格门户和打火石磨损保留。另一次使用含越界门户的专用副本，确认读盘从有效备份恢复，关窗保存有效主档并保留原异常文件。 [门户存档记录](docs/history/M3-REPORT.md#打火石下界门户框架与-v70-存档) · [恢复验证](dist/m3-portal-save-bounds.Glyj3r/recovery/result.json)

v71 将活动维度、两个世界、玩家状态和门户冷却写入同一次原子保存。两个维度各自通过适用高度和方块状态校验。离线回归在闲置维度坐标异常时恢复有效双维度备份。M5 验证两维度分别关窗、独立启动、CRC 和上一代文件。 [双维度存档记录](docs/history/M3-REPORT.md#双维度往返与-v71-存档)

v72 支持下界生成器 12、灵魂沙、下界砖和四个下界疣年龄。M5 从新种植的隔离档独立重开恢复植株，再用该档的实际收获启动酿造。酿造中途关窗后重开产出三瓶粗制药水，闲置下界的种植状态仍保留。 [v72 实测](docs/history/M3-REPORT.md#下界疣采收种植酿造与-v72-存档)

v73 保存烈焰人、在途火球和玩家燃烧计时。读取检查实体及弹体数量、状态和维度坐标边界。M5 从 v73 攻击后的隔离档独立重开，活体、攻击冷却和玩家燃烧继续推进。击杀后的 v72 档独立重开保留烈焰棒，随后从燃料关窗档恢复酿造。已在飞行中的火球待独立重开验收。 [烈焰人存档记录](docs/history/M3-REPORT.md#烈焰人与烈焰棒首批行为)

v62 保存物品栏、容器内或掉在地上的水瓶。M5 验证单瓶取水后正常关窗和独立重开，以及满背包取水后保存地上的一只水瓶。隔离档校验 CRC、备份或自动存档的上一代快照，以及用户主档和备份的前后 SHA-256。 [水瓶验证](docs/history/M3-REPORT.md#玻璃瓶取水与-v62-存档)

v61 用于含迅捷药水、迟缓药水或玻璃瓶的快照。M5 从生存饮用后的隔离存档独立重开，验证玻璃瓶、效果剩余时间、正常关窗保存与备份。离线测试核对三种物品的槽位和数量往返，并拒绝在 v60 头中载入含新物品的物品栏。 [药水窗口与存档日志](docs/history/M3-REPORT.md#迅捷与迟缓药水及-v61-存档)

v60 保存同种效果被覆盖的层级及其剩余时长。加载校验层数、等级顺序、时长与格式版本。M5 从强效果尚未到期的隔离档独立重开并恢复弱效果，使用奶桶后各层均清除。 [v60 恢复记录](docs/history/M3-REPORT.md#同种效果叠加与-v60-存档)

v59 保存隐藏或无限时长的玩家状态效果。旧档保持原有效果计时与显示默认值。M5 验证本世界的指令权限单独写入设定文件，v59 隔离档独立重开仍保有无限时长效果。 [v59 实测](docs/history/M3-REPORT.md#单人效果指令与-v59)

v58 保存速度和缓慢的等级与剩余时间。M5 从饮用打断的隔离档独立重开后，效果剩余时间继续推进，饮用动作从空闲状态开始。音效回放复验独立重开时无声音重放，并核对了各用例存档 CRC 和备份。 [v58 实测](docs/history/M3-REPORT.md#奶桶饮用与-v58-状态效果) · [音效回放](docs/history/M3-REPORT.md#奶桶饮用音效)

v57 保存牛的剩余幼年成长时间、喂养状态、配对进度和繁殖冷却。v55 与 v56 的成年牛记录使用生命周期默认值。活跃配对在 M5 关窗后独立重开继续，最终只生产一头幼牛。Release 回归验证了存档内容和允许的格式版本。 [v57 窗口与单测记录](docs/history/M3-REPORT.md#牛的喂养繁殖与-v57-存档)

v56 用于含奶桶物品的存档。M5 在温带成年牛挤奶后正常关窗，独立启动恢复了快捷栏内的奶桶。满背包留下单个奶桶掉落物的保存、七组测试档 CRC 与各自备份，以及用户主档与备份的前后 SHA-256 均已核验。 [v56 窗口记录](docs/history/M3-REPORT.md#成年牛挤奶与-v56-存档)

v48 支持单页背包右侧新增的两列，以及第十快捷格的物品和选中状态。旧档按原先的位置恢复两组共 54 个储物格及九个快捷格，新增格默认为空。未使用扩展位置的存档按所用功能选择格式。后 27 格有物品时至少使用 v6，读取 v5 时后 27 格默认为空。 [v6 存档记录](docs/history/M3-REPORT.md#物品图标与扩展背包) · [v48 验证](docs/history/M3-REPORT.md#66-格单页背包与-10-格快捷栏)

含红石块或红石灯的世界及物品栏使用 v7，含红石粉时使用 v8。熄灯队列随快照保存剩余 tick，读取时验证目标格、重复项和延迟边界。M5 签名候选验证了延迟期间保存和独立重开，旧候选拒绝读取 v7 副本并保留字节。v8 副本重开的强度、连接及存档字节通过验证。 [红石灯存档](docs/history/M3-REPORT.md#红石块与红石灯) · [红石粉存档](docs/history/M3-REPORT.md#红石粉)

含拉杆或点状红石粉的档案使用 v9。隔离副本保存后重开，拉杆朝向、供电状态、点状连接和存档字节均通过核验。 [v9 实机记录](docs/history/M3-REPORT.md#拉杆与红石粉形状切换)

含中继器的档案使用 v10，记录待执行更新的剩余时间、优先级和顺序。隔离副本验证了跨进程继续一个 8 tick 的待执行更新。 [v10 实机记录](docs/history/M3-REPORT.md#红石中继器)

含红石火把及火把计时记录的档案使用 v11。冷却计时和短期熄灭记录随档案保存。在隔离副本中途重开后，剩余 151 tick 按原计划走完。 [v11 实机记录](docs/history/M3-REPORT.md#红石火把与贴图复核)

含比较器或炼药锅的档案使用 v12。比较器的当前输出和待执行更新一同保存，加载时检查强度、坐标及状态。M5 隔离副本验证了更新到期前退出、独立重开及最终文件逐字节一致。 [v12 实机记录](docs/history/M3-REPORT.md#红石比较器与炼药锅)

含箱子的档案使用 v13。加载时检查槽位数量、单栈容量、容器坐标唯一性，以及该坐标最终方块是否为箱子。M5 隔离副本验证了两箱内容、待更新信号的重开和上一版拒绝读取后的文件完整性。 [v13 实机记录](docs/history/M3-REPORT.md#单箱内容与比较器信号)

v14 支持有方向的新增箱子状态、玩家物品栈和待归还的光标物品。旧档的非空槽位默认读取为一件物品。M5 窗口闭合、独立重开及 v13 信号回归均通过。 [v14 实机记录](docs/history/M3-REPORT.md#单箱玩家交互)

v15 保存掉落物的物品栈、位置、运动和拾取延迟。加载验证堆叠上限、坐标、速度和计时范围。隔离窗口验证拆箱保存独立重开、拾取完成后回写 v14 以及满背包保留地面物品。 [v15 实机记录](docs/history/M3-REPORT.md#箱子掉落拾取与保存)

v16 保存双箱两半的方向，各半独立保存 27 格内容。校验器拒绝缺少相邻半箱或方向不匹配的记录。M5 隔离窗口验证双箱保存重开逐字节一致，以及拆分后物品仍归属原来的半箱。 [v16 实机记录](docs/history/M3-REPORT.md#双箱配对与存档)

v17 保存漏斗方向、五格内容和剩余冷却。加载校验漏斗方块、槽位、坐标唯一性及冷却范围。M5 隔离窗口验证锁定中途保存重开和解锁，最终档与连续运行逐字节一致。 [v17 实机记录](docs/history/M3-REPORT.md#漏斗传输与红石锁定)

v18 保存已按下按钮的剩余时间。加载核对计时位置唯一性、对应按钮状态及材质的时间上限。三枚按钮同时计时的测试世界保存后重开，最终快照与连续运行逐字节一致。 [v18 实机记录](docs/history/M3-REPORT.md#石头与橡木按钮)

v19 保存被触发的压力板强度和剩余计时。加载检查计时位置唯一性、压力板状态及材质的时间上限。M5 在石头板和两种测重板同时计时期间保存并独立重开，恢复的逐刻输出与连续运行匹配，最终档逐字节一致。 [v19 实机记录](docs/history/M3-REPORT.md#四种压力板与存档)

v20 保存侦测器朝向、输出状态和剩余计时。加载检查计时位置唯一性、关联方块、1–2 tick 计时范围及已输出状态的关闭计时。M5 分别在等待开启和正在输出时保存，两次独立重开与连续运行的最终档逐字节一致。 [v20 实机记录](docs/history/M3-REPORT.md#侦测器方向与脉冲)

v21 保存活塞底座、活塞头、待执行动作以及移动中的方块与剩余时间。加载验证每个移动位置恰好归属一项动作，活塞头与底座匹配，载荷和目标位置符合朝向，剩余时间为 1–2 tick。M5 分别在伸出和缩回途中保存并独立重开。 墙面截断的隔离档还验证了移动剩 1 tick 时重开，恢复玩家位置并生成与连续运行逐字节一致的最终档。 [v21 实机记录](docs/history/M3-REPORT.md#普通活塞与黏性活塞)

v22 保存黏液块和蜂蜜块，包括活塞载荷中的方块。读取时验证移动分支与活塞相连，检查重复位置、边界和整组数量。伸出和缩回各独立重开一次，最终档均与连续运行逐字节一致。 [v22 实机记录](docs/history/M3-REPORT.md#黏液块与蜂蜜块联动)

v23 保存发射器和投掷器的九格内容、朝向、触发状态、选槽计数和待执行动作。加载校验物品栈、设备坐标、重复记录和 1–4 刻的剩余时间。四台设备断电且各剩 2 刻时独立重开，最终档与连续运行逐字节一致。 [v23 实机记录](docs/history/M3-REPORT.md#发射器与投掷器)

v24 用于包含空桶物品的存档。空桶每栈最多 16 个，世界格禁止写入空桶物品。六台设备延时剩 2 刻时保存并独立重开，逐刻状态和最终档与连续运行一致。v23 设备重开复验通过。 [v24 实机记录](docs/history/M3-REPORT.md#发射器放水与收水)

v24 扩展回放加入满槽回收和流动水。首次转换前后各存一次，两次独立重开的最终档都与连续运行逐字节一致。转换后样本包含留在九格内的 17 个空桶和一个已抛出的水桶。 [满槽与流动水记录](docs/history/M3-REPORT.md#发射器满槽与流动水)

v25 将箱子的含水状态与朝向及双箱配对写入方块状态，两半各自保存含水属性。读档继续校验配对的位置和方向。M5 从待取水的 v25 独立重开，最终存档与连续运行逐字节一致。 [含水箱重开](docs/history/M3-REPORT.md#发射器与含水箱子)

v26 保存水流队列的时间基准和每个格子的执行刻。读档校验重复位置、坐标和时间范围。v25 及更早的存档沿用根据世界方块重建队列的读取路径。M5 在第 12 刻保存并独立重开，第 15 刻的侧流按时出现，最终档与连续运行逐字节一致。 [水流重开记录](docs/history/M3-REPORT.md#含水箱周边水流与存档恢复)

当前保存时平移 v26 水流队列的时间基准，保留剩余延迟和积压任务的到期顺序。M5 完成旧绝对刻 v26 副本与新存档的独立重开。采铁回放的中间档没有水流队列，重开后新排入的八项更新与连续运行的最终档逐字节一致。 [新水流重开记录](docs/history/M3-REPORT.md#新水流任务的存档时钟)

M5 的 v26 普通窗口在取水后关闭并独立重开，箱内 17 块石头、箱子朝向和快捷栏物品均恢复。水流逐刻重开回归及真实存档前后 SHA-256 核验通过。 [窗口记录](docs/history/M3-REPORT.md#创造模式下放置打开含水箱与取水)

v27 保存箭物品及飞行中和扎入方块的箭。加载校验数量、坐标、速度、方向、寿命和扎入位置。M5 分别从待发射和飞行中存档独立重开，两次最终档均与连续运行逐字节一致。 [箭矢重开](docs/history/M3-REPORT.md#发射器箭矢与按钮)

M5 四个独立窗口在装填、发射、拆墙和拾取后分别关闭并保存。逐次加载 v27 测试副本恢复九格容器与扎入的箭，拾取后快捷栏增加一支箭并移除箭实体。 [装填与拾取记录](docs/history/M3-REPORT.md#发射器装填拆墙与拾箭)

- 游戏线程在 tick 边界提交快照与脏区块代数。后台保存同一代的相关数据。状态代数、区块实体和玩家物品随同提交边界验证，避免局部提交造成复制或丢失。
- 存档头记录格式版本、世界和维度标识、记录长度与校验值。加载先检查大小、格式、版本、坐标、注册 ID 和校验，再应用快照。校验值用于检测意外损坏。导入器还需验证不可信数据和资源上限。
- 在目标文件所在卷提交。候选方式为 SQLite 事务或区域文件加日志与双代快照。使用区域文件时，明确文件同步、提交记录和目录同步。单文件 rename 的原子可见性和断电后的持久性分别测试。
- 保留最近一次确认有效的备份和提交代数。恢复选择可用的最新完整代，提示用户恢复点并保留损坏数据。失败后保留脏状态。测试轮换、磁盘空间不足、保存时退出、并发打开与定期清理。
- 迁移先验证版本和磁盘空间，在用户来源目录之外创建新副本，校验后才切换。遇到未知较新版本时给出版本和处理建议。旧格式支持由版本化的读写和恢复夹具保证。[存档决策草案](ADR/0002-world-storage.md)

## 错误与隔离

核心规则通过类型、状态不变量和资源上限处理常见错误。资源解码、设备初始化、存档读写和 Mod 响应提供明确的出错位置与原因。缺失可替代的纹理使用占位资源。世界格式未知或关键资源无法加载时终止该操作并显示原因。

崩溃日志写入每用户应用日志目录，采用有上限的轮换。记录版本、系统、最近关键事件、线程、模块错误和可用堆栈。进程级崩溃依赖系统崩溃报告及下次启动恢复。诊断包由用户选择导出，清除路径隐私、账号凭据和私有世界信息。

外部 Mod 在能力受限的运行时或独立进程执行。设置指令、时间、内存、文件与网络权限，限制日志及消息长度。插件异常时记录扩展 ID 和行为，核心按已定义的故障恢复方式继续。重复异常可以停用该扩展，恢复世界时再次验证其状态与版本。[扩展决策草案](ADR/0003-extension-boundaries.md)

## 自动化和实机测试

| 层级 | 覆盖 | 证据 |
| --- | --- | --- |
| 单元与属性 | 坐标边界、调色板往返、状态转换、碰撞与射线、容器守恒、校验和迁移 | 测试报告、复现种子和失败最小样例 |
| 夹具与回放 | 逐 tick 游戏事件、跨区块红石、实体行为、旧世界、生成样本和渲染图像 | 版本化世界和输入、期望事件轨迹、图像容差和结果校验 |
| 故障注入 | 写入断点、磁盘满、损坏记录、权限错误、过时任务、资源损坏和 Mod 超时 | 各故障下最新可恢复代、进程状态、错误提示和备份完整性 |
| macOS 冒烟 | 应用包实际启动、键鼠、失焦、分辨率、编辑、保存退出和重启 | 设备、构建、操作结果和日志 |
| 压力与长稳 | 快速飞行、区块反复加载卸载、高频跨边界编辑、定时保存、复杂红石、密集实体与扩展反复启停 | 帧与 tick 延迟、任务堆积、RSS、缓存、句柄峰值、世界哈希和错误 |
| 公开分发 | 签名、公证、干净账户首次安装、升级、卸载应用后保留世界、原生架构验证 | 可追溯产物、签名和实机支持组合 |

故障注入使用隔离测试世界和可控文件系统故障点。长稳时按固定路线循环，区分预热后的稳态上限和逐轮增长。CI 运行可自动化的测试，公用 CI 虚拟机的 FPS 与目标实机数据各自记录。

发布评审要求关键机制夹具通过、已提交存档在受控故障用例下可恢复，以及约定的实机、压力和长稳测试结束。记录稳定性问题的复现条件、缓解办法和回归用例。[测试时长与统计](BENCHMARKS.md)

## M1 首批验证

- 9 项离线锁定测试通过，覆盖三组旧地形 CRC32 与出生点、区块和垂直分段边界、空分段释放、角落编辑的邻区版本、v2 保存与备份恢复。[旧地形记录](dist/m1.6HjOQL/pre-m1-terrain.log) · [离线测试日志](dist/m1.6HjOQL/test-final.log)
- MacBook Air M5 的打包应用从 M0 的测试存档副本启动。脚本跨区块编辑、反复移动、退出保存，再复制产物进行重启。测试检查了 CRC32、种子和编辑记录。重启前后文件 SHA-256 相同。[移动和编辑](dist/m1.6HjOQL/desk-stream-final/stream-1/result.json) · [重启验证](dist/m1.6HjOQL/desk-stream-final/restart-1/result.json)
- 一次实机复测捕获了旧重建流程跳过显式空气编辑的情况。方块当时与生成地形相同，重启后编辑清单却丢失记录。修订后的加载流程保留有效的显式编辑。对原失败夹具的实机复测通过，重启前后文件 SHA-256 相同。所有复测使用独立测试副本。[失败记录](dist/m1.6HjOQL/desk-stream-clock-fixed/restart-1/result.json) · [修复后复测](dist/m1.6HjOQL/explicit-air-final/static-1/result.json)

## M1 遗漏审计

- 自动化存档测试在临时文件写入一部分后注入 `ENOSPC`，分别覆盖写备份和写主档。原存档与备份字节保留，随后可重试。版本头损坏可走备份恢复，未知数字版本仍拒绝写入。主档路径使用保留后缀时会明确拒绝，避免与备份、损坏档或锁文件重合。[13 项离线测试日志](dist/m1-audit.FUZXFE/test-headless.log)
- M5 的独立测试副本在实际产生网格重建后由脚本发出 `SIGKILL`。应用退出码为 -9，主档 SHA-256 保持一致，另一个进程成功读回已保存状态。另一个副本以损坏版本头启动，应用从备份恢复并保留了损坏字节。[进程命令、日志与校验结果](dist/m1-audit.FUZXFE/save-process)
- 游戏输入转换为移动命令后，放置和破坏流程可从库层无窗口回放。同一固定步长输入在测试线程和后台线程产生相同玩家状态和跨区块编辑事件。生产区块生成和渲染任务的跨调度验收待执行。[回放测试](dist/m1-audit.FUZXFE/test-headless.log)
- 窗口再次请求关闭会重试保存。保存故障后，菜单提供重试和明确的「不保存并退出」选项。实机结果见下方保存故障复验。
- 使用现有缓存和空构建目录完成离线锁定构建、应用签名与 ZIP 校验。本机临时工具链需直接调用 Cargo 预构建，并仅在该进程提供 LLVM 库路径。之后用项目脚本打包同一构建目录。[工具链版本](dist/m1-audit.FUZXFE/toolchain.log) · [空目录构建](dist/m1-audit.FUZXFE/build-verified.log) · [应用打包](dist/m1-audit.FUZXFE/package-verified.log)

## M1 区块数据流式加载

- 离线锁定测试验证了三个旧种子地形的 CRC32，覆盖已加载和未加载的区块。分别使用同步路径、一个生成线程、两个生成线程回放跨区块编辑，卸载后重新加载得到相同的方块校验值和编辑清单。另有用例验证移动后丢弃不再请求的列。[15 项测试日志](dist/m1-stream.5lS9Yi/test-final.log)
- M5 真实运行记录了区块数据和网格各自的加载与回收。脚本从 M0 测试存档复制隔离世界，跨区块编辑后保存退出，再复制该产物启动一次。重启前后存档 SHA-256 相同。测试使用世界原型的现有边界和生成规则。[移动和编辑记录](dist/m1-stream.5lS9Yi/desktop/stream-1/result.json) · [重启记录](dist/m1-stream.5lS9Yi/desktop/restart-1/result.json)

## M1 地形 GPU 缓冲

- M5 已运行带持久 GPU 缓冲的 OpenGL 应用。跨区块编辑时网格替换和飞行淘汰产生缓冲释放。脚本核对上传字节与运行期间、退出时的释放字节相等。该数字来自程序记录的缓冲大小。重启后测试存档 SHA-256 一致，静态测量期间没有地形上传，并完成了实际帧截取。[运行记录](dist/m1-gpu.QOAs2z/desktop/stream-1/result.json) · [重启与静态记录](dist/m1-gpu.QOAs2z/desktop/restart-1/result.json) · [实机截图](dist/m1-gpu.QOAs2z/desktop/restart-1/frame.png)
- 旧版 30 分钟测试运行约 14 分半后收到窗口关闭请求。日志确认保存成功，长压测判为失败。新版本在测试窗口提前关闭时会写出已采集的数据和关闭原因。带地形缓冲的新版 30 分钟流式测试已在独立测试副本上启动。[旧版失败](dist/m1-audit.FUZXFE/stress/stress-1/result.json) · [旧版关闭日志](dist/m1-audit.FUZXFE/stress/stress-1/process.log) · [新版记录](dist/m1-gpu.QOAs2z/stress/run.json)

## M1 固定步长和存档提交

- 客户端每秒提交 20 次玩家和方块编辑模拟，移动每步细分三次。视角即时响应，显示位置在已完成状态之间插值。测试以 50 ms 和 10 ms 两种帧间隔提交相同输入，得到相同玩家状态和跨区块编辑顺序。M5 打包应用调用同一模拟入口走完 20 步，同一夹具重启后的 SHA-256 与退出时一致。[离线测试](dist/m1-tick-save.bMtTVC/test-final.log) · [M5 回放](dist/m1-tick-save.bMtTVC/desk-simulation/replay-1/result.json) · [重启](dist/m1-tick-save.bMtTVC/desk-simulation/restart-1/result.json)
- 在测试目录模拟文件重命名后的目录同步错误。再次提交相同快照后，旧备份的字节不变。另一个实际子进程在迁移临时文件完成同步后收到 `SIGKILL`，旧主档的 SHA-256 保持一致，重试后成功迁移至 v2。[故障测试](dist/m1-tick-save.bMtTVC/test-final.log) · [测试夹具哈希](dist/m1-tick-save.bMtTVC/fault-fixtures/sha256.txt)
- 旧压测的窗口关闭和新压测的菜单退出均触发成功保存。脚本用新版本重开两份测试存档的副本，校验了种子和编辑，原测试产物的 SHA-256 前后相同。[窗口退出重开](dist/m1-tick-save.bMtTVC/reopen-window-exit/static-1/result.json) · [菜单退出重开](dist/m1-tick-save.bMtTVC/reopen-menu-exit/static-1/result.json)

- 每个存档使用与主档和写锁同名的 `.rustcraft-pending` 临时文件。持锁的下次写入处理该存档的中断残留。测试连续三次在迁移重命名前强制终止，主档哈希一致，始终只有一份待提交文件。M5 打包程序在独立副本中读取了已提交的种子与编辑，完成保存后回收了对应临时文件，另一个存档的临时文件哈希一致。较新格式的主档和待提交文件均受保护。[故障测试](dist/m1-pending.pJNcMu/verified/test.log) · [测试夹具哈希](dist/m1-pending.pJNcMu/verified/fault-fixtures/sha256.txt) · [M5 实机](dist/m1-pending.pJNcMu/verified/desktop/result.json)

## M1 存档锁与保存故障复验

- 并行测试曾在关闭存档后遇到重新打开失败。修复让后台保存线程结束后显式释放文件锁，回归测试保留复制的文件描述符直到重新打开成功。修复后三轮离线测试均通过 19 项，迁移辅助进程由其父测试调用。[失败日志](dist/m1-verify.Cv0BFF/test-before-lock-fix.log) · [修复后测试](dist/m1-verify.Cv0BFF/test-3.log)
- M5 在两个隔离世界副本中用专用空目录触发关闭窗口保存失败。移除注入点后，F5 保存了新的玩家位置和飞行状态，菜单恢复为「保存并退出」并退出成功。另一副本选择「不保存并退出」，主档 SHA-256 与初始值一致。真实世界和备份通过测试前后校验。[重试日志](dist/m1-verify.Cv0BFF/retry/process.log) · [放弃日志](dist/m1-verify.Cv0BFF/discard/process.log) · [脚本校验](dist/m1-verify.Cv0BFF/ui-outcomes.json) · [真实存档校验](dist/m1-verify.Cv0BFF/protected-save-verification.log)

## M1 30 分钟压力测试

- 早期 M1 打包构建在 M5 完成 30 分钟持续移动、跨区块编辑和网格回收。记录 90 次自动保存和一次成功退出保存，区块列峰值 98，待处理任务峰值 8。程序累计上传的地形缓冲字节数与运行期间及退出时的累计释放量一致。源夹具 SHA-256 一致。该构建早于地形顶点精简和本轮存档锁修复。[完整运行](dist/m1-tick-save.bMtTVC/stress/stress-1/result.json) · [进程日志](dist/m1-tick-save.bMtTVC/stress/stress-1/process.log) · [校验值](dist/m1-verify.Cv0BFF/stress-evidence-check.json)

## 较新格式的备份保护

- 隔离回归复现了旧主档保存时覆盖较新格式备份的问题。存档提交现在检查当前备份，发现未知格式、超出读取大小上限或遇到 I/O 错误时，在写入主档及轮换备份前返回错误。坏校验值等可识别的数据损坏仍可由有效主档重建备份。[修复前失败](dist/m1-backup-guard.xnKF61/test-before.log) · [修复后 20 项离线回归](dist/m1-backup-guard.xnKF61/test-after.log)
- M5 的已签名应用打开 v2 测试主档，退出保存遇到 v3 测试备份时报告版本不支持，并保持窗口打开。测试脚本核对主档、备份和源夹具的 SHA-256 后结束该隔离进程。[实机前后哈希](dist/m1-backup-guard.xnKF61/newer-backup/result.json) · [退出保存日志](dist/m1-backup-guard.xnKF61/newer-backup/process.log)

- 修复包在 M5 上连续回放 30 分钟，90 次自动保存和退出保存成功。区块列峰值为 98，待处理任务峰值为 8，累计 GPU 地形缓冲的上传与释放字节一致。退出档及备份通过 CRC32 校验，隔离副本重新启动并保存后的 SHA-256 一致。真实主档、备份和源夹具的 SHA-256 均与测试前一致。[压力结果](dist/m1-backup-guard.xnKF61/continuous.GheNfF/stress/stress-1/result.json) · [重启结果](dist/m1-backup-guard.xnKF61/continuous.GheNfF/reopen/static-1/result.json) · [真实存档校验](dist/m1-backup-guard.xnKF61/continuous.GheNfF/protected-saves-check.log)

## 启动资源故障

- M5 的隔离构建分别注入了损坏的界面字体、损坏的地形贴图和无效的顶点着色器。三种故障均输出具体原因，并绘制启动提示。提示使用 Macroquad 自带字体，字体解码失败时也能显示。隔离构建在捕获渲染缓冲后自动退出。三个副本的 SHA-256 一致，且未创建存档锁。[界面字体画面](dist/m1-startup.wMk6oc/interface/startup-frame.png) · [贴图画面](dist/m1-startup.wMk6oc/atlas/startup-frame.png) · [着色器画面](dist/m1-startup.wMk6oc/terrain/startup-frame.png)
- 损坏的 Monocraft 字体和播放图标触发日志和界面回退，测试世界仍可加载和保存。正常签名包完成 20 tick 交互回放和重启，重启前后存档 SHA-256 一致，真实世界、备份和测试源档通过校验。[可选资源日志](dist/m1-startup.wMk6oc/optional/preflight/static-1/process.log) · [正常包重启](dist/m1-startup.wMk6oc/release-simulation/restart-1/result.json) · [受保护文件校验](dist/m1-startup.wMk6oc/protected-saves-check.log)

## 最新签名包原生输入

- 使用最新签名包两次打开同一隔离世界，实际执行键鼠选块、跨区块放置与破坏、行走和跳跃。跨区块放置与破坏的三条游戏事件和存档一致。菜单保存退出后重开，随后通过窗口关闭保存。重开前后方块和水平位置一致，玩家从离地约 0.08 格的位置继续落地。[命令](dist/m1-desktop-input.VNiZDC/final/command.txt) · [操作](dist/m1-desktop-input.VNiZDC/final/window-steps.txt) · [实测结果](dist/m1-desktop-input.VNiZDC/final/result.json)
- 两次窗口工具拖动均未改变存档角度。用户操作的复测记录了水平和垂直视角变化，保存后重开副本的 SHA-256 与退出时一致。本次复测同时发生玩家移动和一处隔离世界的方块破坏，原脚本保留失败结果。源夹具、真实主档和备份通过前后哈希校验。[视角复核](dist/m1-desktop-input.VNiZDC/final/mouse-check.onhh1uv9/mouse-look-review.json) · [存档校验](dist/m1-desktop-input.VNiZDC/final/mouse-check.onhh1uv9/protected-saves-recheck.log)

## 原版隔离测试世界

- Java 26.3 在独立目录创建超平坦创造测试世界。首次同进程重进时，四个方块、位置和快捷栏一致，俯仰角变化约 2.85°。完整退出后用新客户端进程重开，复验确认跨区块的两格方块、位置、朝向与快捷栏均一致。已保留两次测试的前后快照及 SHA-256。[首次重进](dist/m1-vanilla-boot.dEKOrY/first-reopen.json) · [完整重启](dist/m1-vanilla-boot.dEKOrY/full-restart.json)

## 最新签名包自动复验

- M5 上按 Cargo.lock 离线复跑 Release 测试。最新签名包的两组桌面回放和各自重开均通过。跨区块放置及两次破坏按顺序提交。两次重开副本的输入及输出 SHA-256 分别一致。真实主档和备份通过前后哈希校验。[20 项 Release 日志](dist/m01-autonomous.KUSDoT/release-clean.log) · [模拟后重开](dist/m01-autonomous.KUSDoT/simulation/restart-1/result.json) · [流式后重开](dist/m01-autonomous.KUSDoT/gpu-stream/restart-1/result.json) · [存档校验](dist/m01-autonomous.KUSDoT/protected-after.log)
- 最新签名包的窗口自动化完成菜单保存退出、重启和原生关闭。另用独立测试副本强制终止正在编辑的进程，最后一次落盘版本在新进程中可重开，前后 SHA-256 一致。损坏头部的副本从备份恢复，保留了损坏文件的原始 SHA-256。[窗口复验](dist/m01-autonomous.KUSDoT/native-repeat.wOZaZE/result.json) · [强制终止](dist/m01-autonomous.KUSDoT/save-process/forced/result.json) · [损坏头部](dist/m01-autonomous.KUSDoT/save-process/damaged-header/result.json)
- Java 26.3 的射线与碰撞补测使用内存夹具。停步位置、碰撞体积差异和窗口输入状态分别列入兼容性矩阵。两种占位情况匹配，侧向窄缝和默认层架蘑菇碰撞未通过一致性对照。[兼容性与复现记录](COMPATIBILITY.md)

## macOS 键位版和 Java 原版窗口回放

- 新签名包通过 23 项 Release 测试、三种修饰键的窗口验证和隔离世界关窗保存。窗口工具提供通用修饰键标志，左右物理键代码由 Rust 回归覆盖。真实主档、备份和源夹具 SHA-256 一致。[Release 日志](dist/m1-windows-keys/final/tests.log) · [窗口结果](dist/m1-windows-keys/final/native/result.json) · [存档校验](dist/m1-windows-keys/final/native/protected-after.log)
- 原版窗口回放使用专用测试世界副本，14 项断言及正常关闭通过。原始测试世界逐文件 SHA-256 一致。早期夹具超时引发一次客户端关闭崩溃，修正为等待初始资源加载完毕后执行，末轮正常关闭。[早期崩溃日志](dist/m1-vanilla-native-attempt-2/process.log) · [末轮日志](dist/m1-vanilla-native-attempt-5/process.log)

- 当前签名包的视角隔离复验确认，鼠标操作改变两个轴，位置、方块和种子一致。另一个新进程完成渲染并再次保存后，SHA-256 与前次退出档一致。[当前鼠标复验](dist/m1-mouse-isolated/result.json) · [主档保护](dist/m1-mouse-isolated/protected-after.log)
- 原版 Java 26.3 使用经哈希校验的隔离副本完成 42 项断言。集成服务器的区块检查覆盖完整和更新中的区块表。增加检查后首轮因区块仍有更新记录而超时，扩大传送距离后通过。返回后状态恢复，源世界和主档目录的对照清单一致。[超时日志](dist/m1-vanilla-round-trip-3/process.log) · [回放结果](dist/m1-vanilla-round-trip-4/result.json)
- 原版完整退出与重开测试连续通过两轮。每轮核对两次启动的进程 ID、退出后的文件清单、重开后的完整方块状态以及玩家朝向、位置和物品。源夹具与真实存档目录通过逐文件 SHA-256 检查。[原版自动重开](dist/m1-vanilla-restart-2/result.json)
- 增加红灌木、墙体和水流用例后，原版第一进程通过 58 项断言，重开进程通过 3 项。两端比较保留了三项一致和三项差异的结果。原版使用测试世界副本，RustCraft 对照在内存中运行，真实存档的 SHA-256 校验通过。[原版结果](dist/m1-vanilla-block-states-1/result.json) · [对照与命令](dist/m1-block-behavior-comparison/result.json) · [真实存档校验](dist/m1-block-behavior-comparison/protected-after.log)
- 新版原版回放首进程通过 74 项断言，重开进程通过 3 项。RustCraft 在内存中对照原版射线和边界编辑。两套对照记录了默认距离差异，真实存档与备份通过 SHA-256 校验。[原版回放](dist/m1-vanilla-reach-actions-1/result.json) · [对照与哈希](dist/m1-reach-action-comparison/result.json) · [真实存档校验](dist/m1-reach-action-comparison/protected-after.log)

## Minecraft Rust 版窗口复验

M5 用最新签名包分别验证菜单保存返回标题及新进程读取后关窗。隔离存档重开后 SHA-256 一致。另一个副本验证反转 Y 轴与改绑前进落盘，并记录地面起跳高度。独立鼠标复验检测到双轴变化，俯仰低于原验收阈值，保留为部分通过。过渡包的窗口测试由 SIGTERM 中止，最终包使用独立副本重新运行。测试夹具和真实世界哈希保持一致。[原生验证结果](dist/m1-ui-final/result.json) · [过渡包日志](dist/m1-rust-edition/native/process.log) · [最新测试日志](dist/m1-ui-final/tests.log)

## 最新签名包的鼠标与异常恢复复验

独立原生鼠标测试测得 yaw 0.248710 rad、pitch -0.360192 rad，达到每轴 0.02 rad 既定阈值。位置、飞行状态、种子和方块校验一致，关窗保存后新进程以相同朝向渲染，保存字节一致。上一轮俯仰约 0.0157 rad 的记录仍保留。另两个副本通过 SIGKILL 后重开与损坏头部后的备份恢复，后者保留损坏原件。真实存档与源夹具通过哈希校验。[原生鼠标及版本](dist/m1-ui-mouse-retest/result.json) · [恢复与版本](dist/m1-ui-final/acceptance-retest.json) · [主档校验](dist/m1-ui-final/save-retest/protected-after.log)

## 贴身放置修补包的退出与恢复

| 路径 | 隔离世界的实测结果 |
| --- | --- |
| 菜单保存退出 | 实际跨区块放置、破坏并重新放置玻璃，保存回标题，再退出。CRC、玻璃及后方石头均经读取校验。[结果](dist/m1-native-acceptance.2ljjKo/play/result.json) |
| 独立重启与关窗 | 新进程进入保存副本，画面恢复玻璃和石头，原生关窗完成保存。种子、编辑、位置与飞行状态一致，窗口输入前后视角变化导致 SHA-256 不同。另一个静态重开用例保存字节一致。[窗口结果](dist/m1-native-acceptance.2ljjKo/restart/result.json) · [静态重开](dist/m1-package-validation.Jp4X48/gpu/restart-1/result.json) |
| 强制终止 | 另用副本，在编辑且尚未提交时发送 SIGKILL。退出码 −9，最后落盘状态与新进程读写后的 SHA-256 一致。[命令与结果](dist/m1-package-validation.Jp4X48/save-process/forced) · [重启日志](dist/m1-package-validation.Jp4X48/save-process/forced-reopen/process.log) |
| 损坏文件 | 在专用副本修改存档头部，从备份恢复，保留损坏文件并核对损坏前后哈希。[命令与结果](dist/m1-package-validation.Jp4X48/save-process/damaged-header) |

真实主档、备份及源夹具在全部操作前后通过 SHA-256 校验。窗口工具错误中止的重启尝试以及两轮未达阈值的鼠标用例独立留档。[窗口保护校验](dist/m1-native-acceptance.2ljjKo/protected-after.log) · [故障注入保护校验](dist/m1-package-validation.Jp4X48/protected-after.log) · [结果索引](dist/m1-acceptance-audit/result-index.json)

前一界面更新包完成 30 分钟连续流式采样，无系统休眠及保存错误，重开保存与原产物 SHA-256 一致。该轮记录 89 次自动保存及一次退出保存，补充脚本的恰好 90 次自动保存判定失败已保留。修补包目前完成流式短测与静态重开。[前包采样](dist/m1-ui-latest-soak/stress/stress-1/result.json) · [失败核验](dist/m1-ui-latest-soak/result.json) · [修补包基准](BENCHMARKS.md#贴身放置修补包实测)

红灌木修补包在四个隔离窗口用例中验证了种植、支撑移除、非法放置拒绝和独立重开。支撑破坏与上方灌木移除在同一模拟 tick 中记录，保存副本重开后的文件 SHA-256 一致，真实主档和备份的哈希校验通过。[窗口用例与记录](dist/m1-shrub-support/result.json) · [保护校验](dist/m1-shrub-support/protected-after.log)

原木轴向修补包兼容已有的 v1 与 v2 存档。快照含横置原木时写 v3，其中的 X、Z 状态由新版本读取。没有横置原木时继续写 v2，旧原木按竖向解释。隔离回归覆盖 v2 转为 v3、CRC、v3 备份恢复及未知 v4 拒写。前一签名包用 v3 主文件加 v2 备份实测，报告不支持存档版本，两个文件通过哈希校验。[稳定性测试](dist/m1-poplar-axis/tests.log) · [旧包实测](dist/m1-poplar-axis/old-reader/result.json) · [主档校验](dist/m1-poplar-axis/protected-after.log)

层架蘑菇修补包仅在快照含有新的四向幼株状态时写 v4。仅含横放原木的快照用 v3，未用这两种状态时用 v2。回归验证 v4 朝向重开、旧蘑菇记录保留、未知 v5 主档及备份拒写。签名包在隔离副本上完成 v4 渲染、正常退出保存和校验。实测文件的 JSON 字节因浮点数规范化发生变化，解码后状态相等。[保存回归](dist/m1-shelf-mushroom/tests.log) · [独立进程结果](dist/m1-shelf-mushroom/render/result.json)

水面遮挡修补使用独立的 v2 视觉夹具比较新旧签名包，各次正常退出后的存档字节一致。最新包另外通过独立 v4 夹具的流式短测和静态重开。真实主档和备份 SHA-256 一致。[复验](dist/m1-water-occlusion/result.json) · [保护校验](dist/m1-water-occlusion/protected-after.log)

## 水面修补包退出与恢复复验

| 退出方式 | M5 隔离副本结果 |
| --- | --- |
| 菜单保存后退出 | 退出码 0，保存了 x=79 区块的玻璃和 x=80 区块的石头。新进程打开世界并实绘两格。[编辑及保存](dist/m1-water-native.RUzYt3/play/result.json) |
| macOS 窗口关闭 | 重启进程记录退出保存成功，退出码 0。种子、编辑、位置和飞行状态一致。窗口操作后的相机角度有变化，存档 SHA-256 随之变化。[重开和关窗](dist/m1-water-native.RUzYt3/restart/result.json) |
| 编辑时强制终止 | 退出码 −9，终止前最后落盘的文件与新进程重开后的文件 SHA-256 一致。[强制终止](dist/m1-water-native.RUzYt3/save-process/forced/result.json) |
| 损坏后备份恢复 | 在单独副本中损坏签名头，应用读取有效备份并保留损坏文件。损坏文件和恢复文件均有独立 SHA-256。[恢复](dist/m1-water-native.RUzYt3/save-process/damaged-header/result.json) |

原生输入、故障注入和 Java 客户端复验均使用隔离测试世界。真实 RustCraft 主档及备份和 Java 世界目录的校验通过。一次窗口绑定误指向重复启动进程，绑定过程标记中止并已复试。隔离双轴用例保留失败，另一次解绑攻击的复验也未测到双轴位移。[真实 Rust 存档校验](dist/m1-water-native.RUzYt3/protected-after.log) · [Java 哈希](dist/m1-water-java/result.json) · [输入复验](dist/m1-water-look-isolated.9ttDdL/drag-1/result.json)

最新签名包在 M5 连续运行 30 分钟，场景持续移动、跨区块编辑和回收网格。90 次自动保存和一次退出保存成功，退出档及备份通过 v4 CRC32 校验。独立进程读取并重存的 SHA-256 与退出档一致。夹具、真实主档和备份的前后哈希一致。[长测命令](dist/m1-water-soak.8Hrd4P/run.zsh) · [压力核验](dist/m1-water-soak.8Hrd4P/result.json) · [重开](dist/m1-water-soak.8Hrd4P/reopen/static-1/result.json)

Java 26.3 窗口验收的三次运行各用一份新隔离世界。首次找不到可绑定的应用，第二次窗口已注册但投递超时，两次都由 Java 测试驱动退出。第三次完成六个输入用例，退出码为 0。三次均通过源夹具和原版真实存档目录的前后哈希核对。[第一次](dist/m1-java-window-mouse-1/result.json) · [第二次](dist/m1-java-window-mouse-2/result.json) · [第三次](dist/m1-java-window-mouse-3/result.json)

沙子与基岩测试使用 Java 隔离存档和 Rust 内存夹具。第二轮将两端基岩放在 y=0，第一轮 Rust 夹具在 y=46 写入被拒绝并保留失败日志。两次 Java 运行均正常退出，原始夹具、原版真实世界目录及 Rust 主档和备份通过哈希复核。[原版复验](dist/m1-java-block-edges-2/result.json) · [失败与配对记录](dist/m1-java-block-edges-retest/result.json) · [Rust 主档哈希](dist/m1-java-block-edges-retest/check-protected.sha256.log)

鼠标诊断构建要求明确指定隔离存档，已正常进入游戏和关窗保存。输入过程无方块编辑，退出存档与夹具 SHA-256 相同。真实主档与备份通过哈希复核。诊断构建的首次 Cargo 元数据解析因离线缺少 Windows 专用包失败，限定 arm64 macOS 后成功离线打包。构建日志保留调试信息剥离警告。[诊断与版本](dist/m1-captured-mouse-trace/result.json) · [构建日志](dist/m1-captured-mouse-trace/build.log) · [存档保护](dist/m1-captured-mouse-trace/protected.sha256.verified.log)

当前签名包在隔离世界完成中键拾取、按 W 穿越 x=80 区块接缝和右键放置。关窗返回 0，验证只修改了 [82, 46, 79] 一格。新进程读取该副本并退出保存，两个文件的 SHA-256 一致。真实主档和备份通过哈希复核。[原生用例与重开](dist/m1-native-pick-and-cross/result.json)

中键选位对照使用两个新 Rust 隔离存档和一个新 Java 隔离世界，并引用已验证的 Rust 满栏用例。两个新 Rust 存档关窗后均与输入夹具逐字节一致。Java 夹具及两端真实存档通过前后哈希核对。[选位验收记录](dist/m1-pick-slot-pair/result.json)

最新签名包在 M5 打开带旧层架蘑菇的合成 v1 隔离副本，捕获一张实际帧后退出并写入 CRC 校验有效的 v2 存档。v1 备份与输入文件 SHA-256 一致。独立进程重开时再次捕获一张实际帧，退出存档与第一次落盘逐字节一致。源夹具、真实主档和备份均通过前后哈希检查。[实机结果与命令](dist/m1-legacy-shelf-reopen/result.json) · [保护校验](dist/m1-legacy-shelf-reopen/protected-after.log)

同房间基准的首个 Rust 测试夹具误用了 `SeaLantern`。最新签名包拒绝该存档并记录保存槽不可用，驱动超时后归档失败。测试夹具改用 `Light` 后，三次 Rust 进程均通过保存验证，落盘 SHA-256 与输入副本一致。三次 Java 运行各用独立隔离世界，同样通过原版源夹具和真实存档目录前后校验。[首次失败](dist/m1-java-rust-room-pilot/1-rust/process.log) · [正式采样](dist/m1-java-rust-room-30s/result.json)

最新签名包通过三个原木轴向的原生窗口关闭及独立重开，保存版本按 X/Y/Z 分别为 v3、v2、v3。西向蘑菇写入 v4 后，从复制并只调整机位的存档移除跨区块支撑，退出档写为 v2。四份最终存档的独立进程重开产物分别与输入档逐字节一致，测试源夹具与真实主档和备份的前后 SHA-256 核验通过。[原木验收](dist/m1-native-poplar-current/result.json) · [蘑菇验收](dist/m1-native-shelf-current/result.json)

隔离鼠标诊断向 Miniquad 输入一次双轴合成位移，关窗保存时方块、种子、坐标及飞行状态均与测试输入相同，偏航和俯仰按灵敏度改变。最新生产包重开并实绘了这份存档，再保存时 SHA-256 一致。真实主档与备份通过校验。[诊断、重开及存档保护](dist/m1-mouse-callback-control/result.json)

M2 本地签名包在 M5 上完成 30 分钟流式运行。90 次自动保存和一次退出保存成功，退出档及备份通过 v5 CRC32 核验。用同一签名二进制独立重开，存档 SHA-256 相同。真实主档和备份通过前后哈希核验。[压力实测](dist/m2-package.1ATUuj/continuity/stress-1/result.json) · [重开复核](dist/m2-continuous.Nb5DdC/continuity-verification.json) · [真实存档哈希](dist/m2-package.1ATUuj/continuity-protected-after.log)

## 背包光标保存验证

用 M5 签名窗口验证背包光标物品在 Esc、关窗和自动保存时归还，兼顾交换和目录暂存。自动保存的副本独立重开后 SHA-256 一致。 [窗口回放](dist/m2-inventory-cursor.39xQuW/verified/result.json) · [重开结果](dist/m2-inventory-cursor.39xQuW/verified/reopen.json)

## 跳跃与低顶旧位置

三组 M5 跳跃回放各在专用测试世界保存，再由独立进程读档和重存。每组的退出档与重开档均通过 CRC，SHA-256 分别一致。使用旧碰撞高度能保存但新高度会撞顶的 v5 副本单独验收，旧坐标从 y=45.22 调整到 45.19，原水平坐标、朝向、飞行状态、快捷栏、种子和方块编辑通过校验，独立重开字节一致。真实 Rust 主档和备份通过测试前后 SHA-256 校验，原版客户端也使用独立测试世界并核对了实际存档目录。 [跳跃重开](dist/m2-ground-jump.ZUhI2z/final/run/result.json) · [旧位置复验](dist/m2-ground-jump.ZUhI2z/final/legacy-pose-result.json) · [真实 Rust 存档](dist/m2-ground-jump.ZUhI2z/final/protected-after.log) · [原版存档校验](dist/m2-ground-jump.ZUhI2z/java-retry/result.json)

M5 在普通箭与压力板共存时保存 v27 副本，独立重开恢复箭和六项计时，供电和熄灯时序与 Java 26.3 一致。水流副本用 v26 保存并独立重开，最终档逐字节一致。 [压力板与存档](docs/history/M3-REPORT.md#普通箭与四种压力板) · [水流回归](docs/history/M3-REPORT.md#箱盖天空水面与物品文字)

v28 按需保存飞行雪球，校验坐标、速度、存活时间和实体数量。v29 按需保存当前生命值、气息和累计摔落距离。M5 的现场重开验证横向飞行雪球，以及启用和关闭死亡不掉落时的死亡档。真实主档与备份的 SHA-256 校验一致。 [阶段记录](docs/history/M3-REPORT.md#树叶摆动物品边缘与世界规则)

v30 按需保存新增合成物品、合成格和工具磨损。M5 独立重开两份工具测试档，重存后逐字节一致。关窗材料归还和工具耗尽也已验证。 [合成与工具耐久](docs/history/M3-REPORT.md#首批合成与工具耐久)

v31 按需保存熔炉的槽位、剩余燃烧时间和加工进度。加载验证熔炉坐标与方块对应、点燃状态与剩余时间相符且槽位合法。M5 在产出前一刻保存并独立重开，最终档与连续运行逐字节相同。出料漏斗还剩 7 刻冷却时的独立重开也通过了逐字节核验。 [漏斗与熔炉实测](docs/history/M3-REPORT.md#漏斗与熔炉自动化) · [熔炉与 v31 实测](docs/history/M3-REPORT.md#生存熔炉)

v32 按需保存按配方累计的熔炼记录、玩家经验值和可拾取经验球。M5 已验证 v31 隔离档升级，熔炉待结算记录、未拾取经验球和玩家经验都能跨独立进程重开，重复拾取与重复结算检查通过。 [v32 验收](docs/history/M3-REPORT.md#熔炉经验与-v32-存档)

v33 按需保存饥饿、饱和度、耗竭和游戏刻计时。M5 在自然恢复第 9 刻保存隔离档，由独立进程运行至第 20 刻，后续逐刻状态及最终文件与连续运行一致。三组窗口进食测试验证正常关窗落盘及备份保存。真实主档和备份通过前后 SHA-256 核验。 [重开与逐刻结果](dist/m3-food-particles.ZN4avT/hunger-regression/result.json) · [关窗存档](dist/m3-food-particles.ZN4avT/hunger-window/result.json)

v34 记录耕地湿度、作物阶段和农田时钟，同时识别生成器 1 和 2。M5 用第 6 刻新播种的隔离档独立重开，生长、收割与合成后的最终档与连续运行逐字节一致。真实主档和备份的哈希前后一致。 [v34 重开记录](dist/m3-wheat.bvdiOE/final/runtime/result.json)

踩踏复验在 v34 隔离档中保存半空位置及累计坠落距离，独立进程接续落地并生成一次作物掉落。已踩坏的档案重开并重存后逐字节一致。空中续读沿用现有的位置与距离记录，速度在恢复时重新积分。 [踩踏重开](dist/m3-farmland-trample.tV8got/final/verified/result.json)

v35 记录堆肥桶阶段及剩余等待刻数，加载核对计时时间范围、唯一坐标与同位置第 7 层方块。M5 在还剩 11 刻时退出，独立重开后产出一次骨粉。取出和催熟结束后，与连续运行最终档逐字节一致。 [堆肥重开](dist/m3-bone-meal.BpIjY6/verified/final-runtime/result.json)

v36 保存堆肥的随机投入次数，使未满堆肥桶在重开后保持后续投入序列。M5 在两只桶还剩 4 刻时退出，再由独立进程运行，后续 126 条样本和最终档与连续运行一致。 [自动堆肥与重开](dist/m3-compost-hoppers.gXAcEY/final/runtime/result.json)

v37 保存草地施肥次数，并校验高草上下两格。M5 从生成器 1 的 v35 测试副本施肥，独立重开后再次施肥，最终存档与连续运行逐字节一致。两份副本保持生成器 1。 [草地回放与重开](dist/m3-grass-meal.mIuITJ/final/runtime/result.json)

v38 保存橡树状态、生成器 3 和橡叶采集次数。M5 在第 68 次采集后退出，独立重开后得到相同的苹果和饥饿状态。生成器 2 的测试副本重开后仍使用生成器 2。 [苹果回放与重开](dist/m3-oak-apples.fvcafq/verified/runtime/result.json)

v39 用于保存进入第二阶段的橡树苗，并沿用施肥次数和农田时钟。完成生长后，没有其他第二阶段树苗的测试档按需回写 v38。M5 独立重开后的树形、物品与最终文件均和连续运行一致。拆石顶测试中的掉落坐标差异单独留档。 [树苗回放与重开](dist/m3-oak-growth.NhmHx0/runtime/result.json) · [石顶测试](dist/m3-oak-growth.NhmHx0/runtime-pilot/result.json)

v40 记录方块、容器和农作物的掉落取样序列。旧存档初次进行相应取样后升级。M5 实测保留 v39 备份，v40 石顶回放重开时圆石状态和最终文件逐字节一致。旧包明确拒读 v40，前后哈希验证主档和备份副本原样保留。 [v40 验收](docs/history/M3-REPORT.md#重开后的掉落与-v40-存档)

v41 保存玩家放置和含水的树叶变体。隔离世界在已放置含水叶时保存，独立重开后取水、回填及拆除，最终文件与连续回放逐字节一致。 [v41 回放](dist/m3-leaf-states.lMBwX5/runtime/result.json)

v42 保存暂存的叶距离、待执行更新的剩余刻及衰减随机刻。加载验证距离、坐标唯一性、队列与实际叶块。M5 在距离传播第 3 刻退出并独立重开，继续衰减后最终档逐字节一致。旧版叶块归属不明时按持久叶迁移，实际副本的备份与原始输入一致。 [v42 回放](dist/m3-leaf-decay.bZIIwM/verified/result.json)

v43 保留同一刻的树叶队列顺序。M5 在多支撑分支有五项待处理工作时保存并独立重开，后续逐刻结果与最终文件一致。v42 直线待处理副本的读取和备份验证通过。 [v43 回放](dist/m3-leaf-branches.7gPkBm/verified/result.json) · [v42 复验](dist/m3-leaf-branches.7gPkBm/v42-reopen/result.json)

M5 的窗口回访验证两块含自然叶的区块卸载和重新装载。离开后推进 2,048 刻时，六个衰减候选仍完整保存。远处重开后回访与连续运行得到逐字节一致的最终存档。 [回访与备份验证](dist/m3-leaf-revisit.8vqznW/revisit/result.json)

v44 按需保存杨树苗、橙红叶状态及杨树掉落次数。M5 从旧 v38 副本开始采集，第二阶段树苗保存在隔离 v44 主档。独立进程从该档恢复后，最终树形和物品与连续运行逐字节一致，备份亦与各进程的初始档匹配。 [v44 M5 原始记录](dist/m3-poplar.HYyEHi/all-colors/result.json)

v45 新增生成器 4、铁材料、剪刀和未结算的铁熔炼经验，继续读取旧熔炉记录。M5 第 200 刻保存后独立重开，通过熔炼、取出、合成和剪叶，最终文件逐字节一致。旧版包拒读 v45 副本，主档与备份的哈希一致。 [v45 回放](dist/m3-iron-shears.SnK3IQ/runtime/result.json) · [旧包拒读](dist/m3-iron-shears.SnK3IQ/old-reader/result.json)

v46 在普通熔炉发生小数经验舍入或玩家成功投出雪球后保存两项操作计数。旧档按零初始化，读取校验格式与计数。M5 从 v32 文件升级、独立重开并生成与连续回放逐字节一致的最终档。v45 包拒读 v46，隔离主档与备份均保留原字节。 [v46 回放](dist/m3-action-random.X7TKsU/final/replay/result.json) · [旧包拒读](dist/m3-action-random.X7TKsU/final/old-reader/result.json)

v47 保存铁镐和 0–249 的已使用耐久。M5 从 v45 隔离档合成铁镐，在使用一次后退出、独立重开，再工作两次。最终档与连续运行逐字节一致。最后一次使用会移除工具，仍保留该次采掘产物。旧版包拒读 v47 后，隔离主档和备份保持原字节。 [铁镐回放](dist/m3-backpack-single.ljZvZ8/pickaxe/result.json) · [旧包拒读](dist/m3-backpack-single.ljZvZ8/old-reader/result.json)

v49 保存红石矿、含红石矿的物品或机械状态，以及生成器 5。M5 回放分别加载生成器 4 和 5 的隔离档，验证生成器 5 独立重开后的矿石数量一致。旧包遇到 v49 后拒读，主档和备份 SHA-256 一致。 [v49 存档实测](docs/history/M3-REPORT.md#红石矿采掘与-v49-存档)

v50 存储红石矿亮态与现有随机刻时钟。M5 持久化亮态、独立重开、远处保留和回到附近后同刻熄灭通过。旧 v49 包拒读亮态副本并保留原字节。 [亮态重开](docs/history/M3-REPORT.md#红石矿点亮与-v50-存档)

v51 保存红石矿的熔炼进度与待结算经验。隔离窗口在第 1999 刻保存，独立重开完成最后一块并两次取出产物，最终存档与连续运行逐字节一致。旧 v50 测试包拒读 v51 并保留两个存档副本。 [v51 验证](docs/history/M3-REPORT.md#红石矿熔炼与-v51-存档)

红石矿亮态在连续运行和独立重开后都经历了 4,096 个远距离世界刻。两组回放均验证远端角色存活，返回附近后在同一刻熄灭。真实主档和备份的 SHA-256 与测试前一致。 [M5 窗口记录](dist/m3-random-clock.c04j3z/runtime/result.json)

v52 持久化高炉和新增的熔炼配方经验。独立重开后进度、产物及经验与连续运行一致。实机窗口关窗保存通过。旧 v51 程序拒绝读取新格式的两个测试副本，两份文件的 SHA-256 保持一致。 [存档实测](docs/history/M3-REPORT.md#高炉与-v52-存档)

高炉自动化在底部漏斗冷却还有 7 刻时保存。独立重开后，炉内进度、出料顺序、比较器信号和待领取经验与连续运行一致，最终测试档逐字节相同。真实主档和备份的 SHA-256 校验通过。 [自动化重开](docs/history/M3-REPORT.md#高炉漏斗与比较器)

潜行模式通过个人设置的原子保存路径写入。M5 隔离窗口点击模式、关窗并独立重开后，Shift 按一下保持潜行。无字段的旧配置默认按住。窗口验收的两份游戏保存通过退出和存档校验，真实主档与备份的 SHA-256 一致。 [M5 窗口记录](dist/m3-sneak-toggle.s1O5S3/runtime-final/result.json)

v53 保存独立的深层生成器、负 Y 编辑、深层矿物和熔炼进度。M5 在第 199 刻保存并重开，最终文件与连续运行逐字节相同。损坏专用世界副本的主档后，从备份恢复了相同文件，损坏原件保留在 `world.corrupt`。v52 候选拒读 v53，退出后两个测试副本的 SHA-256 一致。新候选读取和重写原有 v52 测试档时保留高度规则、位置和高炉库存。 [M5 原始结果](dist/m3-deep-world-acceptance.IE5TpU/verified/result.json)

v54 在存在横向深板岩或新回炉进度及待领取经验时写入。六面深板岩保存后独立重开字节一致。回炉第 1999 刻保存，重开后完成并结算经验，最终档与连续流程字节一致。旧 v53 候选拒读带横向方块或待结算回炉的两个测试档，主档和备份 SHA-256 均一致。 [M5 原始记录](dist/m3-deepslate.xTuze3/runtime/result.json)

天空光根据地形与编辑重算。M5 从保存后的封闭竖井副本独立重开，重复开盖、玻璃和封闭操作后，光照数值和最终存档字节一致。真实主档与备份 SHA-256 校验通过。 [重开结果](dist/m3-sky-light.0ANxGG/reopen/result.json)

红石灯与红石火把的方块光随保存的方块状态重算。M5 在灯剩一刻熄灭时保存，重开后正确移除灯光，保留火把光。最后一次保存与连续运行逐字节一致。真实主档及备份 SHA-256 一致。 [灯光与存档结果](dist/m3-lamp-light.eBL3aC/runtime/result.json)
