# RustCraft M1 验收记录

## M5 Metal 实验复验

获批后从 crates.io 下载固定的 Bevy 0.20.1、winit 0.30.13、wgpu 30.0.2、pollster 0.4.0 及其依赖。缓存和构建产物位于工作区 `dist/m1-metal-online`。独立实验锁文件已生成，两个 arm64 Release 探针分别通过锁定离线构建。 [实验锁文件](../../experiments/render/Cargo.lock) · [首次构建](../../dist/m1-metal-online/build-first.log) · [离线复建和共享测试](../../dist/m1-metal-online/rebuild.log) · [版本指纹](../../dist/m1-metal-online/final.sha256)

- wgpu 30 的顶点缓冲布局要求可选项。winit 探针改用 `Some(VertexBufferLayout)`，原来的 E0308 编译失败已留档。
- Bevy 在创建窗口时将初始尺寸传作逻辑点。首轮在 M5 上实际为 2940 × 1624 像素。改为 768 × 512 逻辑点后，窗口为 1536 × 1024 物理像素，报告系统缩放 2。校验器拒绝初始超大窗口，也拒绝尺寸匹配但缩放为 1 的样本。 [失败版本日志](../../dist/m1-metal-online/baseline-bevy/process.log) · [校验器结果](../../dist/m1-metal-online/size-validator.log)
- 尺寸修复后，Bevy 默认间接绘制的截图只出现背景。禁用 GPU 实例缓冲构建的诊断版本仅画出玻璃。实验相机启用 `NoIndirectDrawing` 后，近、远两片不透明矩形和玻璃均通过像素校验。winit + wgpu 同样通过。该结果适用于本实验的非索引矩形与 M5 运行配置。 [默认版本像素](../../dist/m1-metal-online/bevy-visual/result.json) · [CPU 实例诊断](../../dist/m1-metal-online/bevy-cpu-instances/result.json) · [最终 Bevy 实拍](../../dist/m1-metal-online/bevy-visual-final/result.json) · [最终 winit 实拍](../../dist/m1-metal-online/winit-visual-final/result.json)

两个探针各完成三轮，六轮均报告 Apple M5、Metal、1536 × 1024、Retina 2× 和 FIFO。每轮预热 2 秒并采样约 10 秒。Bevy 与 winit + wgpu 共用几何、玻璃动画及采样实现，计时点分别在 Bevy Update 和 winit 提交呈现请求之后。该结果衡量程序帧循环。 [指标与限制](../../BENCHMARKS.md#m5-metal-独立探针) · [完整 JSON、CSV 和运行记录](../../dist/m1-metal-online/comparison/comparison.json)

Metal 的窗口调整与恢复、静态 GPU 缓冲复用、资源释放、GPU 帧时间及帧捕获分析待实测。现有 SDK 能查询 Metal 适配器。设置进程级 `MTL_CAPTURE_ENABLED=1` 后支持写出 GPU trace 文件，当前环境缺少 `xctrace` 和可用的 Xcode 调试目标。真实主档和备份通过 SHA-256 复核。 [捕获能力预检](../../dist/m1-metal-online/capture-support.log) · [存档核验](../../dist/m1-metal-online/protected-after.log)

## 窗口缩放视角修复候选

旧包在 M5 进入隔离世界后触发 macOS 窗口缩放，未使用移动或拖动输入，落盘偏航变化 −12.62°、俯仰变化 10.69°。原实现比较按窗口大小归一化的位置，缩放后会把坐标变化当成鼠标位移。修复候选改为比较像素坐标，并在暂停、重新捕获和 DPI 变化时重新采样。用相同隔离夹具复测窗口缩放，两个角度变化均为 0，保存文件与夹具逐字节相同。离线 Release 共通过 35 项，另有 1 项测试助手忽略。arm64 签名检查和独立进程重开通过，真实主档和备份的哈希校验通过。[实测结果](../../dist/m1-look-resize/result.json) · [候选包](../../dist/m1-look-resize/release/Minecraft-macOS.zip)

修复候选的自动拖动复测仍得到零位移。实体鼠标和触控板待验证。这一版本的两个 Metal 离线预检分别因缺少 `bevy` 和 `pollster` 返回 101，后续实测见本报告首节。 [自动拖动日志](../../dist/m1-look-resize/drag/process.log) · [Bevy 解析](../../dist/m1-look-resize/metal-resolution/bevy/resolution.log) · [winit + wgpu 解析](../../dist/m1-look-resize/metal-resolution/winit-wgpu/resolution.log)

## 当前签名包验收结论

下列验收记录对应河水遮挡修复包及其历史基线。

最新签名包修复了河水与玻璃覆盖前方不透明方块的问题。Miniquad OpenGL 在关闭深度写入时也关闭了深度测试。修补后，透明方块仍按深度被前景遮挡，透明层之间可以继续混合。M5 定点实拍中，藏在石墙后的水从影响 160,580 个墙面像素降为 0，藏在墙后的玻璃从 69,635 个降为 0。树叶内部采样无颜色变化，叶片缝隙仍可见后方的水。[实拍对比](../../dist/m1-water-occlusion/comparison.png) · [原始帧与像素证据](../../dist/m1-water-occlusion/result.json)

本轮设备为 MacBook Air M5（Mac17,3）、macOS 26.5.1、arm64。签名 ZIP SHA-256 为 `0b9632f1c9fb752e39cac4fb3de6dcff744002799b2a3eebf65a0dd3970ba092`，源码文件清单 SHA-256 为 `7d7ae835309f9e9f067b406a48e2b8d7fd7fe33fb03c8b18e7d69e2d2e1782de`。以下旧包证据按原版本保留。[签名应用包](../../dist/m1-water-occlusion/release/Minecraft-macOS.zip) · [签名和完整版本清单](../../dist/m1-water-occlusion/versions.sha256)

| 状态 | 验收项 | 实际结果和证据 |
| --- | --- | --- |
| 通过 | 构建与启动 | arm64 Release、签名和 ZIP 校验通过。33 项离线测试通过，1 项迁移测试助手标为忽略。M5 签名包进入游戏并实绘。[命令](../../dist/m1-water-occlusion/commands.txt) · [Release 日志](../../dist/m1-water-occlusion/tests.log) · [签名复核](../../dist/m1-water-native.RUzYt3/codesign.log) |
| 通过 | 键盘和跨区块鼠标交互 | W 从 x=77.5 移到 78.65002，空格从 y=45 起跳并在 y=45.905 保存。数字 8 选中玻璃。以 x=80 区块的石头为支撑，在 x=79 区块放置、破坏、重放玻璃，三条编辑事件和落盘结果一致。[操作步骤](../../dist/m1-water-native.RUzYt3/input-steps.txt) · [实测断言](../../dist/m1-water-native.RUzYt3/result.json) |
| 通过 | 中键拾取与玩家穿越区块 | 中键从准星目标拾取琥珀混凝土到快捷栏。按 W 从 x=78.4 穿过 x=80 到 80.40006。右键在 [82, 46, 79] 放下拾取的方块，原目标保留。关窗保存后，独立进程重开并保存得到相同 SHA-256。[操作与证据](../../dist/m1-native-pick-and-cross/result.json) |
| 部分通过 | 中键快捷栏选位 | 原版已有目标方块及满栏时的选位与 Rust 结果相同。第 2、7 格为空、当前选中第 5 格时，Java 选 7，Rust 选 2。满栏时，Java 把替换的草方块移入背包。Rust 的该路径直接替换当前格。[三项对照](../../dist/m1-pick-slot-pair/result.json) |
| 通过 | 菜单保存及退出、独立重启、关窗保存 | 新进程实绘已保存的玻璃与石头，退出码为 0。种子、编辑、位置和飞行状态匹配。重开用例关窗时的最终朝向有变化，保存文件的完整字节不同。独立 v4 静态夹具完成读取与重存。[菜单日志](../../dist/m1-water-native.RUzYt3/play/process.log) · [重启存档和日志](../../dist/m1-water-native.RUzYt3/restart/result.json) · [v4 静态重开](../../dist/m1-water-occlusion/gpu/restart-1/result.json) |
| 通过 | 强制终止和损坏恢复 | 隔离副本编辑时 SIGKILL 返回 −9。上次落盘文件及重开结果的 SHA-256 一致。损坏头部的另一个副本从有效备份恢复，保留损坏原件。真实主档与备份通过前后哈希校验。[故障注入与结果](../../dist/m1-water-native.RUzYt3/save-process/result.json) · [主档校验](../../dist/m1-water-native.RUzYt3/protected-after.log) |
| 未通过 | 受控鼠标双轴视角 | 首轮 yaw −0.58905 rad、pitch −0.64403 rad，都超过每轴 0.02 rad 门槛，但拖动同时破坏了一格。有效飞行夹具的其余隔离复验记录双轴增量为 0。另一次夹具越过世界高度上限，玩家回到出生点。仅在隔离设置中禁用攻击后，两轮拖动未发生编辑，两轴读数均为 0。游戏鼠标捕获和工具投递仍需区分。[逐轮断言](../../dist/m1-water-native.RUzYt3/result.json) · [解绑攻击复验](../../dist/m1-water-look-isolated.9ttDdL/drag-2/result.json) |
| 诊断复现 | 捕获后的 Cocoa 相对位移 | 独立构建在同一 M5 捕获鼠标并收到左键和中键。五条 Cocoa 移动事件记录到不同窗口坐标，各条 `deltaX` 和 `deltaY` 均为 0。Macroquad 订阅坐标和最终视角保持一致，关窗保存字节与夹具相同。当前生产包的双轴验收状态维持未通过。[事件日志](../../dist/m1-captured-mouse-trace/window/process.log) · [诊断版本与命令](../../dist/m1-captured-mouse-trace/result.json) |
| 通过，限诊断 | 双轴位移从 Miniquad 回调传入相机及存档 | 同一个诊断窗口中，工具拖动仍只改变 Cocoa 坐标。给 Miniquad 回调一次明确的 `(32, -24)` 位移后，相机偏航变化 0.083776 rad、俯仰变化 0.062832 rad。最新生产签名包独立重开该隔离存档并逐字节重存。诊断使用合成回调，生产包原生视角仍维持未通过。首两次窗口定位错误在原生窗口缩放后恢复。[诊断、命令、版本与日志](../../dist/m1-mouse-callback-control/result.json) |
| 中止后重试通过 | 第一次重开窗口绑定 | 窗口工具定位到没有隔离变量的重复后台启动，游戏显示存档目录不可用。结束自动启动的重复进程后，同一个预定隔离进程完成重开和关窗。[初次绑定](../../dist/m1-water-native.RUzYt3/restart-binding.json) · [窗口异常记录](../../dist/m1-water-native.RUzYt3/window-anomalies.log) |
| 通过，限已测用例 | Java Edition 26.3 客户端对照 | 本机原版 JAR 与 Mojang 版本元数据匹配。M5 隔离世界内通过 127 项首进程断言、3 项重启断言，其中十种方块的 40 项交互与当前签名源码匹配。另有 6 次外部鼠标操作，4.99/5.01 格、玩家占位与侧向窄缝的 12 项拾取和最终方块断言全部匹配。两次窗口等待超时、一次羊毛射线夹具失败及早期 SDL 回放失败均已留档。[原版与重启](../../dist/m1-java-current-palette-retest/result.json) · [方块配对](../../dist/m1-java-current-palette-pair/result.json) · [窗口配对](../../dist/m1-java-window-pair/result.json) |
| 部分通过 | 方块碰撞、支撑和流体对照 | 石墙、玻璃墙的阻挡、红灌木的通行及失去支撑后的移除共四项匹配。原版水源向下和侧下方传播，Rust 对照中两格在 120 个模拟 tick 后仍为空气，两项判为失败。[双方运行和判定](../../dist/m1-java-current-states-pair/result.json) |
| 部分通过 | 沙子重力与创造模式基岩 | 七项双端断言中四项匹配。原版沙子会落到被移除的支撑格，Rust 版在 120 tick 后仍留在原处。原版创造模式可破坏 y=0 基岩，Rust 版的底层写保护保留该格。首轮尝试把基岩加入 y=46 的 Rust 夹具，被存档规则过滤，失败记录保留。[原版客户端与 Rust 对照](../../dist/m1-java-block-edges-retest/result.json) |
| 通过 | 原木三轴原生放置与重开 | 最新签名包通过快捷键 4 选块和鼠标右键放置。西面、顶面和北面分别保存为 X、Y、Z 轴，与 Java 26.3 客户端对应观察一致。三个隔离存档均由独立进程重开、实绘和重存，文件 SHA-256 各自一致。[操作、版本和原始记录](../../dist/m1-native-poplar-current/result.json) |
| 通过 | 层架蘑菇原生放置与跨区块支撑 | 最新签名包右键放置西向幼株到 x=79，关窗写入 v4。用只调整机位的副本重开，鼠标左键破坏 x=80 的石头后，两格都变为空气。Java 26.3 的西向幼株放置和破坏支撑后的状态一致。最终 v2 副本经独立进程重开并逐字节重存。[操作、版本和原始记录](../../dist/m1-native-shelf-current/result.json) |
| 通过，限原版 | 层架蘑菇随机更新与骨粉 | Java 26.3 客户端九项断言通过。西向幼株的方块状态不参与随机 tick，在 `randomTickSpeed=128` 下运行 40 个服务端 tick，仍为 `age=0`。使用骨粉后客户端和服务端同步到 `age=1`，再次使用返回 `Pass`。Rust 端骨粉交互尚未实现，配对未执行。[命令、版本与运行记录](../../dist/m1-java-shelf-growth-1/result.json) |
| 通过 | 旧格式层架蘑菇存档重开 | 最新签名包读取带旧 `ShelfMushroom` 记录的合成 v1 隔离夹具，写入带 CRC 的 v2 并保留逐字节相同的 v1 备份。独立进程重开、实绘和保存，产物与首次落盘逐字节相同。旧方块保留原状态。[实机记录与 SHA-256](../../dist/m1-legacy-shelf-reopen/result.json) |
| 通过 | Macroquad OpenGL 性能与 GPU 缓冲 | 当前包通过 12 秒区块流式、4 秒静态重开，以及 30 分钟持续流式和独立重开。长测平均 59.98 FPS，1% Low 42.48 FPS，p99 21.29 ms，CPU 16.46%（单逻辑核），RSS 平均 83.96 MiB、峰值 149.84 MiB。90 次自动保存和一次退出保存成功，重开 SHA-256 一致。[基准及原始数据](../../BENCHMARKS.md#水面遮挡修补包实测) · [长测核验](../../dist/m1-water-soak.8Hrd4P/result.json) |
| 通过，限共用房间 | Java 26.3 与 Rust 应用帧循环对照 | 每端三次，均实际渲染 1,001 格布局，按 10 秒预热和约 30 秒采样。三轮中位数 p99 为 Java 17.15 ms、Rust 19.23 ms，CPU 为 37.50% 和 15.18%，平均 RSS 为 924.96 和 148.77 MiB。光照、界面、房间外区块任务和帧节奏仍有差异，完整等负载验收待执行。首次因 Rust 测试夹具名称错误而失败，已保留记录。[统计口径](../../BENCHMARKS.md#共用房间实测) · [原始日志与版本](../../dist/m1-java-rust-room-30s/result.json) |
| 通过，限最小场景 | Metal 双候选 | 两套独立探针均完成锁定离线构建、M5 像素检查与三轮应用帧循环采样。GPU 缓冲生命周期和帧时间待验证。 [实测复验](#m5-metal-实验复验) · [选型记录](../../ADR/0001-core-and-renderer.md) |
| 通过，限 OpenGL | 共有渲染场景基线 | 独立 Macroquad 探针用相同场景网格、1536 × 1024 物理分辨率和公共采样器完成三轮。实拍验证墙面遮挡及玻璃混合。帧节奏为 CVDisplayLink，Metal 候选使用 FIFO。[截图、版本及原始数据](../../dist/m1-macroquad-shared-scene/result.json) |

验收索引目前包含 284 份凭证，其中 222 份通过、33 份失败、13 份部分通过、7 份中止、1 份取消、1 份未执行、1 份预期失败及 6 份汇总。完整等负载 Java 性能对照和两个 Metal 候选的实测状态另列在验收汇总中。历史结果保留对应版本。[验收汇总](../../dist/m1-acceptance-audit/acceptance.json) · [凭证及哈希](../../dist/m1-acceptance-audit/result-index.json)

视觉侧已载入 20 张本机原版方块 PNG、14 个界面精灵和六面全景。完整模型、流体动画、群系染色、光照、完整设置及创造物品栏仍有差距。已确认的行为差异包括水流传播、沙子重力、创造模式基岩、树叶状态和快捷栏持久化。层架蘑菇成熟态、骨粉交互及地形生成的旧蘑菇状态转换仍待对齐。世界当前边界为 160 × 160 × 56 格，无限世界验收列入 M2。网格构建与上传仍占用窗口线程。[资源加载日志](../../dist/m1-water-native.RUzYt3/play/process.log) · [技术债](../../TECHNICAL_DEBT.md) · [无限世界计划](../../PLAN.md#m2-无限地图验收)

**M1 仍待验收。** 当前签名包的纯相对鼠标双轴验收未通过，Metal 缓冲生命周期与代表性区块负载待实测。阶段验收的分类、历史失败、取消及中止记录见审计索引。 [验收汇总](../../dist/m1-acceptance-audit/acceptance.json) · [历史凭证索引](../../dist/m1-acceptance-audit/result-index.json)

## 层架蘑菇修补包验收记录

层架蘑菇签名包修复了新放置的幼株。方块朝向取决于可用的侧面支撑。碰撞和拾取采用菌盖、菌柄的几何范围。破坏支撑时，蘑菇在同一模拟 tick 移除，即使两格处于不同区块。离线 Release 通过 33 项，另有 1 项迁移测试助手标为忽略。[测试命令](../../dist/m1-shelf-mushroom/commands.txt) · [版本清单](../../dist/m1-shelf-mushroom/versions.sha256) · [验收证据](../../dist/m1-shelf-mushroom/result.json)

| 状态 | 验收项 | 实测结果 |
| --- | --- | --- |
| 通过 | 本机原版对照与 Rust 回归 | Java 26.3 客户端记录西向幼株和移除支撑后的结果。官方 JAR 的探针输出四向幼株形状及西向三条射线。Rust 回归覆盖无支撑拒绝放置、玻璃支撑、跨区块移除、形状碰撞和射线。[原版客户端](../../dist/m1-vanilla-shrub-support-retest/result.json) · [几何探针](../../dist/m1-shelf-mushroom/java-probe.log) · [Rust 测试](../../dist/m1-shelf-mushroom/tests.log) |
| 通过 | v4 重开、绘制与退出保存 | M5 签名包读取含西向幼株的 v4 副本。关停后核对 CRC、方块、种子和玩家状态一致，截图中暂停菜单遮住部分模型。主档和备份通过 SHA-256 校验。[重开证据](../../dist/m1-shelf-mushroom/render/result.json) · [实际截图](../../dist/m1-shelf-mushroom/render/rendered.png) · [主档校验](../../dist/m1-shelf-mushroom/protected-after.log) |
| 中止 | 原生键鼠自动化 | 窗口操作超时。程序日志记录进入隔离世界和后续未纳入脚本的输入，受控放置、碰撞与双轴视角序列仍待验收。[中止记录](../../dist/m1-shelf-mushroom/native/result.json) |
| 未执行 | 生长、旧世界蘑菇迁移和渲染候选 | 修补覆盖新放置的幼株。自然生长、骨粉、旧地形生成蘑菇的迁移和新包 30 分钟连续压力测试待执行。Bevy 与 winit + wgpu 缺少依赖且未完成 Metal 实测。[兼容性](../../COMPATIBILITY.md#层架蘑菇幼株复验) · [渲染 ADR](../../ADR/0001-core-and-renderer.md) |

Macroquad OpenGL 的 v4 流式和静态重开短测通过。M1 仍在验收，M2 进入条件未满足。[性能数据](../../BENCHMARKS.md#层架蘑菇修补包实测) · [验收索引](../../dist/m1-acceptance-audit/acceptance.json)

## 原木轴向修补包验收记录

原木轴向签名包按命中面选择 X、Y 或 Z 轴，年轮位于轴向的两端。MacBook Air M5 上的离线 Release 套件通过 29 项，另有 1 项迁移测试助手标为忽略。[构建与测试](../../dist/m1-poplar-axis/commands.txt) · [版本清单](../../dist/m1-poplar-axis/versions.sha256) · [验收证据](../../dist/m1-poplar-axis/result.json)

| 状态 | 项目 | 实际结果 |
| --- | --- | --- |
| 通过 | 原木核心行为 | 修补前点击侧面仍得到竖放原木，回归用例复现失败。修补后六个面通过，并核对三种轴向的端面及树皮映射。本机 Java 26.3 对照覆盖西面、顶面和北面。[修补前](../../dist/m1-poplar-axis/before.log) · [Release 回归](../../dist/m1-poplar-axis/tests.log) · [Java 实测](../../COMPATIBILITY.md#杨木原木轴向复验) |
| 通过 | 三轴实绘与保存 | 从预置 X、Y、Z 轴向的独立存档启动实际签名包，渲染截图后退出保存。测试校验了种子、方块状态与玩家位置和朝向。含横放原木的快照使用 v3，其余快照保持 v2。上一签名包拒绝打开 v3，带 v2 备份的隔离用例通过文件哈希校验。[读取命令](../../dist/m1-poplar-axis/reopen-command.txt) · [X 轴实绘](../../dist/m1-poplar-axis/reopen-x/rendered.png) · [Y 轴实绘](../../dist/m1-poplar-axis/reopen-y/rendered.png) · [Z 轴实绘](../../dist/m1-poplar-axis/reopen-z/rendered.png) · [旧包保护](../../dist/m1-poplar-axis/old-reader/result.json) |
| 中止与未执行 | 当前包原生按键与鼠标 | X 轴原生点击尝试在标题页遇到窗口坐标投递错误并关窗。当前包的原生放置、移动、跳跃和双轴视角仍待补测。前包的实机结果按版本保留。[中止记录](../../dist/m1-poplar-axis/x/result.json) · [前包原生套件](../../dist/m1-native-acceptance.2ljjKo/result.json) |
| 通过 | 当前包渲染短测 | 以带 X 轴原木的 v3 存档为夹具，12 秒流式与 4 秒静态重开通过。主档及备份通过 SHA-256 校验。[性能基准](../../BENCHMARKS.md#原木轴向修补包实测) · [主档校验](../../dist/m1-poplar-axis/protected-after.log) |

水流、层架蘑菇、树叶状态及快捷栏持久化继续待对齐。Metal 依赖与候选实测仍待审批，当前保留 Macroquad OpenGL。**现有证据尚未满足 M2 进入条件。** [待办与历史证据](../../dist/m1-acceptance-audit/acceptance.json) · [无限地图计划](../../PLAN.md#m2-无限地图验收)

## 红灌木修补包验收记录

本节记录红灌木修补版，测试设备为 MacBook Air M5、macOS 26.5.1、arm64。离线 Release 回归通过 26 项，另有 1 项迁移测试助手标为忽略。应用签名和 ZIP 校验通过。[构建与测试命令](../../dist/m1-shrub-support/commands.txt) · [版本清单](../../dist/m1-shrub-support/versions.sha256) · [Release 测试](../../dist/m1-shrub-support/tests.log)

| 状态 | 项目 | 实测结果 |
| --- | --- | --- |
| 通过 | 红灌木放置及支持更新 | Java 26.3 实测石头和沙子拒绝种植，草方块和泥土允许种植，破坏泥土后灌木移除。Rust 回归覆盖同四种支撑。当前包的 M5 窗口测试通过泥土种植、石头拒绝与木板放置对照、打掉支撑、关窗和独立重开。重开副本 SHA-256 一致，真实主档和备份通过校验。[当前包实机](../../dist/m1-shrub-support/result.json) · [Java 实机](../../dist/m1-vanilla-shrub-support-retest/result.json) |
| 失败后通过 | Rust 回归与 Java 夹具 | Rust 修补前错误地允许在石头上种植。Java 首轮的沙子失去下方支撑并下落，导致拾取断言失败。补给沙子下方石块后按原判据复测，首进程 127 项、重启 3 项断言通过。[Rust 修补前](../../dist/m1-shrub-support/before.log) · [Java 首轮](../../dist/m1-vanilla-shrub-support/result.json) |
| 通过 | Macroquad 短测 | 当前包的 12 秒流式与 4 秒静态重开通过。帧循环指标、进程采样和 GPU 缓冲账目已落盘。[当前包性能](../../BENCHMARKS.md#红灌木修补包实测) |
| 中止 | 鼠标视角诊断 | 独立诊断包在标题页遇到窗口测试工具超时，关窗退出。游戏内位移回调没有得到观察。此前两轮静止飞行视角验证仍为失败，当前包的完整原生输入套件待补跑。[诊断记录](../../dist/m1-look-diagnostic/result.json) · [前包双轴结果](../../dist/m1-native-acceptance.2ljjKo/look/result.json) |
| 未执行 | Metal 两候选与最新包 30 分钟连续采样 | Metal 依赖仍待下载批准。以当前阶段的单人游戏修补为优先。Macroquad OpenGL 为实测基线，Metal 选型待实测。30 分钟连续数据来自界面更新包。[渲染 ADR](../../ADR/0001-core-and-renderer.md) · [连续采样](../../dist/m1-ui-latest-soak/stress/stress-1/result.json) |

方块状态的剩余差异包括水流、层架蘑菇形状与支撑、原木轴向和树叶状态。世界仍是 160 × 160 × 56 格，按需生成的地图列入 M2 默认新世界验收。 [原版差距](../../COMPATIBILITY.md#红灌木支撑复验) · [无限地图条件](../../PLAN.md#m2-无限地图验收)

## 贴身放置签名包验收记录

本节记录上一版 `m1-placement-width` 签名包。测试设备为 MacBook Air M5、macOS 26.5.1、arm64。源码无 Git 提交，以文件清单 SHA-256 追溯。包 SHA-256 为 `895490cfce1954f2d028246583fb875bb6d0c94a7f9376923ffa21b4ac4c7275`，源码清单 SHA-256 为 `e04f9a30aabfa66a3e9367b940ac794f875d3c2b9bdbfdd9db059b51da05b5f7`。[版本清单](../../dist/m1-placement-width/versions.sha256)

| 状态 | 项目 | 实际结果 |
| --- | --- | --- |
| 通过 | 构建和签名 | arm64 Release 构建、签名和 ZIP 校验通过。离线 Release 套件 25 项通过，另有 1 项迁移测试助手标为忽略。贴身放置回归在修补前复现失败，在修补后通过。[命令](../../dist/m1-placement-width/commands.txt) · [测试](../../dist/m1-placement-width/tests.log) · [签名](../../dist/m1-placement-width/codesign.log) · [修补前失败](../../dist/m1-placement-width/before.log) |
| 通过 | 原生移动、跳跃、选块、跨区块放置和破坏 | W 将 x 从 77.5 移至 78.65002。空格从 y = 45 起跳，暂停保存时为 y = 45.905。数字 8 选中玻璃。对着 x = 80 的石头，在相邻区块 x = 79 实际完成放置、破坏、再放置玻璃。[输入步骤](../../dist/m1-native-acceptance.2ljjKo/input-steps.txt) · [实机记录](../../dist/m1-native-acceptance.2ljjKo/result.json) |
| 通过 | 菜单保存、独立重启、关窗保存 | 新进程进入隔离世界后实绘玻璃和石头，关窗保存成功，种子、编辑、位置及飞行状态一致。窗口交互后视角变化，两份保存文件的 SHA-256 不同。[菜单退出](../../dist/m1-native-acceptance.2ljjKo/play/result.json) · [重启](../../dist/m1-native-acceptance.2ljjKo/restart/result.json) |
| 未通过 | 原生鼠标双轴 | 两次静止飞行用例保存的 yaw 和 pitch 增量均为 0，低于每轴 0.02 rad。首轮有窗口投递错误，复验报告投递成功但角度仍未改变。前一签名包曾达到阈值。当前证据尚无法区分自动事件投递与游戏捕获的问题。[首轮](../../dist/m1-native-acceptance.2ljjKo/look-first/result.json) · [复验](../../dist/m1-native-acceptance.2ljjKo/look/result.json) · [前包通过](../../dist/m1-ui-mouse-retest/result.json) |
| 中止 | 首次独立重启操作 | 窗口工具返回 `noWindowsAvailable`，该进程在标题页关窗，未进入游戏。另一个独立进程完成上表的重开验证。[中止记录](../../dist/m1-native-acceptance.2ljjKo/restart-title-aborted/result.json) |
| 通过 | 强制终止与损坏恢复 | 最新包在编辑时被 SIGKILL，上一份落盘文件和重启产物哈希一致。损坏头部的独立副本从备份恢复，损坏原件保留。真实主档、备份和源夹具通过 SHA-256 校验。[测试命令](../../dist/m1-package-validation.Jp4X48/save-command.txt) · [结果](../../dist/m1-package-validation.Jp4X48/save-process/result.json) · [保护校验](../../dist/m1-package-validation.Jp4X48/protected-after.log) |
| 部分通过 | Java 26.3 行为对照 | 本机官方客户端首轮 115 项断言、重启 3 项通过。已配对的十种方块在定点石质平台上的拾取、放置、再拾取和破坏共匹配 40/40，玻璃占位几何匹配 3/3。早期实机和回放另覆盖石墙、玻璃墙、跨区块回访及重开。红灌木支撑、水流、树叶状态、层架蘑菇形状、原木轴向和快捷栏持久化仍有差距。[原版运行](../../dist/m1-vanilla-palette/result.json) · [配对结果](../../dist/m1-palette-acceptance.LfqUTG/result.json) · [几何](../../dist/m1-palette-acceptance.LfqUTG/geometry-result.json) · [兼容性](../../COMPATIBILITY.md#当前签名包与-java-263-对照) |
| 未通过 | Java SDL 回放 | 两次自动回放均在首个右键用例失败，分别停于回调状态检查和 SDL 投递的游戏场景前置检查。原版游戏接口和 MouseHandler 回调的已通过用例有各自证据。原版系统鼠标边界用例待验证。[首轮](../../dist/m1-vanilla-sdl-events/result.json) · [重试](../../dist/m1-vanilla-sdl-events-retest/result.json) · [回调通过](../../dist/m1-vanilla-mouse-callbacks/result.json) |
| 通过 | Macroquad 渲染短测 | 最新包区块流式 12 秒与静态重开 4 秒均通过。GPU 缓冲上传及释放账目平衡，静态预热后未重传，重开存档逐字节一致。[测试命令](../../dist/m1-package-validation.Jp4X48/gpu-command.txt) · [原始数据](../../BENCHMARKS.md#贴身放置修补包实测) |
| 通过与独立失败记录 | 前一签名包连续压力测试 | 前包应用帧循环采集约 30 分钟，正常退出，重开保存字节一致。补充核验要求刚好 90 次自动保存，日志实际记录 89 次自动保存及 1 次退出保存，该补充核验保留失败。最新包的 30 分钟复测待执行。[连续采样](../../dist/m1-ui-latest-soak/stress/stress-1/result.json) · [补充核验](../../dist/m1-ui-latest-soak/result.json) |
| 未执行 | 两套 Metal 候选与同场景性能对照 | 两项共享场景及计时测试通过，离线 Cargo 依赖解析因缓存没有 Bevy 返回 101。两套 Metal 编译、运行、同像素尺寸与 FIFO 的测量、画面、深度、透明和 GPU 缓冲验证待执行。Macroquad OpenGL 保留为已实测基线，渲染选型待定。与 Java 的同负载性能对照也待执行。[离线结果](../../dist/m1-ui-metal-acceptance/result.json) · [渲染 ADR](../../ADR/0001-core-and-renderer.md) |

当前包读取本机 Java 26.3 的 20 张方块 PNG、六面菜单全景、部分 HUD 和字形。地形网格、光照、环境遮蔽、云和雾由 Rust 版绘制，保留独立草方块图标与 `RUST EDITION` 字标。原版模型、方块状态渲染、动画、群系染色、完整设置和创造物品栏仍待对齐。[资源来源与验证](../../COMPATIBILITY.md#java-263-方块贴图) · [当前运行日志](../../dist/m1-native-acceptance.2ljjKo/play/process.log)

当前 M1 世界为 **160 × 160 × 56 格**。M2 已将默认新世界的按需生成列为验收项，覆盖旧边界外及负坐标探索、回访恢复、退出重启、内存预算和旧存档副本迁移。其余技术债包括主线程网格构建、macOS 分发矩阵和上述输入及行为缺口。[无限地图计划](../../PLAN.md#m2-无限地图验收) · [技术债](../../TECHNICAL_DEBT.md)

结果索引保留 171 份记录。138 通过、14 失败、7 部分通过、3 中止、1 取消、1 未执行、1 预期失败，另有 6 份汇总。每份结果保留原文件及 SHA-256，旧版证据按原版本归档。Metal 的后续动作是经批准后从 crates.io 下载 Bevy 0.20.1、winit 0.30.13、wgpu 30.0.2、pollster 0.4.0 及传递依赖，写入独立 Cargo 缓存及实验锁文件，使用本机工具链构建两套 arm64 实验。[证据索引](../../dist/m1-acceptance-audit/result-index.json) · [索引脚本](../../dist/m1-acceptance-audit/audit.py)

## 历史验收记录

测试设备为 MacBook Air M5、16 GB、macOS 26.5.1。仓库尚无提交，应用和测试通过源码文件清单及二进制 SHA-256 对应版本。[环境](../../dist/m1-verify.Cv0BFF/desktop-environment.log) · [源码清单](../../dist/m1-verify.Cv0BFF/source-sha256.txt) · [打包产物 SHA-256](../../dist/m1-verify.Cv0BFF/package-sha256.txt)

| 项目 | 验证结果与证据 |
| --- | --- |
| 构建和 macOS 图标 | `cargo build --release --locked --offline` 成功。arm64 应用的本地签名和 ZIP 检查通过。从本机 Java 26.3 纹理重新生成草方块 PNG 与源图一致，应用包内嵌图标的 1024 像素版本通过逐像素核对。[构建](../../dist/m1-verify.Cv0BFF/build.log) · [签名](../../dist/m1-verify.Cv0BFF/codesign.log) · [ZIP 校验](../../dist/m1-verify.Cv0BFF/zip-verification.log) · [图标校验](../../dist/m1-verify.Cv0BFF/icon-verification.log) |
| 世界与固定步长 | 离线回放验证区块和垂直分段边界、卸载后保留编辑、不同线程数下的方块校验、射线距离和跨边界放置破坏。三轮离线回归各通过 19 项。当前世界沿用原型的有限尺寸和生成规则。[测试](../../dist/m1-verify.Cv0BFF/test-3.log) |
| 早期签名包实机回归 | arm64 验证包完成跨区块飞行编辑、静态 GPU 缓冲复用、20 tick 方块交互回放。七个场景均通过。其中三个重新打开了保存重试、放弃保存和长测产物的副本。三个场景的种子、编辑和玩家位置均校验一致。放弃保存产物在重开并写入的副本中按规范顺序重新排序了编辑清单。[命令](../../dist/m1-verify.Cv0BFF/run-desktop-retests.zsh) · [验证汇总](../../dist/m1-verify.Cv0BFF/final-desktop-verification.json) |
| 正常退出与恢复 | 菜单退出、窗口关闭及强制终止均有独立测试副本的保存或重开记录。保存锁在后台写线程结束后显式释放，保留重复描述符时可立即重新打开。失败日志已归档。[M0 退出与恢复汇总](M0-REPORT.md) · [锁回归失败日志](../../dist/m1-verify.Cv0BFF/test-before-lock-fix.log) |
| 桌面写入故障 | M5 两个隔离副本分别运行 F5 重试后保存退出、选择不保存退出。重试后玩家位置与飞行状态写入主档，备份保留旧状态。明确放弃时主档 SHA-256 一致。真实主档和备份的 SHA-256 前后相同。[脚本校验](../../dist/m1-verify.Cv0BFF/ui-outcomes.json) · [主档和备份校验](../../dist/m1-verify.Cv0BFF/protected-save-verification.log) |
| 较新格式的备份保护 | 旧实现会在保存 v2 主档时覆盖 v3 备份。修复后 20 项离线回归通过，M5 签名包在独立副本拒绝轮换 v3 备份，主档及备份的 SHA-256 与测试前一致。[失败记录](../../dist/m1-backup-guard.xnKF61/test-before.log) · [实机验证](../../dist/m1-backup-guard.xnKF61/newer-backup/result.json) · [新版包 SHA-256](../../dist/m1-backup-guard.xnKF61/package-sha256.txt) |
| 30 分钟压力和性能 | 含备份保护修复的签名包通过连续 30 分钟压力测试。90 次自动保存成功，地形 GPU 缓冲累计上传与释放字节相等，重启副本后的 SHA-256 一致。程序帧循环平均 60.00 FPS、1% low 43.58 FPS、p99 22.02 ms。CPU 为一个逻辑核的 21.42%，RSS 平均 100.39 MiB、采样峰值 123.19 MiB。[校验汇总](../../dist/m1-backup-guard.xnKF61/continuous.GheNfF/verification.json) · [重启结果](../../dist/m1-backup-guard.xnKF61/continuous.GheNfF/reopen/static-1/result.json) · [原始记录与版本](../../BENCHMARKS.md) |
| 顶点精简复验 | 长测结束后用同一场景交替运行改动前后各三轮。对照中 p99 中位数为 22.18 → 21.70 ms，上传量为 101.2 → 63.5 MB，静态比较区域的 319,200 个像素一致。系统呈现时间和 GPU 利用率未采集。[六轮数据](../../dist/m1-verify.Cv0BFF/isolated-ab/profile/summary.json) |
| Java 26.3 对照 | 用户提供的客户端 JAR、5,149 个资源对象及 80 个符合 macOS 规则的库均与 Mojang 清单匹配。最新签名包在 M5 直接从该 JAR 载入 20 张 PNG。原版客户端以 arm64 Java `25.0.5.1` 打开隔离世界。已验证跨区块放置和完整客户端重启，重启后两格方块、玩家位置、朝向及快捷栏一致。逐次破坏的覆盖见下表。[兼容性矩阵](../../COMPATIBILITY.md) · [原版隔离启动](../../dist/m1-vanilla-boot.dEKOrY/isolated-world.json) · [完整重启](../../dist/m1-vanilla-boot.dEKOrY/full-restart.json) |
| 渲染后端选型 | Macroquad OpenGL 路径已在实机运行。Bevy 与 winit + wgpu 已有共享场景、帧采样和独立窗口代码。两项共享测试通过，同机脚本的进程采样与失败识别已用无窗口进程验证。离线缺少依赖，Metal 编译、实际画面和性能待验证。[渲染 ADR](../../ADR/0001-core-and-renderer.md) · [脚本验证](../../dist/m1-probe-benchmark.407zSW/headless-sampler/result.json) · [实验源码 SHA-256](../../dist/m1-probe-benchmark.407zSW/source-sha256.txt) |
| 启动资源故障 | 三份隔离构建在 M5 渲染了关键字体、贴图和着色器的故障提示。额外的可选资源故障构建通过启动与保存。该轮签名包通过 20 项离线测试、交互回放和存档重开。表中的 30 分钟数据对应此前的备份保护版本。[故障验证](../../STABILITY.md) · [该轮应用包 SHA-256](../../dist/m1-startup.wMk6oc/release-sha256.txt) |

保存故障使用专用测试路径。目录注入只发生在测试副本的 `.rustcraft-pending` 位置。窗口检查工具曾在重试用例退出后重新启动测试包到标题页，该额外进程已停止，真实世界与备份的校验记录已保留。[重启检查记录](../../dist/m1-verify.Cv0BFF/retry/ui-inspection-relaunch.log)

备份保护问题复现后，先前启动的重复压力测试提前结束，保留了中止记录。修复包第一次长测中发生合盖休眠，连续验证判为失败，产物副本重启后的 SHA-256 一致。复验同时检查墙钟与系统电源日志。[中止记录](../../dist/m1-current-soak.7SJHMB/interruption.log) · [休眠复核](../../dist/m1-backup-guard.xnKF61/stress/continuity-review.json)

早期原生输入补测启动并读入了隔离世界，macOS 锁屏使该轮窗口操作未执行。解锁后的复验使用原始签名包完成实际窗口操作。应用 ZIP SHA-256 为 `83cb8cd71dae5bf9cb8c319ea9f9cf7f666b03e60ea846ed763de486e220e8b9`，可执行文件 SHA-256 为 `7584181967630575c5a005d1cb6924d774dbe08607133e1e91d40ade292e277b`，源码文件清单 SHA-256 为 `337ee305d2a8db50ed4134e51924340bbe0902ce5bd57e663947214ecd89ef66`。[签名包哈希](../../dist/m1-desktop-input.VNiZDC/final/artifact-sha256.txt) · [源码文件清单](../../dist/m1-startup.wMk6oc/source-sha256.txt) · [设备](../../dist/m1-desktop-input.VNiZDC/final/environment.log)

| 改键前原生输入项目 | M5 实际结果 |
| --- | --- |
| 移动与跳跃 | 退出飞行后按 W，x 从 77.5 到 80.49004。空格后暂停，非飞行状态 y 从 45.0 到 46.096664。通过 |
| 选择、放置、破坏和跨区块 | 按 8 选择玻璃，从 x = 80 的石头西侧放置到 x = 79，左键依次破坏玻璃和石头。两列的空气编辑均写入存档。通过 |
| 保存、退出、重启 | F5 和菜单保存退出成功。重启进入隔离世界，随后经原生关闭按钮退出并保存。方块、种子和水平位置一致，角色继续自然落地。通过 |
| 鼠标视角 | 用户在 M5 上操作改键前签名包并保存退出。yaw 改变 1.032 rad，pitch 改变 −0.008399 rad，存档副本重开后保留两个角度。基础双轴响应复核通过。仅鼠标用例同时记录了移动和一处方块破坏，原脚本结果保留为失败。[实测复核](../../dist/m1-desktop-input.VNiZDC/final/mouse-check.onhh1uv9/mouse-look-review.json) · [原始运行](../../dist/m1-desktop-input.VNiZDC/final/mouse-check.onhh1uv9/result.json) |

原生输入按表执行，真实主档和备份哈希一致。[启动命令](../../dist/m1-desktop-input.VNiZDC/final/command.txt) · [操作序列](../../dist/m1-desktop-input.VNiZDC/final/window-steps.txt) · [事件与快照](../../dist/m1-desktop-input.VNiZDC/final/result.json) · [真实存档校验](../../dist/m1-desktop-input.VNiZDC/final/verified-protected-saves.log)

## 改键前签名包自动复测

在同一台 M5 上复核签名包、二进制和源码文件清单，使用 `cargo test --release --locked --offline --target aarch64-apple-darwin` 通过 20 项测试。签名包的桌面进程执行四轮自动复测，包括 20 tick 跨区块交互、12 秒区块流式运行及对两份产物分别重启。两次重开的存档 SHA-256 与复制前一致，GPU 静态缓冲在预热后复用，进程退出时累计释放量等于上传量。测试使用专用世界，真实主档和备份通过前后校验。[Release 命令](../../dist/m01-autonomous.KUSDoT/release-clean.zsh) · [Release 日志](../../dist/m01-autonomous.KUSDoT/release-clean.log) · [版本与签名](../../dist/m01-autonomous.KUSDoT/versions.sha256) · [两组桌面结果](../../dist/m01-autonomous.KUSDoT/simulation.log) · [流式与 GPU 结果](../../dist/m01-autonomous.KUSDoT/gpu-stream.log) · [主档校验](../../dist/m01-autonomous.KUSDoT/protected-after.log)

另用 macOS 窗口输入跑了两段完整进程。第一段选择玻璃、跨区块放置并按序破坏玻璃和石块，再移动、跳跃、F5、从菜单保存退出。第二段从前一段存档的逐字节副本启动，进入后通过窗口关闭保存。十项脚本断言全部通过。另两份独立副本分别验证了强制终止后保留上次落盘状态，以及头部损坏后从备份恢复并保留坏档。窗口检查工具在首次菜单退出后额外重启了一次标题页，已结束该额外进程并核对真实主档和备份哈希。[窗口复验](../../dist/m01-autonomous.KUSDoT/native-repeat.wOZaZE/result.json) · [重开日志](../../dist/m01-autonomous.KUSDoT/native-repeat.wOZaZE/restart/process.log) · [强制终止及恢复命令](../../dist/m01-autonomous.KUSDoT/save-process-command.txt) · [强制终止及恢复结果](../../dist/m01-autonomous.KUSDoT/save-process/result.json)

相同输入坐标和显式距离下，Mojang 26.3 原始类与 RustCraft 十项射线用例全部匹配。原版属性实测基础 4.5 格、创造模式 5.0 格，RustCraft 配置 6 格。层架蘑菇碰撞检查失败，原版的默认碰撞形状非空。玩家与玻璃格的占位比较中，明显重叠和有余量两项一致，站姿侧向窄缝用例失败。原版实体形状在该点仍留有间隙，RustCraft 拒绝放置。这里调用了官方属性及碰撞形状和 RustCraft 放置规则，完整的原版点击流程待执行。[射线及植被](../../dist/m01-autonomous.KUSDoT/behavior-comparison.json) · [距离实测命令](../../dist/m01-autonomous.KUSDoT/range/range.json) · [玩家占位](../../dist/m01-autonomous.KUSDoT/geometry/comparison.json)

窗口工具仍无法绑定运行中的 Java 原版窗口，本机测试命令的事件投递权限检查返回 false。严格的相对鼠标位移用例保留历史失败状态。原生选块、移动、跳跃、跨区块放置破坏及保存重启采用上节的实机记录。[权限预检](../../dist/m01-autonomous.KUSDoT/native-preflight.log) · [视角原始结果](../../dist/m1-desktop-input.VNiZDC/final/mouse-check.onhh1uv9/result.json)

## Windows 键位签名包与原版客户端回放

macOS 版使用 Option → Win、Control → Ctrl、Command → Alt，保留左右侧。M5 上的最终签名包通过 23 项离线 Release 测试。两组窗口组合键均产生预期的逻辑修饰状态，关窗成功保存。左右物理键的区分由代码回归覆盖，窗口工具只提供通用修饰键标志。最新版还通过跨区块交互回放、流式渲染及两次隔离存档重开。[构建和测试命令](../../dist/m1-windows-keys/final/commands.txt) · [当前包与源码 SHA-256](../../dist/m1-windows-keys/final/versions.sha256) · [原生组合键](../../dist/m1-windows-keys/final/native/result.json) · [回放和重开](../../dist/m1-windows-keys/final/simulation.log) · [区块流式场景](../../dist/m1-windows-keys/final/gpu-stream.log)

当前包另通过实际窗口的 Ctrl 地面移动、跳跃、选块和跨区块放置破坏。菜单保存后用新进程打开逐字节副本并关窗，方块编辑、水平位置和两个视角角度均恢复。单独两个副本分别通过强制终止后重开与损坏头部后的备份恢复。真实存档和源夹具 SHA-256 一致。[玩法复验](../../dist/m1-windows-keys/final/native-play/result.json) · [恢复测试](../../dist/m1-windows-keys/final/save-process/result.json) · [哈希校验](../../dist/m1-windows-keys/final/protected-after.log)

当前签名包的鼠标视角复验通过。窗口工具在空中测试姿态下拖动并中键定位，保存得到 yaw 变化 0.057600 rad、pitch 变化 0.081600 rad，角色坐标、飞行状态、种子和方块编辑一致。新进程读取存档、渲染并再次保存，产物 SHA-256 一致。窗口工具的输入序列包含按键进入与退出，视角部分由鼠标操作。历史失败仍留档。[视角结果](../../dist/m1-mouse-isolated/result.json) · [原生窗口日志](../../dist/m1-mouse-isolated/process.log) · [重载日志](../../dist/m1-mouse-isolated/reload-probe/process.log)

官方 Java 26.3 渲染窗口与集成服务器在隔离副本上通过 42 项自动断言，覆盖 5 格拾取边界、同区块及跨区块放置破坏、占位对照、原木三轴、层架蘑菇的方向与失去支撑后的移除、水桶放置和水向下传播。传送到 x = 1,032.5 后，两个测试区块均从客户端缓存和服务器完整及更新区块表中移除。返回后，两端恢复了蘑菇、石头和玻璃的状态。回放使用原版客户端交互接口。源测试世界与真实存档目录的文件哈希一致。[回放代码快照](../../dist/m1-vanilla-round-trip-4/source/VanillaClientCases.java) · [原版窗口证据](../../dist/m1-vanilla-round-trip-4/result.json)

原版退出与重载自动测试连续两轮通过。每轮第一进程通过 46 项断言并正常退出，脚本核对落盘文件已有变化，再启动独立进程。重开后的 3 项断言验证了跨区块石头、玻璃和两个朝向的杨木原木、玩家坐标与朝向、选中的玻璃以及客户端拾取结果。源测试世界和真实存档目录的哈希一致。[第一次重开](../../dist/m1-vanilla-restart-1/result.json) · [第二次重开](../../dist/m1-vanilla-restart-2/result.json) · [重开原始日志](../../dist/m1-vanilla-restart-2/restart.log)

扩展原版回放后，第一进程通过 58 项断言，重新启动后额外通过 3 项。RustCraft 对照程序使用和签名包一致的源码与锁文件离线构建。在相同起点和障碍坐标下，三项碰撞判定匹配，覆盖石墙、玻璃墙和红灌木。另三项原版一致性未通过，涉及移除支撑后的红灌木和水进入下方、侧下方空格。两端分别使用原版的显式位移和 RustCraft 的固定步长移动，位置值用于记录现场。RustCraft 的水用例直接放置水方块并运行 120 个固定 tick。[原版窗口和重开](../../dist/m1-vanilla-block-states-1/result.json) · [两端逐项对照](../../dist/m1-block-behavior-comparison/result.json)

原版射线与距离操作回放通过 74 项首进程断言及 3 项重开断言。将原版客户端记录的眼睛坐标和射线交给 RustCraft 核心后，统一使用 5 格距离时，8 项拾取结果全部匹配。使用各自默认值时有 7 项匹配。实际放置和破坏在 4.99 格处一致，在 5.01 格处各有一项差异。Java 通过游戏绑定触发操作，RustCraft 通过固定步长模拟触发。两端的原生事件路径需独立对照。[原版运行](../../dist/m1-vanilla-reach-actions-1/result.json) · [射线结果](../../dist/m1-pick-comparison/result.json) · [放置与破坏对照](../../dist/m1-reach-action-comparison/result.json)

同一台 M5 上，Java 26.3 与当前 RustCraft 签名包分别完成约 12 秒静态采样，实际帧缓冲均为 1140 × 720、垂直视野均为 58°。完整指标已归档。两端场景、工作量和帧节奏实现有差异，等负载比较待验证。[同机短测和原始数据](../../BENCHMARKS.md#java-对照实验)

## 异常与未执行记录

这一轮历史审计核对了 128 份留存结果的 SHA-256。历史 Release 回归的 `rust-objcopy` 曾因找不到 `libLLVM.dylib` 报调试信息剥离警告，测试进程退出码为 0。显式提供本机工具链的 LLVM 库搜索路径后，Windows 键位版的 23 项回归通过，日志未再出现该警告。[历史索引](../../dist/m1-desktop-input.VNiZDC/final/result-index.json) · [区块审计索引](../../dist/m1-acceptance-block-review/result-index.json) · [审计汇总](../../dist/m1-acceptance-block-review/audit.json) · [键位版 Release 日志](../../dist/m1-windows-keys/final/tests.log)

| 状态 | 项目与证据 |
| --- | --- |
| 失败，后续复测通过 | 显式空气重开、存档锁释放、较新备份保护。[空气编辑](../../dist/m1.6HjOQL/desk-stream-clock-fixed/restart-1/result.json) · [锁](../../dist/m1-verify.Cv0BFF/test-before-lock-fix.log) · [备份](../../dist/m1-backup-guard.xnKF61/test-before.log) |
| 失败或数据作废 | 休眠后的 30 分钟连续性复核失败，重开子项通过。旧版 CPU 计时单位有误，修复后重新采样。Python 元数据 TLS 校验失败，随后用系统 curl 重新核对。[休眠](../../dist/m1-backup-guard.xnKF61/stress/continuity-review.json) · [采样记录](../../BENCHMARKS.md) · [元数据失败](../../dist/m1-audit.FUZXFE/mcmeta-recheck.log) · [元数据复核](../../dist/m1-audit.FUZXFE/reference-curl/verification.json) |
| 预期失败 | 缺少完成标记的采样器负例正确返回失败。损坏资源和存档场景按各自回退或保护合同验收。[采样器](../../dist/m1-probe-benchmark.407zSW/missing-completion/result.json) · [保护测试](../../STABILITY.md) |
| 中止 | 两次早期长测分别由窗口关闭及菜单退出中止。存档保存成功，采样未达 30 分钟。[窗口关闭](../../dist/m1-audit.FUZXFE/stress/stress-1/result.json) · [菜单退出](../../dist/m1-gpu.QOAs2z/stress/stress-1/result.json) |
| 取消 | 备份保护修复后取消旧版重复长测。早一轮输入复测在发现字体缺字后停止。[长测](../../dist/m1-current-soak.7SJHMB/interruption.log) · [旧输入复测](../../dist/m1-exit.6Dkbpj/retry/outcome.log) |
| 失败，后续历史版本复测通过 | 早期单次拖动未改变视角，早期用户操作同时发生移动和方块破坏。后续窗口测试在空中隔离场景自动操作，双轴变化达到阈值，角色位置与方块均一致。首次重开在标题页关窗，只验证了读取。随后在另一个副本中完成重开、渲染和保存的复验。[历史失败](../../dist/m1-desktop-input.VNiZDC/final/mouse-check.onhh1uv9/result.json) · [首次重开](../../dist/m1-mouse-isolated/restart/process.log) · [历史通过](../../dist/m1-mouse-isolated/result.json) |
| 失败，缺少依赖 | Metal 双候选离线解析缺少 Bevy，Cargo 退出码为 101。两项共享测试通过。报告校验器用测试日志复验了匹配设置、分辨率变化和非 FIFO 模式等八个情形。[离线复跑](../../dist/m1-metal-surface-check/resolution.log) · [校验器测试](../../dist/m1-metal-surface-check/validator.log) · [共享测试](../../dist/m1-metal-surface-check/shared-tests.log) |
| 通过 | M5 上的原版 26.3 跨区块放置复验确认 [79, 46, 79] 为玻璃，[80, 46, 79] 为石块，与最新 RustCraft 签名包的放置事件一致。原版截图及存档均已归档。[放置对照](../../dist/m1-vanilla-boot.dEKOrY/glass-placement.json) |
| 通过 | 原版完整退出后由新进程重开，恢复了跨区块的玻璃和石块，以及位置、朝向和快捷栏。两次单独的左键操作先移除玻璃，再移除石块，与 RustCraft 的事件顺序一致。[重启](../../dist/m1-vanilla-boot.dEKOrY/full-restart.json) · [玻璃破坏](../../dist/m1-vanilla-boot.dEKOrY/glass-break.json) · [石块破坏](../../dist/m1-vanilla-boot.dEKOrY/stone-break.json) |
| 通过 | 石墙和玻璃墙均能阻挡玩家。原版客户端两轮均停在 x = 79.700，RustCraft Release 无窗口模拟两轮均停在 x = 79.647，墙面位于 x = 80。原版使用手动键盘输入，RustCraft 使用 40 个模拟 tick，停步坐标仅作观察对照。[石墙对照](../../dist/m1-vanilla-boot.dEKOrY/stone-wall.json) · [玻璃墙对照](../../dist/m1-vanilla-boot.dEKOrY/glass-wall.json) |
| 部分通过 | 保留首轮交互的证据缺口。同进程首次重进时方块、位置及快捷栏匹配，俯仰角变化约 2.85°。随后完整进程重启的复验中朝向匹配。[首轮交互](../../dist/m1-vanilla-boot.dEKOrY/first-interaction.json) · [首次重进](../../dist/m1-vanilla-boot.dEKOrY/first-reopen.json) · [完整重启](../../dist/m1-vanilla-boot.dEKOrY/full-restart.json) |
| 失败，确定存在差异 | 默认层架蘑菇的碰撞形状及玩家与玻璃之间的侧向窄缝用例。[碰撞形状](../../dist/m01-autonomous.KUSDoT/behavior-comparison.json) · [占位对照](../../dist/m01-autonomous.KUSDoT/geometry/comparison.json) |
| 失败，确定存在差异 | 原版红灌木失去支撑后移除，RustCraft 仍保留。原版水进入下方及侧下方，RustCraft 的对应格在 120 tick 后仍为空气。[方块状态对照](../../dist/m1-block-behavior-comparison/result.json) |
| 失败，默认交互距离差异 | 5.01 格处 Java 客户端未拾取目标，也未放置或破坏。RustCraft 的默认 6 格在这三个用例均能操作或命中。[射线对照](../../dist/m1-pick-comparison/result.json) · [放置与破坏对照](../../dist/m1-reach-action-comparison/result.json) |
| 失败，夹具修正后完成对照 | 首次原版占位夹具引用了此版本没有的玩家类型常量。改用 Mojang 的站立角色尺寸后完成三项对照，结果为两项通过、一项存在差异。[初次编译日志](../../dist/m01-autonomous.KUSDoT/geometry/compile-attempt/java.log) · [修正后的对照](../../dist/m01-autonomous.KUSDoT/geometry/comparison.json) |
| 失败，夹具修正后通过 | 原版窗口回放的前四轮分别遇到 API 编译失败、初始化超时及关闭崩溃、测试夹具未同步、通过项数量断言错误。最终按预期用例名称和状态逐项确认通过。[编译失败](../../dist/m1-vanilla-native-attempt-1/result.json) · [关闭崩溃](../../dist/m1-vanilla-native-attempt-2/result.json) · [同步超时](../../dist/m1-vanilla-native-attempt-3/result.json) · [计数断言](../../dist/m1-vanilla-native-attempt-4/result.json) · [末轮](../../dist/m1-vanilla-native-attempt-5/result.json) |
| 失败，增加测试距离后通过 | 原版区块回访加入服务器更新区块表检查后，x = 408.5 的测试等待超时。扩大至 x = 1,032.5 后，客户端缓存和服务器两张区块表均满足卸载条件，返回后状态恢复。[超时日志](../../dist/m1-vanilla-round-trip-3/process.log) · [复验](../../dist/m1-vanilla-round-trip-4/result.json) |
| 未执行 | 锁屏的第一轮窗口输入、无需按键的相对鼠标事件注入、原版占位及距离边角的真实鼠标事件、层架蘑菇自然生长和部分方块状态、同条件 Java 与 RustCraft 性能对照、Metal 候选编译运行及画面与 GPU 缓冲实测。[锁屏记录](../../dist/m1-desktop-input.VNiZDC/result.json) · [原版用例](../../COMPATIBILITY.md) · [渲染 ADR](../../ADR/0001-core-and-renderer.md) |

## 历史阶段结论

**M1 尚未满足本轮设定的 M2 进入条件。** 当前是可玩的有限世界与区块流式底座。Macroquad OpenGL 保留为已运行基线，Metal 选型待实测。最新包从本地原版资源核对和载入 20 张 PNG，网格、天空、云、雾和遮蔽由 RustCraft 绘制。完整原版模型、状态渲染、动画、染色和光照仍有缺口。现存工程债包括主线程网格构建、有限世界、macOS 分发矩阵与当前候选的长稳覆盖。[基准](../../BENCHMARKS.md) · [兼容性](../../COMPATIBILITY.md) · [技术债台账](../../TECHNICAL_DEBT.md) · [渲染 ADR](../../ADR/0001-core-and-renderer.md)

## 剩余验收条件

- **原生输入。** 当前自动化拖动未提供相对位移，双轴视角验收未通过。独立诊断已确认非零 Miniquad 回调可驱动双轴相机并保存。仍需能在捕获态送达相对位移的原生输入。[双轴复验](../../dist/m1-water-look-isolated.9ttDdL/drag-2/result.json) · [诊断对照](../../dist/m1-mouse-callback-control/result.json)
- **原版对照。** 窄缝、占位和距离边界已补齐窗口用例。剩余差异和待测项包括水流、树叶状态、快捷栏持久化、层架蘑菇成熟态和旧地形状态转换。静态房间已完成三轮对照，完整世界的渲染和区块模拟负载仍待对齐。[兼容性矩阵](../../COMPATIBILITY.md#水面修补包与-java-263-复验) · [共用房间实测](../../BENCHMARKS.md#共用房间实测)
- **Metal 编译。** M5 使用已有 Rust 1.100.1 和 macOS SDK 26.5 复跑，共享场景及采样两项测试通过。离线依赖解析因缺少 Bevy 失败。待批准从 crates.io 将 Bevy 0.20.1、winit 0.30.13、wgpu 30.0.2、pollster 0.4.0 及传递依赖下载到工作区独立 Cargo 缓存，生成实验锁文件并编译两套 arm64 测试程序。[共享复验](../../dist/m1-metal-resume.Vzo3MP/shared-tests.log) · [离线失败](../../dist/m1-metal-resume.Vzo3MP/offline-metadata.log) · [环境](../../dist/m1-metal-resume.Vzo3MP/environment.log)

## Minecraft Rust 版界面验收

当前签名包的窗口和应用名为 Minecraft。重绘了草方块应用图标，标题使用独立字标与「RUST EDITION」。全景与部分界面素材在运行时从本机 26.3 安装读取。arm64 Release 通过 24 项测试，另有一项由迁移测试调用的助手标为忽略。签名与 ZIP 校验通过。打包日志保留 rust-objcopy 缺少 libLLVM 的调试剥离警告。[命令](../../dist/m1-vanilla-ui/build-final.zsh) · [包和源码 SHA-256](../../dist/m1-ui-final/versions.sha256) · [Release 日志](../../dist/m1-ui-final/tests.log) · [构建日志](../../dist/m1-ui-final/build.log)

最新签名包实际验证快捷栏选块、跨区块放置玻璃、破坏玻璃和石头、改绑向上方向键并移动和地面跳跃。保存返回标题与独立进程重开通过。重开并关闭窗口后，隔离存档逐字节一致。真实主档和备份 SHA-256 一致。鼠标独立用例测得双轴变化，俯仰约 0.0157 rad，低于先前 0.02 rad 每轴标准，该项保留待复验状态。[原生断言和日志哈希](../../dist/m1-ui-final/result.json)

默认互动距离调整为 5 格。使用官方客户端的记录复验，8 项射线拾取和 4 项放置、破坏结果全部匹配。官方客户端原生鼠标边界仍待验证。本机 Java 渲染器另外导出了 7 个界面基准。当前只覆盖单人创造的主要界面，完整设置、世界管理和创造物品栏仍有差距。[拾取](../../dist/m1-pick-comparison-ui/result.json) · [放置与破坏](../../dist/m1-reach-action-comparison-ui/result.json) · [界面基准](../../dist/m1-vanilla-ui/result.json)

最新索引覆盖 140 份结果，保留历史判断和未通过记录。本轮签名包的固定步长回放和重开短测通过。M2 门槛仍未满足，Metal 候选编译与实机比较需按已约定的范围批准依赖下载。[结果索引](../../dist/m1-ui-final/result-index.json) · [基准记录](../../BENCHMARKS.md)

## 界面更新签名包验收复核

测试设备为 MacBook Air M5、macOS 26.5.1、arm64。验收汇总从实际过程日志、独立存档和版本清单读取。[验收汇总](../../dist/m1-ui-final/acceptance-retest.json) · [包与源码 SHA-256](../../dist/m1-ui-final/versions.sha256)

| 状态 | 项目 | 结果 |
| --- | --- | --- |
| 通过 | 界面更新包原生键鼠 | 移动、地面跳跃、选块、跨区块放置和破坏、保存回标题、重开与关窗保存均通过。原生鼠标复验的 yaw 为 0.248710 rad、pitch 为 -0.360192 rad，达到原定每轴 0.02 rad。位置、飞行状态和方块一致。新进程渲染后保存的 SHA-256 一致。[游戏测试](../../dist/m1-ui-final/result.json) · [鼠标与重开复验](../../dist/m1-ui-mouse-retest/result.json) |
| 通过 | 最新签名包存档保护 | 独立副本的 SIGKILL 返回 −9，重开后的存档与上次落盘一致。损坏头部的副本从备份恢复，并保留损坏原件。真实主档和备份 SHA-256 通过校验。[强制终止与恢复](../../dist/m1-ui-final/save-process/result.json) · [哈希校验](../../dist/m1-ui-final/save-retest/protected-after.log) |
| 通过 | Java 26.3 客户端复验 | 首进程通过 74 项断言，独立进程重启后通过 3 项。六个点击用例经过官方 MouseHandler.onButton，覆盖 4.99、5.01 格的放置与破坏，以及两个玩家占位场景。Rust 核心与 Java 客户端的距离结果 4/4 匹配，已有八项射线用例均匹配。[原版日志与断言](../../dist/m1-vanilla-mouse-callbacks/result.json) · [距离对照](../../dist/m1-ui-callback-comparison/reach-result.json) · [射线对照](../../dist/m1-pick-comparison-ui/result.json) |
| 通过 | Macroquad 实测 | 最新包通过区块流式加载、重建和缓冲释放，重开后通过静态缓冲复用检查。两轮各有完整帧时及进程 CSV。[最新短测](../../BENCHMARKS.md#最新签名包的区块流式与静态复验) |
| 未通过 | 原版行为一致性 | 石墙、玻璃墙、红灌木通行判定三项匹配。红灌木失去支撑、水向下和向侧下方流动三项仍不同。杨木原木轴向、层架蘑菇的碰撞和支撑、角色侧向窄缝以及完整快捷栏持久化有差距。[当前状态对照](../../dist/m1-ui-callback-comparison/states-result.json) · [兼容性矩阵](../../COMPATIBILITY.md) |
| 未执行 | Java 系统事件及性能对照 | 已验证的 MouseHandler 回调从客户端进程内触发。macOS/SDL 的原版窗口事件路径仍待验证。Java 与 Rust 的同负载性能比较待执行。[输入路径记录](../../COMPATIBILITY.md#java-263-鼠标回调与当前代码的行为对照) |
| 未执行 | 两个 Metal 候选 | 离线依赖解析在 Bevy 处返回 101，共享场景与计时两项测试通过。Metal 编译、两窗口等条件性能、画面、深度、透明和缓冲实测待执行。当前选型结论为保留实测过的 Macroquad OpenGL 路径。[本次失败与待执行项](../../dist/m1-ui-metal-acceptance/result.json) · [渲染 ADR](../../ADR/0001-core-and-renderer.md) |

新版从本机 Java 26.3 读取 20 张方块贴图及菜单全景、部分 HUD 和字形资源。标题字标和应用图标是 Rust 版的独立设计。完整菜单设置、创造物品栏、方块模型、动画、光照和染色仍有差距。当前包的流式短测已完成，30 分钟连续测试引用历史签名包。其他技术债包括有限世界、主线程网格构建与分发矩阵。[界面资料](../../dist/m1-vanilla-ui/result.json) · [技术债](../../TECHNICAL_DEBT.md) · [长测证据](../../dist/m1-backup-guard.xnKF61/continuous.GheNfF/verification.json)

复核索引含 151 份留存记录，其中 126 通过、9 失败、6 部分通过、2 中止、1 取消、1 未执行索引记录、1 预期失败，另有 5 份汇总记录。上一轮俯仰低于阈值的结果继续保留，由本次独立复验补齐。[索引](../../dist/m1-ui-final/retest-index.json) · [审计脚本](../../dist/m1-ui-final/audit-retest.py)

**M2 进入条件暂未满足。** Metal 实测所需的联网操作需按 M1 要求先获授权。从 crates.io 下载 Bevy 0.20.1、winit 0.30.13、wgpu 30.0.2、pollster 0.4.0 和传递依赖，写入工作区独立 Cargo 缓存和实验锁文件，再用已有工具链编译运行两个 arm64 实验。
