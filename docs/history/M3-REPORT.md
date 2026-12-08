# M3 开发记录

## 物品图标与扩展背包

快捷栏、创造目录、背包和光标物品共用同一套图标绘制。立方体按 Java 26.3 的 GUI 旋转和比例绘制，草方块与原木分别显示顶面和侧面，玻璃保留透明区域。层架蘑菇使用菌盖和菌柄的小模型，红灌木和水桶使用平面图标。M5 上从运行中的 Java 客户端和本地签名包截取了两组对照画面。此轮验证覆盖已有物品，画面逐像素一致性未验收。 [原版采样](../../dist/m3-inventory-icons.ifUTUb/java/result.json) · [快捷栏对照](../../dist/m3-inventory-icons.ifUTUb/verified/hotbar-comparison.png) · [创造目录](../../dist/m3-inventory-icons.ifUTUb/verified/catalog/frame.png)

主背包扩至 54 格，每页三行九列，右下角草方块标签进入背包。上方箭头可换页。快捷栏采用原版的九格布局。MacBook Air M5 的窗口用例以合成 AppKit 键盘事件逐一验证了数字键 1–9、跨页搬运和数字键交换。标题左下角显示 Cargo 构建版本 `Minecraft Rust 0.1.0`。 [窗口验证](../../dist/m3-inventory-icons.ifUTUb/verified/pages.json) · [版本截图](../../dist/m3-inventory-icons.ifUTUb/verified/title/version.png)

旧 v5 存档的 27 格映射到第一页。第二页有物品时写入 v6。实机使用专用的 v5 副本验证迁移、保存、独立重开和旧版程序拒绝打开 v6。重开后的字节保持一致，旧 v5 备份在首次迁移后与输入副本一致。真实主档和备份通过前后 SHA-256 核验。52 项 Release 测试通过，两个手工导出助手保持忽略。 [实机迁移](../../dist/m3-inventory-icons.ifUTUb/verified/pages.json) · [Release 日志](../../dist/m3-inventory-icons.ifUTUb/verified/tests.log) · [存档核验](../../dist/m3-inventory-icons.ifUTUb/verified/protected-after.log) · [本地签名包](../../dist/m3-inventory-icons.ifUTUb/verified/release/Minecraft-macOS.zip)

## 红石块与红石灯

MacBook Air M5 上运行 Java 26.3 的集成服务器，用冻结并单步推进的方式测量四盏灯。跨 x=79/80 区块边界直接相邻的灯立即点亮。隔石头、隔玻璃和经另一盏灯的三盏灯保持熄灭。断电后的 0–3 个游戏 tick 保持点亮，第 4 tick 熄灯。第 2 tick 恢复供电时，原定熄灯事件到期后灯仍亮。两次独立进程共通过 13 项断言。首轮的石头转发假设失败，第二轮启动器漏识别了带前缀的日志，两轮原始记录已保留。 [原版记录](../../dist/m3-redstone.Uv92hp/java-final/result.json) · [首轮日志](../../dist/m3-redstone.Uv92hp/java/process.log) · [第二轮日志](../../dist/m3-redstone.Uv92hp/java-verified-driver.log)

Rust 签名包在同坐标用游戏的射线交互放置和破坏红石块。六次独立窗口进程通过首次点亮、持续供电重开、断电熄灯、短时断电恢复、延迟期间保存及继续延迟。断电两 tick 后的 v7 文件记录还剩两 tick。重开后第一个 tick 保持亮起，第二个 tick 熄灯，最终文件与连续执行的结果逐字节一致。旧包拒绝读取 v7 副本，退出尝试无法建立写入槽，测试进程随后终止，副本 SHA-256 一致。真实 Rust 主档、备份及 Java 世界的核验通过。 [六次窗口结果](../../dist/m3-redstone.Uv92hp/rust/result.json) · [旧包日志](../../dist/m3-redstone.Uv92hp/old-reader/process.log) · [旧包核验](../../dist/m3-redstone.Uv92hp/old-reader/after.log)

创造目录可选红石块和红石灯。地图与物品贴图优先读取本机材料，随包提供独立绘制的备用贴图。截图验证了灯的两种表面显示。邻格照明、红石粉、其他信号源和复杂电路仍待实现，大电路性能与卸载后继续计时待专项测试。离线锁定构建完成，53 项 Release 测试通过，两个辅助用例忽略。 [贴图来源](../../dist/m3-redstone.Uv92hp/java-assets.json) · [点亮画面](../../dist/m3-redstone.Uv92hp/visual-powered/frame.png) · [熄灭画面](../../dist/m3-redstone.Uv92hp/visual-decay/frame.png) · [Release 日志](../../dist/m3-redstone.Uv92hp/build/tests.log) · [源码清单](../../dist/m3-redstone.Uv92hp/build/source.sha256) · [本地签名包](../../dist/m3-redstone.Uv92hp/build/release/Minecraft-macOS.zip)

## 红石粉

Java 26.3 与 M5 上的 Rust 签名包匹配 13 组电路状态和一次独立重开。18 格直线跨越区块接缝，单源强度从 15 逐格减到 0，双源在中间两格各保留 7。断路使下游归零，断电环路清空，台阶连接在上方受阻后中断，移除支撑后红石粉脱落。直线侧面的灯保持熄灭，通过下方石头转接的灯点亮，断路后第 4 tick 熄灭。Rust 回放用玩家射线破坏并补回同一格红石粉。含红石粉的 v8 副本在重开后字节相同，真实存档和备份校验通过。 [Java 原始记录](../../dist/m3-redstone-wire.xymPIY/java/result.json) · [Rust 窗口记录](../../dist/m3-redstone-wire.xymPIY/final/wire/result.json) · [真实档核验](../../dist/m3-redstone-wire.xymPIY/final/protected-after.log)

编辑只重算受影响的局部线路。信号沿连接逐格减弱，计算范围受最大强度限制。创造目录可以取用红石粉，地面线路随连接形状和强度着色。54 项 Release 测试通过，两个测试助手忽略。4225 格密集线路的 128 次开关全部通过校验，耗时见基准。孤立红石粉的点状切换、与后续组件的交互、卸载重载和 Java 同负载性能对照待验证。 [游戏截图](../../dist/m3-redstone-wire.xymPIY/final/wire/reopen/frame.png) · [Release 日志](../../dist/m3-redstone-wire.xymPIY/final/tests.log) · [基准记录](../../BENCHMARKS.md#红石粉密集电路) · [源码清单](../../dist/m3-redstone-wire.xymPIY/final/source.sha256) · [本地签名包](../../dist/m3-redstone-wire.xymPIY/final/release/Minecraft-macOS.zip)

## 拉杆与红石粉形状切换

Java 26.3 和 MacBook Air M5 上的 Rust 签名包匹配 8 组状态及 2 组重开样本。Rust 窗口通过玩家射线验证地面、墙面和天花板放置，以及空手拨动。三种安装方式分别点亮直接相邻的灯和经支撑石块供电的灯。拆掉支撑后拉杆脱落，灯在第 4 个游戏 tick 熄灭。孤立红石粉用空手从十字切为圆点，强度保持 15，侧面的灯按相同延迟熄灭。 [原版样本](../../dist/m3-lever.LWDgSy/java-cross/result.json) · [Rust 实机回放](../../dist/m3-lever.LWDgSy/verified/lever/result.json)

拉杆的安装面、朝向、开关及点状红石粉写入 v9。测试世界重开后逐字节一致。既有红石粉和灯用例在同一签名包复验通过。Java 测试夹具与真实存档通过哈希核验，真实 Rust 主档和备份通过 SHA-256 核验。54 项 Release 测试通过，两个助手忽略。玩家射线回放首轮从相邻灯内部瞄准墙面，修正夹具机位后通过。蹲下持物时与放置动作的优先级、持握画面与音效仍待完善。 [首轮机位失败](../../dist/m3-lever.LWDgSy/pilot/lever/result.json) · [红石粉回归](../../dist/m3-lever.LWDgSy/verified/wire/result.json) · [红石灯回归](../../dist/m3-lever.LWDgSy/verified/lamps/result.json) · [主档核验](../../dist/m3-lever.LWDgSy/verified/protected-after.log) · [Release 日志](../../dist/m3-lever.LWDgSy/verified/tests.log) · [窗口截图](../../dist/m3-lever.LWDgSy/verified/lever/reopen/frame.png) · [本地签名包](../../dist/m3-lever.LWDgSy/verified/release/Minecraft-macOS.zip)

## 红石中继器

MacBook Air M5 的签名包与 Java 26.3 匹配七条电路的 26 次采样。中继器四档分别延迟 2、4、6、8 个游戏 tick。反向安装阻断输入，侧面中继器可锁住当前状态，一 tick 的输入脉冲经第二档产生四 tick 输出。电路跨越 x=79/80 区块接缝。Rust 窗口用实际摆放和空手操作验证了四档循环。已通电输入旁放置的快速触发依据本机 Java 代码中的放置规则，由 Rust 游戏入口回归覆盖。 [原版记录](../../dist/m3-repeater.DewYlF/java-final/result.json) · [窗口对照](../../dist/m3-repeater.DewYlF/verified/repeater/result.json) · [游戏截图](../../dist/m3-repeater.DewYlF/verified/visual/frame.png)

v10 可记录未执行的中继器更新及其优先级。Rust 退出时保存剩余 8 tick，重开后第 8 tick 点亮。Java 独立启动在测试冻结前推进了 4 tick，因此从可观测的第 4 tick 起对齐比较。拉杆、红石粉和灯的窗口回归通过。55 项 Release 测试通过，两个助手忽略。Java 夹具、真实世界及 Rust 真实主档与备份均通过哈希核验。大电路中同 tick 更新的完整排序、卸载后继续计时与模型逐像素对照待验。 [Release 日志](../../dist/m3-repeater.DewYlF/verified/tests.log) · [主档核验](../../dist/m3-repeater.DewYlF/verified/protected-after.log) · [源码清单](../../dist/m3-repeater.DewYlF/verified/source.sha256) · [本地签名包](../../dist/m3-repeater.DewYlF/verified/release/Minecraft-macOS.zip)

## 红石火把与贴图复核

MacBook Air M5 的签名包与 Java 26.3 匹配 197 个采样点。场景覆盖地面与墙面火把、供电方向、两 tick 通断延迟、支撑移除，以及八次快速熄灭触发的 160 tick 冷却。v11 测试副本在冷却期间保存，剩余 151 tick 在独立进程运行完毕，最终存档数据与连续运行一致。 [原版状态](../../dist/m3-torch.l2Ql5g/java/result.json) · [最终签名包回放](../../dist/m3-torch.l2Ql5g/delivery/torch/result.json)

第一人称红石火把采用 Java 26.3 的手持变换，并沿原版贴图的轮廓生成厚度和侧面。红石粉、中继器和拉杆共用这条物品渲染路径。两组实机截图的手持火把红色轮廓交并比分别为 98.1% 和 98.3%。世界中的火把修正灯芯、红色外框和壁挂角度。中继器修正底座贴图取样、模型方向和基岩锁杆。红石线修正分方向使用的贴图与垂直连接高度，拉杆快捷栏图标改用原版物品模型指定的图层。 [截图对照](../../dist/m3-torch.l2Ql5g/delivery/torch-comparison.png) · [中继器截图](../../dist/m3-torch.l2Ql5g/delivery/visual/repeater/frame.png) · [原版窗口记录](../../dist/m3-torch.l2Ql5g/java-reference/result.json)

核验方块贴图图集的 34 项 PNG 来源及哈希，最终窗口均从本机 Java 26.3 资源加载。其余普通方块在本轮覆盖贴图来源，逐状态模型和逐像素光照仍待核。55 项 Release 测试通过，真实 Rust 主档和备份 SHA-256 一致。 [贴图核验](../../dist/m3-torch.l2Ql5g/delivery/texture-audit.json) · [Release 日志](../../dist/m3-torch.l2Ql5g/delivery/tests.log) · [主档核验](../../dist/m3-torch.l2Ql5g/delivery/protected-after.log) · [本地签名包](../../dist/m3-torch.l2Ql5g/delivery/release/Minecraft-macOS.zip)

缺少 Java 资源时，旧包会把整张不透明替代贴图挤出成方片。新版为点亮和熄灭火把生成带透明轮廓的替代贴图。M5 上以同一 Rust 渲染器加载 Java 26.3 贴图的截图为参照，两组手持画面的红色区域交并比从约 31.4% 提升到 99.7% 和 99.8%。加载原版贴图时，修改前后的手持检测区域逐字节一致。56 项 Release 测试通过，另有两项助手忽略。 [对比图](../../dist/m3-held-torch.095zoO/comparison.png) · [配置、采样与哈希](../../dist/m3-held-torch.095zoO/result.json) · [Release 日志](../../dist/m3-held-torch.095zoO/tests.log) · [主档核验](../../dist/m3-held-torch.095zoO/protected-after.log) · [本地签名包](../../dist/m3-held-torch.095zoO/release/Minecraft-macOS.zip)

## 红石比较器与炼药锅

Java 26.3 与 MacBook Air M5 上的 Rust 签名包匹配 27 个采样点，覆盖比较、减法、侧向压制、两 tick 更新延迟、切换模式后的即时输出，以及跨区块红石粉衰减。水炼药锅的 2 级与 3 级信号分别验证了直接读取和隔一格石头读取。比较器输出、通电状态与前两格红石粉强度均纳入比较。 [Java 原始记录](../../dist/m3-comparator.skOrVh/java-final/result.json) · [Rust 实机记录](../../dist/m3-comparator.skOrVh/pilot/comparator/result.json)

v12 副本在比较器仍输出 2、待处理更新还剩 1 tick 时退出。独立进程重开后按时输出 3，最终档与连续运行逐字节一致。55 项 Release 测试通过，两个助手忽略。红石粉、拉杆、中继器、火把和灯的实机回归通过，真实主档及备份的 SHA-256 一致。 [Release 日志](../../dist/m3-comparator.skOrVh/pilot/tests.log) · [主档核验](../../dist/m3-comparator.skOrVh/pilot/protected-after.log)

创造目录可取用比较器和炼药锅，水桶可把炼药锅加满。窗口截图记录了比较器世界模型、第一人称物品和水炼药锅。模式切换使用脚本写入世界状态完成对照，物理设备操作、箱子和漏斗的容器信号、炼药锅的其他液体交互和模型逐像素对照待验证。 [实机截图](../../dist/m3-comparator.skOrVh/pilot/visual/frame.png) · [源码清单](../../dist/m3-comparator.skOrVh/pilot/source.sha256) · [本地签名包](../../dist/m3-comparator.skOrVh/pilot/release/Minecraft-macOS.zip)

## 单箱内容与比较器信号

Java 26.3 与 M5 上的 Rust 签名包在 28 个采样时刻匹配。两条独立线路分别直接读取箱子和隔一格石头读取箱子，每条线路同时记录比较器及两格红石粉的强度。样本涵盖空箱、可堆叠石头、不可堆叠水桶、满箱、缺一件物品、拆除重放和两 tick 更新延迟。脚本在游戏进程内设置箱子槽位。 [Java 记录](../../dist/m3-chest.vhKKu2/java/result.json) · [Rust 实机记录](../../dist/m3-chest.vhKKu2/final/chest/result.json)

v13 在检查点保存两个各有 27 格物品的箱子以及两项剩余 2 tick 的更新。独立重开后两路信号按时降为 14，最终档与连续运行逐字节一致。Release 测试覆盖了带正确 CRC32 的重复箱子条目、孤立内容和超出容量的水桶栈。上一版在 v13 副本报告版本不受支持，主档和备份哈希通过核验。最终候选 57 项 Release 测试通过，原有比较器线路复验通过，真实主档及备份哈希一致。 [测试日志](../../dist/m3-chest.vhKKu2/final/tests.log) · [上一版记录](../../dist/m3-chest.vhKKu2/final/old-reader/result.json) · [主档核验](../../dist/m3-chest.vhKKu2/final/protected-after.log)

## 单箱玩家交互

创造目录可取出箱子并朝向玩家摆放。右键打开 27 格箱子，支持整栈取放、右键拆分、快捷转移和数字键交换。箱子界面从本机 Java 26.3 读取原版底图，背包区保留两页切换。世界、物品栏和手持模型共用箱子纹理。 [资源与运行记录](../../dist/m3-chest-ui.AJh1uh/final/receipt.json)

Java 26.3 与 M5 签名包均验证了朝西放置、石块挡住箱盖、拆分一栈 17 个石头，以及关闭时将光标上的一件物品并回背包。Rust 窗口由 AppKit 投递事件，最终箱子 8 个、背包 9 个，比较器输出为 1。独立重开后存档逐字节一致。已有 v13 两条信号线路继续通过。59 项 Release 测试通过，真实主档和备份的 SHA-256 一致。 [Java 记录](../../dist/m3-chest-ui.AJh1uh/java/result.json) · [M5 窗口记录](../../dist/m3-chest-ui.AJh1uh/final/window/result.json) · [信号回归](../../dist/m3-chest-ui.AJh1uh/final/chest-signal/result.json) · [Release 日志](../../dist/m3-chest-ui.AJh1uh/final/tests.log)

## 箱子掉落、拾取与保存

创造模式拆箱时，箱内物品按栈分组掉到地上。背包满时，关箱会把放不回背包的光标物品抛到地上。MacBook Air M5 的签名窗口用例通过鼠标拆箱和键盘移动，独立重开后拾取全部 64 个石头、17 个青色羊毛和 1 个水桶。满包关箱和满包重开的两个用例验证水桶仍在地面。v15 记录掉落物的位置、速度、年龄和拾取延迟。61 项 Release 测试、原有单箱信号运行回归和真实主档及备份 SHA-256 核验通过。 [M5 窗口](../../dist/m3-drops.rLsnyp/final/window/result.json) · [信号回归](../../dist/m3-drops.rLsnyp/final/chest-signal/result.json) · [Release 测试](../../dist/m3-drops.rLsnyp/final/tests.log) · [主档核验](../../dist/m3-drops.rLsnyp/final/protected-after.log)

本机 Java 26.3 创造模式破坏夹具观测到箱内物品在破坏前齐全，破坏后同一区域为零个掉落实体。正对照用原版容器掉落函数生成物品并通过原版拾取入口验证相同总量。Rust 在玩家拆箱时保留内容。自然破坏差异的原因、运动轨迹、掉落物之间的自动合并和渲染逐像素对照仍待验证。箱盖动画、双箱及漏斗传输待接入。 [原版运行记录](../../dist/m3-drops.rLsnyp/java-control/result.json) · [首轮原版差异](../../dist/m3-drops.rLsnyp/java-unfrozen/result.json)

## 双箱配对与存档

Java 26.3 的指定场景验证朝西双箱配对、54 格菜单右半箱优先、隔石比较器输出 8、任意半箱挡盖时无法打开且模拟输入为 0，以及拆开后保留另一半内容和单箱模拟输入 15。拆分后 Java 记录的是容器即时模拟输入，延迟后实际比较器输出的早期用例未通过。 [Java 记录](../../dist/m3-double-chest.OksREK/java-verified/result.json) · [早期用例](../../dist/m3-double-chest.OksREK/java-filled/result.json)

M5 签名包通过从普通玩家入口放置配对、从另一半打开并写入第 28 格、独立重开、挡盖检查及拆除含水桶的一半。隔石比较器在配对和重开后输出 8，挡盖夹具恢复待更新后输出 0，拆分后输出 15。另一半的 27 格满栈原样保留，掉落物只有拆除半箱的水桶。v16 核验成对方块的方向和位置，重开后存档逐字节一致。63 项 Release 测试和 v13 单箱信号回归通过。真实 Rust 主档及备份哈希通过核验。 [M5 窗口记录](../../dist/m3-double-chest.OksREK/final/window/result.json) · [单箱信号回归](../../dist/m3-double-chest.OksREK/final/single-chest/result.json) · [Release 日志](../../dist/m3-double-chest.OksREK/final/tests.log) · [主档核验](../../dist/m3-double-chest.OksREK/final/protected-after.log)

双箱渲染读取 Java 26.3 的左右贴图，外观逐像素对照、箱盖动画和水浸状态待验。漏斗为下一项。

## 漏斗传输与红石锁定

漏斗可以从创造目录取用，按放置面朝下或朝四个水平方向输出。五格界面使用本机 Java 26.3 底图。漏斗可从上方箱子抽取，向朝向的箱子或漏斗送出，并在没有上方容器时收取掉落物。比较器读取五格装填度。

Java 26.3 与 M5 签名程序在 36 个采样点匹配。线路从上方箱子抽取，再向东跨过 x=79/80 区块边界送入箱子。两次传输间隔 8 tick，通电期间停运，断电后下一 tick 恢复。v17 在锁定且冷却剩 5 tick 时保存，独立进程重开后逐刻匹配连续运行，最终存档逐字节一致。 [Java 原始记录](../../dist/m3-hopper.kn8Os0/java/result.json) · [Rust 逐刻记录](../../dist/m3-hopper.kn8Os0/verified/timeline/result.json)

M5 另通过窗口事件验证了玩家朝东放置、打开五格界面、放入水桶并关窗保存。该线路中锁定的漏斗仍向比较器输出 3。65 项 Release 测试通过，覆盖空漏斗链的冷却和部分收取掉落物后的数量守恒。单箱 v13 信号和存档回归通过，真实主档和备份的 SHA-256 一致。地面收取轨迹、规模测试及模型逐像素对照待验。 [窗口记录](../../dist/m3-hopper.kn8Os0/verified/window/result.json) · [Release 日志](../../dist/m3-hopper.kn8Os0/verified/tests.log) · [单箱回归](../../dist/m3-hopper.kn8Os0/verified/chest-regression/result.json) · [主档核验](../../dist/m3-hopper.kn8Os0/verified/protected-after.log)

## 石头与橡木按钮

Java 26.3 与 M5 签名包的 36 个采样时刻匹配。测试覆盖地面石头按钮、壁挂橡木按钮和顶面石头按钮及对应红石灯。石头和橡木按钮分别在第 20 和第 30 tick 释放。第 10 tick 再按不会延长脉冲。顶面失去支撑后按钮立即移除，红石灯在四 tick 后熄灭。 [原版记录](../../dist/m3-buttons.Acc5fQ/java/result.json) · [Rust 逐刻记录](../../dist/m3-buttons.Acc5fQ/verified/timeline/result.json)

M5 的普通窗口入口验证了玩家右键放置并触发壁挂按钮。相邻红石灯和隔着支撑石块的红石灯都亮起。关窗时保存了剩余 13 tick 的按钮计时。另一组在三枚按钮同时计时的 v18 副本中独立重开，随后逐 tick 匹配连续运行，最终存档逐字节一致。首次窗口夹具因捕获鼠标时视角偏移而落空，调整测试机位和灵敏度后通过。65 项 Release 测试、漏斗逐刻回归、真实主档和备份 SHA-256 核验均通过。 [窗口记录](../../dist/m3-buttons.Acc5fQ/verified/window/result.json) · [首轮窗口日志](../../dist/m3-buttons.Acc5fQ/verified/window-initial/process.log) · [漏斗回归](../../dist/m3-buttons.Acc5fQ/verified/hopper-regression/result.json) · [Release 日志](../../dist/m3-buttons.Acc5fQ/verified/tests.log)

本轮覆盖玩家按压的石头与橡木按钮。箭触发木质按钮、其他木种、模型逐像素对照和压力板待接续。

## 四种压力板与存档

Java 26.3 与 M5 签名包匹配四条线路的 29 个采样时刻。玩家触发石头压力板，掉落物触发橡木及两种测重压力板。三个掉落实体分别让轻质和重质板输出 3 和 1。第 6 tick 拆除橡木板支撑后，压力板立即消失，灯在第 10 tick 熄灭。两枚测重板在第 11 tick 释放，石头板在第 21 tick 释放。 [原版轨迹](../../dist/m3-plates.MuYhOi/java/result.json) · [Rust 轨迹](../../dist/m3-plates.MuYhOi/verified/timeline/result.json)

M5 普通窗口通过右键放置石头板，玩家触发后直接点亮相邻灯，也经石头支撑点亮另一盏灯。关窗保存了 14 tick 计时。另一组在第 8 tick 保存 v19 副本，石头板剩 13 tick，两枚测重板各剩 3 tick。独立重开后与连续运行的剩余轨迹匹配，最终档逐字节一致。66 项 Release 测试通过，两项导出助手按配置忽略。v18 按钮逐刻与重开回归通过。真实主档和备份前后 SHA-256 一致。 [窗口记录](../../dist/m3-plates.MuYhOi/verified/window/result.json) · [按钮回归](../../dist/m3-plates.MuYhOi/verified/button-regression/result.json) · [Release 日志](../../dist/m3-plates.MuYhOi/verified/tests.log) · [存档保护日志](../../dist/m3-plates.MuYhOi/verified/protected-after.log)

压力板的原版方块、物品定义和四种贴图从本机 Java 26.3 JAR 核对路径和 SHA-256。压力板音效、生物和投射物触发、不同支撑面的边界、组合电路和多实体压力测试待验证。 [原版资源清单](../../dist/m3-plates.MuYhOi/verified/pressure-plate-assets.json)

### 第一人称红石火把复验

Java 26.3 的手持火把沿原版贴图的透明轮廓生成一像素厚度的模型，摆放后使用另一套方块模型。M5 最新包与原版窗口截帧在两组固定机位的手持红色区域交并比分别为 98.41% 和 98.37%。使用内置贴图时，与同一 Rust 包读取 Java 贴图的交并比分别为 99.71% 和 99.77%。手持渲染沿用已验收的外观，新增模型前后面间距、四个侧面及墙面状态转物品的回归测试。 [画面对照](../../dist/m3-plates.MuYhOi/verified/torch-comparison.png) · [截图测量与哈希](../../dist/m3-plates.MuYhOi/verified/torch-comparison.json) · [M5 本地测试包](../../dist/m3-plates.MuYhOi/verified/release/Minecraft-macOS.zip)

## 侦测器方向与脉冲

Java 26.3 与 M5 签名包的东向和向上线路匹配 21 个采样时刻。正面变化后延迟 2 个游戏刻，从背面输出 2 个游戏刻。侧面变化、等待期间连改和高电平期间连改均未新增脉冲。拆除取消该位置等待的脉冲，随后重放保持静止。东向线路越过 x=79/80 的区块边界点亮背面灯，两条线路的侧面灯全程熄灭。 [原版采样](../../dist/m3-observer.gxNXUx/java/result.json) · [Rust 逐刻记录](../../dist/m3-observer.gxNXUx/verified/timeline/result.json)

普通窗口右键放置的侦测器朝东，关窗保存成功。v20 分别在等待开启剩 1 tick 和正在输出剩 2 tick 时保存，由两个独立进程重开。两份最终存档均与连续运行逐字节一致。66 项 Release 测试和 v19 压力板回归通过，两项导出助手按配置忽略。真实主档和备份 SHA-256 核验通过。 [窗口日志](../../dist/m3-observer.gxNXUx/verified/window/result.json) · [v19 回归](../../dist/m3-observer.gxNXUx/verified/plate-regression/result.json) · [Release 日志](../../dist/m3-observer.gxNXUx/verified/tests.log) · [主档核验](../../dist/m3-observer.gxNXUx/verified/protected-after.log)

模型按朝向分配检测面、侧面、顶面和普通或点亮的输出面，五张贴图从本机 Java 26.3 JAR 读取。六向模型的逐像素比对、长链、邻接侦测器时钟和区块卸载时序待验证。新增状态超过 256 个后，区块内的方块数组每格由 1 字节增到 2 字节。实际 RSS、帧时间与大规模侦测器更新耗时待测。 [原版资源清单](../../dist/m3-observer.gxNXUx/verified/observer-assets.json) · [M5 本地测试包](../../dist/m3-observer.gxNXUx/verified/release/Minecraft-macOS.zip)

## 普通活塞与黏性活塞

Java 26.3 与 MacBook Air M5 签名包的七条线路匹配 15 个游戏刻。线路覆盖普通活塞推玻璃、黏性活塞拉回玻璃、短脉冲下留住推出的玻璃、推动 12 格玻璃，以及拒绝移动 13 格玻璃或箱子。第七条线路的正面红石块未让活塞伸出。推动跨过了 x=79/80 的区块边界。 [Java 原始记录](../../dist/m3-piston.Al5iJo/java/result.json) · [Rust 逐刻对照](../../dist/m3-piston.Al5iJo/verified/timeline/result.json)

普通窗口右键把黏性活塞朝西放置，相邻红石块驱动它伸出，关闭窗口保存为 v21。在伸出和缩回各剩 2 tick 时分别保存，并用独立进程重开，两个最终快照均与连续运行逐字节一致。67 项 Release 测试通过，两项导出助手仍按配置忽略。侦测器 v20 回归通过，真实主档和备份的 SHA-256 核验通过。 [窗口记录](../../dist/m3-piston.Al5iJo/verified/window/result.json) · [侦测器回归](../../dist/m3-piston.Al5iJo/verified/observer-regression/result.json) · [Release 日志](../../dist/m3-piston.Al5iJo/verified/tests.log) · [存档哈希](../../dist/m3-piston.Al5iJo/verified/protected-after.log)

活塞底座、活塞头、推杆和移动中的玻璃分别绘制。实机截帧覆盖静止、伸出途中、伸出完成和缩回途中。素材来自本机 Java 26.3 JAR，日志保留了初次截图未输出及窗口验收脚本变量覆盖两处失败。压力测试、移动碰撞和玩家位移、音效、破坏掉落、黏液块和蜂蜜块粘连、准连接边界和复杂多活塞次序仍待实测或补齐。 [原版资源清单](../../dist/m3-piston.Al5iJo/verified/java-assets.json) · [M5 动作截图](../../dist/m3-piston.Al5iJo/verified/piston-motion.png) · [M5 本地测试包](../../dist/m3-piston.Al5iJo/verified/release/Minecraft-macOS.zip)

### 活塞推动玩家

M5 签名包与 Java 26.3 对照了水平推出、墙面截断、垂直上推、侧面避让和黏性回缩五个创造飞行场景。60 个逐刻位置样本的最大单轴误差为 0.00000518 格。碰撞随移动方块的形状变化，活塞每半格计算扫掠区域，推动距离受其他碰撞面约束。 [Java 记录](../../dist/m3-piston-collision.oOTnB8/java-synced-flight/result.json) · [M5 对照](../../dist/m3-piston-collision.oOTnB8/pilot/player-retry/result.json)

墙面截断场景在活塞还剩 1 tick 时保存 v21，独立重开后恢复玩家位置，继续运行的最终档与连续运行逐字节一致。67 项 Release 测试及原七条活塞线路回归通过。初次夹具缺少旧档所需的快捷栏字段，已修正并保留失败日志。掉落物和生物受推、黏液块和蜂蜜块粘连，以及多活塞同刻推动仍待验证。 [旧线路回归](../../dist/m3-piston-collision.oOTnB8/pilot/piston-regression/result.json) · [首次运行日志](../../dist/m3-piston-collision.oOTnB8/pilot/player/east/process.log)

### 黏液块与蜂蜜块联动

Java 26.3 与 M5 签名包在五条线路的 11 个游戏刻一致。黏液块与蜂蜜块都能在伸出和收回时带动侧面的玻璃，两种方块彼此分离。主轴与分支合计 12 格时整组移动，合计 13 格时活塞保持收起。侧面的箱子留在原位。先核对整组目标，再提交跨区块的变动。 [Java 逐刻记录](../../dist/m3-piston-adhesion.6CqF5q/java/result.json) · [M5 逐刻记录](../../dist/m3-piston-adhesion.6CqF5q/final/adhesion/result.json)

在伸出和缩回途中分别保存 v22，独立重开后两份最终存档均与连续运行逐字节一致。v21 直线活塞、玩家推动及其重开回归通过。68 项 Release 测试通过，两项导出助手按配置忽略。真实主档与备份的 SHA-256 核验通过。 [直线活塞回归](../../dist/m3-piston-adhesion.6CqF5q/final/piston-regression/result.json) · [玩家推动回归](../../dist/m3-piston-adhesion.6CqF5q/final/push-regression/result.json) · [Release 日志](../../dist/m3-piston-adhesion.6CqF5q/final/tests.log) · [存档哈希](../../dist/m3-piston-adhesion.6CqF5q/final/protected-after.log)

两种方块已加入创造目录，场景中的双层透明模型使用本机 Java 26.3 的四张贴图。M5 已截图检查分支移动时的渲染。外观逐像素对照、黏液弹跳、蜂蜜侧滑和移动时携带实体仍待验证或实现。 [素材来源和哈希](../../dist/m3-piston-adhesion.6CqF5q/final/java-assets.json) · [M5 运行截图](../../dist/m3-piston-adhesion.6CqF5q/final/piston-moving.png) · [M5 本地测试包](../../dist/m3-piston-adhesion.6CqF5q/final/release/Minecraft-macOS.zip)

## 发射器与投掷器

Java 26.3 与 MacBook Air M5 签名包的四条线路各对照 20 个游戏刻。两种方块在上升沿后第 4 刻执行，提前断电时仍会执行，持续供电期间只执行一次。发射器和前方无容器的投掷器抛出石头，另一台投掷器把石头跨区块送入箱子。目标箱子的 27 格全部堆满时，源槽保留 3 块石头，目标箱和地面物品数量均保持预期。 [Java 逐刻记录](../../dist/m3-ejectors.XALVBt/java-expanded/result.json) · [M5 逐刻记录](../../dist/m3-ejectors.XALVBt/verified/timeline/result.json)

普通窗口右键放置朝西的投掷器并打开九格界面。存入一桶水后，比较器输出 2，关闭窗口保存成功。逐刻验收另在四台设备均剩 2 刻时保存 v23。独立进程重开后按原时序执行，最终档与连续运行逐字节一致。69 项 Release 测试通过，含重复计时或计时位置缺少设备的拒绝测试。两项导出助手按配置忽略，漏斗回归通过，真实主档和备份通过 SHA-256 核验。 [窗口验收](../../dist/m3-ejectors.XALVBt/verified/window/result.json) · [漏斗回归](../../dist/m3-ejectors.XALVBt/verified/hopper-regression/result.json) · [Release 日志](../../dist/m3-ejectors.XALVBt/verified/tests.log) · [存档核验](../../dist/m3-ejectors.XALVBt/verified/protected-after.log)

六向模型和九格面板使用本机 Java 26.3 JAR 的资源。发射器音效、准连接边界和多设备时序仍待验证。 [素材来源与哈希](../../dist/m3-ejectors.XALVBt/verified/java-assets.json) · [M5 本地测试包](../../dist/m3-ejectors.XALVBt/verified/release/Minecraft-macOS.zip)

## 发射器放水与收水

在 MacBook Air M5 上，Java 26.3 与 Rust 包的六条线路各匹配 15 个游戏刻。发射器向空处放水，第二次通电回收水源。石头堵住出口时抛出水桶，前方无水时抛出空桶。两个空桶叠放时消耗其中一个，装满的桶进入空槽。向已有水源放水时原位维持水源并收回空桶。同样的输入放进投掷器时输出水桶物品。 [Java 逐刻记录](../../dist/m3-dispenser-buckets.eQjn5q/java/result.json) · [M5 逐刻记录](../../dist/m3-dispenser-buckets.eQjn5q/verified/timeline/result.json)

存有空桶的世界用 v24 存档。六台设备均剩 2 刻执行时存档，独立进程重开与连续运行的最终档逐字节一致。v23 的四条基础回路和重开复验通过。离线 Release 运行 69 项测试通过，两项导出助手按配置忽略。真实主档和备份通过前后 SHA-256 校验。 [v23 回归](../../dist/m3-dispenser-buckets.eQjn5q/verified/ejector-regression/result.json) · [Release 日志](../../dist/m3-dispenser-buckets.eQjn5q/verified/tests.log) · [存档核验](../../dist/m3-dispenser-buckets.eQjn5q/verified/protected-after.log)

空桶已接入创造目录、物品栈及图集。窗口逐刻用例通过游戏模拟入口执行，普通玩家手动装填和手持外观对照待测。初次编译的回放函数类型错误已修复，最终包仍有 `rust-objcopy` 找不到 `libLLVM.dylib` 的剥离调试信息警告。macOS 本地签名、ZIP 完整性和验收二进制 SHA-256 均通过。 [原版资源哈希](../../dist/m3-dispenser-buckets.eQjn5q/verified/java-assets.json) · [首次编译日志](../../dist/m3-dispenser-buckets.eQjn5q/pilot/tests.log) · [最终构建日志](../../dist/m3-dispenser-buckets.eQjn5q/verified/build.log) · [包核验](../../dist/m3-dispenser-buckets.eQjn5q/verified/package-check.log)

### 发射器满槽与流动水

新增三条线路，与先前六条线路一起逐刻对照 Java 26.3 和 Apple M5，共 9 路各 15 刻。九格各放两个空桶时，发射器在触发后第 4 刻移除前方水源。九格仍满，留下 17 个空桶，抛出 1 个水桶。用空桶对准一级流动水时，发射器抛出空桶并保留流动水。用水桶对准一级流动水时，出水格变成水源，槽中留下空桶。原有六路与上一轮原版记录一致。 [Java 实测](../../dist/m3-bucket-edges.VDKcES/java/result.json) · [M5 实测](../../dist/m3-bucket-edges.VDKcES/verified/timeline/result.json)

在设备剩余 2 刻触发和首次出水完成后分别保存 v24，含落地水桶的存档也通过独立重开。两次重开的最终档均与连续运行逐字节一致。69 项 Release 测试通过，两个导出助手按配置忽略。真实主档与备份 SHA-256 核验通过。此次扩展验收覆盖稳定的一级流水。含水方块、普通玩家装填和手持外观、投射物、音效及性能仍待实测。 [Release 日志](../../dist/m3-bucket-edges.VDKcES/verified/tests.log) · [产物核验](../../dist/m3-bucket-edges.VDKcES/verified/artifact-check.json) · [M5 本地测试包](../../dist/m3-bucket-edges.VDKcES/verified/release/Minecraft-macOS.zip)

### 发射器与含水箱子

Java 26.3 和 MacBook Air M5 在单箱和双箱两条线路上各匹配 15 个游戏刻。发射器在第 5 刻让目标箱含水并留下一个空桶。第二次触发在第 13 刻取走水源并恢复水桶。两条线路的箱子均朝北，双箱只有被对准的一半含水。单箱 64 块石头、双箱两半分别 64 和 1728 块石头均保留，箱子的模拟输出和已稳定的隔石比较器分别保持 1 和 8。首份 Java 记录的比较器直到放水才收到更新，最终夹具通过一次侧向红石更新使比较器在水桶触发前稳定。 [首份 Java 记录](../../dist/m3-waterlogged-chests.1yOZcl/java/result.json) · [最终 Java 记录](../../dist/m3-waterlogged-chests.1yOZcl/java-comparator/result.json) · [M5 逐刻记录](../../dist/m3-waterlogged-chests.1yOZcl/verified/timeline/result.json)

第 11 刻的 v25 存档保留两个含水箱格、两个剩余 2 刻的取水动作、箱内物品和比较器输出。独立重开后的最终档与连续运行逐字节一致。Rust 回归覆盖拆除干湿混合双箱的任意一半。拆除含水半箱后，原格保留水源。拆除干燥半箱后，另一半仍含水。剩余箱子的物品在两种情况下均保留。70 项 Release 测试和 v24 九路回放通过。真实主档、备份、源码与测试包的 SHA-256 核验通过。含水箱外观、周边流体交互、其他含水方块和性能待实测。构建仍有 LLVM 动态库缺失导致的调试信息剥离警告。 [v24 回归](../../dist/m3-waterlogged-chests.1yOZcl/verified/bucket-regression/result.json) · [Release 日志](../../dist/m3-waterlogged-chests.1yOZcl/verified/tests.log) · [构建日志](../../dist/m3-waterlogged-chests.1yOZcl/verified/build.log) · [产物核验](../../dist/m3-waterlogged-chests.1yOZcl/verified/artifact-check.json) · [M5 本地测试包](../../dist/m3-waterlogged-chests.1yOZcl/verified/release/Minecraft-macOS.zip)

### 含水箱周边水流与存档恢复

Java 26.3 与 MacBook Air M5 对照四条线路，各采集 27 个游戏刻。有底部支撑的含水箱在第 10 刻向侧面出水。底部留空的含水箱在第 10 刻先产生向下的水流，第 15 刻再向侧面出水。发射器在第 18 刻取水，周边水流在第 23 刻前退去。外部水源从侧面或上方向干燥箱子流动时，两条线路的箱子都保持干燥，四条线路均保留箱内的 64 块石头。首次 Java 夹具编译错误和修正后的原始采样均留档。 [首轮编译日志](../../dist/m3-chest-flow.1TbqsW/java/process.log) · [Java 逐刻记录](../../dist/m3-chest-flow.1TbqsW/java-reference/result.json)

旧存档只保存水方块。第 12 刻重开后，水流更新从读档起重新计时，使侧流晚两刻出现和消退。v26 增加水流更新队列和时间基准。修复后，独立重开的逐刻结果匹配 Java，最终存档与连续运行逐字节一致。71 项 Release 测试通过，包括 v25 迁移和拒绝重复水流更新记录。两条含水箱线路和九条水桶线路也通过回归。真实主档与备份通过前后 SHA-256 校验，本地签名和 ZIP 验证通过。性能和含水箱外观逐像素对照待测。构建仍有缺少 LLVM 动态库的调试信息剥离警告。 [旧版重开差异](../../dist/m3-chest-flow.1TbqsW/baseline/timeline/result.json) · [修复后重开](../../dist/m3-chest-flow.1TbqsW/verified/timeline/result.json) · [Release 日志](../../dist/m3-chest-flow.1TbqsW/verified/tests.log) · [产物核验](../../dist/m3-chest-flow.1TbqsW/verified/artifact-check.json) · [M5 本地测试包](../../dist/m3-chest-flow.1TbqsW/verified/release/Minecraft-macOS.zip)

### 创造模式下放置、打开含水箱与取水

Java 26.3 客户端用创造模式玩家的默认使用键验证了在水源中放置朝西的箱子、持空桶普通右键打开 27 格箱子，以及潜行右键收取箱内水源。取水后箱子变干，箱内 17 块石头保留。手中的空桶仍在，物品栏增加 1 个水桶。潜行时将水桶对准干燥箱子，原版把水倒在所点面的相邻格，箱子保持干燥。该项 Java 对照使用玩家物品交互入口。前两份原版夹具的射线被支撑方块挡住，随后两份验证了排水并保留了对倒水落点的调查记录。 [最终 Java 记录](../../dist/m3-player-chest-water.ZcrszC/java-adjacent/result.json) · [落点调查日志](../../dist/m3-player-chest-water.ZcrszC/java-final/process.log)

MacBook Air M5 使用合成 AppKit 键鼠事件运行四个独立的签名窗口，完成放置、在普通箱界面存入 17 块石头、开箱、潜行取水、关闭窗口、重开和在邻格倒水。v26 重开后箱子朝向及干燥状态、17 块石头和快捷栏均通过核验，存档中的待执行水流在运行中继续消退。首轮窗口验收要求重开期间仍在演进的水流存档逐字节相同，该判据失败。最终窗口用例使用围住水流的场景验证物品与箱子状态，水流时序和最终文件逐字节对照仍由单独回放执行并通过。 [首次窗口记录](../../dist/m3-player-chest-water.ZcrszC/final/window/result.json) · [最终窗口记录](../../dist/m3-player-chest-water.ZcrszC/final/window-contained/result.json) · [水流逐刻回归](../../dist/m3-player-chest-water.ZcrszC/final/chest-flow-regression/result.json)

71 项 Release 测试通过，含水箱和九条水桶线路通过回归，真实主档和备份的 SHA-256 通过前后核验。保留首次构建的 Rust 借用错误，最终包有缺少 LLVM 动态库的调试信息剥离警告，本地签名及 ZIP 校验通过。外观逐像素对照和性能待测。 [首次构建](../../dist/m3-player-chest-water.ZcrszC/candidate/tests.log) · [最终构建](../../dist/m3-player-chest-water.ZcrszC/final/build.log) · [Release 测试](../../dist/m3-player-chest-water.ZcrszC/final/tests.log) · [产物核验](../../dist/m3-player-chest-water.ZcrszC/final/artifact-check.json) · [M5 本地测试包](../../dist/m3-player-chest-water.ZcrszC/final/release/Minecraft-macOS.zip)

## 发射器箭矢与按钮

Java 26.3 与 MacBook Air M5 在四条线路上各对照 15 个游戏刻。短脉冲在上升沿后第 4 刻发射。水平箭下一刻扎入石墙，向下发射的箭扎入按钮下方的支撑方块。接触橡木按钮的箭让按钮输出并触发同一发射器再发射一次。石按钮保持弹起。投掷器把一支箭作为物品送入相邻箱子。首份 Java 用例从侧面掠过按钮，两类按钮均未触发。向下发射的用例验证了接触差异。两版都保留轨迹坐标，Rust 使用自己的确定性散布，逐坐标轨迹存在差异。 [Java 侧面记录](../../dist/m3-dispenser-arrows.ODFBrP/java/result.json) · [Java 四路对照](../../dist/m3-dispenser-arrows.ODFBrP/java-down/result.json) · [M5 四路对照](../../dist/m3-dispenser-arrows.ODFBrP/final/arrow/result.json)

分别在待发射和首批箭飞行与扎入并存时保存 v27。两次独立重开的最终档均与连续运行逐字节一致。新增 Rust 回归验证箭留在橡木按钮旁时经过一次 30 刻复查仍供电，背包拒收时保留箭，拾取后下一次复查断电。72 项 Release 测试、九路水桶和原有按钮回归通过。真实存档和备份 SHA-256、本地签名和 ZIP 校验通过。 [Release 测试](../../dist/m3-dispenser-arrows.ODFBrP/final/tests.log) · [水桶回归](../../dist/m3-dispenser-arrows.ODFBrP/final/bucket/result.json) · [按钮回归](../../dist/m3-dispenser-arrows.ODFBrP/final/button/result.json) · [产物校验](../../dist/m3-dispenser-arrows.ODFBrP/final/artifact-check.json)

箭物品图标和实体贴图从本机 Java 26.3 客户端读取，并记录资源 SHA-256。当前有实机截图，逐像素对照、窗口内玩家拾取、玩家与生物命中、其他投射物、声音及性能待验证或实现。Release 打包仍有一条调试信息剥离警告。 [素材记录](../../dist/m3-dispenser-arrows.ODFBrP/final/java-assets.json) · [构建日志](../../dist/m3-dispenser-arrows.ODFBrP/final/build.log) · [M5 本地测试包](../../dist/m3-dispenser-arrows.ODFBrP/final/release/Minecraft-macOS.zip)

### 发射器装填、拆墙与拾箭

Java 26.3 的隔离世界通过玩家容器界面将一支箭装进发射器中央格。箭扎入石墙后，移除支撑的第一刻保持静止，第二刻获得向下速度，第三刻开始下落。13 个采样点的水平坐标保持一致，箭在测试地面的上方 0.05 格处停下。随后由玩家拾回一支箭。首轮夹具瞄准有误，下一轮已完成交互和采样，验收脚本补登记新增的瞄准断言后通过。 [Java 实测](../../dist/m3-arrow-pickup.01ZV0G/java-reference/result.json)

在 MacBook Air M5 上，旧签名包拆墙后箭横移 0.805 格。修复版从静止释放箭，由重力使其下落。相同夹具的最终水平位移为 0，落点高度与 Java 样本一致。四个独立窗口使用合成 AppKit 输入，分别在九格界面装填、放置红石块发射、拆墙使箭落地、走近拾取。每次关窗保存，下个进程使用副本接续。最后快捷栏恢复一支箭，场景中箭实体消失。 [旧版复现](../../dist/m3-arrow-pickup.01ZV0G/verified/window-baseline/result.json) · [修复版窗口实测](../../dist/m3-arrow-pickup.01ZV0G/verified/window-final/result.json)

73 项 Release 测试通过，包括拆墙后的起落时序回归。原有四条箭矢线路及两次 v27 定时重开复验通过，真实主档和备份通过 SHA-256 核验。构建仍记录一条调试信息剥离警告，本地签名与 ZIP 校验通过。不同初始弹道、其他碰撞边界、实体命中和性能仍待专项实测。 [Release 日志](../../dist/m3-arrow-pickup.01ZV0G/verified/tests.log) · [四路回归](../../dist/m3-arrow-pickup.01ZV0G/verified/arrow-regression/result.json) · [产物核验](../../dist/m3-arrow-pickup.01ZV0G/verified/artifact-check.json) · [M5 本地测试包](../../dist/m3-arrow-pickup.01ZV0G/verified/release/Minecraft-macOS.zip)

## 普通箭与四种压力板

本机 Java 26.3 与 MacBook Air M5 各记录 12 路、每路 27 个游戏刻。普通箭低空穿过或扎入支撑时，橡木板输出 15，两种测重板各输出 1。石板与仅从高处飞过的各路输出 0。旧 Rust 包未计入箭实体，目标灯保持熄灭。修复版逐刻匹配供电与熄灯时序，第 8 刻的 v27 副本保留箭实体和 6 项压力板计时，独立重开后的最终档与连续运行逐字节相同。Java 首轮远端铁板所在区块延后 2 刻开始更新，最终夹具在采样前等待区块进入实体更新。 [Java 原始记录](../../dist/m3-arrow-plates.7Z51EA/java-reference/result.json) · [旧版失败记录](../../dist/m3-arrow-plates.7Z51EA/baseline/replay/result.json) · [签名包逐刻对照](../../dist/m3-visual-polish.ITCSuh/final/arrow-plate/result.json) · [旧压力板回归](../../dist/m3-visual-polish.ITCSuh/final/plate/result.json)

## 箱盖、天空、水面与物品文字

单箱和双箱改用 Java 26.3 木纹外侧。双箱两片贴图的接合边各自对齐，封闭模型省去箱体与箱盖的共面内侧。在固定机位的同一箱盖区域，平均亮度由 43.02 变为 117.37。天空改为按镜头角度插值，一列 220 个像素中最大相邻颜色通道差从 6 降到 1。 [同机位对照](../../dist/m3-visual-polish.ITCSuh/final-comparison.png) · [像素结果](../../dist/m3-visual-polish.ITCSuh/pixel-check.json)

单独加载 Java 26.3 静水与流水的 32 帧贴图。流水方向取自水面高度，帧切换由现有地形着色器完成。正常资源和内置替代贴图两种运行方式分别采集三帧，水面采样区发生变化，两次回放各自的快捷栏区域逐像素相同。流水生成和保存重开通过已有水与落沙回归。基准工具原先只识别到 v19，曾拒绝实测输出的 v26 档。将工具同步至 v27 后重新运行，水与落沙各自的独立重开均逐字节一致。资源包自定义动画元数据、不同透明材质叠置和性能成本待测。 [水面动图](../../dist/m3-visual-polish.ITCSuh/water-motion.gif) · [原版素材 SHA-256](../../dist/m3-visual-polish.ITCSuh/source-assets.json) · [水与落沙回归](../../dist/m3-visual-polish.ITCSuh/final/block-mechanics-pass/result.json)

背包及容器左上角标题用实色字，鼠标悬浮提示采用本机 Java 26.3 边框和自动边缘定位。快捷栏物品名保留像素字体并淡出，空槽隐藏名称。签名包实机截取创造背包和快捷栏名称。首次箱盖截图收到游戏内背包输入，保留原始记录并用无菜单的同机位截图重测。首个水面差分脚本把水面边缘纳入固定像素区，修正后改用连续帧的快捷栏区域作固定对照。 [最终截图记录](../../dist/m3-visual-polish.ITCSuh/final-frames/result.json) · [首次像素检查](../../dist/m3-visual-polish.ITCSuh/pixel-check-first.log) · [修复版测试包](../../dist/m3-visual-polish.ITCSuh/final/release/Minecraft-macOS.zip)

## 树叶摆动、物品边缘与世界规则

视频设置增加树叶摆动、物品边缘平滑和显示坐标。摆动与平滑各有关闭、均衡、高三档，默认均衡。树叶顶点按世界位置连续摆动，共用边的相邻顶点同步，区块网格沿用缓存。对立体物品图标，均衡档每轴采 2 点，高档每轴采 4 点，并按界面缩放缓存解析后的图标。像素精灵保留原有采样。坐标按所在方块取整，默认关闭，并遵循 F1 隐藏 HUD。 [M5 截图对照](../../dist/m3-gameplay-options.kvMn9t/window/comparison.png) · [树叶动图](../../dist/m3-gameplay-options.kvMn9t/window/foliage.gif) · [实机结果](../../dist/m3-gameplay-options.kvMn9t/window/result.json)

选项中的世界规则支持切换创造与生存测试，配置死亡不掉落、摔落伤害、溺水伤害和立即重生。选项随当前世界的配置文件保存。M5 隔离档验证了致死摔落、死亡画面、保留三栏物品与生成五个掉落栈两种分支。两种死亡档均通过独立重开，保留对应物品状态且未重复生成掉落。立即重生恢复满血和出生点。关闭摔落伤害后，同机位落地未死亡。溺水用例从耗尽气息开始，启用伤害时生命值由 20 降为 16，关闭时保持 20。生存测试仍缺饥饿、合成、生物伤害和完整物品消耗。首次重建缺少回放夹具的向量导入，补上后 73 项 Release 测试通过。本轮未做画质选项的性能对照。 [跌落与重开记录](../../dist/m3-gameplay-options.kvMn9t/window/result.json) · [溺水记录](../../dist/m3-gameplay-options.kvMn9t/drowning/result.json) · [首次编译日志](../../dist/m3-gameplay-options.kvMn9t/first-build-tests.log) · [产物核验](../../dist/m3-gameplay-options.kvMn9t/verified/artifact-check.json)

## 雪球与发射器

本机 Java 26.3 与 M5 在六条线路各匹配 27 个游戏刻。短脉冲后第 4 刻发射。向下撞击支撑的雪球在消失的同刻触发橡木板和两种测重板，反馈信号使上方的发射器再次发射。石板保持零输出。水平雪球接触石墙后消失，投掷器把雪球作为物品送入相邻箱子。第 5 刻存入 v28 的横向飞行雪球及三个压力板和发射器的计时由独立进程恢复，最终档与连续回放逐字节相同。普通箭与压力板复验通过。原版与 Rust 的随机散布、玩家亲手投掷、生物接触、水中弹道和声音仍待对照。 [Java 原始轨迹](../../dist/m3-snowballs.spuUcC/java/result.json) · [M5 雪球对照](../../dist/m3-gameplay-options.kvMn9t/verified/snowballs/result.json) · [普通箭回归](../../dist/m3-gameplay-options.kvMn9t/verified/arrow-plate/result.json) · [原版素材 SHA-256](../../dist/m3-gameplay-options.kvMn9t/reference-assets.json)

## 生存徒手采集与放置

Java 26.3 与 M5 在六种方块上匹配徒手按住至破坏的刻数及掉落。泥土 16 刻、草方块 19 刻、沙子 16 刻、杨木原木 62 刻、石头 152 刻、玻璃 10 刻。草方块掉泥土，石头和玻璃徒手破坏无方块掉落。Java 初次脚本未按游戏刻给服务器留出确认时间，第二次读数包含前一块的 5 刻冷却。最终夹具在旧方块为空时走完冷却，按单次连续挖掘进行对照。 [Java 逐项对照](../../dist/m3-survival-mining.7RlTfU/java-final/result.json) · [M5 结果](../../dist/m3-survival-mining.7RlTfU/right-runtime/result.json)

M5 完成松开重置、重新挖掘、拾取泥土、放置扣除和独立重开。阻挡放置与使用拉杆保留原物品。空桶取水与倒水互换，成功投出雪球扣一枚。进度条在准星右侧，经同机位画面比对确认。74 项 Release 和发射器雪球复验通过。旧版与本轮的创造挥手图像比较均报背景像素差异，动作时序和方块修改检查通过。首次 Rust 夹具遗漏建造目标的失败记录留存。 [准星右侧截图](../../dist/m3-survival-mining.7RlTfU/right-runtime/loop/progress-right.png) · [旧版创造截图验收](../../dist/m3-survival-mining.7RlTfU/creative-baseline/result.json) · [本轮创造截图验收](../../dist/m3-survival-mining.7RlTfU/final/creative/result.json) · [产物核验](../../dist/m3-survival-mining.7RlTfU/right-hud/artifact-check.json)

## 首批合成与工具耐久

本机 Java 26.3 在隔离世界验证了五个配方的产物，覆盖杨木板、木棍、工作台、木镐与石镐。Java 读取的木镐和石镐耐久分别为 59 和 131。M5 窗口通过物品栏和工作台合成相同产物。Rust 回放中，木镐和石镐分别在第 24 和第 13 刻挖掉测试石块，各掉一块圆石并消耗一点耐久。仅剩一点耐久时完成挖掘后工具消失。Java 的持镐破坏时序待对照。 [Java 配方及工具属性](../../dist/m3-crafting.OMFEVj/java/result.json) · [M5 的 13 个子场景](../../dist/m3-crafting.OMFEVj/verified/result.json) · [工作台截图](../../dist/m3-crafting.OMFEVj/verified/preview/frame.png)

两份 v30 工具档独立重开后逐字节一致。关闭窗口时，未使用的合成材料归还背包。满背包时 Shift 合成在下一份产物放不下前停止，Release 回归覆盖此边界。76 项 Release 测试通过，两个测试助手按配置忽略。压力板及含水箱回放复验通过。 [Release 日志](../../dist/m3-crafting.OMFEVj/final/tests.log) · [压力板回归](../../dist/m3-crafting.OMFEVj/final/pressure-plate/result.json) · [含水箱回归](../../dist/m3-crafting.OMFEVj/final/chest-flow/result.json)

## 右侧竖直挖掘条与背包复验

在 M5 的 1140 × 720 游戏画面和两倍界面缩放下，进度条位于准星右侧，边界为 6 × 32 像素。第 3 刻和第 7 刻的白色填充分别为 4 和 12 像素，从相同顶端往下增长。松开挖掘键后条带消失。12 项挖掘及交互回放通过，覆盖六种徒手挖掘、松开重置、拾取和放置及独立重开。 [三帧像素对照](../../dist/m3-mining-vertical.S79IYy/mining/loop/progress-vertical.png) · [M5 挖掘记录](../../dist/m3-mining-vertical.S79IYy/mining/result.json)

主背包分两页，每页三行九列，另有九格快捷栏。生存模式按 E 后用页码按钮换页。创造模式按 E 后从草方块标签进入背包，用箭头换页。四次独立进程通过窗口内合成输入验证了创造和生存的存入、关窗保存、独立重开与取回。两种模式均将泥土存到第二页最后一格，重开后取回快捷栏，第一页的玻璃始终在原格。保存与备份均通过校验，真实主档和备份的前后 SHA-256 一致。 [背包窗口与存档记录](../../dist/m3-mining-vertical.S79IYy/backpack/result.json)

离线 Release 测试通过 76 项，两个测试助手按配置忽略。测试包通过本地签名和 ZIP 完整性校验。工具链缺少 `rust-objcopy` 所需的 `libLLVM.dylib`，构建仍记录调试信息剥离警告。 [M5 本地测试包](../../dist/m3-mining-vertical.S79IYy/release/Minecraft-macOS.zip) · [测试日志](../../dist/m3-mining-vertical.S79IYy/tests.log) · [构建日志](../../dist/m3-mining-vertical.S79IYy/build.log)

## 生存熔炉

普通熔炉可用八块圆石合成。右键打开三格面板，可装入原料和燃料，再取走产物。首批支持圆石变石头、沙子变玻璃、杨木原木变木炭。朝向与点燃状态在方块上显示，面板用本机 Java 26.3 的熔炉界面和进度图。创造目录滚动后可以找到熔炉和木炭。 [素材来源和 SHA-256](../../dist/m3-furnace.v7CJMq/java-assets.json)

Java 26.3 和 M5 各采集四组熔炉在 12 个时点的状态。48 条记录的点燃状态、三格物品种类和数量一致。三种原料都在第 200 刻产出。本轮用一块木板的两组在第 301 刻熄灭，产物格塞满的熔炉保留原燃料。M5 在第 199 刻保存燃烧和加工状态，独立重开后第 200 刻继续产出，最终档与连续运行逐字节相同。 [Java 原始记录](../../dist/m3-furnace.v7CJMq/java/result.json) · [Rust 逐刻对照与重开](../../dist/m3-furnace.v7CJMq/final/timeline/result.json)

M5 窗口输入验证了生存模式朝西放置熔炉，装入一块圆石和一块木板，取出一块石头并关窗保存。真实主档与备份在测试前后的 SHA-256 相同，含水箱回归通过。首轮未来版本保护测试的夹具仍将 v31 当成未来格式，更新夹具至 v32 后，两条原有保护断言及 v31 新增校验均通过。熔炉经验、漏斗分面进出、熔炉传播光照、配方书和其余燃料及配方待验证或实现。 [窗口操作](../../dist/m3-furnace.v7CJMq/final/window/result.json) · [含水箱复验](../../dist/m3-furnace.v7CJMq/final/chest-flow/result.json) · [首轮日志](../../dist/m3-furnace.v7CJMq/final/tests-first.log) · [最终日志](../../dist/m3-furnace.v7CJMq/final/tests.log)

## 标题画面全景接缝

左、右两面纹理原先对调，导致标题背景两侧的树冠、地面和天空边界错接。修正纹理对应后，用 M5 分别启动两份签名包并捕获 1140 × 720 的标题画面。12 段相邻贴图边缘中，最严重一段的平均 RGB 通道差由 85.34 降至 5.04。截图来自各自启动阶段的相近旋转角度。此轮按标题背景的六面拼接验收。 [M5 修复前后截图](../../dist/m3-title-panorama.TSkODh/comparison.png) · [原始像素检查](../../dist/m3-title-panorama.TSkODh/result.json)

最终包通过 77 项 Release 测试、本地签名和 ZIP 完整性校验。构建仍记录调试信息剥离警告。 [macOS 本地测试包](../../dist/m3-title-panorama.TSkODh/final/release/Minecraft-macOS.zip) · [最终构建日志](../../dist/m3-title-panorama.TSkODh/final/build.log)

## 漏斗与熔炉自动化

上方漏斗连接原料格，侧面漏斗连接燃料格。空桶可从侧面进入燃料格，一次只保留一个。下方漏斗先取产物，再取燃料格中的空桶或水桶，木炭等燃料留在熔炉内。投掷器向熔炉送物时也使用目标面的槽位规则。 [传输实现](../../src/world/hopper.rs)

Java 26.3 与 M5 签名包的六种布局各采样 20 个时点。120 条记录的熔炉点燃状态、炉内三格和各容器采样槽一致。跨 x=79/80 区块的自动线路在第 200 刻由下方漏斗取到石头，下一次第 210 刻采样时石头已在箱中。上方漏斗将木板放入原料格，侧面漏斗保留无法作燃料的沙子。下方漏斗与箱子填满时，熔炉保留全部产物和待用燃料。 [Java 数据](../../dist/m3-furnace-hoppers.xJyPHz/java/result.json) · [M5 数据](../../dist/m3-furnace-hoppers.xJyPHz/final/timeline/result.json)

第 201 刻保存的 v31 副本保留了出口漏斗中的石头、剩余 7 刻冷却和熔炉的燃烧及加工状态。独立重开后，最终存档与连续运行逐字节一致。真实主档与备份的前后 SHA-256 一致。原有漏斗和投掷器线路复验通过，77 项 Release 测试通过。Java 的任意放置与区块重载顺序、投掷器直接对准熔炉的分面场景、经验和光照待专项实测或补齐。构建仍记录调试信息剥离警告。 [漏斗回归](../../dist/m3-furnace-hoppers.xJyPHz/final/hopper-regression/result.json) · [投掷器回归](../../dist/m3-furnace-hoppers.xJyPHz/final/ejector-regression/result.json) · [Release 日志](../../dist/m3-furnace-hoppers.xJyPHz/final/tests.log) · [本地测试包](../../dist/m3-furnace-hoppers.xJyPHz/final/release/Minecraft-macOS.zip)

## 熔炉经验与 v32 存档

原版 Java 26.3 的隔离世界烧制圆石。漏斗取走九块产物后，玩家经验和场景经验球均为零。手取十块产物中的五块时结算 1 点经验，取余下五块时不重复结算。另一座炉子经漏斗取走九块后，玩家取最后一块也结算 1 点。拆除一座已被漏斗取走全部十块产物的熔炉，生成 1 点经验。 [Java 七项断言](../../dist/m3-furnace-experience.HPe41I/java/result.json)

Rust 在烧成时按配方累计次数。玩家成功从产物格取出物品或熔炉被拆除时，累计记录结算为经验球。当前三种配方的每份产物平均值来自本机 Java 数据，石头和玻璃各 0.1，木炭为 0.15。生存 HUD 在九格快捷栏上方显示经验进度和等级。浮点舍入边界、经验球分拆与运动路径、拾取冷却、死亡掉落和附魔联动待专项对照。 [配方及素材 SHA-256](../../dist/m3-furnace-experience.HPe41I/delivery/reference-assets.json) · [M5 经验栏截图](../../dist/m3-furnace-experience.HPe41I/delivery/runtime-final/experience-hud.png)

M5 签名包从 v31 隔离档开始烧制，按需落盘为 v32。重开后通过窗口合成输入重复了取半组、关窗归还光标物品、再次重开取余量、领取自动化累计经验和拆炉。另用专用夹具保存一颗未拾取的经验球，独立重开后拾取，再重开仍保留 1 点经验且球不再出现。真实主档和备份在这些测试前后 SHA-256 一致。上一轮漏斗的 120 条采样复验一致，重开与连续运行最终档逐字节相同。77 项 Release 测试通过。首轮窗口夹具追加的快捷栏点击未达到预期，改用关窗归还光标物品验证。第二轮验收脚本错误地要求单件物品必须有计数字段，已按存档编码修正，两次失败记录均保留。 [M5 窗口与重开](../../dist/m3-furnace-experience.HPe41I/delivery/runtime-final/result.json) · [经验球重开](../../dist/m3-furnace-experience.HPe41I/delivery/orb-reopen/result.json) · [漏斗回归](../../dist/m3-furnace-experience.HPe41I/delivery/hopper-v32/result.json) · [首轮记录](../../dist/m3-furnace-experience.HPe41I/delivery/runtime/result.json) · [第二轮记录](../../dist/m3-furnace-experience.HPe41I/delivery/runtime-close-return/result.json) · [Release 日志](../../dist/m3-furnace-experience.HPe41I/delivery/tests.log)

## 进食、饱和度与粒子效果

在本机 Java 26.3 的隔离世界中，面包和苹果都需 32 个游戏刻。面包回复 5 点饥饿和 6 点饱和度，苹果回复 4 点饥饿和 2.4 点饱和度。饱食已满时拒绝普通进食。Rust 的生存 HUD 在原版饥饿图标上以金色描边显示隐藏饱和度，饥饿和饱和度分别显示。v33 按需保存饥饿、饱和度、耗竭和计时。 [Java 记录](../../dist/m3-food-particles.ZN4avT/java/result.json)

Java 客户端队列对面包和苹果各测得 6 次咀嚼喷发，每次 5 片，吃完时再喷出 16 片。M5 签名包实测面包和苹果的 41 刻回放，按食物纹理从第一人称画面右侧飞出。提前松手后已生成的碎屑自然消失，进食终止且保留食物。饱食已满时没有碎屑。方块破坏复验覆盖石头 64 片、挥空、实心墙遮挡、自然消退和存档独立重开。石头重开的两个结果与各自退出档字节一致。颜色、随机散布和轨迹与 Java 的逐像素对照标记为待验证。 [进食粒子记录](../../dist/m3-food-particles.ZN4avT/food/result.json) · [面包截图](../../dist/m3-food-particles.ZN4avT/food/bread-particles.png) · [苹果截图](../../dist/m3-food-particles.ZN4avT/food/apple-particles.png) · [破坏粒子复验](../../dist/m3-food-particles.ZN4avT/break/result.json)

最终包另通过三组窗口输入，验证按住右键进食、提前松手和饱食已满，三组均由窗口关闭后保存。23 组饥饿回归含 21 条 Java 耗竭、自然恢复和饥饿伤害采样、四档饱和度实绘，以及在自然恢复第 9 刻保存后独立重开。重开至第 20 刻的状态和存档与连续运行一致。 [窗口输入与关窗](../../dist/m3-food-particles.ZN4avT/hunger-window/result.json) · [逐刻对照与重开](../../dist/m3-food-particles.ZN4avT/hunger-regression/result.json) · [金色饱和度截图](../../dist/m3-food-particles.ZN4avT/hunger-regression/saturation.png)

锁定离线 Release 测试通过 77 项，两个测试助手按配置忽略。本地签名与 ZIP 校验通过。构建仍记录工具链的调试信息剥离警告。首轮脚本目录层级写错，未进入构建，修正脚本后重新执行。真实 Rust 主档与备份的前后 SHA-256 一致。破坏回放采集了短窗口帧循环数据，未做粒子开关或原版帧率的性能对照。 [Release 日志](../../dist/m3-food-particles.ZN4avT/tests.log) · [构建日志](../../dist/m3-food-particles.ZN4avT/build.log) · [首轮构建路径错误](../../dist/m3-food-particles.ZN4avT/tests-path-error.log) · [测试包](../../dist/m3-food-particles.ZN4avT/release/Minecraft-macOS.zip)

## 小麦种植、面包与 v34 存档

本机 Java 26.3 在隔离世界验证了木锄开垦与消耗一次耐久、种子单次扣除、耕地润湿和干燥、八个生长阶段、未成熟和成熟掉落以及木锄和面包配方。矮草徒手掉种子的 12.5% 概率来自原版 JAR 的掉落表。结果文件记录了 JAR、模型、贴图、配方、掉落表路径与 SHA-256。 [Java 十项实测](../../dist/m3-wheat.bvdiOE/java/result.json) · [素材清单](../../dist/m3-wheat.bvdiOE/final/runtime/result.json)

M5 最终包在三格田里完成开垦、播种、随机生长、收割与工作台合成。沿连续运行与第 6 刻保存后独立重开的两条路径，三株均在该夹具的第 56,043 个农田游戏刻全部成熟，随后共收获三份小麦及五份种子，并合成一份面包。两条路径最终 v34 文件逐字节一致。该刻数取自定种子的加速回放，原版生长用例直接触发作物随机刻。真实主档和备份在测试前后的 SHA-256 一致。 [M5 回放与重开](../../dist/m3-wheat.bvdiOE/final/runtime/result.json) · [成熟小麦截图](../../dist/m3-wheat.bvdiOE/final/runtime/full/wheat-mature.png)

新世界以生成器 2 增加矮草，已有世界按自己的生成器加载。Release 测试覆盖跨正负区块的生成一致性、矮草种子来源、耕地润湿、逐步干燥与幼苗掉落。79 项 Release 测试和进食粒子回归通过。首轮专用水槽的底部通向原地形，远处矮草被水冲落后混入掉落总数。封闭夹具底部后按原断言通过。踩踏、骨粉、完整光照和旧世界自然种子获取待补。 [Release 日志](../../dist/m3-wheat.bvdiOE/final/tests.log) · [首轮失败日志](../../dist/m3-wheat.bvdiOE/pilot.log) · [进食复验](../../dist/m3-wheat.bvdiOE/final/food-regression/result.json) · [本地 macOS 测试包](../../dist/m3-wheat.bvdiOE/final/release/Minecraft-macOS.zip)

## 耕地踩踏与落地恢复

Java 26.3 在隔离世界通过六组测试。0.5 格落地保留耕地，1.25 格落地在 128 次里踩坏 104 次，1.5 格的指定场景踩坏耕地。关闭摔落伤害及非飞行的创造玩家仍可踩坏。踩坏时泥土表面升高 1/16 格，玩家脚下位置同步抬高。幼苗掉一份种子，成熟小麦掉一份小麦及至多三份种子。首轮 Java 夹具仅调用实体移动，漏掉原版处理玩家移动包时调用的落地检查。修正后保留原断言并重测，首轮日志留档。 [Java 通过记录](../../dist/m3-farmland-trample.tV8got/java-packet-path/result.json) · [首轮失败记录](../../dist/m3-farmland-trample.tV8got/java/result.json)

M5 最终包通过半格、1.5 格、创造、成熟作物和五格开关伤害等回放。两份普通跳跃用固定种子获得踩坏与保留两种结果，最高点均高出耕地约 1.252 格。空中第 5 刻保存的副本重开后能继续踩坏、掉落一次种子。已落地的副本独立重存与退出档逐字节一致。真实主档与备份的 SHA-256 一致。79 项 Release 测试及小麦种植重开回归通过。不同支撑交界、随机分布的定量对照和其他实体踩踏仍待验证。 [M5 回放和重开](../../dist/m3-farmland-trample.tV8got/final/verified/result.json) · [小麦回归](../../dist/m3-farmland-trample.tV8got/final/wheat/result.json) · [Release 日志](../../dist/m3-farmland-trample.tV8got/final/tests.log) · [本地 macOS 测试包](../../dist/m3-farmland-trample.tV8got/final/release/Minecraft-macOS.zip)

## 堆肥桶、骨粉与 v35 存档

本机 Java 26.3 通过 12 项断言。1 根骨头合成 3 份骨粉，3 块杨木板合成 6 块台阶，7 个木台阶合成 1 个堆肥桶。第一份种子填入空桶时必定升一层，后续投入消耗一份种子并按概率升层。第 7 层填满后等待 20 个游戏刻，取出一份骨粉并清空。骨粉对幼苗的增量为 2–5 个生长阶段，上限为成熟。 [Java 客户端原始记录](../../dist/m3-bone-meal.BpIjY6/java/result.json)

M5 签名包回放由两次杨木台阶合成开始，合成及放置堆肥桶，随机投入种子，在第 19 刻观察到第 7 层保持，第 20 刻才可取出一份骨粉。由骨头合成的骨粉将小麦推进 0 → 2 → 4 → 7，随后两次继续尝试，手里均保留 3 份。第 9 刻保存仍有 11 刻待处理的 v35 副本，独立重开后与连续运行的最终档逐字节一致。真实主档与备份前后 SHA-256 一致。 [M5 实测与 24 项原版文件哈希](../../dist/m3-bone-meal.BpIjY6/verified/final-runtime/result.json) · [堆肥完成截图](../../dist/m3-bone-meal.BpIjY6/verified/final-runtime/full/compost-ready.png)

首轮夹具拿可放置的石头测试拒收，石头按常规放置逻辑挡住桶，回放超时。修正为木棍后保持不消耗及不填层两项要求，并限制脚本的投入循环。79 项 Release 测试和小麦回归通过。比较器输出已接入，红石时序和漏斗自动化仍待对照。自然骨头来源、其他骨粉目标和催熟粒子待实现。 [首轮失败](../../dist/m3-bone-meal.BpIjY6/final/runtime.log) · [Release 日志](../../dist/m3-bone-meal.BpIjY6/verified/tests.log) · [小麦回归](../../dist/m3-bone-meal.BpIjY6/verified/wheat-regression/result.json) · [本地测试包](../../dist/m3-bone-meal.BpIjY6/verified/release/Minecraft-macOS.zip)

## 自动堆肥与比较器

Java 26.3 和 M5 在五种布局、21 个时点的 105 条记录一致。顶部漏斗可投放小麦种子，侧面漏斗保留原物品，顶部漏斗保留无法堆肥的石头。下方漏斗有空间时在第 20 刻直接取出骨粉，随后把它送入跨区块的箱子。下方漏斗满载时堆肥桶保留产物并使比较器读到 8，腾出一格后才抽取。红石锁定期间保留成品，解除锁定后开始转移。对照包含比较器读数 0、1、7、8 及对应的更新延迟。 [Java 记录](../../dist/m3-compost-hoppers.gXAcEY/java-verified/result.json) · [M5 记录](../../dist/m3-compost-hoppers.gXAcEY/final/runtime/result.json)

第 16 刻保存两只还剩 4 刻的堆肥桶、漏斗状态和随机投入次数。第六条 Rust 线路继续投入多份种子。重开后六条线路的 126 条样本与连续运行一致，最终 v36 存档逐字节一致。真实主档与备份的哈希一致。手工堆肥、对成熟小麦再次使用骨粉、熔炉漏斗 120 条采样和 79 项 Release 测试通过。原版首轮采样的日志解析遗漏服务端前缀，旧熔炉脚本仍要求 v31，分别改用修正的解析和已有 v32 验收脚本。投掷器联动、比较器中间读数的原版时序和高负载规模待覆盖。 [首轮日志解析失败](../../dist/m3-compost-hoppers.gXAcEY/java/result.json) · [旧 v31 脚本记录](../../dist/m3-compost-hoppers.gXAcEY/final/furnace-regression.log) · [手工复验](../../dist/m3-compost-hoppers.gXAcEY/final/manual-regression/result.json) · [熔炉回归](../../dist/m3-compost-hoppers.gXAcEY/final/furnace-v32-regression/result.json) · [Release 日志](../../dist/m3-compost-hoppers.gXAcEY/final/tests.log)

## 骨粉扩散、草种与生长粒子

Java 26.3 实测草方块上方被玻璃占据时骨粉保留，无遮挡时消耗一份骨粉并生成矮草、高草与花。直接向矮草使用骨粉可得到上下两格的高草。运行中的 Java 客户端在该草方块粒子事件后新增 45 个粒子。 [Java 对照](../../dist/m3-grass-meal.mIuITJ/java/result.json)

M5 在生成器 1 的隔离副本用骨粉生成矮草、高草、虞美人、蒲公英和茜草花，破坏生成的草后得到一份小麦种子。旧生成器玩家需要已有的骨粉或可投入堆肥桶的材料。本轮采用三种花的通用组合，原版各生物群系的花种权重仍待对照。截图记录草方块 45 个、小麦 15 个绿色生长粒子的两组回放，粒子在后续采样归零。 [六组回放与原版素材哈希](../../dist/m3-grass-meal.mIuITJ/final/runtime/result.json) · [草地方块截图](../../dist/m3-grass-meal.mIuITJ/final/runtime/full/growth-particles.png) · [小麦截图](../../dist/m3-grass-meal.mIuITJ/final/runtime/wheat/growth-particles.png)

第一次施肥后保存 v37 副本，独立重开再施肥，最终档与连续两次施肥逐字节一致。v37 记录草地施肥次数并校验高草的上下半部。79 项 Release、进食粒子和自动堆肥回归通过，真实主档和备份哈希前后一致。 [进食回归](../../dist/m3-grass-meal.mIuITJ/final/food-regression/result.json) · [自动堆肥回归](../../dist/m3-grass-meal.mIuITJ/final/compost-regression/result.json) · [本地测试包](../../dist/m3-grass-meal.mIuITJ/final/release/Minecraft-macOS.zip)

## 橡树与苹果

本机 Java 26.3 运行中的客户端通过四项断言，覆盖橡树树叶徒手掉落、剪刀采集、黄色杨树叶不掉苹果以及一块橡木原木合成四块橡木木板。每种叶子各抽样 4096 次，橡树样本得到 25 个苹果、189 株树苗和 149 根木棍。剪刀仅有 Java 证据。 [原版原始记录](../../dist/m3-oak-apples.fvcafq/java/result.json)

M5 签名包验证生成器 3 在新世界生成橡树，并在生成器 2 的测试副本中徒手破坏叶子、拾取并吃掉苹果。第 68 次采集后保存 v38，重开与连续回放都在第 136 次采集取得苹果，食用后饱食度从 12 恢复到 16，饱和度达到 2.4。最终存档逐字节一致，真实主档和备份前后哈希一致。首轮回放因地形日志格式解析失败，最终四组回放通过。80 项 Release 测试通过，两个助手按配置忽略。 [首轮失败](../../dist/m3-oak-apples.fvcafq/final/runtime.log) · [M5 回放与素材哈希](../../dist/m3-oak-apples.fvcafq/verified/runtime/result.json) · [橡树截图](../../dist/m3-oak-apples.fvcafq/verified/runtime/terrain/oak.png) · [测试日志](../../dist/m3-oak-apples.fvcafq/verified/tests.log)

## 橡树苗与 v39 存档

Java 26.3 在隔离世界通过五项检查，覆盖放置后的初始阶段、受阻时消耗骨粉且保留树苗、移除顶盖后长成橡树，以及两次成功随机刻分别推进阶段和长成橡树。本轮从本机 JAR 提取的行为参考和两份资源文件均记录了路径和 SHA-256。 [Java 对照](../../dist/m3-oak-growth.NhmHx0/java/result.json) · [参考文件清单](../../dist/m3-oak-growth.NhmHx0/runtime/result.json)

M5 通过四组签名包回放。玩家放置树苗，隔着顶盖施肥 32 次后仍保留第二阶段树苗。拆除顶盖再用三份骨粉长成橡树，树冠横跨区块边界。独立进程读取第 33 个农田游戏刻的 v39 存档后，最终文件与连续回放逐字节一致。自然生长回放在加速推进至第 9346 个农田游戏刻时长成橡树，骨粉余量保持 64。两项刻数只描述本轮固定种子的夹具。真实主档和备份在测试前后的 SHA-256 一致。 [M5 回放](../../dist/m3-oak-growth.NhmHx0/runtime/result.json) · [进阶树苗](../../dist/m3-oak-growth.NhmHx0/runtime/checkpoint/oak-growth.png) · [跨区块橡树与粒子](../../dist/m3-oak-growth.NhmHx0/runtime/full/oak-growth.png)

首轮拆石顶后，两条路径的树形、消耗和计时一致，圆石的掉落坐标存在差异。掉落位置当前使用未持久化的通用游戏刻取样。复验改用生存模式下破坏后无掉落的玻璃顶，仍要求顶盖完整时树苗保留，最终两份存档逐字节一致。80 项锁定离线 Release 测试通过，两个助手按配置忽略。草地施肥六组与苹果四组 M5 回归通过。树形采用普通小橡树，原版大橡树、蜂巢、树叶衰减及完整亮度传播待实现或对照。 [石顶失败记录](../../dist/m3-oak-growth.NhmHx0/runtime-pilot/result.json) · [草地回归](../../dist/m3-oak-growth.NhmHx0/grass-regression/result.json) · [苹果回归](../../dist/m3-oak-growth.NhmHx0/apple-regression/result.json) · [测试日志](../../dist/m3-oak-growth.NhmHx0/candidate/tests.log) · [源码哈希](../../dist/m3-oak-growth.NhmHx0/candidate/source.sha256) · [本地测试包](../../dist/m3-oak-growth.NhmHx0/candidate/release/Minecraft-macOS.zip)

## 重开后的掉落与 v40 存档

方块和容器掉落的位置、速度与拆分，以及矮草、高草和成熟小麦的掉落抽样，改用存档中的掉落序列。现有存档从序列开头开始取样，已保存的物品实体继续按原位置和速度恢复。首次产生掉落抽样后才使用 v40。 [保存与恢复实现](../../src/save.rs) · [掉落实装](../../src/world/drops.rs)

M5 重跑原先失败的石顶场景。连续与独立重开两条路径各掉落一块圆石，坐标、速度、年龄与拾取延时一致，最终 v40 存档逐字节一致。旧签名包拒绝读取 v40 主档副本，副本主档、v39 备份及真实世界文件哈希前后一致。81 项锁定离线 Release 测试通过。新增成熟小麦测试验证已有掉落和继续收割、旧备份原样保留及非法计数拒读。 [M5 石顶回放](../../dist/m3-loot-sequence.hV9lhG/stone-roof/result.json) · [旧包拒读](../../dist/m3-loot-sequence.hV9lhG/old-reader/result.json) · [Release 日志](../../dist/m3-loot-sequence.hV9lhG/final/tests.log)

M5 通过苹果四组、小麦三组、耕地踩踏十一组和草地九组回归。草地首轮单一夹具的 12 次收割未产生种子，扩大到固定的四个世界种子后，51 次破坏共得到两份种子。该结果用于验证获取路径。掉落概率的定量对照、玩家雪球随机散布和熔炉经验随机舍入的重开一致性仍待验证。本轮未单独测量运行开销。 [草地首轮记录](../../dist/m3-loot-sequence.hV9lhG/grass-regression/result.json) · [四种子结果](../../dist/m3-loot-sequence.hV9lhG/grass-multi-seed/result.json) · [苹果回归](../../dist/m3-loot-sequence.hV9lhG/apple-regression/result.json) · [小麦回归](../../dist/m3-loot-sequence.hV9lhG/wheat-regression/result.json) · [踩踏回归](../../dist/m3-loot-sequence.hV9lhG/trample-regression/result.json) · [源码哈希](../../dist/m3-loot-sequence.hV9lhG/final/source.sha256) · [本地测试包](../../dist/m3-loot-sequence.hV9lhG/final/release/Minecraft-macOS.zip)

## 树叶持久、含水与 v41 存档

Java 26.3 在隔离世界通过六项检查。放置的橡树叶持久属性为真，放在水源中同时获得含水属性。跨区块的六格自然叶链在砍去原木后，第一格距离依次经过 1、3、5、7，全链在第六个游戏刻达到距离 7。直接触发随机刻后，自然叶消失，手动放置的叶子保留。拆掉含水叶会留下水源。 [Java 原始记录](../../dist/m3-leaf-states.lMBwX5/java/process.log)

M5 三组回放通过放置橡树叶、在水源中放置杨树叶、取水、回填和拆叶留水。含水存档由独立进程恢复，最终 v41 文件与连续运行逐字节一致。真实主档和备份的 SHA-256 前后一致。两种变体沿用各自的材质和物品图标入口。自然叶的逐刻距离、衰减和既有存档的叶子归属迁移待接入。81 项锁定离线 Release、含水箱与苹果回归通过。本轮未单独测量网格成本。 [M5 回放与本机资源哈希](../../dist/m3-leaf-states.lMBwX5/runtime/result.json) · [含水箱回归](../../dist/m3-leaf-states.lMBwX5/chest-flow-regression/result.json) · [苹果回归](../../dist/m3-leaf-states.lMBwX5/apple-regression/result.json) · [Release 日志](../../dist/m3-leaf-states.lMBwX5/final/tests.log) · [本地测试包](../../dist/m3-leaf-states.lMBwX5/final/release/Minecraft-macOS.zip)

## 自然树叶衰减与 v42 存档

M5 的六格橡树叶链跨越 x=79/80 区块边界。移除原木后的 0–7 刻与 Java 26.3 的 48 个距离值全部一致，第 6 刻六格均达到距离 7。后续随机刻使自然树叶脱落，手动放置的独立叶块保留。第 3 刻保存的 v42 夹具从独立进程重开，匹配剩余逐刻记录及连续运行的最终文件。 [Java 日志](../../dist/m3-leaf-states.lMBwX5/java/process.log) · [M5 逐刻对照](../../dist/m3-leaf-decay.bZIIwM/verified/result.json)

旧存档显式记录的基础叶块无法区分原先是玩家建造还是骨粉生成。迁移将这些叶块标为持久。隔离 v41 夹具验证七块旧叶保留，备份与输入逐字节一致，真实主档和备份前后哈希一致。实现以方块编辑触发局部传播，并对已识别的无支撑叶所在区块段做随机采样。旧世界原先失去支撑且本轮未受编辑影响的地形叶、复杂分支的同刻更新次序、杨树掉落表和规模开销待专项验收。 [旧档回放](../../dist/m3-leaf-decay.bZIIwM/verified/legacy/process.log) · [实现](../../src/world/leaves.rs)

81 项锁定离线 Release 测试通过，两个助手按配置忽略。含水树叶三组、橡树苗四组和苹果四组通过。最初运行命令早于打包完成，未启动游戏，错误日志已保留。 [启动时机记录](../../dist/m3-leaf-decay.bZIIwM/runtime.log) · [含水叶](../../dist/m3-leaf-decay.bZIIwM/leaf-state-regression/result.json) · [橡树苗](../../dist/m3-leaf-decay.bZIIwM/oak-regression/result.json) · [苹果](../../dist/m3-leaf-decay.bZIIwM/apple-regression/result.json) · [Release 日志](../../dist/m3-leaf-decay.bZIIwM/final/tests.log) · [本地测试包](../../dist/m3-leaf-decay.bZIIwM/final/release/Minecraft-macOS.zip)

## 多支撑树叶与 v43 队列

在 Java 26.3 和 M5 上比较同一组三维分支。它横跨 x=79/80，含一片持久树叶。按游戏刻移除两根原木、补回第一根并添加上方原木。旧实现的坐标排序导致第 6 至第 9 刻的部分距离提前变化。修复后按执行时刻和入队顺序更新，同一坐标去重，每次最多执行 512 项。本次复验对齐全部 104 个距离值。 [Java 实测](../../dist/m3-leaf-branches.7gPkBm/java/process.log) · [旧实现的差异](../../dist/m3-leaf-branches.7gPkBm/baseline-run/result.json) · [M5 对照](../../dist/m3-leaf-branches.7gPkBm/verified/result.json)

第 5 刻用 v43 保存五项待处理更新。独立进程重开后的逐刻记录与最终存档均匹配连续执行。已有 v42 的直线待处理档也能独立恢复，并原样保留备份。真实主档和备份哈希前后一致。81 项离线 Release、直线叶链和含水叶回归通过。远区块重新进入、大规模林地成本和其他更新拓扑仍待验证。 [v42 共存验证](../../dist/m3-leaf-branches.7gPkBm/v42-reopen/result.json) · [直线回归](../../dist/m3-leaf-branches.7gPkBm/line-regression/result.json) · [含水回归](../../dist/m3-leaf-branches.7gPkBm/water-regression/result.json) · [Release 日志](../../dist/m3-leaf-branches.7gPkBm/final/tests.log) · [本地测试包](../../dist/m3-leaf-branches.7gPkBm/final/release/Minecraft-macOS.zip)

## 树叶区块回访与远处候选开销

MacBook Air M5 的三次窗口回放使用正常区块加载流程。相机离开时测试叶链所在的两个区块均被卸载，六片失去支撑的叶子在远处推进 2,048 个游戏刻后仍在。返回并确认两个区块重新驻留后，定种子的链在第 5,903 个活跃刻完成衰减，手动放置的叶子保留。远处保存 v43 后由独立进程返回，最终文件与连续回放逐字节一致。隔离档备份与输入一致，真实主档和备份的 SHA-256 前后一致。 [窗口回放](../../dist/m3-leaf-revisit.8vqznW/revisit/result.json)

旧实现即使没有待处理的距离更新，也反复清理距离缓存并扫描远处衰减区块。新版只在距离缓存有待清理的变更时清理，随机采样按玩家附近的区块段查询。M5 的 8,192 个远处候选测试中，该子系统的每刻耗时从约 142.14 µs 降至 0.47 µs。这组基准只测 Rust 树叶更新函数的 CPU 耗时。81 项离线 Release 与直线、多支撑、含水回归通过。密集活动林冠、内存及原版远区块时序仍待专项比较。 [统计与原始数据](../../BENCHMARKS.md#远处树叶衰减候选) · [多支撑回归](../../dist/m3-leaf-revisit.8vqznW/branch-regression/result.json) · [直线回归](../../dist/m3-leaf-revisit.8vqznW/line-regression/result.json) · [含水回归](../../dist/m3-leaf-revisit.8vqznW/water-regression/result.json) · [Release 日志](../../dist/m3-leaf-revisit.8vqznW/final/tests.log) · [本地测试包](../../dist/m3-leaf-revisit.8vqznW/final/release/Minecraft-macOS.zip)

## 杨树采集、三色树冠与 v44 存档

Java 26.3 的黄色杨树叶徒手掉落抽样执行 4,096 次，共得到 191 株杨树苗及 113 根木棍。实测覆盖剪刀采叶、一根原木合成四块木板、顶盖阻挡时消耗骨粉并保留第二阶段，以及去掉顶盖后长成树。另有 24 次独立生长的配置抽样，观察到黄色 6 棵、橙色 5 棵和红色 13 棵。该抽样只确认三种颜色能出现。 [Java 对照](../../dist/m3-poplar.HYyEHi/java-colors/result.json)

Rust 既有世界可以从杨树叶获取树苗和木棍，徒手破坏及自然衰减共用掉落逻辑。M5 的五组窗口覆盖从无树苗开始采叶、拾取与种植、用骨粉推进、受阻、重开、自然生长及三色树冠。红色夹具在第 7 次采叶得到树苗，顶盖存在时消耗 32 份骨粉，去掉顶盖后再用 4 份生长。v44 中途档从独立进程恢复，与连续回放的最终文件逐字节一致。真实主档和备份前后哈希一致。 [M5 回放与 12 项参考文件哈希](../../dist/m3-poplar.HYyEHi/all-colors/result.json) · [红色实绘](../../dist/m3-poplar.HYyEHi/verified/full/frame.png)

本轮生长采用独立的锥形树冠，三种颜色共用当前的叶距离、含水、持久和掉落规则。Java 的树枝、树冠空隙、层架蘑菇、颜色概率、剪刀及附魔仍待实现或配对。81 项锁定离线 Release、含水叶、苹果及橡树苗回归通过。旧版拒读 v44，隔离副本与真实存档哈希前后一致。橡树苗首轮回归脚本仍要求 v42，按已有 v43 的队列持久化格式校正断言后通过。本轮没有采集性能对照。 [含水叶回归](../../dist/m3-poplar.HYyEHi/water-regression/result.json) · [苹果回归](../../dist/m3-poplar.HYyEHi/apple-regression/result.json) · [橡树苗首轮](../../dist/m3-poplar.HYyEHi/oak-growth-regression/result.json) · [橡树苗复验](../../dist/m3-poplar.HYyEHi/oak-growth-verified/result.json) · [旧版拒读](../../dist/m3-poplar.HYyEHi/old-reader/result.json) · [Release 日志](../../dist/m3-poplar.HYyEHi/final/tests.log) · [本地测试包](../../dist/m3-poplar.HYyEHi/final/release/Minecraft-macOS.zip)

## 采铁、剪刀与 v45 存档

本机 Java 26.3 通过 12 项。木镐破坏铁矿石无掉落，石镐获得一份粗铁。熔炉第 199、200、399、400 刻的铁锭数量分别为 0、1、1、2。两种对角摆法都能用两枚铁锭合成剪刀。剪刀最大耐久 238，剪下橡树及三色杨树叶均获得一片对应叶块并消耗一点耐久。Java 首轮剪叶的掉落断言失败，复验在更换熔炉并准备叶子后清理附近掉落，原断言通过。 [原版结果](../../dist/m3-iron-shears.SnK3IQ/java-final/result.json) · [首轮结果](../../dist/m3-iron-shears.SnK3IQ/java/result.json)

M5 签名包的五组隔离回放验证木镐与石镐的挖掘时长和产物、熔炉装填与取出、两铁锭合成剪刀、四种叶块掉落、含水叶拆除后保留水源及最后一点耐久。第 200 刻保存并独立重开后，最终 v45 文件与连续执行逐字节一致，包括铁熔炼经验、四种叶块及剪刀耐久。首轮末尾流动水仍有排队更新，两份存档的剩余延迟相同，绝对水流时钟不同。最终夹具封闭水源并验证水流队列清空。真实主档和备份的 SHA-256 前后一致，旧版包拒读 v45 并保留副本。 [实机记录与参考文件哈希](../../dist/m3-iron-shears.SnK3IQ/runtime/result.json) · [首轮记录](../../dist/m3-iron-shears.SnK3IQ/verified/result.json) · [旧版拒读](../../dist/m3-iron-shears.SnK3IQ/old-reader/result.json)

## 新水流任务的存档时钟

旧采铁回放的连续运行和重开档都有八项水流更新，各剩两刻。读档重新开始计时后，两条路线保存了不同的绝对刻号，水流队列是唯一出现差异的字段。新保存会把队列的时间基准移到当前刻或最早积压任务之前，保留剩余延迟、到期顺序和同刻顺序。存档继续使用 v26 的字段布局。 [前后存档哈希](../../dist/m3-water-clock.y0qQ7d/result.json)

M5 测试包的七组采铁与剪刀回放包含开放水源的连续运行和独立重开。两条路线在中间存档之后才首次出水，最终存档都保留八项剩两刻的更新，文件逐字节一致。四组含水箱回放对照已归档的 Java 26.3 采样。新版第 12 刻存档和旧版绝对刻 v26 副本都在独立进程恢复，四条线路在相同刻出现侧流并退水，三份最终档逐字节一致。旧版副本的备份保留原字节。 [开放水流实机记录](../../dist/m3-water-clock.y0qQ7d/iron-replay/result.json) · [含水箱逐刻结果](../../dist/m3-water-clock.y0qQ7d/chest-flow/result.json)

83 项锁定离线 Release 测试通过，3 项忽略。新增回归验证跨过单刻处理上限的 515 项更新在保存恢复后仍按原顺序执行。真实主档和备份的 SHA-256 前后一致。首轮目录定位和测试代码类型错误的日志保留。最终应用的本地签名和 ZIP 通过验证，构建仍有 LLVM 调试信息剥离警告。本轮未测性能。 [Release 日志](../../dist/m3-water-clock.y0qQ7d/tests.log) · [构建命令](../../dist/m3-water-clock.y0qQ7d/build.zsh) · [回放命令](../../dist/m3-water-clock.y0qQ7d/replay.zsh) · [本地测试包](../../dist/m3-water-clock.y0qQ7d/release/Minecraft-macOS.zip)

## 熔炉经验与玩家雪球的随机重开

M5 的旧版回放在同一 v32 夹具上分别连续执行和独立重开。第二次取出五份熔炼产物时，经验从连续运行的 0 点变为重开的 1 点。第二颗雪球飞行一刻后的速度也不同。两项行为此前都用进程内游戏刻参与取样。 [旧版运行数据](../../dist/m3-action-random.X7TKsU/baseline/replay/result.json)

普通熔炉的小数舍入和玩家成功投出的雪球各推进一条独立序列，v46 保存两个计数。整点经验可直接结算。新版读入旧 v32 夹具，先存下各进行一次操作的检查点，再在独立进程取出第二炉产物并投出第二颗雪球。两条路线都获得 1 点经验，雪球的位置和速度相同，最终 v46 存档逐字节一致。旧版包拒读 v46 隔离副本，主档和备份哈希前后一致。 [新版三组回放](../../dist/m3-action-random.X7TKsU/final/replay/result.json) · [旧包拒读日志](../../dist/m3-action-random.X7TKsU/final/old-reader/result.json)

84 项锁定离线 Release 测试通过，3 项忽略。沉淀的 Java 26.3 参考用例与发射器雪球六路、普通熔炉整点经验窗口回归均通过。真实主档与备份的 SHA-256 前后一致。构建仍有 LLVM 调试信息剥离警告。本轮没有测量性能或对照 Java 的玩家投掷和小数经验分布。 [Release 日志](../../dist/m3-action-random.X7TKsU/final/tests.log) · [发射器回放](../../dist/m3-action-random.X7TKsU/final/dispenser-regression/result.json) · [熔炉窗口](../../dist/m3-action-random.X7TKsU/final/furnace-regression/result.json) · [本地测试包](../../dist/m3-action-random.X7TKsU/final/release/Minecraft-macOS.zip)

## 铁镐与红石块回收

本机 Java 26.3 通过铁镐工作台配方、耐久耗尽及 12 组工具与方块组合。已确认铁镐速度为 6、耐久为 250。Minecraft 中木、石、铁三种镐都可回收红石块，石镐和铁镐可采出粗铁。红石矿只有铁镐在本轮三种工具中产出红石粉。首轮客户端断言通过，Python 验证器因断言顺序错误判为失败，修正顺序后重新运行通过。 [原版实测](../../dist/m3-iron-pickaxe.twMHj5/java-verified/result.json) · [首轮记录](../../dist/m3-iron-pickaxe.twMHj5/java/result.json)

M5 工作台窗口从三块铁锭、两根木棍合成并保存铁镐。三种镐对石头、铁矿石与红石块的九组持续挖掘通过，耗时以原版运行时采集的每刻进度换算。第一次使用后保存 v47，独立重开再执行两次采掘，最终档与连续回放逐字节一致。最后一点耐久回放及 v46 包拒读 v47 均通过，采铁与剪刀链回归通过。首次 Rust 夹具未预留连续挖掘间的冷却，失败记录保留。红石矿的 Rust 矿物及自然生成仍待接入。本轮无性能对照。 [工作台窗口](../../dist/m3-backpack-single.ljZvZ8/iron-window/result.json) · [采掘与耐久](../../dist/m3-backpack-single.ljZvZ8/pickaxe/result.json) · [首轮回放](../../dist/m3-iron-pickaxe.twMHj5/pickaxe/result.json) · [旧包拒读](../../dist/m3-backpack-single.ljZvZ8/old-reader/result.json) · [剪刀回归](../../dist/m3-backpack-single.ljZvZ8/shears-regression/result.json)

## 同屏背包、物品分类与搜索

左侧包含建筑、装备、物品、自然分类和末尾的搜索。右侧上方是跟随指针的角色预览与 2×2 合成区，下方是六排储物格和九格快捷栏。目录覆盖 73 个内置物品，逐一校验其 Java 26.3 标识的本机 JAR 文件及 SHA-256。自动测试验证以非 Minecraft 命名空间标记的条目只会列在搜索结果末尾。实际 Mod 注册与加载待接入。 [本机 JAR 条目与哈希](../../dist/m3-backpack-recipe-final.SoFuDI/catalog-reference.json) · [界面截图](../../dist/m3-backpack-recipe-final.SoFuDI/window/catalog-search.png)

点击目录中的 2×2 配方会从储物区、快捷栏和已有合成格安排一份真实材料。材料不足时半透明显示所需材料和产物，点击预览不会获得物品。3×3 配方显示工作台提示。创造模式右键从目录拿取，未放入槽位的物品不会写入存档。窗口测试验证手工合成、自动填料、缺料预览、缺料点击结果无产物、搜索焦点、数字快捷键、第 54 格保存和独立重开。角色在两个光标位置的截帧通过检查。 [11 组窗口记录](../../dist/m3-backpack-recipe-final.SoFuDI/window/result.json) · [缺料预览](../../dist/m3-backpack-recipe-final.SoFuDI/window/recipe-preview.png) · [人物转向](../../dist/m3-backpack-recipe-final.SoFuDI/window/avatar-pointer-comparison.png)

最终包 87 项锁定离线 Release 测试通过，3 项忽略，铁镐四组复验通过。真实主档与备份的 SHA-256 前后一致。首次编译的类型和借用错误均有保留日志。最终本地签名及 ZIP 完整性核验通过，构建仍有 LLVM 调试信息剥离警告。本轮未测性能。 [Release 日志](../../dist/m3-backpack-recipe-final.SoFuDI/tests.log) · [铁镐复验](../../dist/m3-backpack-recipe-final.SoFuDI/pickaxe/result.json) · [本地测试包](../../dist/m3-backpack-recipe-final.SoFuDI/release/Minecraft-macOS.zip)

新世界采用生成器 4，在地下石层生成 Rust 自有的铁矿脉。签名窗口在出生点附近的固定体积找到 435 格铁矿。Release 逐体素测试涵盖正负坐标、原地图边界和流式区块，验证矿石只替换生成器 3 的石头。旧生成器继续按原有规则生成，旧生存世界的常规铁矿来源仍待补齐。82 项锁定离线 Release 测试及苹果、漏斗熔炉回归通过。原版矿脉分布、深层矿石、时运、精准采集和剪刀的其他交互待对照。本轮未采集性能基准。 [单元测试](../../dist/m3-iron-shears.SnK3IQ/confirmed/tests.log) · [苹果回归](../../dist/m3-iron-shears.SnK3IQ/apple-regression/result.json) · [熔炉与漏斗回归](../../dist/m3-iron-shears.SnK3IQ/furnace-regression/result.json) · [本地测试包](../../dist/m3-iron-shears.SnK3IQ/confirmed/release/Minecraft-macOS.zip)

## 66 格单页背包与 10 格快捷栏

左侧目录格从 18 增至 20 个界面像素，滚动轨道并入右边框。当前 73 个物品可装进 90 格视口，界面验证覆盖未溢出布局，溢出后的拖动待实测。主背包六行十一列，十格快捷栏在储物区下方，两侧各缩进半个格宽。大小箱子的容器区各为 27 格和 54 格，两种窗口的玩家区都一次显示 33 格储物和十格快捷栏，三部分共用中线。 [背包截图](../../dist/m3-centered-hotbar.XZwGU7/window-final/backpack-left.png) · [小箱截图](../../dist/m3-centered-hotbar.XZwGU7/window-final/chest-extension/window.png) · [大箱截图](../../dist/m3-centered-hotbar.XZwGU7/window-final/double-chest-extension/window.png)

MacBook Air M5 实际窗口通过 17 组回放，键盘输入由 AppKit 注入。覆盖数字行 1–9、0 和外接数字键区的 0 键事件、从工作台和两种箱子界面把有耐久的铁镐移进第十快捷格、旧 v14 读入、v48 保存、独立重开和损坏副本备份恢复。旧包遇到 v48 时拒读，测试副本和真实主档及备份的 SHA-256 校验均通过。最终离线 Release 90 项通过，3 项忽略，铁镐 4 组回归通过。首轮测试夹具的箱子左右半部写反，修正后重跑通过，首轮日志已保留。构建留有 LLVM 调试信息剥离警告。本轮未采集性能基准。 [窗口记录](../../dist/m3-centered-hotbar.XZwGU7/window-final/result.json) · [旧包拒读](../../dist/m3-centered-hotbar.XZwGU7/old-reader/result.json) · [Release 测试](../../dist/m3-centered-hotbar.XZwGU7/tests.log) · [构建日志](../../dist/m3-centered-hotbar.XZwGU7/build.log) · [本地测试包](../../dist/m3-centered-hotbar.XZwGU7/release/Minecraft-macOS.zip)

## 红石矿采掘与 v49 存档

Java 26.3 和 MacBook Air M5 对照覆盖木镐、石镐和铁镐。木镐与石镐各消耗一点耐久，产出为零。铁镐消耗一点耐久，Rust 回放产出 5 个红石粉和 3 点经验，落在原版规则的 4–5 个和 1–5 点范围内。三种镐的 Rust 破坏耗时为 152、77、16 刻，与 Java 实测挖掘进度按每刻累加换算一致。Java 另验证攻击点亮、亮度 9、随机刻熄灭。Rust 的点亮与熄灭、深层矿及熔炼待实现。 [Java 证据](../../dist/m3-redstone-ore.4OKnVa/java/result.json) · [M5 回放和参考文件哈希](../../dist/m3-redstone-ore.4OKnVa/runtime-final/result.json)

生成器 5 在当前世界第 1 至 15 层用独立矿脉算法替换部分石头。种子 42 的指定区域生成 249 格红石矿，独立进程重开后数量一致。生成器 4 在同一范围保持零格红石矿。负坐标、区块边界和旧地图边界的逐格回归验证了流式区块与单点查询一致，原有铁矿和其余方块保持原样。旧包拒绝载入 v49 测试副本，主档和备份校验值一致。原版高度下限、深板岩矿脉及分布仍待对照。 [生成器回放](../../dist/m3-redstone-ore.4OKnVa/runtime-final/result.json) · [旧包拒读](../../dist/m3-redstone-ore.4OKnVa/old-reader/result.json)

离线 Release 共 91 项通过、3 项忽略，四组铁镐回归通过。首次 Rust 验收在读取本机 JAR 缺少的配置条目时停止，最终报告记录了缺失路径并通过回放。真实主档和备份 SHA-256 前后一致。打包仍有 LLVM 调试信息剥离警告。本轮没有采集性能基准。 [Release 测试](../../dist/m3-redstone-ore.4OKnVa/tests.log) · [铁镐回归](../../dist/m3-redstone-ore.4OKnVa/pickaxe-regression/result.json) · [本地测试包](../../dist/m3-redstone-ore.4OKnVa/release/Minecraft-macOS.zip)

## 红石矿点亮与 v50 存档

Java 26.3 实测覆盖攻击点亮且光照值为 9、随机刻熄灭、普通踩踏、潜行踩踏、空手使用和放置物品时继续放置。MacBook Air M5 回放通过对应的亮态交互，六面开放时发出六颗火花，截帧核验了红色像素。Rust 的绘制为矿石表面使用最低亮度，通用邻格光照传播和环境火花仍待实现。 [Java 对照](../../dist/m3-redstone-ore-glow.uLWxHT/java/result.json) · [M5 回放](../../dist/m3-redstone-ore-glow-final.nr5uSS/verified/result.json) · [亮态截帧](../../dist/m3-redstone-ore-glow-final.nr5uSS/verified/redstone-ore-lit.png)

v50 持久化亮态，复用既有的随机刻时钟和区块段候选。亮态在远处回放中保留，返回后连续运行和独立重开在相同的计数熄灭。远处回放记录总模拟刻和随机刻时钟，两个计数的差异待诊断。旧 v49 包拒读亮态副本，真实主档和备份的 SHA-256 一致。最终离线 Release 91 项通过、3 项忽略，铁镐 4 路回归通过。首轮视觉验证发现火花被绿色纹理压暗，已换成原版通用粒子纹理并复验。验证器首轮计时断言及白昼画面取样范围均保留失败记录。 [旧包拒读](../../dist/m3-redstone-ore-glow-final.nr5uSS/old-reader/result.json) · [Release 测试](../../dist/m3-redstone-ore-glow-final.nr5uSS/tests.log) · [本地测试包](../../dist/m3-redstone-ore-glow-final.nr5uSS/release/Minecraft-macOS.zip)

## 红石矿熔炼与 v51 存档

Java 26.3 和 M5 普通熔炉从 10 块红石矿产出 10 个红石粉。第 199、200、1999、2000 刻的产物分别为 0、1、9、10。第一次取出 5 个红石粉结算 7 点经验，取走剩余 5 个时没有新增经验。Rust 继续使用既有的熔炉燃料、输入输出和经验结算流程。 [Java 运行记录](../../dist/m3-redstone-smelting.BknO9n/java/result.json) · [Rust 逐刻记录和配方 SHA-256](../../dist/m3-redstone-smelting-final.vG1af3/runtime/result.json)

v51 保护正在熔炼红石矿的进度和待结算经验。第 1999 刻保存的测试世界已有 9 个产物，最后一块的进度为 199 刻。重开完成后，连续运行与独立重开的最终档逐字节一致。旧 v50 程序拒绝读取 v51 测试副本。真实主档和备份的 SHA-256 一致。 [旧包拒读](../../dist/m3-redstone-smelting-final.vG1af3/old-reader/result.json)

11 组 M5 回放、3 组既有熔炉和漏斗回归、92 项离线 Release 测试通过，3 项忽略。首次熔炼回放报告了经验累计值，后续改为报告每次领取的增量并保留首次日志。远处随机刻新增了代码级回归，隔离用例确认 4096 个模拟刻后时钟为 4101，原有窗口夹具仍报告 32。两条窗口回放保持亮态和熄灭时刻一致，时钟读数差异待定位。高炉、深层红石矿和邻格光照待实现。 [测试日志](../../dist/m3-redstone-smelting-final.vG1af3/tests.log) · [熔炉回归](../../dist/m3-redstone-smelting-final.vG1af3/furnace-regression/result.json) · [测试包](../../dist/m3-redstone-smelting-final.vG1af3/release/Minecraft-macOS.zip)

## 红石矿邻格光照

点亮的红石矿在 Rust 中发出等级 9 的方块光。光沿六个方向传播，每格衰减一级，普通玻璃允许通过，实心石头阻挡直线并允许光从旁边绕行。区块网格只查询附近的亮态矿石，光源和附近不透明方块变化时更新受影响区块。亮态重开后从存档重建光源索引。 [Rust 回放](../../dist/m3-block-light.51Ru7o/runtime/result.json)

Java 26.3 在独立的空气、石头、玻璃和熄灭场景分别采得 9/8/7、9/0/5、9/8/7 和 0/0/0，Rust 跨区块回放与这些读数一致。最初 Java 同场景编辑的下游读数停留在 7，熄灭后的下游读数停留在 8 和 7，动态更新对照仍待复验。Rust 通过动态编辑和重开，并用两张 M5 截图核对邻近石面受光。现有实现覆盖红石矿和方块表面渲染。其他光源、天空光、半透明材质精细衰减和规模性能均待验证。 [Java 独立场景](../../dist/m3-block-light.51Ru7o/java-isolated/result.json) · [首轮动态日志](../../dist/m3-block-light.51Ru7o/java-retry/process.log) · [点亮截图](../../dist/m3-block-light.51Ru7o/runtime/block-light-lit.png) · [熄灭截图](../../dist/m3-block-light.51Ru7o/runtime/block-light-dark.png)

最终 14 组 M5 窗口回放和 93 项锁定离线 Release 测试通过，3 项忽略。真实主档及备份 SHA-256 一致。远处随机刻的隔离测试和窗口夹具读数差异仍可复现。 [Release 测试](../../dist/m3-block-light.51Ru7o/tests.log) · [测试包](../../dist/m3-block-light.51Ru7o/release/Minecraft-macOS.zip)

## 红石矿远距离随机刻与动态光照复验

旧回放把远端测试角色放在空中并设置飞行。生存模拟关闭飞行，角色死亡后退出当刻处理，导致 4,096 次回放调用只把随机刻时钟从 5 推进到 32。新夹具在远端搭建站台。M5 连续运行和独立重开两组回放均确认角色存活并保持原坐标，时钟从 5 增至 4,101，矿石仍亮。返回附近后两组均再过 748 刻熄灭，时钟为 4,849。这一调整只涉及测试夹具。 [旧回放](../../dist/m3-redstone-ore-glow-final.nr5uSS/verified/glow-continuous/process.log) · [新回放](../../dist/m3-random-clock.c04j3z/runtime/result.json)

Java 26.3 夹具在采掘和熔炼后解除冻结，关闭随机刻以控制熄灭时点。新增场景在同一盏矿石光源旁先放石头、再换玻璃、移除玻璃并熄灭光源。跨区块读数依次为 9/8/7、9/0/5、9/8/7 和 0/0/0，与 Java 独立场景及 Rust 回放一致。Java 共 37 条断言通过。其他光源、天空光与半透明材质衰减的完整覆盖待实测。 [Java 原始结果](../../dist/m3-random-clock.c04j3z/java-dynamic/result.json) · [Rust 对照](../../dist/m3-random-clock.c04j3z/runtime/result.json)

14 组 M5 窗口回放和 93 项锁定离线 Release 测试通过，3 项忽略。测试覆盖采掘、点亮、光照、熔炼及独立重开。测试前后真实主档与备份 SHA-256 一致。打包仍有 LLVM 调试信息剥离警告。本轮没有采样性能。 [Release 日志](../../dist/m3-random-clock.c04j3z/tests.log) · [本地测试包](../../dist/m3-random-clock.c04j3z/release/Minecraft-macOS.zip)

## 高炉与 v52 存档

高炉使用工作台，以五块铁锭、一台普通熔炉和三块平滑石头合成。普通熔炉可以把石头烧成平滑石头。高炉可加工粗铁、铁矿石、红石矿石和铁镐，每份 100 刻，一块木炭可处理八份。对照覆盖沙子保留原样、燃料不足时停止、木炭续燃及铁粒产物。取走一半红石粉时结算十份的共 7 点经验，再取剩余产物时经验增量为零。 [Java 26.3 原始记录](../../dist/m3-blast-furnace.uqVUFE/java-final/process.log) · [配方与贴图来源和 SHA-256](../../dist/m3-blast-furnace-final.eVuH8c/runtime/result.json)

本机 Java 与 M5 的七组场景在 17 个采样刻逐条一致，共 119 条。第 799 刻保存时已出七份红石粉，下一份进度为 99。独立重开后的采样、取出产物以及最终存档与连续运行一致，最终存档逐字节相同。v51 测试包拒绝载入 v52 的主档和备份副本，两份文件的 SHA-256 一致。 [断点续跑记录](../../dist/m3-blast-furnace-final.eVuH8c/runtime/result.json) · [旧包拒读](../../dist/m3-blast-furnace-final.eVuH8c/old-reader/result.json)

M5 实际窗口使用 AppKit 事件打开高炉，截图显示燃料火焰和待取出的三个铁锭，取出放入快捷栏后正常关窗保存。93 项锁定离线 Release 测试通过，3 项忽略。Java 实际世界、Rust 真实主档及备份均通过保护校验。首次编译错误保留，最终包通过本地签名及 ZIP 校验，仍有 LLVM 调试信息剥离警告。本轮未测性能。更多原版金属物品、高炉单独的漏斗与比较器对照和动态前面板贴图待验证。 [窗口截图](../../dist/m3-blast-furnace-final.eVuH8c/window/blast-furnace/window.png) · [窗口记录](../../dist/m3-blast-furnace-final.eVuH8c/window/result.json) · [Release 日志](../../dist/m3-blast-furnace-final.eVuH8c/tests.log) · [本地测试包](../../dist/m3-blast-furnace-final.eVuH8c/release/Minecraft-macOS.zip)

## 高炉漏斗与比较器

Java 26.3 与 M5 对照覆盖六组装置。顶部漏斗送入粗铁或沙子，侧面漏斗只接受合适燃料或符合槽位规则的空桶，底部漏斗先取产物，再取桶。满输出槽和满接收容器会阻止加工或搬运。比较器记录包含直接读取和隔实心方块读取。最终 36 个采样刻的 216 条记录逐条一致。 [Java 原始结果](../../dist/m3-blast-automation.QKz54e/java-final/result.json) · [M5 对照](../../dist/m3-blast-automation-final.sJmwrg/runtime/result.json)

首轮物品搬运和点亮状态均匹配，比较器有 39 条读数差异。炉内物品改变时，原逻辑仅比较修改前后的容器信号值，导致输出值尚在等待更新的比较器漏收通知。普通熔炉和高炉现在会在实际槽位内容变化时通知邻近比较器，比较器继续使用既有调度检查目标等级。 [首轮差异](../../dist/m3-blast-automation.QKz54e/runtime/result.json)

第 101 刻保存时，底部漏斗持有首个铁锭且冷却剩 7 刻，第二份粗铁的加工进度为 1。独立重开的 108 条记录与 Java 采样一致，最终 v52 存档与连续运行逐字节相同。自动取件保留两份配方经验，世界中未生成经验球。普通熔炉 120 条逐刻记录复验通过，93 项离线 Release 测试通过，3 项忽略。真实主档与备份 SHA-256 一致。打包仍有 LLVM 调试信息剥离警告，本轮未测性能。 [高炉回放](../../dist/m3-blast-automation-final.sJmwrg/runtime/result.json) · [普通熔炉回归](../../dist/m3-blast-automation-final.sJmwrg/regular-regression/result.json) · [Release 日志](../../dist/m3-blast-automation-final.sJmwrg/tests.log) · [本地测试包](../../dist/m3-blast-automation-final.sJmwrg/release/Minecraft-macOS.zip)

## 潜行、边缘保护与低顶通行

潜行让第一人称眼高从 1.62 格降到 1.27 格，碰撞高度从 1.8 格降到 1.5 格，第三人称角色向前弯腰。潜行稳定移动速度为普通步行的约 30%。边缘保护按 0.05 格步长校验脚下支撑，松开潜行键后恢复普通跨边移动。位于低顶时，移动后重新确认是否有头顶空间，腾出空间的当刻即可恢复站姿。 [站立与潜行截帧](../../dist/m3-sneak-verified.OS5nRg/runtime/avatar-comparison.png)

Java 26.3 和 MacBook Air M5 的本地包在步行、潜行、边缘和低顶四组中共对照 267 刻。边缘只比较同地形的前 42 刻，其余各比较 75 刻。最终姿态逐刻一致，最大水平差约 0.00030 格。首轮错误地用 v14 存档装载上半台阶，读取失败。改用 v35 后，发现退出低顶多蹲一刻，修复后通过原判据。独立进程重开低顶测试档，脚下位置与保存文件逐字节一致。真实主档、备份及 Java 世界哈希均通过保护校验。 [Java 采样](../../dist/m3-sneak.ald6AM/java-final/result.json) · [首轮记录](../../dist/m3-sneak.ald6AM/pilot/result.json) · [低顶延迟记录](../../dist/m3-sneak-final.PiXlmG/runtime/result.json) · [最终记录](../../dist/m3-sneak-verified.OS5nRg/runtime/result.json)

锁定离线 Release 通过 93 项，3 项忽略。轻按跳跃、持续跳跃和低顶跳跃重新对照通过。Mac 包通过本地签名校验及 ZIP 完整性检查，编译器仍报告 LLVM 调试信息剥离警告。M5 使用签名游戏窗口内的确定性回放，实体 Shift、潜行涉水、飞行和各类方块的组合交互留待专项。 [构建和回归](../../dist/m3-sneak-verified.OS5nRg/tests.log) · [跳跃回归](../../dist/m3-sneak-verified.OS5nRg/jump/result.json) · [macOS 测试包](../../dist/m3-sneak-verified.OS5nRg/release/Minecraft-macOS.zip)

## 潜行右键的方块与物品优先级

Java 26.3 中，按住 Shift 并持玻璃右键，拉杆保持原状态，箱子保持关闭，玻璃放在所点面的相邻格。双手空着时，拉杆照常切换，箱子照常打开。首轮 Java 驱动的断言顺序与报告预期不符，修正顺序后原有十项断言全部通过。 [Java 原始日志](../../dist/m3-sneak-use.GeQqPe/java-verified/process.log)

旧 Rust 包在持玻璃右键时错误拨动拉杆，在空手时错误拦截开箱。将方块使用优先级统一后，MacBook Air M5 的四个独立窗口全部通过。两次玻璃放置都生成放置事件且记录到音频输出进度。四处测试档均通过关窗保存及 CRC 校验，真实主档和备份 SHA-256 校验一致。规范覆盖创造模式的拉杆和箱子，其他交互方块、副手与生存消耗需独立对照。 [旧包复现](../../dist/m3-sneak-use.GeQqPe/baseline/result.json) · [修复后验收](../../dist/m3-sneak-use.GeQqPe/runtime/result.json)

离线 Release 通过 93 项，3 项忽略。本地包与源码哈希通过校验，LLVM 调试信息剥离警告仍在。本次未做性能对照。 [测试日志](../../dist/m3-sneak-use.GeQqPe/tests.log) · [macOS 测试包](../../dist/m3-sneak-use.GeQqPe/release/Minecraft-macOS.zip)

## 水中潜行与创造飞行下降

Java 26.3 的浅水和深水样本显示，按住 Shift 会把眼高降至 1.27 格，浅水前进也会减速。深水用例中，玩家下潜到底部后，松开 Shift 恢复 1.62 格眼高。创造飞行保持站姿，按住 Shift 加速下降，松键后速度逐刻衰减，空格输入逐渐反转为上升。Rust 现有的水下冲量继续沿用，潜行姿态和输入减速扩展到水中，飞行竖直速度按采样验证的加速与阻尼更新。 [Java 采样](../../dist/m3-descend.77RSKw/java/result.json)

MacBook Air M5 运行本地签名包，三组各 25 刻的姿态和飞行状态与 Java 一致，最大位置差低于 0.00004 格。五组既有移动回放与干地潜行回归通过，锁定离线 Release 测试 93 项通过，3 项忽略。测试使用隔离存档，真实主档和备份 SHA-256 校验一致。飞行接触地面和狭窄水道的姿态切换待验证。本轮未测性能，构建仍有既有的 LLVM 调试信息剥离警告。 [M5 原始记录](../../dist/m3-descend.77RSKw/runtime/result.json) · [移动回归](../../dist/m3-descend.77RSKw/movement-regression/comparison.json) · [干地潜行回归](../../dist/m3-descend.77RSKw/sneak-regression/result.json) · [本地测试包](../../dist/m3-descend.77RSKw/release/Minecraft-macOS.zip)


## 创造飞行落地与撞顶

Java 26.3 从距石面 1.5 格处按住 Shift，角色在第六刻准确落到石面并退出飞行，同时进入潜行。松键后恢复站姿。起点距顶棚只有 0.2 格时，角色在第二刻贴到顶棚并保持飞行，随后可向下离开。Rust 飞行复用了地面移动的纵向碰撞检测，在顶棚处保留衰减中的飞行速度。 [Java 样本](../../dist/m3-flight-contact.SjaxB8/java/result.json)

M5 测试包对照上述两组共 50 刻，最大位置差约 0.0000164 格，姿态和飞行状态逐刻一致。自由空间升降及两组水中潜行回归通过，离线 Release 通过 93 项，3 项忽略。落地和撞顶的隔离存档保存了正确飞行状态，真实主档和备份 SHA-256 校验一致。水平飞行、在水中着陆及移动碰撞面的行为待专项。本轮未测性能，构建保留既有 LLVM 调试信息剥离警告。 [M5 验收](../../dist/m3-flight-contact.SjaxB8/runtime/result.json) · [测试日志](../../dist/m3-flight-contact.SjaxB8/tests.log) · [本地测试包](../../dist/m3-flight-contact.SjaxB8/release/Minecraft-macOS.zip)

## 潜行按住与切换

「选项 → 按键控制 → 潜行」现可在按住与切换间切换。默认按住。两种方式均使用现有潜行输入，影响姿态、移动和右键优先级。使用键盘的切换状态在关闭背包后继续生效，鼠标绑定在打开面板后解除。潜行模式存进个人设置，游戏中的切换状态随世界会话结束而清除。旧设置读取时默认为按住。

Java 26.3 用隔离客户端对照默认设置、松键后保持潜行、背包打开时释放绑定、关闭后恢复、再次按键站立，五项通过。首轮客户端五项断言通过，但报告脚本缺少该组预期断言清单，汇总失败。补齐后独立运行通过，原版真实世界哈希一致。 [首轮记录](../../dist/m3-sneak-toggle.s1O5S3/java/result.json) · [原版最终结果](../../dist/m3-sneak-toggle.s1O5S3/java-verified/result.json)

MacBook Air M5 三个独立窗口的 14 项检查通过。实际点击设置后关窗重启，合成 AppKit Shift 验证首次按下后松键仍保持潜行，打开再关闭背包后持玻璃绕过拉杆放置，第二次按键恢复站立。无新字段的旧配置按住潜行、松开站立。关窗保存 CRC 及真实主档和备份 SHA-256 校验通过。锁定离线 Release 通过 93 项，3 项忽略。包本地签名与 ZIP 校验通过，LLVM 调试信息剥离警告仍在。实体键盘和鼠标绑定仍待专项，本轮未采集性能。 [M5 检查与源码哈希](../../dist/m3-sneak-toggle.s1O5S3/runtime-final/result.json) · [离线测试](../../dist/m3-sneak-toggle.s1O5S3/candidate/tests.log) · [本地测试包](../../dist/m3-sneak-toggle.s1O5S3/candidate/release/Minecraft-macOS.zip)

## 放置反馈、音量与全屏

M5 合成右键放置玻璃后，同一视角的挥手帧和动作结束帧都显示已放入世界的玻璃，手持玻璃的位置不同。音频日志记录玻璃放置样本和输出进度，静音时同类事件被拦截。前轮音量滑块的设置文件记录主音量 50%、方块音量 76% 和静音状态，独立重开保留三项。暂未对其他方块逐一实测或核对音效听感。 [挥手帧](../../dist/m3-sneak-toggle.s1O5S3/runtime-final/swing.png) · [恢复帧](../../dist/m3-sneak-toggle.s1O5S3/runtime-final/settled.png) · [持久化设置](../../dist/m3-window-settings.hKoTCw/verified/persisted-options.json)

全屏开关位于「选项 → 视频设置 → 显示设置」。M5 窗口操作记录了短按 Esc 依次返回视频设置、选项和标题画面，以及长按 1.8 秒退出全屏。最后一个候选从设置启动原生全屏，窗口记录 1470×923，标题和主按钮组位于画面中央，自动点击第一项进入世界列表。其他显示器和缩放档位的标题布局待验。 [Esc 窗口日志](../../dist/m3-window-settings.hKoTCw/verified/reopen.log) · [全屏实机日志](../../dist/m3-sneak-toggle.s1O5S3/fullscreen-title/process.log) · [全屏截图](../../dist/m3-sneak-toggle.s1O5S3/fullscreen-title/frame.png)

## 负 Y 地形、深层采掘与 v53 存档

生成器 6 的可建造高度范围为 Y=-64 至 319。在四组区块列中逐格核对负坐标、Y=0 两侧和旧地图边缘，直接获取与已生成区块的结果一致。样本包括深板岩、深层铁矿和深层红石矿。生成器 5 的测试副本仍使用原有高度范围，并保留 v52 高炉、产物及玩家位置。 [离线测试](../../dist/m3-deep-world-acceptance.IE5TpU/candidate/tests.log)

Java 26.3 隔离运行通过 28 项。MacBook Air M5 在 Y=-17 的 12 种镐与方块组合匹配原版挖掘进度换算的刻数、采掘等级、掉落范围和耐久。石镐与熔炉现可混用圆石和深板岩圆石，合成取出后对应材料格清空。普通熔炉中的深层铁矿在第 200 和 400 刻产出，高炉中的深层红石在第 100 和 200 刻产出，两路共 12 个采样匹配。 [Java 原始结果](../../dist/m3-deep-world-acceptance.IE5TpU/java/result.json) · [M5 原始记录](../../dist/m3-deep-world-acceptance.IE5TpU/verified/result.json)

第 199 刻存档后独立重开，最终 v53 存档与连续运行逐字节一致。主档故障注入只修改测试副本，备份恢复与损坏原件保留均通过 SHA-256。旧 v52 候选在标题界面正常退出并拒读 v53，主档及备份的哈希一致。真实主档、备份和用于对照的原版世界没有哈希变化。第一轮回放遗漏冷却刻，第二轮旧包在无法保存的世界界面等待，原日志已保留。 [两次早期结果](../../dist/m3-deep-world-acceptance.IE5TpU/runtime/result.json) · [旧包等待记录](../../dist/m3-deep-world-acceptance.IE5TpU/runtime-final/old-reader/process.log) · [备份恢复](../../dist/m3-deep-world-acceptance.IE5TpU/verified/recovery/process.log)

锁定离线 Release 通过 94 项，3 项忽略。签名与 ZIP 校验均通过，保留现有 LLVM 调试信息剥离警告。原版同种子矿脉、洞穴与群系分布、深板岩摆放轴和天空光待验证，本次未做性能对照。 [本地 macOS 测试包](../../dist/m3-deep-world-acceptance.IE5TpU/candidate/release/Minecraft-macOS.zip)

## 深板岩轴向、回炉与 v54 存档

深板岩贴着支撑方块的哪个面放置，就沿该面的轴转向。Java 26.3 的六面放置均匹配 M5 回放，每次生存放置消耗 1 块。渲染回归校验三条轴上的两张端面都选用端面贴图，另外四个面选用侧面贴图。横向深板岩仍使用同一个物品标识，方块朝向也随活塞移动。首次回放的上下放置站位触发了碰撞，保留失败日志，最终在与目标方块有效分离的位置重试通过。 [Java 记录](../../dist/m3-deepslate.xTuze3/java/result.json) · [M5 记录](../../dist/m3-deepslate.xTuze3/runtime/result.json) · [首轮回放](../../dist/m3-deepslate.xTuze3/pilot/result.json)

普通熔炉把深板岩圆石烧回深板岩，每块 200 刻。相同材料放入高炉后，原料和燃料均保留。两端烧制 10 块后，第一次取走 5 块获得 1 点经验，第二次取走剩余 5 块无额外经验。Java 独立客户端通过 16 项对照。 [普通熔炉与高炉原始日志](../../dist/m3-deepslate.xTuze3/runtime/full/process.log)

M5 在第 1999 刻保存，保留 9 块产物的未结算经验和第十块的进度。独立重开完成取料后的存档与连续运行逐字节一致。放置和回炉分别产生 v54，上一轮的 v53 深层矿检查点以相同字节重写。旧版对两类 v54 副本均返回不支持的版本并正常退出，四份主档及备份副本 SHA-256 一致，真实主档和备份哈希也通过核验。 [新旧包读写结果](../../dist/m3-deepslate.xTuze3/runtime/result.json)

锁定离线 Release 通过 96 项，3 项忽略，保留既有的 LLVM 调试信息剥离警告。局部签名和 ZIP 校验通过。原版镜像与随机旋转模型变体待对照，本轮未测性能。 [测试日志](../../dist/m3-deepslate.xTuze3/candidate/tests.log) · [本地 macOS 测试包](../../dist/m3-deepslate.xTuze3/candidate/release/Minecraft-macOS.zip)

## 地下天空光

封闭竖井及支巷的五个测点天空光均为 0。移除石盖后，竖井仍照到地下 Y=-18，竖井及横向三格的天空光为 15、14、13、12，第一个横向格跨越区块边界。玻璃盖保留进光，放回石盖恢复原始暗度。Java 26.3 与 M5 四组共 20 个亮度值一致，M5 截帧也记录了开合后的实际画面。 [Java 样本](../../dist/m3-sky-light.0ANxGG/java/result.json) · [M5 首次结果](../../dist/m3-sky-light.0ANxGG/runtime/result.json) · [开盖截图](../../dist/m3-sky-light.0ANxGG/runtime/sky-open.png)

区块复用已缓存的各列最高遮光位置，编辑影响透明度时使相邻网格失效。天空光从存档中的方块状态重算。独立重开测试复现四阶段并得到字节一致的 v53 文件，真实主档和备份 SHA-256 一致。锁定离线 Release 通过 97 项，3 项忽略，保留既有的 LLVM 调试信息剥离警告。首次 Release 的几何失效测试把不透明更改也限定在一格内。更新后分别核验透明编辑的一格范围及遮光编辑的传播范围。 [独立重开](../../dist/m3-sky-light.0ANxGG/reopen/result.json) · [首次测试](../../dist/m3-sky-light.0ANxGG/initial-tests.log) · [最终测试](../../dist/m3-sky-light.0ANxGG/tests.log) · [本地测试包](../../dist/m3-sky-light.0ANxGG/release/Minecraft-macOS.zip)

当前普通方块面根据天空光变暗。完整的形状遮挡、水、叶片、灯具照明、昼夜和 Java 像素观感仍需对照。M5 十二秒地表连续编辑测得采样期网格处理累计时间从 2377 增至 2496 ms，帧循环约为 60 FPS，p99 约 46 ms。该短测的静态 1% low 波动较大，长期数据待采集。 [表格与原始产物](../../BENCHMARKS.md#地下天空光首次性能对照)

## 红石灯与红石火把照明

点亮的红石灯发出 15 级方块光，点亮的红石火把发出 7 级。封闭地下通道的七个测点在点灯、石头遮挡、换成玻璃、双光源、断电及移除火把等七个阶段与 Java 26.3 一致，共 49 项光照读数。两个光源重叠时取较高值，石头隔断光路，玻璃允许方块光通过。M5 截帧显示灯照亮了邻近的普通墙面。 [Java 原始结果](../../dist/m3-lamp-light.eBL3aC/java/result.json) · [M5 原始结果](../../dist/m3-lamp-light.eBL3aC/runtime/result.json) · [点灯截图](../../dist/m3-lamp-light.eBL3aC/runtime/full/lamp-powered.png)

红石灯还剩一刻熄灭时保存，独立重开后在下一刻熄灯，附近火把仍照常发光。最终 v53 存档与连续运行逐字节一致，测试档备份和真实主档及备份的 SHA-256 通过。离线 Release 通过 98 项，3 项忽略，保留既有 LLVM 调试信息剥离警告。墙上红石火把熄灭与重新点亮另有 Rust 回归。 [保存重开](../../dist/m3-lamp-light.eBL3aC/runtime/resume/process.log) · [Release 测试](../../dist/m3-lamp-light.eBL3aC/tests.log) · [本地测试包](../../dist/m3-lamp-light.eBL3aC/release/Minecraft-macOS.zip)

M5 四组短测已经完成。连续编辑前后帧循环 p99 为 46.05 和 46.15 ms，网格累计耗时由 2356.99 增至 2489.10 ms。结果来自各 12 秒的单次采样，灯具密集场景与长期运行仍待测。 [基准方法、完整指标与原始产物](../../BENCHMARKS.md#红石灯与红石火把照明短测)

## 鼠标绑定与潜行切换

把潜行绑定到中键并启用切换模式后，松开中键仍保持潜行。打开背包会解除鼠标的切换状态，背包中的中键不触发潜行，关闭后恢复站立，再点击即可潜行。键盘绑定关闭背包后恢复先前的切换状态。 [Java 26.3 九项断言](../../dist/m3-sneak-mouse.7CON3m/java/result.json) · [M5 窗口事件](../../dist/m3-sneak-mouse.7CON3m/runtime/sneak-mouse-play.log)

M5 在当前签名包的四次独立窗口启动中通过 18 项检查。本轮直接在隔离设置中写入中键绑定并解除该键的选块绑定，使用进程内合成 AppKit 事件进行测试。鼠标用例正常关窗，存档 CRC 通过，真实主档和备份 SHA-256 一致。本轮扩充了回归脚本，现有包已支持该行为。实体设备和通过设置菜单改绑中键待验证。 [M5 原始结果](../../dist/m3-sneak-mouse.7CON3m/runtime/result.json) · [本地测试包](../../dist/m3-lamp-light.eBL3aC/release/Minecraft-macOS.zip)

## 全屏主菜单居中

旧版通过 macOS 原生窗口按钮进入全屏，仍按保存的窗口模式设置摆放主菜单。现在从 AppKit 读取窗口实际状态，在全屏可绘制区域内为标题、版本副标题及整组按钮计算同一纵向中心。标题按现有字体的可见字形校准横向位置，左下角继续显示构建版本号。

M5 的 1470×923 视口中，原生切换到全屏后整组内容的纵向偏差从向上 148.5 像素降至向下 0.5 像素，GUI 缩放 3 的全屏启动偏差为 0。两种全屏入口均能点击单人游戏进入世界列表，1140×720 窗口模式也通过点击和正常关闭。98 项锁定离线 Release 测试通过，3 项忽略，保留 LLVM 调试信息剥离警告。 [测量与命中记录](../../dist/m3-title-center-final.Arg9dZ/runtime/result.json) · [全屏截图](../../dist/m3-title-center-final.Arg9dZ/runtime/after-native/frame.png) · [本地测试包](../../dist/m3-title-center-final.Arg9dZ/release/Minecraft-macOS.zip)

首轮测量期间真实主档和备份 SHA-256 发生变化，来源未确认，两份文件的 CRC 校验通过。测试命令指定了独立存档，窗口日志记录未写盘退出。最终复验的四次启动均正常结束，隔离存档、设置文件及真实主档和备份的前后 SHA-256 一致。 [首轮记录](../../dist/m3-title-center.YeS8Je/runtime/result.json)


在更新的 M5 本地包中复测，四组共 24 项检查通过。原生切换和随设置启动的纵向中心偏差分别为 0.5 和 0 像素，标题及按钮的横向偏差至多 1 像素。两种全屏入口及窗口对照均可进入世界列表并正常退出，真实主档及备份的 SHA-256 校验通过。测量基于游戏可绘制区域。 [复测原始数据](../../dist/m3-title-center-recheck.i7rQeE/runtime/result.json) · [复测截图](../../dist/m3-title-center-recheck.i7rQeE/runtime/after-native/frame.png) · [复测包](../../dist/m3-sky-material.IPyIK2/release/Minecraft-macOS.zip)

## 潜行与半砖台阶

在干地有支撑时，步行和潜行都会自动抬升到可通行的半砖台阶。碰撞检查使用当前姿态的高度和最多 0.6 格的抬升范围。半砖上方留有 1.5 格净空时，松开 Shift 后仍保持下蹲，离开低顶时恢复站立。净空不足和遇到一整格高的台阶时，玩家停在方块边缘。 [Rust 碰撞实现](../../src/player.rs)

Java 26.3 和 MacBook Air M5 对照 5 个台阶场景共 375 刻，姿态和脚下高度逐刻一致，最大水平差约 0.00030 格。旧包的潜行样本卡在半砖前，站立台阶场景在旧回放中会错误送入潜行输入。首次原版窗口在采样中途退出，日志和独立重跑均已保留。 [Java 通过记录](../../dist/m3-sneak-step.pzBZGb/java-retry/result.json) · [Java 首轮](../../dist/m3-sneak-step.pzBZGb/java/result.json) · [旧包测量](../../dist/m3-sneak-step.pzBZGb/baseline/result.json) · [M5 结果](../../dist/m3-sneak-step.pzBZGb/runtime/result.json)

同一候选通过平台边缘、低顶重开、跳跃、涉水和创造飞行回归。98 项锁定离线 Release 测试通过，3 项忽略，保留既有 LLVM 调试信息剥离警告。真实主档和备份 SHA-256 核验一致。斜向台阶和移动碰撞面的组合待验证。本轮的短窗口回放用于行为对照，性能尚未做专项测量。 [跳跃](../../dist/m3-sneak-step.pzBZGb/ground-jump/result.json) · [涉水与飞行](../../dist/m3-sneak-step.pzBZGb/descend/result.json) · [测试包](../../dist/m3-sneak-step.pzBZGb/release/Minecraft-macOS.zip)

## 潜行斜向移动与墙角

干地斜向移动按本刻位移较大的水平轴优先处理碰撞。测试中的角色在柱角沿正确的墙面滑动，经过柱子后继续原来的斜向移动。Java 26.3 与 M5 比较了斜向上半砖及斜向擦过柱角两组共 150 刻，姿态及脚下高度逐刻一致，水平轴最大差约 0.00115 格。柱角案例的 X 轴误差由旧包约 1.234 格降到 0.00016 格。旧包回放只记录 X 和 Y 轴，本轮新增 Z 轴采样。 [Java](../../dist/m3-sneak-diagonal.arzPpP/java/result.json) · [旧包](../../dist/m3-sneak-diagonal.arzPpP/baseline/result.json) · [M5](../../dist/m3-sneak-diagonal.arzPpP/runtime/result.json)

直线台阶、边缘防跌落、低顶姿态及存档重开回归通过。98 项锁定离线 Release 测试通过，3 项忽略。真实主档和备份 SHA-256 一致。多级台阶及移动碰撞面继续待验，本轮未做性能专项。 [测试日志](../../dist/m3-sneak-diagonal.arzPpP/tests.log) · [本地测试包](../../dist/m3-sneak-diagonal.arzPpP/release/Minecraft-macOS.zip)

## 一格高水道与干地匍匐

完全没入水中时，可按冲刺键开始游泳。持续向前时松开冲刺键仍可穿过一格高的水道。在干地一格高的通道内，角色以匍匐姿态移动，离开低顶后恢复站立。匍匐和游泳共用 0.6 格碰撞高度与 0.4 格眼高，第三人称模型插值到水平姿态。 [匍匐截帧](../../dist/m3-swim-tunnel.N70NGK/runtime/first-checkpoint/prone.png)

两组各 60 刻的 Java 26.3 与 M5 对照中，姿态、脚下高度和游泳标志逐刻一致，最大水平偏差约 0.00019 格。首次 Java 夹具延续了上一场景的创造飞行状态，解除飞行后重跑通过。干地低顶检查点保存并在独立进程重开后，位置和匍匐姿态一致，两个保存文件逐字节相同。真实主档和备份的 SHA-256 核验通过。 [Java 首轮](../../dist/m3-swim-tunnel.N70NGK/java/result.json) · [Java 通过记录](../../dist/m3-swim-tunnel.N70NGK/java-retry/result.json) · [M5 结果](../../dist/m3-swim-tunnel.N70NGK/runtime/result.json)

潜行、涉水、创造飞行和跳跃回归通过。98 项锁定离线 Release 测试通过，3 项忽略，现有 LLVM 调试信息剥离警告仍在。抬头浮出水面、斜向游泳、由水进入干燥隧道及第三人称动画与原版逐帧对照待验证。本轮未作性能对照。 [测试日志](../../dist/m3-swim-tunnel.N70NGK/tests.log) · [跳跃回归](../../dist/m3-swim-tunnel.N70NGK/ground-jump/result.json) · [测试包](../../dist/m3-swim-tunnel.N70NGK/release/Minecraft-macOS.zip)

## 抬头上浮与跳跃出水

抬头游泳时，上浮推力取决于头顶方向对应的方块格是否含水。眼睛越过水面后，角色可以在身体仍接触水时保持泳姿。按住跳跃冲出水面时，最后一刻水中移动用水阻，下一刻恢复站姿并延续空中冲刺。首轮 M5 回放复现抬头提前停止上浮以及出水姿态晚一刻，原始样本可供复查。 [首轮 M5 结果](../../dist/m3-swim-surface.O8olbT/pilot/result.json)

最终两组共 120 刻的 Java 26.3 与 M5 对照中，眼睛出水时刻、姿态和游泳标志逐刻一致，最大坐标分量偏差为 0.00029 格。抬头组第 27 刻眼睛离水，随后保持游泳直至停止前进。跳跃组第 20 刻眼睛离水，第 21 刻结束游泳，第 22 刻恢复站姿。水道和干地匍匐存档重开回归通过，真实主档和备份的 SHA-256 一致。本轮未做性能对照。 [Java 参考](../../dist/m3-swim-surface.O8olbT/java-stable/result.json) · [M5 结果](../../dist/m3-swim-surface-final.nDfk2t/runtime/result.json) · [测试包](../../dist/m3-swim-surface-final.nDfk2t/release/Minecraft-macOS.zip)

## 从水中进入干地低顶

游泳上升时先检查角色能抬到的高度，再处理向前移动。这样脚在同一刻抬过岸沿时，角色能以泳姿进入一格高的通道。离水后，当前净空继续要求匍匐。若在到达入口前已经站起，低顶会挡住角色。 [Java 原始记录](../../dist/m3-swim-bank.dQ6w1s/java-entry/result.json) · [旧包卡在岸边的记录](../../dist/m3-swim-bank.dQ6w1s/entry-pilot/result.json)

三组场景共 180 刻通过 MacBook Air M5 和 Java 26.3 对照。覆盖开阔岸边登陆、站姿在低顶前受阻，以及保持低姿态进入干地通道。三组姿态、游泳标志及眼睛是否没入水中逐刻一致，最大坐标分量差约 0.00023 格。同时通过原有水道、抬头上浮、跳跃出水和低顶存档重开回归。98 项锁定离线 Release 测试通过，3 项忽略。真实主档和备份 SHA-256 一致。本轮未测性能。 [M5 原始结果](../../dist/m3-swim-bank-final.hvbW6U/runtime/result.json) · [测试日志](../../dist/m3-swim-bank-final.hvbW6U/tests.log) · [测试包](../../dist/m3-swim-bank-final.hvbW6U/release/Minecraft-macOS.zip)

## 半砖、树叶与水的天空光

密闭竖井里，下半砖所在格接到 15 级天空光，但会挡住向下的直射光。上半砖和双层半砖从顶部挡光。橡树叶和静止水源所在格为 14，下面两格为 13 和 12。Java 暂停游戏刻以固定水和树叶，确认光照读数稳定后采样。 [Java 26.3 记录](../../dist/m3-sky-material.IPyIK2/java/result.json)

M5 对照五种材料的 30 个测量值，换回下半砖后再次读到相同结果。上下半砖互换使邻近区块重新生成网格。独立进程重开后重做整组操作，最终存档逐字节一致。开口、玻璃、封闭竖井回归及真实主档和备份的 SHA-256 核验通过。98 项离线 Release 测试通过，3 项忽略。 [材料对照](../../dist/m3-sky-material.IPyIK2/runtime/result.json) · [重开](../../dist/m3-sky-material.IPyIK2/reopen/result.json) · [旧场景回归](../../dist/m3-sky-material.IPyIK2/regression/result.json)

M5 连续编辑的 12 秒短测中，网格累计时间增加约 5.2%，帧循环 p99 从 46.31 ms 增至 46.88 ms。该短测覆盖竖井材料变更和连续编辑。构建保留既有 LLVM 调试信息剥离警告。 [基准与原始数据](../../BENCHMARKS.md#半砖天空光遮挡短测) · [本地测试包](../../dist/m3-sky-material.IPyIK2/release/Minecraft-macOS.zip)

## 跨区块半砖的侧向遮光

Java 26.3 的四组实测中，两块半砖同向时，天空光与红石灯均沿通道依次读到 15、14、13、12。两块半砖一上一下时，两种光照均读到 15、14、0、0。RustCraft 旧实现的灯光在错位接缝后仍有 13、12 级。两个传播过程现在共用半砖形状判断。灯光队列携带访问时读到的方块状态，省去再次读取。 [Java 原始结果](../../dist/m3-slab-light.YprGMS/java/result.json) · [旧实现失败日志](../../dist/m3-slab-light.YprGMS/baseline.log)

MacBook Air M5 的签名包通过四组组合及恢复同向半砖的 40 个光照读数。独立进程重开后重复通过，最终 v53 存档字节一致，真实主档和备份的 SHA-256 核验通过。既有灯具和天空光回归通过，锁定离线 Release 测试 99 项通过、3 项忽略。 [游戏回放](../../dist/m3-slab-light.YprGMS/verified/result.json) · [存档重开](../../dist/m3-slab-light.YprGMS/reopen/result.json) · [灯具回归](../../dist/m3-slab-light.YprGMS/lamp-regression/result.json) · [天空光回归](../../dist/m3-slab-light.YprGMS/sky-regression/result.json) · [Release 日志](../../dist/m3-slab-light.YprGMS/tests.log)

首轮截图的亮度取样随半砖朝向改变了所测表面，复测将镜头转向同一块石墙。封住接缝前后，固定区域的平均灰度从 75.53 降至 5.40，恢复通光后回到 75.53。半砖模型自身仍使用固定面亮度，后续需使用环境光并与原版截图对照。本轮未做性能测试，构建仍有既有 LLVM 调试信息剥离警告。 [首轮图像校验](../../dist/m3-slab-light.YprGMS/runtime/result.json) · [通光截图](../../dist/m3-slab-light.YprGMS/verified/slab-open.png) · [遮光截图](../../dist/m3-slab-light.YprGMS/verified/slab-sealed.png) · [本地测试包](../../dist/m3-slab-light.YprGMS/release/Minecraft-macOS.zip)

## 半砖表面的环境光

半砖外侧面读取相邻格的世界光照，缩进半格的水平面读取本格光照。两者复用普通方块的亮度曲线。在同一封闭石室里，Java 26.3 与 M5 连续切换上下半砖和红石灯，五个阶段的天空光与方块光读数均一致。 [Java 原始记录](../../dist/m3-slab-surface.5MZTGD/java-retry/result.json) · [M5 实测](../../dist/m3-slab-surface.5MZTGD/runtime/result.json)

旧包的半砖木面在开关灯前后亮度相同。新包下半砖在点亮时平均灰度为 100.33，熄灭后为 7.65，再次熄灭得到相同读数。上半砖对应 94.33 和 7.09。Java 对应区域为 74.62、8.53 和 71.20、8.11。暗处响应得到恢复，亮处仍存在可测的观感差异。该对照覆盖红石灯开关，半砖表面在自然天空光下的观感待单独实测。 [旧包失败记录](../../dist/m3-slab-surface.5MZTGD/baseline/result.json) · [M5 截图](../../dist/m3-slab-surface.5MZTGD/runtime-preview.png)

99 项锁定离线 Release 测试通过，3 项忽略。跨区块半砖遮光与竖井材料回归通过，真实主档和备份的 SHA-256 核验通过。首轮 Java 夹具误用了当前版本不存在的界面选项，移除该调用后五阶段均通过，首轮日志已保留。本轮未做性能对照，构建保留既有 LLVM 调试信息剥离警告。 [首轮 Java 日志](../../dist/m3-slab-surface.5MZTGD/java/process.log) · [回归](../../dist/m3-slab-surface.5MZTGD/seam-regression/result.json) · [构建测试](../../dist/m3-slab-surface.5MZTGD/tests.log) · [本地测试包](../../dist/m3-slab-surface.5MZTGD/release/Minecraft-macOS.zip)

## 跨区块水流与天空光

在单格竖井夹具中，水第 6 刻越过 X79/80 区块边界，井内五个测点从 15 级直射光降为 14、13、12、11、10。第 26 刻移除水源后，天空光随水逐格退去，到第 51 刻恢复 15 级。Java 26.3 与 M5 在 23 个采样时点的六处水状态和六处天空光读数全部一致，现有水流及光照规则通过此场景。 [Java 采样](../../dist/m3-water-sky.QN2xKj/java-exact/result.json) · [M5 原始结果](../../dist/m3-water-sky.QN2xKj/verified/result.json)

第 26 刻保存的 v53 副本保留三条待执行的水流更新。独立进程重开后，剩余采样时点与连续运行一致，最终存档逐字节相同。M5 井内固定截图区域在退水后逐像素恢复。真实主档与备份的 SHA-256 核验通过，99 项离线 Release 测试通过、3 项忽略。本轮未做性能对照，构建保留既有 LLVM 调试信息剥离警告。开放河流、含水方块的光照和原版水面像素观感仍待对照。 [水流截图](../../dist/m3-water-sky.QN2xKj/verified/full/water-sky-flowing.png) · [退水截图](../../dist/m3-water-sky.QN2xKj/verified/full/water-sky-drained.png) · [构建测试](../../dist/m3-water-sky.QN2xKj/tests.log) · [本地测试包](../../dist/m3-water-sky.QN2xKj/release/Minecraft-macOS.zip)

## 普通熔炉与高炉照明

普通熔炉和高炉的四个朝向均在燃烧时发出 13 级方块光，熄灭后撤销光源。在封闭通道内用一根木棍实测，两类炉子均于第 1 刻点亮，高炉在第 51 刻熄灭，普通熔炉在第 101 刻熄灭。燃烧时距炉体 1、3、6 格的光照分别为 12、10、7，其中第三格跨越区块边界。M5 和 Java 26.3 的七个采样时点均一致。候选只在亮态变化时刷新测试中的相邻区块网格。 [Java 结果](../../dist/m3-furnace-light.xHT2Sd/java/result.json) · [旧实现复现](../../dist/m3-furnace-light.xHT2Sd/baseline-retry.log) · [M5 原始结果](../../dist/m3-furnace-light.xHT2Sd/runtime/result.json)

第 25 刻保存后独立进程启动，两座炉子在推进下一刻前即恢复邻格光照，并在与连续运行相同的时点熄灭。最终 v53 存档逐字节一致，真实主档和备份 SHA-256 校验通过。普通熔炉通道的固定画面区域在暗、亮、熄灭阶段的平均灰度分别为 5.56、39.84、5.56，重开后恢复到 39.84。红石灯、红石矿及熔炼回归通过，锁定离线 Release 测试通过 100 项，3 项忽略。原版像素观感和性能尚待专项测试，构建保留既有 LLVM 调试信息剥离警告。 [点亮截图](../../dist/m3-furnace-light.xHT2Sd/runtime/full/furnace-light-burning.png) · [灯具回归](../../dist/m3-furnace-light.xHT2Sd/lamp-regression/result.json) · [采掘及熔炼回归](../../dist/m3-furnace-light.xHT2Sd/ore-smelting-regression/result.json) · [测试日志](../../dist/m3-furnace-light.xHT2Sd/tests.log) · [本地测试包](../../dist/m3-furnace-light.xHT2Sd/release/Minecraft-macOS.zip)

## 温带成年牛与小麦吸引

Java 26.3 实测草方块符合生成条件、石头地面不符合，成年牛碰撞体为 0.9×1.4 格。平地场景中，手持小麦可吸引牛接近。RustCraft 接入温带成年牛，使用相同碰撞体尺寸，检查直射天空光、净空和液体后在附近已加载区块尝试成群生成。牛会闲逛并响应小麦，遇到方块及其他牛会停止或滑沿允许的方向。自然群组的距离、数量限制及寻路是当前实现，原版各群系的产量、路径与动画时序仍待对照。 [Java 26.3 记录](../../dist/m3-cow.H3RZ75/java-retry/result.json)

MacBook Air M5 的签名窗口从无牛的 v53 隔离档生成了 8 只牛。平地对照中，空手时初始牛留在起点附近。按数字键 2 切到小麦后，它从 X79.5 走到 X84，停在距玩家 2.5 格处。正常关窗保存 v55 后，在独立进程恢复牛的位置和动画状态，继续手持小麦，首只牛仍停在同一位置。实测以合成 AppKit 输入控制窗口，遇到失焦暂停则通过「回到游戏」重新开始采样。 [M5 四组测试](../../dist/m3-cow.H3RZ75/final/focus/result.json) · [实机截图](../../dist/m3-cow.H3RZ75/final/focus/wheat/frame.png)

锁定离线 Release 测试通过 101 项，3 项忽略。真实主档与备份 SHA-256、测试档 CRC、签名及 ZIP 校验通过。旧版读取器不支持含牛的 v55 文件。首轮 Java 夹具用了错误的实体注册类，首轮 M5 脚本错误地限制生成海拔，另两轮窗口因失焦暂停而失败，原始记录均保留。本轮尚未实现挤奶、繁殖、战斗和掉落，也未做规模性能对照。 [Java 编译日志](../../dist/m3-cow.H3RZ75/java/process.log) · [首轮 M5 记录](../../dist/m3-cow.H3RZ75/runtime/result.json) · [失焦记录](../../dist/m3-cow.H3RZ75/final/active/result.json) · [测试日志](../../dist/m3-cow.H3RZ75/final/tests.log) · [本地测试包](../../dist/m3-cow.H3RZ75/final/release/Minecraft-macOS.zip)

## 成年牛挤奶与 v56 存档

Java 26.3 与 MacBook Air M5 在四种物品结果上一致。生存模式下，单个空桶原地换成奶桶，三个空桶消耗一个并添加一个奶桶，满背包时奶桶掉到地上。创造模式下，连续挤两次保留空桶数量，物品栏只新增一个奶桶。M5 的玻璃遮挡及超出当前生存交互距离的用例均保留空桶。Java 幼年牛拒绝挤奶已有参考，RustCraft 当前候选覆盖成年牛。两端的精确距离边界、奶桶饮用和状态效果仍待验证或实现。 [Java 结果](../../dist/m3-cow-milk.knrEcV/java/result.json) · [M5 七组结果](../../dist/m3-cow-milk-recheck.3Pbh7U/runtime/result.json)

正常关窗后，独立启动从 v56 恢复快捷栏内的奶桶。七组均核对了存档格式、CRC 与写入前的备份，用户主档和备份 SHA-256 在测试前后一致。首轮窗口用例的单桶数量使用了非规范存储值 `1`，触发 `invalid hotbar`，随后窗口进入选项菜单。改用隐含单件的 `0` 后，原签名候选通过七组测试。离线锁定 Release 构建的测试为 101 项通过、3 项忽略。本轮没有专项性能采样。 [原始失败日志](../../dist/m3-cow-milk.knrEcV/final/runtime/single/process.log) · [复测命令](../../dist/m3-cow-milk-recheck.3Pbh7U/runtime-command.txt) · [测试日志](../../dist/m3-cow-milk.knrEcV/final/tests.log) · [本地测试包](../../dist/m3-cow-milk.knrEcV/final/release/Minecraft-macOS.zip)

## 牛的喂养繁殖与 v57 存档

本机 Java 26.3 的隔离世界通过七项对照。用小麦喂成年牛后进入 600 刻的繁殖状态，重复喂养和冷却期喂养均保留小麦，创造模式喂养也保留小麦。两头牛配对后出生一头幼牛，双亲进入冷却，幼牛在剩余 12,000 刻时吃一份小麦后剩余 10,800 刻。首轮参考记录了两头成年牛在同次采样中的冷却读数相差一刻，复测依据两头牛各自的合法范围及最多一刻差异。 [Java 七项采样](../../dist/m3-cow-feeding.Cg31bQ/java/result.json) · [首轮采样](../../dist/m3-cow-feeding.j2GkCY/java/result.json)

M5 签名窗口八组通过，覆盖生存重复喂养、创造喂养、冷却拒绝、幼牛喂养、幼牛拒绝挤奶、配对保存、独立重开后出生及幼牛成熟。第 34 刻关闭窗口，在新进程载入 v57 后出生一头幼牛，双亲进入冷却。窗口加载了温带幼牛贴图，幼牛有独立模型和较小碰撞体。七组成年牛挤奶在同包复跑通过。锁定离线 Release 测试 102 项通过、3 项忽略。测试档 CRC、单轮备份、用户主档与备份 SHA-256、包签名及 ZIP 校验均通过。首轮存档单测漏加载生物所在区块，保留失败日志。 [M5 八组记录](../../dist/m3-cow-lifecycle.cysCtz/runtime/result.json) · [幼牛截图](../../dist/m3-cow-lifecycle.cysCtz/runtime/calf/frame.png) · [挤奶回归](../../dist/m3-cow-lifecycle.cysCtz/milk-regression/result.json) · [首轮失败日志](../../dist/m3-cow-lifecycle.yMcOBy/tests.log) · [构建与测试日志](../../dist/m3-cow-lifecycle.cysCtz/tests.log) · [本地测试包](../../dist/m3-cow-lifecycle.cysCtz/release/Minecraft-macOS.zip)

当前配对使用平面移动和本地避障。原版寻路、跨障碍配对的逐刻行为、红心粒子、动物声音和规模性能待验证或补齐。繁殖会产生经验，经验数量分布尚未与原版比较。

## 奶桶饮用与 v58 状态效果

Java 26.3 的隔离客户端通过七项对照。原版实体的物品使用更新在第 31 刻保留奶桶及两种效果，第 32 刻完成饮用。生存模式获得一个空桶，创造模式保留奶桶，两者都会清除效果且饱食度、饱和度保持原值。首轮实时步进存在采样竞态，最终用例在原版集成服务端逐次执行真实物品使用更新。 [Java 最终记录](../../dist/m3-milk-drink.A0n6EX/java/result.json) · [首轮记录](../../dist/m3-milk-drink.DFjEa8/java/result.json)

M5 签名候选通过五组窗口操作，覆盖生存和创造模式饮用、松开右键、切换快捷格及独立重开。两个中断用例均记录饮用开始和结束，奶桶与效果保留。松手后关窗时效果剩余 566 刻，独立启动后继续计时并在下一次关窗保存为 532 刻。隔离档校验了 CRC 及写入前备份。测试前后用户主档和备份的 SHA-256 一致。 [M5 原始数据](../../dist/m3-milk-use.TFJswn/runtime/result.json) · [复测命令](../../dist/m3-milk-use.TFJswn/runtime-command.txt) · [本地测试包](../../dist/m3-milk-use.TFJswn/release/Minecraft-macOS.zip)

v58 保存速度和缓慢的等级与剩余时间，并接入基础地面移动。M5 的效果来自隔离档预设。游戏内赋予效果的入口、效果栏、其他效果和原版饮用音效仍待开发，移动属性和饮用画面的精确原版对照仍待实测。锁定离线 Release 测试 103 项通过、3 项忽略，同包四组进食及粒子回归通过。本轮未运行专项性能测试，构建保留既有 LLVM 调试信息剥离警告。 [Release 测试](../../dist/m3-milk-use.TFJswn/tests.log) · [进食回归](../../dist/m3-milk-use.TFJswn/food-regression/result.json) · [构建日志](../../dist/m3-milk-use.TFJswn/build.log)

## 单人效果指令与 v59

游戏默认关闭指令执行。玩家可在「选项 → 世界规则」打开「允许指令」，再按 `/` 输入 `/effect give @s speed 30 0`、`/effect give @s slowness infinite` 或 `/effect clear`。支持单人目标 `@s`、`@p`、`@a`，时长 1–1000000 秒或 `infinite`，等级参数 0–255，末尾 `true` 隐藏图标。没有开启权限时，提交指令只显示错误提示。Java 26.3 通过七项对照，覆盖权限拒绝、默认值、隐藏图标、参数上限、无限时长与清除。最初截帧发生在世界载入中，最终样本等待可操作场景。 [Java 对照](../../dist/m3-effect-command.idvp8v/java/result.json) · [原版 HUD](../../dist/m3-effect-command.idvp8v/java/effect-hud.png)

M5 八组通过，包含设置界面开启权限并保存、关闭权限时拒绝、非法参数、同时显示两种图标、隐藏、单独清除、到期与独立重开。两张可见图标在指定采样点与本机 JAR 原素材逐像素相同，图标与原版截图使用同一逻辑位置。v59 保存隐藏与无限时长，普通有限效果继续使用 v58。隔离档读写、备份、用户主档及备份 SHA-256、签名与 ZIP 校验均通过。锁定离线 Release 为 104 项通过、3 项忽略。 [M5 记录](../../dist/m3-effect-recheck.KLvGMW/runtime/result.json) · [本机 HUD](../../dist/m3-effect-recheck.KLvGMW/runtime/both/frame.png) · [Release 测试](../../dist/m3-effect-use.7rkhSi/tests.log) · [本地测试包](../../dist/m3-effect-use.7rkhSi/release/Minecraft-macOS.zip)

多层效果的覆盖恢复、将到期的图标闪烁、效果粒子、其他目标选择器和效果类型仍待补齐。

## 同种效果叠加与 v60 存档

Java 26.3 的九组逐刻测试覆盖强效果临时覆盖、弱效果继续计时、多层依次恢复、同等级续时、等时到期与无限弱效果复原。有限的强效果结束时，游戏恢复仍有效的下一层及其图标显示状态。对照中，持续 20 刻的速度 II 结束后，原先剩余 100 刻的速度 I 恢复为 80 刻。 [Java 九组结果](../../dist/m3-effect-layers.nxYyHO/java/result.json)

M5 的三组窗口测试使用正常指令输入、关窗及独立重开。第二级速度剩 23 刻时关闭窗口，v60 保存了隐藏的强效果和被覆盖的无限速度 I。独立重开后，速度 I 和原版图标恢复。清除指令会移除活跃和被覆盖的全部层级。两组奶桶回归共 10 项通过，分别覆盖单层及多层效果的饮用、打断、换格和重开。 [M5 三组结果](../../dist/m3-effect-layer-use.chpRJj/runtime/result.json) · [图标复原截图](../../dist/m3-effect-layer-use.chpRJj/runtime/layer-reopen/frame.png) · [单层回归](../../dist/m3-effect-layer-use.chpRJj/milk-regression/result.json) · [多层回归](../../dist/m3-effect-layer-use.chpRJj/milk-layered/result.json)

v58 和 v59 的单层数据沿用存档读取路径，存在被覆盖的效果时写入 v60。读档校验等级顺序、层数和计时。用户主档和备份的 SHA-256 前后一致。锁定离线 Release 107 项通过、3 项忽略。JAR 图标、候选源码和包均可从测试记录追溯。到期闪烁和效果粒子待补齐。本轮未采样专项性能。 [Release 日志](../../dist/m3-effect-layer-use.chpRJj/tests.log) · [本地测试包](../../dist/m3-effect-layer-use.chpRJj/release/Minecraft-macOS.zip)

## 奶桶饮用音效

Java 26.3 隔离客户端通过八项对照。客户端声音监听器在第 9、13、17、21、25、29 和 32 刻收到 `entity.generic.drink`，分类为玩家，基础音量 0.5，音高在 0.9 至 1.0 之间。 [Java 结果](../../dist/m3-milk-audio.eyTKjT/java/result.json)

MacBook Air M5 的签名候选通过八组窗口回放。生存和创造饮用复现七次触发，松开右键或换格后停止触发，独立重开不重放未完成的饮用。总音量和玩家分类分别静音时仍完成物品使用，所有音效均被抑制。半音量将增益从 0.50 降至 0.25。记录包含资产索引中 `sounds.json` 和 `random/drink.ogg` 的原始 SHA-256，以及实际播放用例的 Rodio 输出流进度。扬声器录音和端到端延迟待测。 [M5 原始结果](../../dist/m3-milk-audio-use.yrrXVX/runtime/result.json) · [复测命令](../../dist/m3-milk-audio-use.yrrXVX/runtime-command.txt)

各隔离世界正常关窗保存，存档 CRC、写入前备份及测试前后的用户主档和备份 SHA-256 均通过核验。锁定离线 Release 107 项通过、3 项忽略，签名和 ZIP 校验通过。此次无专项性能采样，构建保留既有的调试信息剥离警告。 [Release 日志](../../dist/m3-milk-audio-use.yrrXVX/tests.log) · [构建日志](../../dist/m3-milk-audio-use.yrrXVX/build.log) · [源文件哈希](../../dist/m3-milk-audio-use.yrrXVX/source.sha256) · [本地测试包](../../dist/m3-milk-audio-use.yrrXVX/release/Minecraft-macOS.zip)

## 迅捷与迟缓药水及 v61 存档

Java 26.3 隔离世界通过八项。烈焰粉供能后，水瓶和地狱疣在酿造开始后的第 400 刻产出粗制药水，再加入糖得到迅捷药水。满饱食度可以开始饮用，松手打断保留药水。第 32 刻完成使用，生存模式返还玻璃瓶并赋予 3600 刻速度 I，创造模式保留迟缓药水并赋予 1800 刻缓慢 I。两种效果可以同时存在。 [Java 结果](../../dist/m3-potion-reference.B6mbg4/java/result.json)

Rust 先接入两种普通药水和玻璃瓶的目录条目、手持与快捷栏图标、饮用、音效和状态效果。M5 从预装药水的测试档通过五组窗口回放，覆盖生存使用、创造保留、松开、换格和独立重开。生存关窗时速度尚余 3579 刻，独立重开后继续计时至 3545 刻，玻璃瓶仍在原格。两种模式完成饮用均触发七个声音事件，同包另外通过八组多层效果奶桶及音量回归。记录包含原版瓶身、液体层和玻璃瓶贴图的 SHA-256。测试截图覆盖手持、快捷栏与效果 HUD，精确视觉对照待测。 [M5 五组结果](../../dist/m3-potion-use.R8UhSo/runtime/result.json) · [手持截图](../../dist/m3-potion-use.R8UhSo/runtime/creative/frame.png) · [奶桶回归](../../dist/m3-potion-use.R8UhSo/milk-regression/result.json)

v61 为含两种药水或玻璃瓶的档案版本。测试核对通过存档 CRC、写入前备份及用户主档和备份的前后 SHA-256。锁定离线 Release 109 项通过、3 项忽略，早期存档测试的编译与错误类型断言失败均保留原始日志。本轮无专项性能采样，包保留既有的调试信息剥离警告。生存制药所需的取水、酿造台及原料获取仍待接入。 [Release 日志](../../dist/m3-potion-use.R8UhSo/tests.log) · [早期编译日志](../../dist/m3-potion-use.xjFzpu/tests.log) · [早期断言日志](../../dist/m3-potion-use.FrFUIc/tests.log) · [本地包](../../dist/m3-potion-use.R8UhSo/release/Minecraft-macOS.zip)

## 玻璃瓶取水与 v62 存档

Java 26.3 隔离客户端通过 11 项测试。工作台用 V 形排列的三块玻璃制作三个玻璃瓶。单个玻璃瓶原位换成水瓶，成组使用时消耗一只玻璃瓶并把水瓶放入物品栏，背包满时水瓶掉在地上。水源与含水树叶保留水，一级流动水无法装瓶。创造模式连续向同一水源装瓶两次，保留三只空瓶并添加一只水瓶。炼药锅取水和倒水各改变一级水位，装满后拒绝继续倒水。饮用水瓶耗时 32 刻，保留状态效果、饱食度和饱和度。原版工作台配方的 JAR 路径和 SHA-256 保存在 M5 结果中。 [Java 结果](../../dist/m3-water-bottle-java.4PB13p/java/result.json)

MacBook Air M5 签名候选通过 12 组窗口回放。工作台实际摆放三块玻璃并取出三只玻璃瓶，验证水源、含水树叶、流动水、单只和成组取水、满背包掉落、创造模式重复取水、炼药锅取水和倒水、水瓶饮用及独立重开。v62 保存玩家物品栏或掉落物中的水瓶。测试校验 CRC 和备份，用户主档和备份 SHA-256 前后一致。同包五组迅捷及迟缓回归通过。首轮夹具缺少姿态字段，次轮在自动存档后错误地要求备份仍是启动档，两份原始记录已保留。 [M5 结果](../../dist/m3-water-bottle-use.FHulcc/runtime-final/result.json) · [药水回归](../../dist/m3-water-bottle-use.FHulcc/potion-regression/result.json) · [首轮记录](../../dist/m3-water-bottle-use.FHulcc/runtime/result.json) · [次轮记录](../../dist/m3-water-bottle-use.FHulcc/runtime-verified/result.json)

锁定离线 Release 109 项通过、3 项忽略，签名与 ZIP 校验通过。取水和倒水音效、酿造台、原料获取及专项性能待补。 [测试日志](../../dist/m3-water-bottle-use.FHulcc/tests.log) · [复测命令](../../dist/m3-water-bottle-use.FHulcc/runtime-final-command.txt) · [本地测试包](../../dist/m3-water-bottle-use.FHulcc/release/Minecraft-macOS.zip)

## 酿造台与 v63 存档

Java 26.3 六项对照通过，覆盖烈焰粉提供 20 次燃料、开始消耗一次、三瓶共用一份原料、从第 200 刻的方块实体存档恢复、取消酿造以及糖和发酵蛛眼的转化结果。Rust 接入了这三条配方、酿造界面、工作台配方和烈焰棒分解。锁定离线测试确认中途快照可恢复且无效燃料数据被拒绝。 [Java 记录](../../dist/m3-brewing-java.XuBjXg/java/result.json) · [Release 测试](../../dist/m3-brewing-use.RixrKC/tests.log)

M5 在窗口里从快捷栏放入三瓶水、地狱疣和烈焰粉，关闭窗口保存后独立重开，得到三瓶粗制药水。前后快照核验 CRC、槽位、进度、剩余燃料及备份，用户主档与备份哈希前后一致。转化迅捷和迟缓已有 Java 对照，Rust 从原料到这两种成品的窗口回放仍待补。材料自然获取、漏斗、比较器、世界中的瓶架占位和酿造音效也待接入。 [M5 原始结果](../../dist/m3-brewing-use.RixrKC/runtime/result.json)

## 第一人称饮用与容器单页背包

第一人称饮用以瓶口定位，抬手时瓶身旋转，瓶口移到屏幕下方中央的嘴部位置。M5 重放正常饮用、创造饮用、松手、换格、重开及动作截帧共六组。第三人称的药水手持与动作待补。 [药水回放](../../dist/m3-drink-single-page.3w0hro/potion/result.json) · [饮用截图](../../dist/m3-drink-single-page.3w0hro/potion/pose/frame.png)

容器面板同时显示 6 排 × 11 列玩家储物格和下方居中的 10 格快捷栏，较矮的窗口使用能容纳完整面板的比例。工作台、小箱子和大箱子逐格检查边框，并经窗口操作把第 66 格的铁镐移到第十快捷格，验证耐久与保存。酿造台也通过同一候选的关闭与独立重开。锁定离线 Release 110 项通过，3 项忽略。本轮未运行专项性能采样，构建保留既有调试信息剥离警告。 [容器回放](../../dist/m3-drink-single-page.3w0hro/containers/result.json) · [大箱子截图](../../dist/m3-drink-single-page.3w0hro/containers/double-chest-extension/window.png) · [酿造复验](../../dist/m3-drink-single-page.3w0hro/runtime/result.json) · [本地测试包](../../dist/m3-drink-single-page.3w0hro/release/Minecraft-macOS.zip)

全套背包回放的 17 个窗口进程均正常退出，交互和存档断言已走完。最后的图像断言沿用了四项铁类搜索结果的旧预期。按当前目录的六个匹配项对同一批原始截图复验通过。保留失败状态和后续图像结果。 [完整回放](../../dist/m3-drink-single-page.3w0hro/backpack-regression/result.json) · [图像复验](../../dist/m3-drink-single-page.3w0hro/backpack-image-recheck/result.json)

## 低位药水姿态与第三人称持瓶

第一人称饮用时，瓶子位于右下方，瓶底朝右，瓶口朝左上。M5 的 1140 × 720 像素窗口在饮用时测得瓶塞最高点从待机的第 400 行降至第 541 行，可见药液的横向中心比瓶塞靠右约 43 像素。 [截图](../../dist/m3-potion-tilt-right.tSLdo4/runtime/pose/preview.png) · [像素测量](../../dist/m3-potion-tilt-right.tSLdo4/pose-image-result.json)

Java 26.3 的第三人称参考包含前后各一组静止和饮用画面，采样时剩余使用时间为 21 刻，手臂仍接近待机姿势。Rust 版本按用户反馈添加显式抬臂，手腕固定瓶身尺寸，并将瓶口朝向角色嘴部。两种视角均在 M5 通过窗口回放。 [原版参考](../../dist/m3-third-person-drink.L4Cw5t/java/result.json) · [第三人称截图](../../dist/m3-potion-tilt-right.tSLdo4/runtime/third-person-comparison.png)

最终候选的八组 M5 窗口回放通过，覆盖三种视角、饮用完成、松手和换格中断及独立重开，用户主档和备份的哈希一致。锁定离线 Release 111 项通过、3 项忽略。保留了上一版未收到换格用例右键触发的记录。此次未做专项性能测量。 [M5 回放](../../dist/m3-potion-tilt-right.tSLdo4/runtime/result.json) · [前一版失败](../../dist/m3-low-potion-drink.YtxiwO/runtime/result.json) · [Release 测试](../../dist/m3-potion-tilt-right.tSLdo4/tests.log) · [本地测试包](../../dist/m3-potion-tilt-right.tSLdo4/release/Minecraft-macOS.zip)

### 拉近瓶身并显示开瓶动作

第一人称饮用改用靠近相机的开瓶模型，瓶身继续从右下方斜入。模型复用药水贴图，玻璃瓶颈上方的瓶塞从正反面和挤出侧面裁除。M5 新旧饮用截图同为 1140 × 720 像素，固定区域的瓶塞色像素从 2445 降为 0，可见药液色像素从 6841 增至 7919。 [画面对比](../../dist/m3-uncorked-potion.oRxrvn/runtime/pose/comparison.png) · [像素校验](../../dist/m3-uncorked-potion.oRxrvn/pose-image-result.json)

M5 六组窗口回放通过，覆盖第一人称截帧、两种模式饮用、松手和换格打断及独立重开。用户主档与备份的哈希一致。锁定离线 Release 112 项通过、3 项忽略。 [窗口记录](../../dist/m3-uncorked-potion.oRxrvn/runtime/result.json) · [Release 测试](../../dist/m3-uncorked-potion.oRxrvn/tests.log) · [本地测试包](../../dist/m3-uncorked-potion.oRxrvn/release/Minecraft-macOS.zip)

## 新世界的生存与创造选择

单人游戏界面在「创建新的世界」下方显示模式切换。初始选择为生存，确认创建后按该模式初始化物品栏，并将模式写入当前存档的设置文件。已有世界的列表显示读取到的实际模式。双击空格在创造中切换飞行，生存中仍按普通跳跃处理。此候选沿用单世界槽位。 [生存选项截图](../../dist/m3-new-world-mode.h0VFuA/runtime-final/survival/menu.png) · [创造选项截图](../../dist/m3-new-world-mode.h0VFuA/runtime-final/creative/menu.png)

MacBook Air M5 通过五组窗口回放，覆盖取消创建、两种模式创建与独立重开。测试核对了起始快捷栏、飞行状态、设置、存档 CRC 和重开时的备份，用户主档与备份的哈希前后一致。首轮创造重开脚本重复双击空格，关闭了已保存的飞行，最终夹具只在创建后发送双击空格。112 项锁定离线 Release 测试通过、3 项忽略。 [最终回放](../../dist/m3-new-world-mode.h0VFuA/runtime-final/result.json) · [首轮记录](../../dist/m3-new-world-mode.h0VFuA/runtime/result.json) · [Release 测试](../../dist/m3-new-world-mode.h0VFuA/tests.log) · [本地测试包](../../dist/m3-new-world-mode.h0VFuA/release/Minecraft-macOS.zip)

## 甘蔗、制糖与 v64 存档

Java 26.3 的九项隔离世界用例验证了干燥地块拒绝种植、临水沙地种植、长高所需的随机刻、三格的自然生长上限、掉落、骨粉无效、失去水源后瓦解以及一根甘蔗合成一份糖。本地 JAR 中的物品贴图、方块贴图、模型、掉落表和配方的 SHA-256 记录在 M5 回放结果中。 [Java 实测](../../dist/m3-sugar-cane-java.SMW9wv/java/result.json) · [资源哈希](../../dist/m3-sugar-cane.NMJjyY/runtime-final/result.json)

新世界使用生成器 7，在临水的沙岸生成甘蔗。已存世界继续使用各自的生成器版本。v64 可保存甘蔗及其生长年龄。M5 四组窗口回放覆盖临水种植、干地拒绝、采收上段并保留底段、捡起后在背包合成糖、关窗与独立重开。真实主档与备份哈希一致。同包五组新世界模式回归通过。 [背包实拍](../../dist/m3-sugar-cane.NMJjyY/runtime-final/harvest/frame.png) · [窗口记录](../../dist/m3-sugar-cane.NMJjyY/runtime-final/result.json) · [模式回归](../../dist/m3-sugar-cane.NMJjyY/mode-regression/result.json)

候选构建锁定离线 Release 113 项通过、3 项忽略。额外地形测试验证生成器 6 和 7，并核对流式区块内外读出的甘蔗一致。Rust 当前同步处理失去支撑，Java 用例触发了方块的计划刻，精确时序与其他原版地块仍待验证。本轮保留了错误使用 v63 夹具以及采收后未走近掉落物的记录。 [测试日志](../../dist/m3-sugar-cane.NMJjyY/tests.log) · [地形测试](../../dist/m3-sugar-cane.NMJjyY/terrain-test.log) · [夹具失败](../../dist/m3-sugar-cane.NMJjyY/runtime/result.json) · [拾取失败](../../dist/m3-sugar-cane.NMJjyY/runtime-v64/result.json) · [本地测试包](../../dist/m3-sugar-cane.NMJjyY/release/Minecraft-macOS.zip)

### 采收所得的糖酿成迅捷药水

同一签名包在 MacBook Air M5 完成三次独立启动。用例从采收回放的隔离存档复制背包中实际合成的糖，并在副本预装三瓶粗制药水和酿造台燃料。玩家在窗口内把糖放入原料槽。第一次关窗保存了 382 刻进度和 18 次剩余燃料。重开后，酿造台消耗一份糖，产出三瓶迅捷药水。再次重开取出并饮用一瓶，返还玻璃瓶，瓶架保留另外两瓶。关闭窗口时速度 I 剩余 3584 刻，原版对照的初始持续时间为 3600 刻。 [窗口回放](../../dist/m3-sugar-brewing.dHp8W5/runtime/result.json) · [成品截图](../../dist/m3-sugar-brewing.dHp8W5/runtime/finish/frame.png) · [复测脚本](../../dist/m3-sugar-brewing.dHp8W5/run.zsh)

## 棕色蘑菇、发酵蛛眼与 v65 存档

Java 26.3 六项实测覆盖两种配方排列、拒绝红色蘑菇、缺料或重复原料，以及棕色蘑菇掉落一份本体。配方、掉落表和原版贴图的 SHA-256 与窗口结果一同存档。 [Java 实测](../../dist/m3-fermented-eye-java.Y6rnoN/java/result.json) · [资产哈希](../../dist/m3-fermented-eye.lz50st/runtime/result.json)

新世界使用生成器 8，在深层洞穴生成少量棕色蘑菇。地形测试比对了流式区块和查询结果，以及同种子生成器 7 的地形。M5 在隔离世界采收棕色蘑菇，捡起后在单页背包的 2×2 合成格中换序放入蘑菇、糖和蜘蛛眼，得到一份发酵蛛眼。独立重开后仍可读取产物，存档 CRC、备份和真实主档的哈希均已校验。窗口试验预置糖和蜘蛛眼。锁定离线 Release 115 项通过、3 项忽略。 [窗口记录](../../dist/m3-fermented-eye.lz50st/runtime/result.json) · [成品截图](../../dist/m3-fermented-eye.lz50st/runtime/craft/frame.png) · [Release 测试](../../dist/m3-fermented-eye.lz50st/tests.log) · [本地测试包](../../dist/m3-fermented-eye.lz50st/release/Minecraft-macOS.zip)

### 发酵蛛眼酿成迟缓药水

MacBook Air M5 的三次窗口回放使用一份上轮在背包合成的发酵蛛眼，以及另一份隔离存档里用采收所得的糖酿成的三瓶迅捷药水。脚本验证两份来源的 SHA-256，再把药水和 18 次剩余燃料放到合成存档的酿造台里。游戏中加入发酵蛛眼后，关窗保存剩余 382 刻与 17 次燃料。独立重开完成三瓶迟缓药水，再次重开取出并饮用一瓶，获得空玻璃瓶和缓慢 I，其余两瓶留在酿造台。末次存档的缓慢 I 剩余 1785 刻，Java 26.3 创造模式对照的起始持续时间为 1800 刻。真实主档与备份的哈希前后一致。 [M5 结果](../../dist/m3-fermented-brewing.lTLuBq/runtime/result.json) · [成品截图](../../dist/m3-fermented-brewing.lTLuBq/runtime/finish/frame.png) · [复测脚本](../../dist/m3-fermented-brewing.lTLuBq/run.zsh)

## 普通蜘蛛、蜘蛛眼与 v66 存档

Java 26.3 隔离客户端通过四项检查。普通蜘蛛碰撞体宽 1.4 格、高 0.9 格，最大生命 16，近战攻击属性为 2。使用原版战利品上下文分别抽样环境与玩家击杀的掉落，两个用例观测到的线数量上限均为 2。环境用例蜘蛛眼为 0，玩家击杀用例取得蜘蛛眼。保留观察超时和夹具断言失败的原始记录。 [Java 结果](../../dist/m3-spider-java.tOFKkx/java/result.json) · [超时](../../dist/m3-spider-java.yo6YlQ/java/result.json) · [首轮掉落断言](../../dist/m3-spider-java.gtIFKv/java/result.json)

MacBook Air M5 签名包通过六组窗口回放，覆盖隔离暗室的候选生成、蜘蛛接近与攻击、隔墙阻挡、存活蜘蛛的连续重开、玩家击杀及掉落物重开。击杀用例从一只已受伤的蜘蛛开始，玩家正常点击和前进，拾得两根线、一只蜘蛛眼及五点经验。后续两组从该回放的隔离档提取实际拾取的蜘蛛眼，在游戏背包合成发酵蛛眼并独立重开。模型截图显示正常的八腿、眼睛与身体。纹理和掉落表的 JAR 路径与 SHA-256 随结果记录。 [M5 六组结果](../../dist/m3-spider-use.8QPLp0/runtime/result.json) · [蜘蛛截图](../../dist/m3-spider-use.8QPLp0/runtime/combat/frame.png) · [合成与重开](../../dist/m3-spider-use.8QPLp0/fermented/result.json)

v66 保存蜘蛛位置、生命、追击、冷却和线。锁定离线 Release 116 项通过、3 项忽略，包含 v65 兼容、非法状态拒绝和字段往返。实机验证 CRC、备份及用户主档的前后 SHA-256。构建保留既有的调试信息剥离警告，签名和 ZIP 检查通过。洞穴自然地形的生成分布、日夜行为、攀爬、跳扑、环境死亡、音效和密集实体性能待覆盖。 [Release 测试](../../dist/m3-spider-use.8QPLp0/tests.log) · [复测命令](../../dist/m3-spider-use.8QPLp0/runtime-command.zsh) · [本地测试包](../../dist/m3-spider-use.8QPLp0/release/Minecraft-macOS.zip)

修复打开生存背包时跳过蜘蛛更新。最新签名包通过七组蜘蛛窗口回放，新增用例打开背包后玩家生命从 20 降到 18。用该包实际拾取的蜘蛛眼再次通过合成与独立重开。锁定离线 Release 仍为 116 项通过、3 项忽略，签名、ZIP 与两次验收的用户主档和备份前后哈希均通过校验。 [最终窗口记录](../../dist/m3-spider-use.bZfYbX/runtime/result.json) · [最终合成记录](../../dist/m3-spider-use.bZfYbX/fermented/result.json) · [最终候选](../../dist/m3-spider-use.bZfYbX/release/Minecraft-macOS.zip)

## 沙砾、燧石、打火石与 v67 存档

Java 26.3 隔离客户端通过八项检查。无附魔徒手采掘与铁锹战利品各抽样 192 次，得到 18 和 23 份燧石，其余各得一份沙砾。原版战利品表给出的无附魔概率为 10%。另外验证沙砾从悬空位置落地、两种打火石合成排列、拒绝多出的原料，以及单件堆叠和 64 点最大耐久。首轮记录的行为全部通过，汇总脚本因用例顺序不匹配而报失败。 [最终 Java 记录](../../dist/m3-flint-java.zBEv4b/java/result.json) · [首轮 Java 记录](../../dist/m3-flint-java.Wvmw9c/java/result.json)

M5 五组窗口回放覆盖两种采掘掉落、在 2×2 背包用实拾燧石和预置铁锭合成打火石、关窗重开并恢复成品，以及沙砾在下落中关窗后独立重开继续落地。首次进入游戏的自动化回放走动距离不足，燧石已掉出但仍在地面，结果栏合成了铁粒。最终回放调整走向后验证实际拾取、消耗和成品。生成器 9 为新世界生成水下沙砾斑块，定点查询与流式区块一致，旧世界仍按各自生成器读取。新世界取消、生存、创造及两种模式重开的五组回归通过。 [M5 五组](../../dist/m3-flint-use.Hgyamh/runtime-pickup/result.json) · [合成截图](../../dist/m3-flint-use.Hgyamh/runtime-pickup/craft/frame.png) · [拾取前失败](../../dist/m3-flint-use.Hgyamh/runtime-final/result.json) · [模式回归](../../dist/m3-flint-use.Hgyamh/mode-regression/result.json)

锁定离线 Release 117 项通过、3 项忽略，签名与 ZIP 校验通过。v67 保存沙砾、燧石、打火石，以及下落沙砾的材质、位置和速度。测试核验存档 CRC、备份及用户主档的前后 SHA-256。构建仍有既有调试信息剥离警告。打火石点火、原版生成分布、铲类与附魔差异和专项性能待补。 [Release 测试](../../dist/m3-flint-use.Hgyamh/tests.log) · [复测命令](../../dist/m3-flint-use.Hgyamh/runtime-command.zsh) · [本地测试包](../../dist/m3-flint-use.Hgyamh/release/Minecraft-macOS.zip)

## 岩浆、黑曜石与 v68 存档

Java 26.3 的隔离客户端通过六项对照。水接触岩浆源的侧面或上方生成黑曜石，接触横向流动岩浆生成圆石。岩浆向下流入水中生成石头并保留上方岩浆源。原版工具属性判定允许钻石镐和下界合金镐回收黑曜石，铁镐无法回收。 [原版结果](../../dist/m3-lava-java.168VLN/java/result.json)

MacBook Air M5 最终候选通过七组窗口回放，覆盖取岩浆、倒岩浆、侧面混合产生黑曜石和圆石、等待中的流体更新退出、重开生成石头，以及接触岩浆失血。原版上方接水用例与 Rust 的跨区块保存单测单独记录。v68 保存流体队列与岩浆伤害冷却。旧世界按各自的生成器读取，新世界的生成器 10 在深层生成独立岩浆源。该分布由本项目设计，生成器单测核对了流式地形与单点查询。五组新世界模式回归覆盖取消、两种模式创建与各自重开。 [M5 七组](../../dist/m3-lava-use.OQuIhH/runtime-final/result.json) · [模式回归](../../dist/m3-lava-use.OQuIhH/mode-regression/result.json)

锁定离线 Release 119 项通过、3 项忽略，包签名和 ZIP 校验通过。各运行使用隔离测试档，校验快照 CRC 和备份，用户主档和备份前后哈希一致。初轮测试使用了超出旧生成器高度的坐标，首轮窗口回放误判圆石产出后自动选择的 v67，另一轮因窗口失焦暂停。最终夹具修正了世界高度、版本预期和焦点恢复。构建仍记录调试信息剥离警告。钻石镐回收、岩浆动画、离开岩浆后的燃烧、其他混合边界及下界门户尚待完成。 [离线测试](../../dist/m3-lava-use.OQuIhH/tests.log) · [首轮单测](../../dist/m3-lava-use.zxJFdp/tests.log) · [版本断言记录](../../dist/m3-lava-use.LQYVbj/runtime/result.json) · [焦点记录](../../dist/m3-lava-use.OQuIhH/runtime/result.json) · [候选包](../../dist/m3-lava-use.OQuIhH/release/Minecraft-macOS.zip)

## 钻石镐、黑曜石采掘与 v69 存档

Java 26.3 隔离客户端通过七项。石镐破坏普通钻石矿时没有钻石掉落，铁镐开采普通与深层钻石矿各掉一颗并产生 3 至 7 点经验。铁镐破坏黑曜石时无掉落，钻石镐回收一块。工作台用三颗钻石和两根木棍合成钻石镐，最后一次采掘耗尽 1561 点耐久。 [原版结果](../../dist/m3-diamond-java.Dcp2GL/java/result.json)

M5 九组窗口回放验证两类钻石矿、石镐无掉落、工作台合成、钻石镐回收黑曜石、高耐久磨损保存和重开、最后一次使用损坏。合成夹具复制三次隔离采掘存档中实际产生的三颗钻石，并提供两根木棍。回收用例使用该次合成的镐。高磨损与最后一次使用的用例从预设磨损值开始。初轮回放在矿石破坏后继续攻击到后方地板，修正夹具瞄准与攻击路径后复验。 [M5 结果](../../dist/m3-diamond-use.V6A8XX/runtime-final/result.json) · [合成截图](../../dist/m3-diamond-use.V6A8XX/runtime-final/craft/frame.png) · [初轮记录](../../dist/m3-diamond-use.V6A8XX/runtime/result.json)

生成器 11 加入深层钻石矿脉，保留旧世界的生成器版本。矿脉分布由项目自行设计，流式区块和单点查询一致。v69 扩大耐久字段的整数范围，验证旧格式读取、1559 和 1560 磨损值的存档路径及损坏上限。锁定离线 Release 121 项通过、3 项忽略。五组创建与重开回归、签名及 ZIP 校验通过，隔离窗口回放中用户主档和备份 SHA-256 前后一致。构建仍记录既有调试信息剥离警告，本轮无专项性能采样。 [离线日志](../../dist/m3-diamond-use.V6A8XX/tests.log) · [创建回归](../../dist/m3-diamond-use.V6A8XX/mode-regression/result.json) · [测试包](../../dist/m3-diamond-use.V6A8XX/release/Minecraft-macOS.zip)

同包复验此前的木镐、石镐和铁镐。四组回放验证采掘结果、v45 和 v47 存档、重开后的磨损，以及铁镐最后一次使用。连续运行与分段重开的最终档字节一致。 [旧工具回归](../../dist/m3-diamond-use.V6A8XX/iron-regression/result.json)

## 打火石、下界门户框架与 v70 存档

Java 26.3 隔离客户端通过八项对照，覆盖 X 和 Z 两个轴向、省略四角、破坏框架、最小及最大可用尺寸、超宽框架和打火石最后一次使用。21×21 内框生成 441 格门户，22 格宽的内框只点起普通火焰。 [原版结果](../../dist/m3-portal-java.lNlwiH/java/result.json)

MacBook Air M5 的签名包通过八组窗口回放，覆盖两轴点火、省角、拆除承重框架、过小框架、21×21 框架、打火石耗尽和独立重开。v70 保存火与两个轴向的门户格。存档 CRC 与备份经核验，用户主档及备份的前后 SHA-256 一致。首轮缺角用例失败，修正窗口验证器后使用相同的游戏二进制复测。锁定离线 Release 122 项通过、3 项忽略。本轮待覆盖窗口中的超宽框架、维度传送、落点选择与专项性能。 [M5 结果](../../dist/m3-portal-use.blcrHV/runtime-final/result.json) · [首轮记录](../../dist/m3-portal-use.blcrHV/runtime/result.json) · [Release 日志](../../dist/m3-portal-use.blcrHV/tests.log) · [本地测试包](../../dist/m3-portal-use.blcrHV/release/Minecraft-macOS.zip)

### 下界往返的 Java 26.3 实测

隔离的 Java 26.3 客户端通过 11 项检查。生存玩家在积累 76 刻时仍在主世界，传送时读数为 81 刻。目标侧没有门户时，原版创建了同轴门户。到达后玩家冷却为 10 刻，停留在门户内维持冷却，离开后降为 0。创造模式返回原主世界门户，再次入门时复用下界门户。关窗后由新进程启动，玩家仍在下界，同轴门户位置和副手三颗钻石保留。两个 Java 进程均正常退出。夹具源和用户原版世界目录的 SHA-256 清单通过核验。 [最终结果](../../dist/m3-portal-travel-java.lbnbzQ/java/result.json)

目标门搜索边界实测在下界为 16 格、主世界为 128 格，沿水平轴移出边界一格均排除了该门。首轮记录保留了把玩家冷却预期设为 300 刻的错误。第二轮发现手动推进冻结世界与玩家传送计数存在时序差异。最终夹具保持正常世界速率并直接读取玩家传送进度。RustCraft 的双维度往返仍待实现。 [搜索原始日志](../../dist/m3-portal-travel-java.lbnbzQ/java/process.log) · [首轮冷却断言](../../dist/m3-portal-travel-java.tMOKkM/java/result.json) · [冻结计时记录](../../dist/m3-portal-travel-java.b3jErM/java/result.json)

### 门户存档坐标校验与备份恢复

读盘现在先检查方块坐标，再检查门户框架。MacBook Air M5 用隔离存档副本启动签名包。主档 CRC 正确但含一格越界门户，游戏从有效备份进入世界，关窗后写回可读的 v70 档。原异常档保留在 `world.corrupt`，该文件、有效备份和用户主档与备份均通过 SHA-256 核验。 [恢复结果](../../dist/m3-portal-save-bounds.Glyj3r/recovery/result.json) · [复测脚本](../../dist/m3-portal-save-bounds.Glyj3r/recover.py)

同一候选通过九组窗口回放，补测 22 格宽的内框只点起普通火焰。锁定离线 Release 123 项通过、3 项忽略。签名和 ZIP 校验通过，构建保留既有调试信息剥离警告。本轮没有新增性能采样。 [窗口回放](../../dist/m3-portal-save-bounds.Glyj3r/runtime/result.json) · [测试日志](../../dist/m3-portal-save-bounds.Glyj3r/tests.log) · [本地测试包](../../dist/m3-portal-save-bounds.Glyj3r/release/Minecraft-macOS.zip)

### 双维度往返与 v71 存档

玩家走进已点燃的门户即可进入独立下界。生存需要等待，创造可以快速传送。目标门户搜索应用 8 倍坐标比例，根据目标维度检查 16 或 128 格水平范围。缺少目标门时，在 16 格范围内选址并生成同轴门户及安全平台。复用时按距离选择现有门。玩家进入后保持 10 刻冷却，离开门户才逐刻递减。首个可玩下界使用自有地形生成，提供下界岩、基岩、岩浆、无天空光和红雾。

MacBook Air M5 的签名包通过六组窗口回放。生存短暂停留仍在主世界，持续停留后进入下界。下界关窗重开保留人物位置和门户冷却。走出门户等待后重新进入，返回原主世界门户，再次重开仍在主世界。另一路验证创造快速传送。各路保存保留钻石、打火石、经验和主世界的玻璃标记。v71 在同一个原子快照保存两个维度，校验 CRC、上一代备份及用户主档 SHA-256。锁定离线 Release 125 项通过、3 项忽略。另有同包九组 v70 门框回归。 [最终窗口回放](../../dist/m3-nether-travel.Dqiwqs/runtime-final/result.json) · [下界截图](../../dist/m3-nether-travel.Dqiwqs/runtime-final/return/outside.png) · [门框回归](../../dist/m3-nether-travel.Dqiwqs/frame-regression/result.json) · [离线测试](../../dist/m3-nether-travel.Dqiwqs/tests.log) · [本地测试包](../../dist/m3-nether-travel.Dqiwqs/release/Minecraft-macOS.zip)

首次测试发现新建和复用门户时选择不同的框内落点，两条路径现使用同一距离规则。先前两轮失败分别保留。下界生态、结构、酿造原料、环境亮度、门户画面过渡、不同轴的精确落点和各类维度规则待对照。本轮没有专项性能采样。 [落点回归](../../dist/m3-nether-travel.BbWHDo/tests.log) · [损坏夹具回归](../../dist/m3-nether-travel.BPKVQM/tests.log)

### 下界疣采收、种植、酿造与 v72 存档

Java 26.3 的八项隔离用例验证灵魂沙种植、拒绝下界岩及灵魂土、四个生长阶段、未成熟掉落 1 个、无时运成熟掉落 2 至 4 个、骨粉无效、失去支撑后消失，以及灵魂沙 0.875 格碰撞高度与 0.4 速度因子。参考资源路径、JAR 校验值与八份资源的 SHA-256 随结果保存。首轮原版夹具在装备种子前缓存了交互物品，最终夹具重新复验实际扣除。 [原版结果](../../dist/m3-nether-wart-java.aZElxN/java/result.json) · [首轮原版记录](../../dist/m3-nether-wart-java.ErqmYg/java/result.json)

首次进入的新下界使用生成器 12，在下界砖种植室生成灵魂沙和成熟下界疣。种植室布局与分布由本项目设计，已生成的旧下界继续使用其保存的生成器。v72 保存新块、作物生长年龄及双维度状态。单测核对流式区块与单点查询、暗处生长和失去灵魂沙后的成熟掉落。 [离线测试](../../dist/m3-nether-wart-use.xjVt9i/tests.log)

MacBook Air M5 签名包通过五组窗口回放。玩家从自然生成的植株拾取 4 个下界疣，重种消耗 1 个并独立重开。酿造用例从该隔离档取其实际收获的一份下界疣，提供预置的酿造台、水瓶和燃料。窗口装料后关窗保存剩余 382 刻，独立重开生成 3 瓶粗制药水。同包六组 v72 往返与重开回归通过，用户主档及备份 SHA-256 一致。锁定离线 Release 127 项通过、3 项忽略，签名和 ZIP 校验通过。 [采收、重开与酿造](../../dist/m3-nether-wart-use.xjVt9i/runtime-final/result.json) · [种植截图](../../dist/m3-nether-wart-use.xjVt9i/runtime-final/plant/frame.png) · [往返回归](../../dist/m3-nether-wart-use.xjVt9i/travel-regression/result.json) · [测试包](../../dist/m3-nether-wart-use.xjVt9i/release/Minecraft-macOS.zip)

岩壁与下界砖的阴影仍偏暗。原版堡垒分布和时运尚待对照。本轮没有专项性能采样。首轮窗口未能挖掘，随后补齐作物到挖掘硬度的映射。下一轮生成了掉落物，夹具移动距离不足以拾取，最终延长了实际走近路线。 [挖掘失败](../../dist/m3-nether-wart-use.6kDIg4/runtime/result.json) · [拾取前记录](../../dist/m3-nether-wart-use.xjVt9i/runtime/result.json)

### 烈焰人与烈焰棒首批行为

Java 26.3 隔离客户端通过六项对照，覆盖烈焰人的碰撞体与生命、火焰免疫和水敏感性、环境与玩家击杀掉落、烈焰棒配方以及火球伤害和燃烧时长。 [Java 记录](../../dist/m3-blaze-java.6BRC8C/java/result.json)

MacBook Air M5 通过五组隔离窗口回放，覆盖项目下界砖结构生成烈焰人、火球伤害和燃烧、隔墙遮挡、玩家击杀拾取烈焰棒及独立重开。攻击与生成样本存为 v73，烈焰棒重开样本存为 v72。用户主档和备份的前后 SHA-256 一致。锁定离线 Release 128 项通过、3 项忽略。 [M5 结果](../../dist/m3-blaze-use.DPjZBK/runtime/result.json) · [离线日志](../../dist/m3-blaze-use.DPjZBK/tests.log) · [本地测试包](../../dist/m3-blaze-use.DPjZBK/release/Minecraft-macOS.zip)

同包补测从击杀回放的重开档取实际拾得的烈焰棒。玩家在背包中把一根棒合成两份粉，再将两份粉放入预置的空燃料酿造台。酿造开始后剩 19 次燃料、1 份未用的粉。关闭窗口时剩余 384 刻，独立重开得到三瓶粗制药水。水瓶、下界疣和酿造台由测试夹具提供。另用火球攻击回放的 v73 档独立启动，燃烧从 73 刻继续到 50 刻，烈焰人攻击冷却从 67 刻继续到 44 刻。两轮前后的用户主档和备份 SHA-256 一致。 [合成与供能](../../dist/m3-blaze-brewing.qAyl5e/runtime/result.json) · [v73 重开](../../dist/m3-blaze-reopen.1imNg2/runtime/result.json)

原版堡垒结构与分布、时运、自然生成密度、音效和密集场景性能待验证。

### 酿造台比较器输出

Java 26.3 七项对照通过。空酿造台输出 0，一只空玻璃瓶输出 1，一瓶水输出 3，三瓶水输出 9，五槽满载输出 15。单份烈焰粉进槽时输出 1，转为 20 次内部燃料后输出 0。用一瓶水和五份下界疣酿造时输出 4，完成后消耗一份下界疣，输出降为 3。首轮七条断言通过，启动器遗漏了用例登记，整轮结果保留为失败。 [最终原版记录](../../dist/m3-brew-comparator-java.E3OY7N/java/result.json) · [首次运行](../../dist/m3-brew-comparator-java.Cs5q8e/java/result.json)

MacBook Air M5 在窗口中装入一瓶水、五份下界疣和一份烈焰粉。直接读取和隔一格实心石头读取的比较器在中途关窗后均保存为 4。独立重开并完成酿造后均输出 3，产出一瓶粗制药水。v63 回归验证旧档重新计算信号，以及比较器待更新期间保存重开后继续按两刻延迟执行。锁定离线 Release 129 项通过，3 项忽略。用户主档和备份的前后 SHA-256 一致。 [M5 回放](../../dist/m3-brew-comparator-use.GlqDG0/comparator/result.json) · [离线测试](../../dist/m3-brew-comparator-use.GlqDG0/tests.log) · [本地测试包](../../dist/m3-brew-comparator-use.GlqDG0/release/Minecraft-macOS.zip)

### 酿造台漏斗联动与 v74 存档

Java 26.3 通过七项。顶部接收下界疣和烈焰粉作为材料，保留漏斗里的水瓶。侧面可以送入水瓶和燃料粉，侧面无法把下界疣放进材料槽。底部可以抽取尚未酿造的水瓶，保留原料和燃料。原版的底面还允许向瓶槽插入水瓶。首轮把顶部的烈焰粉误当成无效材料。另一轮断言全部通过，启动器的期望顺序有误。这些结果均单独保留。 [最终原版记录](../../dist/m3-brewing-hoppers-java.UgayN1/java/result.json) · [顶部诊断](../../dist/m3-brewing-hoppers-java.QLEhrS/java/result.json) · [顺序诊断](../../dist/m3-brewing-hoppers-java.lzZgdD/java/result.json)

M5 签名包通过五组窗口回放。顶部漏斗装入下界疣并保留水瓶，侧面装入水瓶和燃料，关窗时保存剩余 366 刻及 19 次燃料，独立启动完成粗制药水。底部漏斗在单独的夹具抽走预置水瓶，原料和燃料仍在酿造台。顶部放入烈焰粉后生成 v74，独立重开保有材料槽内的一份粉，燃料仍为 0。首轮抽取已经发生，但供料也同时开始并改变了内部燃料，最终用独立夹具复测。用户主档和备份的前后 SHA-256 一致。锁定离线 Release 130 项通过、3 项忽略。 [M5 最终结果](../../dist/m3-brewing-hoppers-use.4dEHfR/runtime-final/result.json) · [首轮失败](../../dist/m3-brewing-hoppers-use.4dEHfR/runtime/result.json) · [Release 日志](../../dist/m3-brewing-hoppers-use.4dEHfR/tests.log) · [本地测试包](../../dist/m3-brewing-hoppers-use.4dEHfR/release/Minecraft-macOS.zip)

同包各通过两组比较器和手动三瓶酿造回归。 [比较器回归](../../dist/m3-brewing-hoppers-use.4dEHfR/comparator-regression/result.json) · [手动酿造回归](../../dist/m3-brewing-hoppers-use.4dEHfR/manual-regression/result.json)

### 烈焰粉配方与力量药水 v75

Java 26.3 原版四项对照通过。水瓶加烈焰粉产出平凡药水，粗制药水加烈焰粉产出力量药水。力量 I 持续 3600 刻，攻击伤害增加 3 点，饮用完成返还玻璃瓶。原版对照记录了两种药水颜色，M5 回放记录了对应资源的路径和 SHA-256。 [Java 记录](../../dist/m3-blaze-powder-brewing-java.wuiTOY/java/result.json)

RustCraft v75 在 MacBook Air M5 通过五组窗口回放。中途保存的 v74 酿造台在重开后完成两种产物。烈焰人初始生命为 20 点，空手攻击一次后剩 19 点，应用饮用所得的力量 I 后，同样一击剩 16 点。v75 保存并恢复力量效果计时。用户主档和备份的前后 SHA-256 一致。锁定离线 Release 131 项通过、3 项忽略。 [M5 结果](../../dist/m3-strength-potion-use.WkFCJ9/runtime/result.json) · [离线日志](../../dist/m3-strength-potion-use.WkFCJ9/tests.log) · [本地测试包](../../dist/m3-strength-potion-use.WkFCJ9/release/Minecraft-macOS.zip)

平凡药水的 Rust 饮用路径复用普通药水逻辑，独立窗口验收待补。力量效果粒子、更多力量等级、喷溅与滞留变体、酿造完成音效及密集自动化性能待覆盖。构建保留本机工具链的调试信息剥离警告。
