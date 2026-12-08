# 实测基准

首台目标机搭载 Apple M5 与 16 GB 统一内存，运行 macOS 26.5.1。M1 已完成 30 分钟连续压力测试、顶点精简的三轮同机对照，以及 Java 26.3 与最新 Rust 签名包的三轮同房间短测。独立 Metal 探针已完成三组同机短测。发布级长稳、完整世界工作负载对齐和 Metal GPU 帧时间待实测。

## 独立运行入口

建议提供共享核心的无窗口基准入口，以及使用正式渲染路径的窗口基准入口。前者服务区块、存档、实体和红石，后者服务画面、帧时间和资源压力。控制器接受场景 ID、种子、输入回放、持续时间、渲染配置与输出路径，用测试目录保存副本。记录结果为 JSON/CSV 和可读摘要，附复现命令与提交版本。

## 红石粉密集电路

MacBook Air M5 上运行 65×65 格红石粉网格。保持远端电源接通，切换近端电源 128 次。每次用两电源的距离公式校验全部 4,225 格。计时覆盖一次世界编辑和同步信号更新。最终构建记录的中位数为 **0.597 ms**，p99 为 **1.099 ms**，峰值为 **1.157 ms**。Java 同负载耗时仍待采集。 [汇总 JSON](dist/m3-redstone-wire.xymPIY/final/wire-stress.json) · [128 条原始采样](dist/m3-redstone-wire.xymPIY/final/wire-stress.csv) · [测试日志](dist/m3-redstone-wire.xymPIY/final/tests.log)

## 场景集

M3 的普通蜘蛛回放验证行为、存档和渲染截图。该轮未采集帧时间、CPU、RSS 或密集实体模拟开销。 [M5 回放](dist/m3-spider-use.bZfYbX/runtime/result.json)

M3 的沙砾回放记录了下落状态、采掘结果和重开。批量下落及生成器 9 的单区块耗时尚无专项测量。 [M5 回放](dist/m3-flint-use.Hgyamh/runtime-pickup/result.json)

M3 岩浆候选在 MacBook Air M5 上记录了新世界静止和区块编辑两个场景。每个场景预热 2 秒、采样 8 秒。帧时间取自程序帧循环，CPU 按一个逻辑核心为 100% 计。首轮与窗口回归有时间重叠，以下数据来自独立重跑。岩浆密集区和 Java 同场景采样待补。 [复测命令](dist/m3-lava-use.OQuIhH/pilot-command.zsh) · [运行元数据](dist/m3-lava-use.OQuIhH/pilot-isolated/run.json)

| 场景 | 平均 FPS | 1% low FPS | p99 帧时间 | CPU | 平均 RSS | 峰值 RSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 静止 | 60.01 | 55.26 | 17.92 ms | 18.55% | 153.94 MiB | 167.05 MiB |
| 区块编辑 | 59.71 | 22.01 | 43.70 ms | 25.63% | 155.25 MiB | 168.16 MiB |

[静止原始数据](dist/m3-lava-use.OQuIhH/pilot-isolated/static-1) · [编辑原始数据](dist/m3-lava-use.OQuIhH/pilot-isolated/edit-1) · [有重叠的首轮](dist/m3-lava-use.OQuIhH/pilot)

| 场景 | 主要测量 | 控制条件 |
| --- | --- | --- |
| 静态观景和固定路线飞行 | FPS、1% low、帧时间、CPU/GPU、内存、GPU 上传及 Draw Calls | 固定分辨率、视野、视距、模拟距离、光影、贴图、VSync 和 FPS 约束 |
| 新区块生成和已有区块重访 | 生成、读盘、解码、网格、上传与端到端延迟分别报告 | 固定种子、路线、速度和缓存工况。同种子地形有差异时用等效夹具另测 |
| 区块边界高频编辑 | 拾取处理、取消任务、重建次数、上传与帧尖峰 | 固定编辑坐标序列和每秒数量，检查最后的块和网格 |
| 密集实体与复杂地形 | 每 tick 耗时、碰撞候选、AI 更新量、寻路耗时 | 固定场地、实体类型、数量、目标和模拟距离 |
| 红石长链、环路和跨区块电路 | 每 tick 更新耗时、p99、队列深度、输出轨迹 | 固定电路、触发输入、初始顺序和场景状态，验证期待结果 |
| 空世界与重编辑世界存取 | 保存与加载耗时、写入字节、持久化延迟、恢复时间 | 固定数据量、磁盘、压缩设置、备份条件和提交频率 |
| 无 Mod 与带受支持扩展启动 | Mod 解析、验证、编译/加载、初始化和内存 | 固定扩展版本和大小。缓存冷启动和重启分别测量 |

## 指标与统计

- **帧率**用实际呈现帧数除以测量时间。**1% low** 用最慢 1% 帧时间的均值取倒数，样本数向上取整。另报帧时间中位数、p95、p99 和最长帧。
- **CPU**报告进程用户态与系统态时间，并以测量窗口归一化，注明 100% 代表一个逻辑核。**GPU**用 macOS 可用的 GPU 工具记录帧 GPU 时间、采样与占用口径。共享 GPU 计数器缺乏进程归属时按整机指标标注；缺测写「未采集」。
- **内存**记录 RSS 起点、峰值、稳态趋势和进程重访同一场景后的占用。可取得时报告 GPU 分配估算与 Apple 统一内存口径。
- **任务耗时**同时记录次数与 p50、p95、p99，区分排队、执行和应用。保存区分请求返回、数据写入和持久化完成。实体、红石和 Mod 子项按各场景输出。

## Java 对照实验

### 共用房间实测

MacBook Air M5（Mac17,3）、macOS 26.5.1、arm64、16 GiB 内存，运行开始时接通电源。两端读取同一份 1,001 格房间布局，包含石墙、三个玻璃块和两个海晶灯。使用 1140 × 720 帧缓冲、58° 垂直视野、相同水平坐标与朝向，实际眼高相差 0.01 格。每次预热 10 秒并采样约 30 秒，按 Java→Rust、Rust→Java、Java→Rust 依次运行。Java 对每轮采样前后的客户端和服务端方块状态做了核验。Rust 每轮保存的 SHA-256 与输入夹具一致，并记录了静态 GPU 缓冲复用。[运行命令、版本与原始数据索引](dist/m1-java-rust-room-30s/result.json) · [原始画面对照](dist/m1-java-rust-room-30s/room-comparison.png)

| 三轮中位数 | 平均 FPS | 1% Low FPS | p99 帧时间 | CPU 单逻辑核占比 | RSS 平均值 | 采样 RSS 峰值 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Java 26.3 | 59.90 | 51.96 | 17.15 ms | 37.50% | 924.96 MiB | 1,092.70 MiB |
| 最新 Rust 签名包 | 60.00 | 43.18 | 19.23 ms | 15.18% | 148.77 MiB | 149.09 MiB |

帧率来自应用帧循环。Java 通过内置帧日志采样，CPU 与 RSS 通过 macOS `ps` 采集。Rust 从应用帧循环、`getrusage` 与 `proc_pidinfo` 采集。Java 使用 VSync、60 FPS 上限、4 区块视距和 5 区块模拟距离。Rust 使用 CVDisplayLink 和 OpenGL swap interval 0。房间内方块、取景方向一致，光照、手持模型、快捷栏、房间外区块任务和帧节奏仍有差异。系统呈现时间与 GPU 占用未采集。首次试跑因 Rust 夹具的海晶灯枚举名错误而失败，已保留超时和保存保护日志。[聚合统计](dist/m1-acceptance-audit/acceptance.json) · [首轮失败](dist/m1-java-rust-room-pilot/result.json)

### 早期静态短测

已在 M5 确认 Java 26.3 原版客户端和隔离测试世界启动。行为核对后的短测采集了帧间隔、CPU 和 RSS。两端在相同坐标朝东静止，帧缓冲为 1140 × 720，垂直视野为 58°，各预热 10 秒并采集约 12 秒。Java 使用超平坦场景、4 区块视距、5 区块模拟距离、VSync 和 60 FPS 上限。RustCraft 使用生成地形、64 格标称绘制距离及 Miniquad 的 CVDisplayLink 节奏。两端场景几何、工作量及帧节奏实现有差异，样本用于确认采集方法。[启动与场景](dist/m1-vanilla-boot.dEKOrY/isolated-world.json) · [Java 配置和产物](dist/m1-java-pilot-1/result.json) · [RustCraft 配置和产物](dist/m1-same-mac-pilot/rustcraft-run.json)

| 单次静态短测 | 平均 FPS | 1% low FPS | p99 帧时间 | CPU 单逻辑核占比 | RSS 平均 / 峰值 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Java 26.3 | 59.87 | 51.32 | 17.04 ms | 42.10% | 576.87 / 596.13 MiB |
| RustCraft 当前签名包 | 60.00 | 55.49 | 17.72 ms | 20.57% | 100.71 / 100.77 MiB |

Java 帧间隔来自内置帧日志，CPU 和 RSS 由 macOS 进程采样得到。RustCraft 使用程序帧循环与进程内部采样。两行均属于 CPU 侧帧间隔，系统呈现时间和 GPU 占用未采集。工作负载对齐且多轮复测后再评估性能差异。[Java 帧 CSV](dist/m1-java-pilot-1/frames.csv) · [Java 进程 CSV](dist/m1-java-pilot-1/process.csv) · [RustCraft 帧 CSV](dist/m1-same-mac-pilot/rustcraft/frames.csv) · [RustCraft 进程 CSV](dist/m1-same-mac-pilot/rustcraft/process.csv)

建议用同一台 Mac、相同电源与温度条件、相同分辨率、视距和模拟距离。记录芯片、内存、macOS、显示刷新率、JVM 版本和堆设置、Java 原版版本、RustCraft commit 及图形配置。两款程序各安排至少 3 次重复，顺序交错，区分冷启动、预热和稳态。建议每个稳态窗口至少 120 秒，记录样本量、重复间波动、丢帧和异常。

优先使用双方能执行的同一坐标输入路线与逻辑夹具。视觉不同或规则缺失的场景单列，量化解释差异。Java 进程无法提供的内部阶段指标按可观测的共同端到端边界比较。优化报告保存原始基线版本、候选版本及适用配置。公开性能结论附画质与机制对齐状态。

## 初始执行门槛（待 M0 校准）

- 每次变更运行相关单测、回放或端到端冒烟。
- 周期验证执行 30 分钟混合压力。发布候选先执行 8 小时循环，并记录 RSS、线程数、句柄、帧时间和累计错误。正式时长在 M0 根据资产和设备情况确认。
- 首轮候选以稳定可测为验收，后续性能目标依 M0 基线设定。超过测量噪声的 p99 退化应解释或修复。存档恢复和确定性回放中的已确认数据完整性问题阻断发布。

## 2026-12-05 M1 首批实测

`scripts/benchmark-macos.py` 以独立测试存档启动每个打包应用。产物中的 `run.json` 包含测试命令和二进制、源码清单的 SHA-256，各场景保存环境参数、结果、进程日志、原始帧和进程样本。仓库尚无 Git 提交，本轮使用源码清单标识版本。

帧时间来自 RustCraft 程序帧循环。CPU 由 `getrusage(RUSAGE_SELF)` 提供的用户态加系统态计数按时长换算，100% 对应一个逻辑核。RSS 按约 1 秒采样。初期程序曾把 Mach 时钟计数直接当成纳秒，旧日志的 CPU 数值失效，原始记录保留。修订后两组测试使用相同的采集代码。[单位交叉核对记录](dist/m1.6HjOQL/cpu-units.log)

首批对照分别测量静态和跨区块编辑，两边均使用同一测试存档、1140 × 720 窗口和本机 20 张 Java 贴图。每组单次采样 8 秒。平均帧率约 60，跨区块编辑场景的 p99 和 RSS 在本次采样中降低。先做多轮长采样，再估计变化幅度和波动。GPU 占用、本机系统呈现时间和 Java Edition 对照尚未采集。[脚本生成的结果表](dist/m1.6HjOQL/pilot-summary.md) · [改造前命令与版本](dist/m1.6HjOQL/pilot-before-final/run.json) · [改造后命令与版本](dist/m1.6HjOQL/pilot-after-final/run.json)

M1 审计版的 30 分钟飞行和编辑混合测试运行约 14 分半后因窗口关闭而中止。测试副本完成保存，压力测试采样时长不足。[原始结果](dist/m1-audit.FUZXFE/stress/stress-1/result.json) · [进程日志](dist/m1-audit.FUZXFE/stress/stress-1/process.log)

流式区块数据版另做了 M5 短回放，用于验证实际加载、卸载、队列预算和重启一致性。回放与旧版长压测在同一台 Mac 上并行，帧时间与 CPU 采样可追溯到这次运行环境。[命令和版本](dist/m1-stream.5lS9Yi/desktop/run.json) · [回放数据](dist/m1-stream.5lS9Yi/desktop/stream-1/result.json)

GPU 缓冲改造的短对照使用同一 M5、同一 1140 × 720 窗口、同一测试存档。每个版本用程序帧循环测量一次静态和一次跨区块编辑，预热 2 秒，采样 8 秒。两场景的 CPU 占用和进程 RSS 均降低，编辑场景 p99 从 20.03 ms 升至 21.37 ms，已记录待复验。GPU 利用率与系统呈现时间仍缺测。[短测汇总](dist/m1-gpu.QOAs2z/pilot-summary.md) · [改造前原始数据](dist/m1-gpu.QOAs2z/pilot-before) · [改造后原始数据](dist/m1-gpu.QOAs2z/pilot-after)

新版 30 分钟压力场景同时覆盖连续飞行、跨区块编辑、区块及网格淘汰和自动保存。该轮在采样约 270 秒时因菜单退出而中止，应用保存了测试存档和部分 CSV。[提前退出记录](dist/m1-gpu.QOAs2z/stress/stress-1/result.json) · [部分原始数据](dist/m1-gpu.QOAs2z/stress/stress-1)

跨区块编辑负载的三轮前后复验按 A/B、B/A、A/B 顺序运行，每次预热 2 秒、采样 12 秒。前后 p99 中位数为 19.70 ms 和 21.27 ms，CPU 中位数为 21.64% 和 18.22%，平均 RSS 的中位数为 140.90 MiB 和 105.03 MiB。编辑场景的帧尾回退在三轮均出现。测试结果记录程序帧循环和进程内存。[启动参数与版本](dist/m1-tick-save.bMtTVC/edit-ab/run.json) · [复验汇总](dist/m1-tick-save.bMtTVC/edit-ab/summary.json)

包含固定步长与存档提交修复的早期 M1 构建在 M5 上通过 1,800 秒采样，预热 10 秒。程序帧循环平均 60.00 FPS、1% low 43.49 FPS、p99 21.67 ms。进程 CPU 为一个逻辑核的 18.78%，RSS 平均 89.33 MiB、采样峰值 105.72 MiB。前后各五分钟的 RSS 中位数分别为 87.98 和 89.69 MiB。测量期间有短时并行验证操作。系统屏幕呈现时间和 GPU 利用率未采集。[命令与版本](dist/m1-tick-save.bMtTVC/stress/run.json) · [脚本结果](dist/m1-tick-save.bMtTVC/stress/stress-1/result.json) · [帧 CSV](dist/m1-tick-save.bMtTVC/stress/stress-1/frames.csv) · [进程 CSV](dist/m1-tick-save.bMtTVC/stress/stress-1/process.csv) · [完整性校验](dist/m1-verify.Cv0BFF/stress-evidence-check.json)

地形顶点精简的分项短测使用同一测试存档，前后各三轮，每轮预热 2 秒、采样 8 秒。旧版 30 分钟测试同时运行。以发生网格更新的帧计，构建和上传中位耗时分别为 1.74 → 1.17 ms 和 0.220 → 0.140 ms。应用帧循环 p99 中位数为 22.86 → 22.25 ms，需在无并行压测下复验。静态截图对照的 319,200 个地表区域像素一致。[分项汇总](dist/m1-mesh.ASMPuE/profile/summary.json) · [测试脚本](dist/m1-mesh.ASMPuE/profile.py)

长测退出后，同机串行复验六次跨区块编辑短测，顺序为 A/B、B/A、A/B，每次预热 2 秒、采样 8 秒。地形顶点精简前后的三轮 p99 中位数为 22.18 → 21.70 ms，1% low 中位数为 43.52 → 45.74 FPS，网格更新帧的构建中位耗时为 3.46 → 2.91 ms，上传量为 101.2 → 63.5 MB。319,200 个对照地形区域像素一致。这组短测覆盖顶点改造前后两个版本，绝对耗时受运行环境影响。[命令与版本](dist/m1-verify.Cv0BFF/isolated-ab/profile/run.json) · [汇总与各轮数据](dist/m1-verify.Cv0BFF/isolated-ab/profile/summary.json)

备份保护修复后，首次压力回放的帧循环累计 1,800 秒，实际经过约 4 小时 8 分钟。macOS 日志记录了 15 次进入休眠，其中首次由合盖触发。该轮连续运行与性能验收判为失败，重启副本的 SHA-256 校验通过。测试脚本现在同时核对墙钟耗时与程序帧采样时间，并独立记录测试脚本 SHA-256。[连续性复核](dist/m1-backup-guard.xnKF61/stress/continuity-review.json) · [电源事件](dist/m1-backup-guard.xnKF61/stress/power-events.log) · [重启验证](dist/m1-backup-guard.xnKF61/reopen/static-1/result.json)

备份保护修复后的同一 arm64 包在 M5 上完成连续 30 分钟流式压力测试。预热 10 秒，墙钟耗时 1,810.21 秒，系统电源日志在测试区间内无休眠事件。程序帧循环平均 60.00 FPS、1% low 43.58 FPS、p99 帧时间 22.02 ms。CPU 为一个逻辑核的 21.42%，按秒采样的 RSS 平均 100.39 MiB、峰值 123.19 MiB，前后各五分钟 RSS 中位数为 97.61 和 99.94 MiB。系统呈现时间和 GPU 利用率未采集。[命令、二进制和脚本版本](dist/m1-backup-guard.xnKF61/continuous.GheNfF/stress/run.json) · [校验汇总](dist/m1-backup-guard.xnKF61/continuous.GheNfF/verification.json) · [帧 CSV](dist/m1-backup-guard.xnKF61/continuous.GheNfF/stress/stress-1/frames.csv) · [进程 CSV](dist/m1-backup-guard.xnKF61/continuous.GheNfF/stress/stress-1/process.csv)

Metal 选型脚本使用现有基准的 FPS、1% low、p99、CPU 和 RSS 统计口径。M5 上的无窗口采样核对了帧 CSV 与进程 CSV，并验证缺少完成标记时保留失败记录。Bevy 和 winit + wgpu 的编译、实际窗口画面及性能仍待验证。[实验说明](experiments/render/README.md) · [采样测试](dist/m1-probe-benchmark.407zSW/headless-sampler/result.json) · [失败识别测试](dist/m1-probe-benchmark.407zSW/missing-completion/result.json)

Metal 选型汇总会核对两个探针在启动和采样结束时报告的适配器、分辨率、缩放和 FIFO。测试日志覆盖了不一致的分辨率及非 FIFO 模式，校验器按预期拒绝这些数据。实际 Metal 采样仍待执行。[脚本测试](dist/m1-metal-surface-check/validator.log)

M1 复核共索引 94 份留存的 `result.json`。其中两个旧压力测试提前退出，一次因切换候选版本而取消，一次受多次休眠影响判失败。长测与早期顶点对照的数据分别对应各自二进制和源码记录。Java 同机性能、Metal 窗口性能和屏幕呈现时间仍待实测。[过程与状态索引](dist/m1-desktop-input.VNiZDC/final/result-index.json)

## 最新签名包的 M5 流式短测

在同一台 M5 上用 `scripts/benchmark-macos.py --mode gpu-stream` 运行最新签名包。预热 2 秒，采样 12 秒，共 720 帧和 13 个进程样本。程序帧循环平均 60.00 FPS，1% low 为 39.82 FPS，p99 为 21.91 ms。CPU 为单个逻辑核的 16.20%，RSS 时间加权平均 101.63 MiB，采样峰值 102.08 MiB。另一次静态重开验证了预热后的 GPU 地形缓冲复用。短测与上文的 30 分钟结果各有对应版本。GPU 利用率、屏幕呈现时间、Java 同机与 Metal 双候选仍未采集。[完整命令与二进制](dist/m01-autonomous.KUSDoT/gpu-stream/run.json) · [包及源码 SHA-256](dist/m01-autonomous.KUSDoT/versions.sha256) · [脚本结果](dist/m01-autonomous.KUSDoT/gpu-stream/stream-1/result.json) · [帧 CSV](dist/m01-autonomous.KUSDoT/gpu-stream/stream-1/frames.csv) · [进程 CSV](dist/m01-autonomous.KUSDoT/gpu-stream/stream-1/process.csv)

新增 Windows 键位后的当前包通过相同流式场景的 12 秒采样。程序帧循环平均 60.00 FPS，1% low 为 46.06 FPS，p99 为 20.75 ms，单逻辑核 CPU 占比 20.61%，RSS 平均 123.73 MiB、峰值 123.95 MiB。当前样本用于回归，性能变化需重复对照。[命令](dist/m1-windows-keys/final/gpu-stream/run.json) · [当前包与源码](dist/m1-windows-keys/final/versions.sha256) · [结果](dist/m1-windows-keys/final/gpu-stream/stream-1/result.json) · [帧 CSV](dist/m1-windows-keys/final/gpu-stream/stream-1/frames.csv) · [进程 CSV](dist/m1-windows-keys/final/gpu-stream/stream-1/process.csv)

## Minecraft Rust 版候选短测

MacBook Air M5 在同一候选上各采样约 4 秒。测量应用帧循环，CPU 以一个逻辑核为基准，RSS 峰值来自采样。窗口截图对照与 Metal 性能比较另有验收条件。[命令和运行环境](dist/m1-ui-final/simulation/run.json) · [签名包哈希](dist/m1-ui-final/versions.sha256)

| 场景 | 平均 FPS | 1% Low FPS | p99 帧时间 ms | CPU | RSS 平均 | RSS 峰值 | 证据 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| replay-1 | 59.99 | 39.83 | 22.89 | 6.67% | 103.84 MiB | 106.62 MiB | [原始数据](dist/m1-ui-final/simulation/replay-1) |
| restart-1 | 60.00 | 39.39 | 19.15 | 13.95% | 140.80 MiB | 147.83 MiB | [原始数据](dist/m1-ui-final/simulation/restart-1) |

## 界面更新签名包的区块流式与静态复验

测试设备为 MacBook Air M5、macOS 26.5.1、arm64。帧间隔来自应用帧循环，CPU 按单逻辑核计，RSS 峰值来自进程采样。流式回合中的 GPU 缓冲上传和释放累计字节相等，静态回合在预热后无重传。该轮使用现有 Macroquad OpenGL 游戏场景。等条件 Metal 对照尚未执行。[运行命令和版本](dist/m1-ui-final/gpu-stream/run.json) · [签名包 SHA-256](dist/m1-ui-final/versions.sha256)

| 场景 | 平均 FPS | 1% Low FPS | p99 ms | CPU | RSS 平均 MiB | RSS 峰值 MiB | 证据 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 区块流式 12 秒 | 60.00 | 42.88 | 21.98 | 17.73% | 94.32 | 99.58 | [原始数据](dist/m1-ui-final/gpu-stream/stream-1) |
| 静态重开 4 秒 | 60.00 | 47.11 | 20.57 | 15.38% | 135.48 | 147.27 | [原始数据](dist/m1-ui-final/gpu-stream/restart-1) |

## 贴身放置修补包实测

MacBook Air M5、macOS 26.5.1、arm64。帧间隔来自 RustCraft 应用帧循环。CPU 以一个逻辑核为 100%，RSS 平均值按时长加权，峰值为采样最大值。两次短测沿用 Macroquad OpenGL 游戏路径。[测试命令](dist/m1-package-validation.Jp4X48/gpu-command.txt) · [运行元数据](dist/m1-package-validation.Jp4X48/gpu/run.json) · [签名及源码](dist/m1-placement-width/versions.sha256)

| 场景与签名包版本 | 平均 FPS | 1% Low FPS | p99 ms | CPU | RSS 平均 MiB | RSS 峰值 MiB | 原始数据 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 12 秒区块流式，贴身放置修补包 | 60.01 | 43.60 | 21.81 | 15.79% | 110.58 | 136.80 | [帧与进程 CSV](dist/m1-package-validation.Jp4X48/gpu/stream-1) |
| 4 秒静态重开，贴身放置修补包 | 59.99 | 44.26 | 21.11 | 14.31% | 98.59 | 102.20 | [帧与进程 CSV](dist/m1-package-validation.Jp4X48/gpu/restart-1) |
| 30 分钟区块流式，前一界面更新包 | 59.93 | 38.80 | 21.28 | 16.25% | 76.83 | 105.52 | [帧与进程 CSV](dist/m1-ui-latest-soak/stress/stress-1) |

修补包流式测试共上传 105,462,540 字节，运行中释放 93,181,752 字节，退出释放 12,280,788 字节。静态重开在预热后无缓冲重传，两轮保存文件 SHA-256 一致。[流式结果](dist/m1-package-validation.Jp4X48/gpu/stream-1/result.json) · [重开结果](dist/m1-package-validation.Jp4X48/gpu/restart-1/result.json)

前包的 30 分钟测量覆盖 1,799.9979 秒帧循环，墙钟为 1,810.49 秒。系统电源日志在该时间段无休眠记录。进程退出及重开存档校验通过。要求恰好 90 次自动保存的补充核验保留失败，实际为 89 次自动保存与一次退出保存。修补包长测和同设置 Metal 对照待执行。[长测命令](dist/m1-ui-latest-soak/command.txt) · [长测签名版本](dist/m1-ui-final/versions.sha256) · [补充核验](dist/m1-ui-latest-soak/result.json)

## 红灌木修补包实测

MacBook Air M5、macOS 26.5.1、arm64 上的 Macroquad OpenGL 样本。记录应用帧循环，CPU 以单逻辑核为 100%，RSS 平均值按时长加权。[命令](dist/m1-shrub-support/gpu-command.txt) · [签名与源码](dist/m1-shrub-support/versions.sha256)

| 场景 | 平均 FPS | 1% Low FPS | p99 ms | CPU | RSS 平均 MiB | RSS 峰值 MiB | 原始证据 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 12 秒流式 | 59.99 | 41.00 | 21.68 | 16.99% | 137.95 | 141.72 | [帧与进程 CSV](dist/m1-shrub-support/gpu/stream-1) |
| 4 秒静态重开 | 59.99 | 44.67 | 20.31 | 16.26% | 136.68 | 140.97 | [帧与进程 CSV](dist/m1-shrub-support/gpu/restart-1) |

## 原木轴向修补包实测

MacBook Air M5、macOS 26.5.1、arm64。Macroquad OpenGL 两轮均使用含横置原木的 v3 存档。采样为应用帧循环，CPU 按单逻辑核计。RSS 平均按时长加权，峰值为采样最大值。[命令](dist/m1-poplar-axis/gpu-command.txt) · [签名版本](dist/m1-poplar-axis/versions.sha256)

| 场景 | 平均 FPS | 1% Low FPS | p99 ms | CPU | RSS 平均 MiB | RSS 峰值 MiB | 原始证据 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 12 秒流式 | 59.99 | 41.23 | 22.21 | 17.24% | 86.54 | 90.31 | [原始数据](dist/m1-poplar-axis/gpu/stream-1) |
| 4 秒静态重开 | 60.09 | 47.64 | 17.92 | 14.66% | 148.23 | 148.23 | [原始数据](dist/m1-poplar-axis/gpu/restart-1) |

## 层架蘑菇修补包实测

MacBook Air M5、macOS 26.5.1、arm64。Macroquad OpenGL 读取 v4 幼株夹具。测量应用帧循环，CPU 按单逻辑核计，RSS 平均按时长加权，峰值取自采样。[命令](dist/m1-shelf-mushroom/gpu-command.txt) · [签名版本](dist/m1-shelf-mushroom/versions.sha256)

| 场景 | 平均 FPS | 1% Low FPS | p99 ms | CPU | RSS 平均 MiB | RSS 峰值 MiB | 原始证据 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 12 秒流式 | 59.99 | 39.03 | 23.24 | 16.28% | 100.30 | 100.59 | [原始数据](dist/m1-shelf-mushroom/gpu/stream-1) |
| 4 秒静态重开 | 60.02 | 39.20 | 23.31 | 9.23% | 148.52 | 148.61 | [原始数据](dist/m1-shelf-mushroom/gpu/restart-1) |

## 水面遮挡修补包实测

MacBook Air M5、macOS 26.5.1、arm64。Macroquad OpenGL 读取含层架蘑菇的 v4 夹具。帧间隔来自应用帧循环，CPU 按单逻辑核计，RSS 平均按时长加权，峰值取自采样。[运行命令](dist/m1-water-occlusion/gpu-command.txt) · [版本清单](dist/m1-water-occlusion/versions.sha256)

| 场景 | 平均 FPS | 1% Low FPS | p99 ms | CPU | RSS 平均 MiB | RSS 峰值 MiB | 原始证据 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 12 秒流式 | 59.99 | 43.98 | 20.69 | 16.79% | 102.50 | 103.23 | [原始数据](dist/m1-water-occlusion/gpu/stream-1) |
| 4 秒静态重开 | 60.00 | 45.94 | 18.19 | 13.96% | 148.48 | 148.48 | [原始数据](dist/m1-water-occlusion/gpu/restart-1) |
| 30 分钟流式 | 59.98 | 42.48 | 21.29 | 16.46% | 83.96 | 149.84 | [帧 CSV](dist/m1-water-soak.8Hrd4P/stress/stress-1/frames.csv) · [进程 CSV](dist/m1-water-soak.8Hrd4P/stress/stress-1/process.csv) |

最新包长测预热 10 秒，随后采集 1,800.0003 秒、107,958 帧和 1,801 个进程样本。墙钟耗时 1,810.51 秒，测试时段无系统休眠或唤醒记录。游戏内 GPU 账目记录 12,546,245,952 字节累计上传，运行及关停释放量总和一致。前后各 5 分钟的 RSS 中位数为 135.42 MiB 和 57.50 MiB。系统呈现间隔和 GPU 利用率未采集。[原始运行环境](dist/m1-water-soak.8Hrd4P/stress/run.json) · [运行命令](dist/m1-water-soak.8Hrd4P/run.zsh) · [长测复核](dist/m1-water-soak.8Hrd4P/result.json)

较早的界面更新包长测为 59.93 FPS、1% Low 38.80 FPS、p99 21.28 ms。该次采样器通过。附加脚本要求恰有 90 次自动保存，日志记录 89 次加一次退出保存，附加验收的失败记录仍可追溯。[历史长测 CSV](dist/m1-ui-latest-soak/stress/stress-1) · [附加验收](dist/m1-ui-latest-soak/result.json)

Bevy 和 winit + wgpu 的探针统一请求 1536 × 1024 物理像素，采样器核查 FIFO、Metal 适配器、缩放及实际分辨率。九条日志校验用例通过。该次离线预检在共享清单的 Bevy 依赖解析处返回 101。后续窗口数据见 M5 Metal 独立探针一节。[本轮预检](dist/m1-metal-physical-size/result.json)

独立 Macroquad OpenGL 探针在 M5 用同一场景数据和 1536 × 1024 物理分辨率完成三轮，每轮预热 2 秒、采样约 10 秒。中位数为平均 60.00 FPS、1% Low 37.03 FPS、p99 25.37 ms、单逻辑核 CPU 6.19%、RSS 平均 87.24 MiB、采样峰值 94.27 MiB。帧时间来自程序循环，窗口由 CVDisplayLink 驱动并使用 OpenGL swap interval 0。采样与截图分开运行。首次截图暴露测试探针的 Alpha 混合系数差异，已修正并保留原始帧。[原始样本、像素与版本](dist/m1-macroquad-shared-scene/result.json)

本轮新增的 Java 窗口点击和方块回放用于功能验收。脚本未在这些运行中启用性能采样。Java 同负载性能对照仍待执行。[原版窗口记录](dist/m1-java-window-mouse-3/result.json) · [原版方块回放](dist/m1-java-current-palette-retest/result.json)

## M5 Metal 独立探针

MacBook Air M5、macOS 26.5.1、arm64。Bevy 与 winit + wgpu 均以 Metal、FIFO、1536 × 1024 物理像素和 Retina 2× 运行同一组三片矩形。各运行三轮，预热 2 秒，每轮约 10 秒。下表是各指标的三轮中位数。CPU 以一个逻辑核为 100%，RSS 峰值来自进程采样。

| 探针 | 平均 FPS | 1% low FPS | p99 帧时间 | CPU | RSS 平均 | RSS 采样峰值 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bevy | 60.00 | 44.63 | 18.29 ms | 46.85% | 182.62 MiB | 183.23 MiB |
| winit + wgpu | 60.00 | 55.43 | 17.33 ms | 6.37% | 89.74 MiB | 89.78 MiB |

Bevy 在 Update 阶段记录间隔，winit + wgpu 在提交呈现请求后记录间隔。两边的系统呈现时间和 GPU 利用率均未采集。Bevy 使用直接绘制的 PBR 无光照材质，winit + wgpu 使用精简 WGSL 管线，两套实现的引擎调度和绘制成本包含在各自的进程指标中。本轮实绘的五个采样点在两种玻璃位置上均跨探针匹配。涉及实际区块和长时间资源释放的对照待实测。 [原始汇总与每轮结果](dist/m1-metal-online/comparison/comparison.json) · [命令与版本](dist/m1-metal-online/comparison/run.json) · [统计复核脚本](dist/m1-metal-online/verify-results.py) · [Bevy 像素](dist/m1-metal-online/bevy-visual-final/result.json) · [winit 像素](dist/m1-metal-online/winit-visual-final/result.json)

## M2 网格预算对照

MacBook Air M5，三组交替运行两个版本。流式场景每轮预热 2 秒并采样 12 秒，随后通过新进程跑静态重开。下表为流式三轮中位数，测量程序帧循环。CPU 按单个逻辑核计，RSS 峰值为进程采样值。

| 版本 | 平均 FPS | 1% low FPS | p99 | CPU | RSS 平均 | RSS 峰值 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 调整前 | 59.99 | 34.50 | 27.67 ms | 21.34% | 89.93 MiB | 99.59 MiB |
| 调整后 | 59.99 | 36.79 | 26.22 ms | 20.83% | 97.84 MiB | 148.94 MiB |

静态 p99 中位数由 18.47 ms 变为 20.46 ms。流式和静态均通过缓冲与保存断言，RSS 升高和静态长尾差异仍需复验。 [样本、哈希和中位数](dist/m2-render-budget.26ypas/comparison.json) · [运行顺序与命令](dist/m2-render-budget.26ypas/compare.log)

## M2 的 30 分钟流式运行

MacBook Air M5 上预热 10 秒，程序帧循环采样 1,800.00 秒，墙钟共 1,810.56 秒。平均 59.97 FPS，1% low 为 36.13 FPS，p99 为 25.71 ms。单逻辑核 CPU 平均 19.08%，RSS 时间加权平均 60.19 MiB，采样峰值 87.28 MiB。该场景在旧地图内往返，期间有本机探针和后续候选编译。此组数据用于持续运行和保存验证。系统呈现时间和 GPU 耗时未采集。 [脚本结果](dist/m2-package.1ATUuj/continuity/stress-1/result.json) · [帧循环 CSV](dist/m2-package.1ATUuj/continuity/stress-1/frames.csv) · [进程 CSV](dist/m2-package.1ATUuj/continuity/stress-1/process.csv) · [命令](dist/m2-package.1ATUuj/continuity-command.txt) · [版本](dist/m2-package.1ATUuj/continuity/run.json)

持续探索另用签名候选飞行约 736 格往返，跨越旧地图边界和 x=0，默认视距为四区块。程序帧循环采样约 80 秒，平均 60.00 FPS，1% low 为 39.35 FPS，p99 为 23.23 ms。单逻辑核 CPU 平均 15.30%，RSS 平均 98.96 MiB，采样峰值 149.28 MiB。驻留区块和待处理区块任务峰值分别为 124 和 8。此场景与上面的 30 分钟运行使用不同路线和候选版本。 [结果、命令及版本](dist/m2-continuous.Nb5DdC/exploration/result.json) · [帧循环 CSV](dist/m2-continuous.Nb5DdC/exploration/continuous/flight/frames.csv) · [进程 CSV](dist/m2-continuous.Nb5DdC/exploration/continuous/flight/process.csv)

## M2 区块候选列表复用试验

三组前后交替运行了 12 秒流式场景和独立静态重开。流式三轮中位数的程序 p99 由 26.29 ms 升至 27.38 ms，单逻辑核 CPU 由 19.54% 升至 21.05%。静态 p99 由 23.09 ms 降至 22.14 ms。全部运行通过各自的保存和缓冲校验。动态路线的退出机位随时钟变化，重开整帧哈希不同。另用两端相同的水下固定机位实拍获得字节一致的画面。由于流式指标回退，已撤回候选列表复用和队列跳过试验。 [各轮数据](dist/m2-chunk-scratch.XwFGcT/comparison.json) · [固定机位](dist/m2-chunk-scratch.XwFGcT/fixed-capture.json) · [版本差异](dist/m2-chunk-scratch.XwFGcT/source-comparison.diff) · [撤回后源码校验](dist/m2-chunk-scratch.XwFGcT/rollback-after.log)

## M2 破坏音效设备初始化

MacBook Air M5，石头、玻璃和挥空在同一隔离世界脚本回放。每包运行一轮，预热 2 秒后采样 4 秒。帧时间来自程序帧循环，CPU 按单个逻辑核计，RSS 峰值来自进程采样。

| 设备打开时机 | 平均 FPS | 1% low FPS | p99 帧时间 | CPU | RSS 平均 | RSS 峰值 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 首次破坏 | 58.51 | 17.51 | 27.27 ms | 11.09% | 111.30 MiB | 112.38 MiB |
| 程序启动 | 60.00 | 46.36 | 19.64 ms | 14.86% | 124.87 MiB | 143.47 MiB |

新版在首次攻击前已经打开设备。两轮均验证实际播放和存档。系统呈现时间、GPU 耗时及重复测量仍待采集。 [首个签名包原始结果](dist/m2-break-audio.IxDNRA/rust/replay/result.json) · [最终签名包原始结果](dist/m2-break-audio.IxDNRA/final/rust/replay/result.json) · [最终帧循环 CSV](dist/m2-break-audio.IxDNRA/final/rust/replay/frames.csv) · [最终进程 CSV](dist/m2-break-audio.IxDNRA/final/rust/replay/process.csv)

## 远处树叶衰减候选

MacBook Air M5，锁定依赖的离线 Release 测试。每种候选规模预热 128 次，测量 24 批，每批调用树叶更新函数 128 次。候选与玩家的 X 范围重叠，Z 方向超过活动半径。表中是各批平均单刻耗时的中位数，覆盖该函数的 CPU 耗时。FPS、系统呈现时间、GPU、整进程内存及 Java 性能对比待独立测量。

| 远处候选数 | 改动前（µs/刻） | 改动后（µs/刻） |
| ---: | ---: | ---: |
| 0 | 0.0156 | 0.0104 |
| 1 | 0.0176 | 0.0160 |
| 1,024 | 14.84 | 0.49 |
| 8,192 | 142.14 | 0.47 |

各条件均校验候选与编辑记录数量。保存了两版的构建命令、源码 SHA-256、基础提交、工具链和原始批次数据。 [命令脚本](dist/m3-leaf-revisit.8vqznW/bench.zsh) · [前测 CSV](dist/m3-leaf-revisit.8vqznW/before/samples.csv) · [后测 CSV](dist/m3-leaf-revisit.8vqznW/after/samples.csv) · [统计 JSON](dist/m3-leaf-revisit.8vqznW/benchmark.json) · [前测源码清单](dist/m3-leaf-revisit.8vqznW/before/source.sha256) · [后测源码清单](dist/m3-leaf-revisit.8vqznW/after/source.sha256)

## 地下天空光首次性能对照

同一台 M5、同一份生成器 6 存档和视角依次运行加入天空光前后的签名包。每组预热 4 秒、采样 12 秒。帧时间测量程序帧循环，CPU 使用单核心百分比，RSS 使用 MiB。连续编辑在镜头附近交替改变跨区块的两格。 [脚本与参数](dist/m3-sky-light.0ANxGG/benchmark-pair.py) · [四组原始帧、进程采样和日志](dist/m3-sky-light.0ANxGG/benchmark-surface/)

| 场景 | 平均 FPS | 1% low FPS | p99（ms） | CPU（%） | RSS 平均／峰值（MiB） | 采样期网格累计（ms） |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 静止・改动前 | 57.58 | 10.80 | 18.18 | 17.56 | 168.27／168.83 | 0.00 |
| 静止・改动后 | 60.00 | 51.47 | 17.96 | 16.26 | 165.99／166.11 | 0.00 |
| 连续编辑・改动前 | 59.79 | 21.71 | 45.39 | 28.61 | 167.95／167.97 | 2377.03 |
| 连续编辑・改动后 | 59.84 | 21.62 | 45.86 | 28.62 | 167.28／167.31 | 2496.46 |

连续编辑的网格累计时间在这次采样增加约 5%。静止场景的初次网格构建累计时间从 152.63 ms 增至 213.43 ms。此前使用地下视角运行时，假定的连续编辑点在绘制半径之外，日志没有任何采样期网格重建。该记录保留供查阅，连续编辑使用表内地表视角重测。静止帧尾波动和长时间表现仍待多轮测量。 [地表结果](dist/m3-sky-light.0ANxGG/benchmark-surface/result.json) · [地下试测](dist/m3-sky-light.0ANxGG/benchmark/result.json)

## 红石灯与红石火把照明短测

同一台 MacBook Air M5 依次运行两个签名包，使用同一份含亮灯和亮火把的测试存档。每组预热 4 秒，采样 12 秒。帧时间来自程序帧循环，CPU 以单核 100% 计。系统呈现时间、GPU 和长期表现待采集。 [运行命令与统计 JSON](dist/m3-lamp-light.eBL3aC/benchmark/result.json) · [原始 CSV 和进程日志](dist/m3-lamp-light.eBL3aC/benchmark/)

| 场景 | 平均 FPS | 1% low FPS | p99（ms） | CPU（%） | RSS 平均／峰值（MiB） | 采样期网格累计（ms） |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 静止・改动前 | 60.00 | 47.39 | 18.15 | 16.33 | 166.61／166.67 | 0.00 |
| 静止・改动后 | 60.00 | 51.37 | 18.10 | 18.46 | 168.58／168.64 | 0.00 |
| 连续编辑・改动前 | 59.48 | 21.49 | 46.05 | 27.01 | 168.48／168.55 | 2356.99 |
| 连续编辑・改动后 | 59.61 | 21.40 | 46.15 | 28.49 | 167.90／168.08 | 2489.10 |

本次连续编辑采样的网格累计时间增加 5.6%，p99 增加约 0.10 ms。采样阶段的编辑为镜头附近的重复方块修改。灯具密集布置和频繁开关需要独立测试。 [基准脚本](dist/m3-sky-light.0ANxGG/benchmark-pair.py)

## 半砖天空光遮挡短测

M5 同一地表存档和视角，比较本轮前后的本地签名包。每组预热 4 秒，采样 12 秒。帧时间来自游戏帧循环，CPU 以单核 100% 计。 [命令与原始数据](dist/m3-sky-material.IPyIK2/benchmark/result.json)

| 场景 | 平均 FPS | 1% low FPS | p99（ms） | CPU（%） | RSS 平均／峰值（MiB） | 网格累计（ms） |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 静止・改动前 | 60.00 | 55.13 | 18.00 | 16.04 | 166.19／166.20 | 0.00 |
| 静止・改动后 | 60.00 | 55.32 | 18.00 | 15.76 | 166.39／166.42 | 0.00 |
| 连续编辑・改动前 | 59.42 | 21.46 | 46.31 | 29.02 | 167.11／167.12 | 2581.12 |
| 连续编辑・改动后 | 58.56 | 21.18 | 46.88 | 30.48 | 167.12／167.14 | 2715.86 |

单次连续编辑短测的网格累计时间增加约 5.2%。多轮采样、密集半砖场景和系统呈现时间仍待测。 [四组帧时间和进程样本](dist/m3-sky-material.IPyIK2/benchmark/)
