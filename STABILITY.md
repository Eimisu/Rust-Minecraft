# 稳定性、存档和验证

M2 的 v5 存档记录生成器版本、九格快捷栏、背包和正在下落的沙子。四方向实机回放完成区块卸载、回访和独立重开。旧档副本迁移保留姿态、种子与编辑，且备份与原副本逐字节一致。未来版本、截断校验、提交中断及下落沙子重开另有 Release 回归。 [当前实测](docs/history/M2-REPORT.md) · [回归日志](dist/m2-package.1ATUuj/tests.log)

以下合同和发布门槛用于后续验收。已执行的首批 M1 验证见本页末尾。

## 存档合同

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
