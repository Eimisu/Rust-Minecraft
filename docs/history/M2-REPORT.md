# M2 阶段验收记录

测试设备为 MacBook Air M5（Mac17,3）、macOS 26.5.1、arm64。候选包使用锁定依赖离线构建并通过签名验证。43 项 Release 回归通过。主档和备份均通过测试前后的 SHA-256 校验。 [候选包](../../dist/m2-package.1ATUuj/release/Minecraft-macOS.zip) · [版本](../../dist/m2-package.1ATUuj/package.sha256) · [源码](../../dist/m2-package.1ATUuj/source.sha256) · [回归](../../dist/m2-package.1ATUuj/tests.log) · [存档保护](../../dist/m2-package.1ATUuj/protected-after.log)

## 地图与存档

签名包的四组回放分别越过旧地图的东、西、南、北边界。西、北用例进入负坐标。每组在目标位置放置、砸掉并重放玻璃，再破坏另一侧的石头。回放通过移动命令越界，通过测试机位切换使目标区块退出驻留范围。回访时地形与编辑的区域 CRC32 与离开前一致。独立重开恢复角色位置、快捷栏和编辑，存档文件逐字节一致。四次探索的待处理区块队列峰值均为 8。旧存档副本迁移至 v5 后保留原种子、姿态和方块编辑，备份逐字节匹配迁移前的输入。 [四方向与迁移](../../dist/m2-package.1ATUuj/exploration/result.json) · [原始命令](../../dist/m2-package.1ATUuj/verify.log)

当前仍使用 RustCraft 地形规则，保留旧的 160 × 160 生成区域，并按需生成外围。新区块为带符号坐标，旧区域三份种子的地形校验值保留。世界高度仍为 56 格，水平坐标受当前 f32 精度限制，范围为每轴 −262,144 至 262,143 格。原版同种子还原及更远坐标的精度验收待执行。 [地形与流式回归](../../dist/m2-package.1ATUuj/tests.log)

## 玩法、界面与输入

- 本机 Java 26.3 和 Rust 签名候选在指定夹具上观察到水源为 0、下方和侧下方为 8。打破支撑后沙子落到原支撑格，下方石头保留。两个 Rust 用例独立重开均逐字节复现。负坐标接缝处的排水、下落中的沙子保存与恢复通过 Rust 回归。其他水流、落沙、含水方块及视觉规则仍需逐项配对。 [签名包与原版对照](../../dist/m2-package.1ATUuj/paired/result.json) · [Rust 回归](../../dist/m2-package.1ATUuj/tests.log)
- 新存档持久化九格快捷栏、选中槽和背包内容。Rust 回归覆盖已有目标、从当前槽查找空槽、满快捷栏时移入背包。较早候选在原生窗口把水桶放入第九格，关闭后独立重开保持该格。最终候选的视频设置滑条从 4 改至 6 个区块，值成功写入隔离设置文件。创造物品栏完整分类、物品模型和其余原版设置待对齐。 [中键与存档回归](../../dist/m2-package.1ATUuj/tests.log) · [快捷栏窗口复验](../../dist/m2-input.2oTy90/result.json) · [视频设置复验](../../dist/m2-ui-native.hbjgW5/result.json)
- 较早 M2 签名候选在 M5 窗口记录 432 帧非零鼠标位移，关闭后保存的偏航变化 0.07593 rad、俯仰变化 −0.75922 rad。独立重开后存档 SHA-256 一致。该轮自动拖动超时，日志混有移动、跳跃和飞行切换，物理输入设备也未辨识。实体鼠标与触控板的受控独立双轴验收仍待执行。 [原始日志、保存姿态和重开](../../dist/m2-input.2oTy90/result.json)

## 区块性能与 Metal

Macroquad 以四个网格任务作为每帧构建预算，按现有区块重建和距离排序。三组前后交替测试均完成 12 秒流式和静态重开。流式 p99 中位数为 27.67 → 26.22 ms，静态重开 p99 为 18.47 → 20.46 ms，流式 RSS 采样峰值中位数为 99.59 → 148.94 MiB。峰值变化和静态长尾需进一步复验。 [原始结果与指标](../../dist/m2-render-budget.26ypas/comparison.json)

独立 wgpu 探针用游戏网格生成器导出的八列真实区块几何，在 M5 Metal 实际提交索引绘制。静态重复 12 帧无新增上传并得到相同的 GPU 读回哈希，编辑改变哈希，卸载和退出后 Metal 缓冲数分别回到初始的 4 个。复访重新得到首帧哈希。应用记录的累计上传与释放均为 2,404,716 字节。此实验使用离屏颜色输出和固定相机。 [GPU 缓冲及像素读回](../../dist/m2-metal-chunks.izzPsl/result.json)

同一份网格夹具随后通过 Bevy 与 wgpu 的八项离屏对照。两边均在 M5 Metal 绘制，连续 12 次静态画面读回复用各自的缓冲分配，编辑改变画面哈希，卸载时清除区块网格分配，复访恢复各自的画面哈希。Bevy 卸载后未再持有这些区块的顶点、索引切片，进程内总 Metal 缓冲数为 48，高于冷启动的 38。两套管线的非空画面哈希不同。GPU 帧时间、长时间缓冲峰值和真实游戏画面一致性待实测。构建中的 LLVM 调试信息剥离警告已归档，两套探针均成功退出。 [对照结果与版本](../../dist/m2-bevy-chunks.srU0X4/comparison/result.json) · [构建日志](../../dist/m2-bevy-chunks.srU0X4/recheck-build.log) · [渲染选型](../../ADR/0001-core-and-renderer.md)

同一 M2 签名包通过 30 分钟连续流式运行，完成 90 次自动保存和一次退出保存。区块数据的驻留峰值为 124，网格驻留峰值为 86，待处理区块任务峰值为 8。网格累计上传与释放账目相等。压力存档及备份通过 CRC32，独立重开后的存档 SHA-256 与退出档一致。真实主档和备份通过前后复核。场景在旧地图范围内往返，测试期间编译过其他候选包，分项性能数据见基准记录。 [压力实测](../../dist/m2-package.1ATUuj/continuity/stress-1/result.json) · [重开校验](../../dist/m2-continuous.Nb5DdC/continuity-verification.json) · [主档复核](../../dist/m2-package.1ATUuj/continuity-protected-after.log)

另一个 M5 签名候选按正常飞行步长从 x=176.5 飞到约 x=−191.50 后返回，跑过旧边界和负坐标。46 次进入沿途区块时数据均已驻留，折返点确认出发区块已卸载。回访恢复同一片区的 CRC32，退出后独立重开恢复位置、朝向、方块和快捷栏，存档逐字节一致。此场景使用默认四区块视距。 [连续飞行命令与实测](../../dist/m2-continuous.Nb5DdC/exploration/result.json) · [真实存档复核](../../dist/m2-continuous.Nb5DdC/protected-after.log)

## 地面冲刺视野

地面冲刺按固定 tick 向 15% 的视野增幅过渡，渲染在两个模拟 tick 之间插值。M5 签名包在 58° 基准下实测 58.00° → 66.70° → 58.00°，保存后独立重开逐字节一致。44 项 Release 回归通过。首轮夹具缺少 v5 快捷栏字段，程序拒绝打开并保留失败。修正夹具后以同一签名二进制复测通过。原版依据为本机 Java 26.3 类文件，直接操作原版客户端的冲刺对照待执行。 [签名包](../../dist/m2-sprint-camera.0OXNbd/release/Minecraft-macOS.zip) · [实绘与重开](../../dist/m2-sprint-camera-retry/result.json) · [截图](../../dist/m2-sprint-camera-retry/sprint.png) · [首轮失败](../../dist/m2-sprint-camera.0OXNbd/run/result.json)

## 创造模式第一人称攻击

本机 Java 26.3 在隔离场景通过七项断言。命中石头后客户端立即移除方块，服务端确认移除。命中和挥空均启动 6 tick 的主手动画。Rust 签名包以持石头和空手各跑一轮，逐 tick 检查与 Java 的动画相位，两个回放都只产生一次石头移除。八张实际帧验证了挥动和回到静止姿态，两份退出档独立重开的 SHA-256 各自一致。44 项 Release 回归通过，原版和 Rust 真实存档的校验均通过。 [原版回放](../../dist/m2-creative-swing.srpotU/java-verified/result.json) · [Rust 回放](../../dist/m2-creative-swing.srpotU/rust-verified/result.json) · [持石画面](../../dist/m2-creative-swing.srpotU/rust-verified/stone/comparison.png) · [空手画面](../../dist/m2-creative-swing.srpotU/rust-verified/air/comparison.png) · [签名包](../../dist/m2-creative-swing.srpotU/verified/release/Minecraft-macOS.zip)

首轮 Rust 脚本预期的动画相位与 Java 帧采样时点不一致，且失焦后截到了暂停菜单。第二轮 Java 取样发现末尾相位为 1.0。随后用实际原版相位收敛测试和实现，动画回放保持在游戏画面。当前第一人称手臂几何和光照仍为近似，物品切换、放置挥动、破坏粒子和声音待按原版实测。 [首轮 Rust 记录](../../dist/m2-creative-swing.srpotU/rust/result.json) · [Java 首轮相位记录](../../dist/m2-creative-swing.srpotU/java-phase/result.json)

## 第一人称右手模型与破坏碎屑

第一人称右手改用 Java 26.3 宽版手臂的尺寸、肩部变换和分层袖口 UV。持石与空手采用独立的 70° 透视投影。在 M5 的 1140 × 720 固定机位下，两种静止轮廓在采样区域内分别与原版轮廓重合，采样点集合的交并比均为 1.0。光照和其他皮肤、物品的逐项比对仍待完成。 [原版画面与版本](../../dist/m2-hand-alignment.ja0JEK/java-verified/result.json) · [轮廓测量](../../dist/m2-hand-alignment.ja0JEK/final/positions/result.json) · [签名包](../../dist/m2-hand-alignment.ja0JEK/final/release/Minecraft-macOS.zip)

创造模式打碎石头实测生成 64 个使用石头贴图的碎屑，挥空生成 0 个。实机回放验证消退，实心墙后有碎屑时采样区仍与消退后的画面一致。客户端粒子总量上限为 1024，单次编辑超量时淘汰最旧的碎屑。最终包通过 45 项 Release 回归以及持石、空手和碎屑场景的独立重开。Rust 主档与备份、Java 测试源档和真实世界目录均通过哈希复核。 [原版碎屑结果](../../dist/m2-break-particles.XitlMy/java/result.json) · [Rust 碎屑回放](../../dist/m2-hand-alignment.ja0JEK/final/particles/result.json) · [挥动回归](../../dist/m2-hand-alignment.ja0JEK/final/swing/result.json) · [主档复核](../../dist/m2-hand-alignment.ja0JEK/final/protected-after.log)

原版首轮空手截图截到了加载画面，复验在场景就绪后取帧。第一人称模型修正后的初次碎屑遮挡测试把挥动的手臂纳入采样区域。最终验收分别采集第一人称模型和碎屑场景，保留了原来的碎屑深度判据。 [首轮加载画面](../../dist/m2-hand-alignment.ja0JEK/java/empty.png) · [遮挡初次记录](../../dist/m2-hand-alignment.ja0JEK/particle-regression/break-particles-occluded/result.json)

## 方块破坏音效与手臂复验

Java 26.3 在隔离世界通过十项断言，石头与玻璃分别触发一次对应的方块音效，挥空时无方块音效。Rust 使用本机官方索引 34 的 Ogg 音频。签名包载入十组共 42 个音频样本，M5 的 Core Audio 回放记录确认两段音效开始并结束，挥空时无播放记录。物理扬声器输出和听感待比对。退出后独立重开，两处方块均为空气，存档 SHA-256 一致。 [原版实测](../../dist/m2-break-audio.IxDNRA/java-retry/result.json) · [Rust 实测](../../dist/m2-break-audio.IxDNRA/final/rust/result.json) · [资源哈希与来源](../../dist/m2-break-audio.IxDNRA/final/rust/assets.json)

最终候选再次通过持石与空手的第一人称轮廓、挥动和碎屑遮挡回放，45 项 Release 回归通过。真实主存档和备份的 SHA-256 核对通过。构建保留本机 `rust-objcopy` 缺少 LLVM 动态库的调试信息剥离警告，签名和实机运行通过。 [轮廓复验](../../dist/m2-break-audio.IxDNRA/final/hand/result.json) · [回归](../../dist/m2-break-audio.IxDNRA/final/tests.log) · [受保护存档复核](../../dist/m2-break-audio.IxDNRA/final/protected-after.log) · [签名包](../../dist/m2-break-audio.IxDNRA/final/release/Minecraft-macOS.zip)

## 第一人称空手光照

空手模型的皮肤和袖口现在按各面随姿态转动后的朝向计算主世界双向光照。M5 固定机位的 Java 26.3 对照关闭了原版屏幕暗角，分别沿东、南两个朝向比对每组 38,582 个手臂内部像素。按 0–255 RGB 通道计算，平均绝对误差东向由 9.70 降至 0.16，南向由 11.34 降至 0.04。两组空手和持石的轮廓边界检查通过。持石颜色、世界光照衰减和屏幕暗角待处理。 [原版截图与哈希](../../dist/m2-hand-light.hrpuk7/java-cleared/result.json) · [修改前](../../dist/m2-hand-light.hrpuk7/verified/baseline/result.json) · [修改后](../../dist/m2-hand-light.hrpuk7/verified/hand/result.json)

南向首轮取景把背景石块纳入轮廓，清理隔离夹具后按相同判据复验通过。最终包的 45 项 Release 回归及创造攻击挥动、正常退出和独立重开通过。真实主档和备份 SHA-256 一致。 [首轮记录](../../dist/m2-hand-light.hrpuk7/final/hand/result.json) · [Release 回归](../../dist/m2-hand-light.hrpuk7/verified/tests.log) · [挥动与重开](../../dist/m2-hand-light.hrpuk7/verified/swing/result.json) · [主档核验](../../dist/m2-hand-light.hrpuk7/verified/protected-after.log) · [签名包](../../dist/m2-hand-light.hrpuk7/verified/release/Minecraft-macOS.zip)

## macOS 触控板上下视角

「选项 → 按键控制 → 触控板设置」提供手动视角设备选择和独立的上下反转。选中触控板后，反转关闭时上下视角跟随单指移动方向。鼠标和触控板分别保存垂直反转设置。MacBook Air M5 的签名窗口通过合成 AppKit 事件验证菜单、正负位移、关窗及独立重开，切回鼠标后按鼠标设置处理上下视角。实体设备分别验收待完成。46 项 Release 回归通过，真实存档及备份哈希通过复核。 [窗口结果](../../dist/m2-trackpad.Jiw7Rn/window/result.json) · [Release 回归](../../dist/m2-trackpad.Jiw7Rn/tests.log) · [存档校验](../../dist/m2-trackpad.Jiw7Rn/protected-after.log) · [签名包](../../dist/m2-trackpad.Jiw7Rn/release/Minecraft-macOS.zip)

## 第一人称手持立方体

第一人称立方体按 Java 26.3 方块物品模型排列各面的纹理坐标。每个面的亮度根据物品姿态和主世界的双向光计算。在 M5 的固定机位，关闭原版暗角后分别比对东、南朝向的 54,261 个持石内部像素。0–255 RGB 通道平均绝对误差东向由 7.97 降至 0.15，南向由 2.94 降至 0.06。两组持石轮廓完全重合。空手光照、创造攻击动画、隔离存档退出重开和 46 项 Release 回归通过。完整物品模型、其他方块实绘、动态光照与屏幕暗角待覆盖。 [原版实测](../../dist/m2-held-block.GnmXkh/java/result.json) · [修改前](../../dist/m2-held-block.GnmXkh/baseline/result.json) · [修改后](../../dist/m2-held-block.GnmXkh/hand/result.json) · [挥动与重开](../../dist/m2-held-block.GnmXkh/swing/result.json) · [签名包](../../dist/m2-held-block.GnmXkh/release/Minecraft-macOS.zip)

## 声音设置

macOS「选项 → 声音设置」加入独立设计的主音量、方块音量和恢复默认控件。两个滑杆各自保存，现有方块音效的播放增益为主音量、方块音量和样本增益的乘积。M5 签名窗口用合成 AppKit 输入验证了五种场景。两个滑杆均为 50% 时，石头样本以 0.250 增益播放，新进程重开后的结果相同。任一滑杆为 0% 时，破坏仍保存，未创建对应的播放声道。恢复默认后两个滑杆均为 100%，石头样本恢复到 1.000 增益。46 项 Release 回归和默认音效回放通过，真实主档及备份哈希通过复核。 [窗口验收](../../dist/m2-audio-settings.yeyNf4/verified/retest/result.json) · [默认音效回放](../../dist/m2-audio-settings.yeyNf4/verified/default-sound/result.json) · [存档校验](../../dist/m2-audio-settings.yeyNf4/verified/protected-after.log) · [签名包](../../dist/m2-audio-settings.yeyNf4/verified/release/Minecraft-macOS.zip)

首轮恢复默认夹具从默认值启动，修改后又恢复到启动状态，程序未重写配置。复验从已保存的 50% 设置启动，并确认恢复默认实际写盘。播放证据来自游戏和 Core Audio 日志。实体扬声器听感和其他声音类别待验证。 [首轮结果](../../dist/m2-audio-settings.yeyNf4/verified/window/result.json) · [复验命令](../../dist/m2-audio-settings.yeyNf4/verified/verify-window.py)

## 沙块下落与层架蘑菇支撑

方块支撑规则由世界编辑统一处理，玩家直接编辑和沙块等物理更新都会触发。Java 26.3 实测确认，层架蘑菇能附着在沙块侧面，沙块失去地板支撑后层架蘑菇脱落，沙块落入下方。M5 签名包用相同坐标跨区块复现了旧版本的悬空问题。修复版依次记录地板移除、沙块离开原位、层架蘑菇脱落和沙块落地。退出和独立重开后的隔离存档 SHA-256 一致，真实主档、备份和夹具通过核验。47 项 Release 测试及普通水流、落沙回放通过。 [Java 实测](../../dist/m2-falling-support.6pa376/java-no-vsync/result.json) · [修复前后](../../dist/m2-falling-support.6pa376/final/result.json) · [物理回归](../../dist/m2-falling-support.6pa376/final/mechanics/result.json) · [签名包](../../dist/m2-falling-support.6pa376/final/release/Minecraft-macOS.zip)

两次 Java 启动在窗口呈现阶段超时。线程记录定位到 `SDL_GL_SwapWindow`，关闭隔离测试配置内的垂直同步后通过。既有存档中曾保存的悬空蘑菇保留原状，修复作用于此后发生的支撑状态变化。 [启动超时](../../dist/m2-falling-support.6pa376/java-retry/result.json) · [线程记录](../../dist/m2-falling-support.6pa376/java-retry.threads.txt) · [真实档核验](../../dist/m2-falling-support.6pa376/final/protected-after.log)

## 创造模式中键拾取

背包已有目标方块时，中键拾取会把它与快捷栏目标格交换。快捷栏和背包都满且其中没有目标方块时，中键拾取会替换当前选中格，原物品会被覆盖。背包其他各格保持原有内容。已有快捷栏目标、查找空快捷格及把替换物移入空背包格的回归均通过。Java 26.3 隔离回放共通过 23 项断言，M5 上的两个版本用合成 AppKit 中键事件复现并核对了背包交换与全满替换。修复版两份测试存档重开后哈希一致，47 项 Release 测试通过。 [原版回放](../../dist/m2-creative-pick.XSesk5/java-retest/result.json) · [M5 验收](../../dist/m2-creative-pick.XSesk5/final/window/result.json) · [回归](../../dist/m2-creative-pick.XSesk5/final/tests.log) · [签名包](../../dist/m2-creative-pick.XSesk5/final/release/Minecraft-macOS.zip)

Java 首轮的 23 条客户端断言全部通过，但报告校验脚本把三条附加断言排到了末尾，导致验收失败。校正顺序后使用同一客户端用例重新运行并通过。真实主档及备份哈希核验通过。 [首轮记录](../../dist/m2-creative-pick.XSesk5/java/result.json) · [真实档核验](../../dist/m2-creative-pick.XSesk5/final/protected-after.log)

## 背包光标与存档

旧签名包从背包拿起羊毛后按 Esc，再关窗保存，复现了羊毛丢失。修复版跟踪物品的原槽位。关闭背包或窗口时归还光标上的原有物品，背包打开时的自动保存也会把该物品纳入快照。目录方块替换已有物品时，先把被替换的物品拿在光标上。将它放入空格可完成替换，直接关窗可恢复原格。M5 签名包的六种合成 AppKit 操作用例与 48 项 Release 测试通过。取得的自动存档独立重开后字节一致，真实主档和备份通过哈希核验。 [窗口回放](../../dist/m2-inventory-cursor.39xQuW/verified/result.json) · [自动档重开](../../dist/m2-inventory-cursor.39xQuW/verified/reopen.json) · [Release 测试](../../dist/m2-inventory-cursor.39xQuW/verified/tests.log) · [真实档核验](../../dist/m2-inventory-cursor.39xQuW/verified/protected-after.log) · [签名包](../../dist/m2-inventory-cursor.39xQuW/verified/release/Minecraft-macOS.zip)

补充目录替换测试时，初版夹具将默认已有石头的第 2 个快捷格误当作空格，因此断言失败。显式在夹具清空目标格后，通过同一断言，并在实际窗口回放核对提交与关闭两条路径。 [首轮日志](../../dist/m2-inventory-cursor.39xQuW/final/tests.log)

## 第三人称镜头避障

第三人称镜头使用方块碰撞面的实际距离，并按当前视场角与宽高比检查近裁剪面的四角。M5 签名窗口以合成 F5 事件切换三个视角。在空旷场景和无碰撞红灌木旁，前后镜头均保持 4 格。靠近玻璃墙角的后视角缩至 0.46 格，正对石墙的前视角缩至 1.46 格，回到第一人称时为 0 格。隔离存档重开后的 SHA-256 一致。49 项 Release 测试及第一人称空手、持石、水流和落沙回放通过。第三人称角色模型和 Java 镜头逐帧对照待验收。 [M5 回放](../../dist/m2-camera.cU6Du2/result.json) · [第一人称回归](../../dist/m2-camera.cU6Du2/first-person/result.json) · [物理回归](../../dist/m2-camera.cU6Du2/mechanics/result.json) · [签名包](../../dist/m2-camera.cU6Du2/release/Minecraft-macOS.zip)

## 地面跳跃

地面纵向位移按 20 Hz 游戏 tick 计算，碰撞子步只分配该 tick 的位移。角色到达支撑面或低顶时，纵向碰撞直接截到接触点。持续按跳跃可在落地后再次起跳，并受 10 tick 的重复起跳间隔约束。站立碰撞高度使用 1.80 格。旧存档若仅因站立高度增加而与低顶相交，会尝试下移 0.03 格以保留原水平位置和朝向。M5 签名包读取旧位置夹具时从 y=45.22 调整到 45.19，保存并独立重开后哈希一致。 [运动代码](../../src/player.rs) · [固定步长](../../src/simulation.rs) · [旧位置复验](../../dist/m2-ground-jump.ZUhI2z/final/legacy-pose-result.json)

| 隔离场景 | Java 26.3 客户端轨迹 | Rust 修复前 | Rust 修复后 |
| --- | --- | --- | --- |
| 平地轻按 | 第 6 tick 最高 1.252203 格，第 12 tick 落地 | 第 7 tick 最高 1.341660 格，第 12 tick 仍在空中 | 最高 1.252190 格，第 12 tick 落地 |
| 平地长按 | 第 13、25 tick 再次起跳 | 没有再次起跳 | 第 13、25 tick 再次起跳 |
| 低顶轻按 | 第 1 tick 上升 0.200000 格，第 3 tick 落地 | 第 1 tick 上升 0.118889 格，落地后残留约 0.00334 格间隙 | 第 1 tick 上升 0.200001 格，第 3 tick 落地 |

两端各采 99 个位置。修复包相对 Java 的最大逐 tick 高度误差为 0.0000187 格，低于 0.00005 格阈值。三份 Rust 退出档均通过 CRC 校验，独立重开再保存后的 SHA-256 分别一致。50 项 Release 测试通过，两个手工导出助手依然标记为忽略。同一签名包通过第一人称画面、水流、落沙及飞行跨列编辑回放。原版首轮采样因测试驱动引用旧字段而未通过编译，保留失败日志。样本来自客户端模拟与 Rust 窗口内的脚本输入。冲刺起跳横向轨迹、水下转换与实体输入设备待单独验收。 [Java 客户端](../../dist/m2-ground-jump.ZUhI2z/java-retry/result.json) · [首次失败](../../dist/m2-ground-jump.ZUhI2z/java/process.log) · [旧包数据](../../dist/m2-ground-jump.ZUhI2z/baseline/run/result.json) · [修复包数据](../../dist/m2-ground-jump.ZUhI2z/final/run/result.json) · [Release 测试](../../dist/m2-ground-jump.ZUhI2z/final/tests.log) · [第一人称回归](../../dist/m2-ground-jump.ZUhI2z/final/first-person/result.json) · [方块回归](../../dist/m2-ground-jump.ZUhI2z/final/mechanics/result.json) · [飞行回归](../../dist/m2-ground-jump.ZUhI2z/final/simulation/replay-1/result.json) · [本地签名包](../../dist/m2-ground-jump.ZUhI2z/final/release/Minecraft-macOS.zip)

## 双轴视角、第三人称与移动

进入或恢复游戏时，视角以捕获光标当帧的位置为基准，避免漏掉首批相对位移。M5 签名窗口将合成 AppKit 双轴事件送入游戏，验证触控板上下反转、独立进程读回设置、切回鼠标以及保存后的双轴角度。首轮有额外系统输入混入，隔离该输入后按同一判据通过。两种实体设备分别进行的受控双轴验收仍待执行。 [通过记录](../../dist/m2-controls-movement.IwW2DV/verified/window/result.json) · [首轮记录](../../dist/m2-controls-movement.IwW2DV/final/window/result.json)

F5 的两个第三人称视角显示头、躯干、手臂和腿，使用双层皮肤贴图。角色随实际移动摆动四肢，攻击带动右臂。第三人称隐藏准星。M5 前后视角截图中均有模型，第一人称画面仍通过空手和持石回归。 [前视](../../dist/m2-controls-movement.IwW2DV/verified/avatar/avatar-front/frame.png) · [后视](../../dist/m2-controls-movement.IwW2DV/verified/avatar/avatar-back/frame.png) · [第一人称回归](../../dist/m2-controls-movement.IwW2DV/verified/first-person/result.json)

冲刺起跳使用水平冲量和空中惯性。涉水以角色碰撞体和水面判断接触，按 tick 施加阻力、上浮和下潜。石面冲刺起跳、浅水走停、深水上浮、下潜及出水返回水面共对照 125 个 Java 26.3 位置样本，最大误差为 0.0000373 格。51 项 Release 测试通过。 [Java 原始轨迹](../../dist/m2-controls-movement.IwW2DV/java-surface/result.json) · [Rust 对照](../../dist/m2-controls-movement.IwW2DV/verified/movement/comparison.json) · [测试日志](../../dist/m2-controls-movement.IwW2DV/verified/tests.log) · [本地签名包](../../dist/m2-controls-movement.IwW2DV/verified/release/Minecraft-macOS.zip)
