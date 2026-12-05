# 0001 核心与渲染边界

状态为待审核。

M1 游戏实机使用 Macroquad OpenGL。两套独立 Metal 探针已完成 M5 窗口、共享动画场景的像素检查和三组交替采样。winit + wgpu 在该小场景中测得较低的 CPU 和 RSS。Bevy 使用 `NoIndirectDrawing` 绘制实验矩形，默认间接路径出现只画背景的故障。M2 用同一份八列区块几何验证了两套探针的离屏更新、静态分配复用和卸载。两套管线的非空画面哈希不同，真实窗口的区块负载、GPU 帧时间和长期资源峰值待测，选型维持待审核。 [共享窗口对照](../dist/m1-metal-online/comparison/comparison.json) · [区块离屏对照](../dist/m2-bevy-chunks.srU0X4/comparison/result.json)

以下试验沿革记录各轮当时的验收状态。

M2 的独立 wgpu 探针使用游戏网格生成器导出的八列区块几何。Apple M5 上执行索引绘制，并在每一阶段等 GPU 完成后读回颜色输出。编辑和卸载改变读回哈希，复访恢复首帧哈希。静态 12 帧复用缓冲，卸载和关停后 Metal 缓冲数回到预热前的 4 个。Bevy 对应负载、GPU 帧时间和持续压力对照待实测，渲染选型待审核。 [命令、版本和原始结果](../dist/m2-metal-chunks.izzPsl/result.json)

## 背景

原型的游戏规则、窗口与渲染位于同一运行路径。后续需要用无窗口回放验证游戏规则，并用实际 macOS GPU 输出验证图形性能。

## 候选与建议

保留 Macroquad 作为测量和交互参考。建议进入小规模选型时比较 Bevy 加自定义区块渲染、winit + wgpu 的 Metal 后端。Bevy 的 ECS、调度、资源、界面和音频降低客户端集成成本。winit + wgpu 允许直接控制上传预算、网格生命周期与渲染阶段，同时团队需要自行处理更多客户端功能。直接使用 Metal 可获得更细的后端控制，也会提高图形维护与未来移植成本。

模拟核心拥有方块和实体状态，输出不可变的帧快照与增量。渲染器消费这些数据，拥有 GPU 上传、释放和绘制状态。方块分段采用紧凑存储，活跃实体可独立评估 Bevy ECS。核心的公开接口避免依赖渲染器和窗口的类型，以支持无窗口验证。

## 通过条件

在同一台 Mac 上验证窗口、失焦键鼠、Retina 和可变分辨率、深度与透明、持续编辑、GPU 帧时间和区块卸载。对两个主要候选使用同一份几何、素材和渲染路径测试场景，记录实现复杂度、启动开销、GPU 验证错误、1% low、p99 和峰值内存。技术选择以小规模试验结论审核。

M1 复核将 Bevy 与 winit + wgpu 的矩形顶点顺序收敛到同一份代码。两个实验都请求 768 × 512 逻辑尺寸和 FIFO，脚本会核对实际像素尺寸、缩放比例和 Metal 适配器。实机验收还需核对透明面与深度遮挡，使用 GPU 帧捕获检查静态缓冲复用、玻璃更新、窗口调整时的深度附件以及资源释放。当前 Macroquad 游戏帧时来自不同场景和窗口设置，且依赖 OpenGL 的 CVDisplayLink 帧节奏。选型维持待验证。[最新共享源码清单](../dist/m1-desktop-input.VNiZDC/final/probe-source-sha256.txt) · [离线编译记录](../dist/m1-desktop-input.VNiZDC/final/bevy-offline.log)

当前命令行 SDK 未提供可调用的 `xctrace`。先用现有 SDK 完成窗口、画面与应用级样本复验，GPU 帧捕获工具如果需要额外安装，再单独确认。

恢复验收时在 M5 用现有 Rust 1.100.1 重新编译共享测试程序，两项测试通过。Cargo 离线依赖解析在 Bevy 条目失败，实际 Metal 窗口、GPU 缓冲与性能均待验证。[复验命令与结果](../dist/m1-metal-resume.Vzo3MP/shared-tests.log) · [源码指纹](../dist/m1-metal-resume.Vzo3MP/source-sha256.txt) · [离线记录](../dist/m1-metal-resume.Vzo3MP/offline-metadata.log)

最新签名包在 M5 上复验了 Macroquad 的流式补载、缓冲释放和静态缓冲复用。该实测使用游戏场景，可用作现有实现的回归基线。Bevy 和 winit + wgpu 的公平对照仍取决于两套实验均完成 Metal 构建及同设置运行。[流式短测](../dist/m01-autonomous.KUSDoT/gpu-stream/stream-1/result.json) · [静态复用](../dist/m01-autonomous.KUSDoT/gpu-stream/restart-1/result.json)

键位更新的签名包再次通过 Macroquad 流式和静态缓冲复用回归。版本采用独立 SHA-256 记录。Metal 比较仍待现有选型实验完成。[软件版本与命令](../dist/m1-windows-keys/final/gpu-stream/run.json) · [当前静态缓冲结果](../dist/m1-windows-keys/final/gpu-stream/restart-1/result.json)

本轮再次通过两项共享测试，离线 Cargo 仍在解析 Bevy 时停止。两套候选的窗口编译、实绘、深度、透明、缓冲表现及性能比较仍待实测。[源码哈希](../dist/m1-metal-preflight-acceptance/source.sha256) · [共享测试](../dist/m1-metal-preflight-acceptance/shared-tests.log) · [离线解析](../dist/m1-metal-preflight-acceptance/resolution.log)

选型脚本现在要求两个实验进程在启动和采样结束时都报告 Metal 适配器、像素尺寸、缩放和 FIFO 设置，并核对所有运行的配置一致。Bevy 报告窗口资源的呈现模式，winit + wgpu 报告用于配置 surface 的呈现模式。八项测试日志检查通过。两套实验的实际编译和 GPU 输出仍待执行。[校验器测试](../dist/m1-metal-surface-check/validator.log) · [离线解析](../dist/m1-metal-surface-check/resolution.log)

Rust 版界面在当前 Macroquad 渲染路径下运行并使用本机 26.3 全景资源。界面重构后的签名包通过游戏固定步长回放和重开短测。该数据对应游戏路径。Metal 两候选依赖解析失败的历史记录继续保留，编译、同场景运行和选型结论仍待实测。[当前回放](../dist/m1-ui-final/simulation/replay-1/result.json) · [离线失败](../dist/m1-metal-surface-check/resolution.log)

M5 最新签名包的 Macroquad 区块流式基准验证了缓冲上传和释放字节守恒，静态重开验证预热后无重传。Metal 离线解析仍在 Bevy 处停止，共享场景和定时两项测试通过。Metal 实机编译、同分辨率与 FIFO 的性能比较和画面测试待执行，选型维持待验证。[当前包缓冲数据](../dist/m1-ui-final/gpu-stream/stream-1/result.json) · [Metal 复核](../dist/m1-ui-metal-acceptance/result.json)

贴身放置修补包再验证了实际游戏窗口、流式 GPU 缓冲上传与释放、静态复用。Macroquad 的游戏场景作为回归基线。两个独立的 Metal 实验仍待依赖，未形成性能排序或迁移决定。获批后从 crates.io 下载固定版本和传递依赖至工作区独立缓存，再测量同一网格场景、同物理分辨率与 FIFO，并检查深度、透明、窗口行为和 GPU 缓冲。[修补包基准](../BENCHMARKS.md#贴身放置修补包实测) · [独立实验](../experiments/render/README.md) · [缺少依赖的记录](../dist/m1-ui-metal-acceptance/result.json)

当前以单人游戏内功能为优先。红灌木修补包继续使用 Macroquad OpenGL，流式上传释放和静态复用短测通过。Metal 实验保留独立，候选结论仍待实际测量。[当前包实测](../BENCHMARKS.md#红灌木修补包实测)

原木轴向修补包通过 Macroquad 实绘和 v3 存档的区块流式回归。当前样本覆盖应用帧循环与 GPU 缓冲账目。等条件 Metal 窗口实验待执行。[实测基准](../BENCHMARKS.md#原木轴向修补包实测)

层架蘑菇修补包在现有 Macroquad 路径完成幼株模型绘制及 v4 流式区块和静态重开短测，Metal 选型仍待同场景实测。[实测基准](../BENCHMARKS.md#层架蘑菇修补包实测)

Miniquad OpenGL 0.4.11 的管线会在禁止深度写入时关闭深度测试。透明地形绘制现在保留测试并在提交后恢复 OpenGL 写入掩码。M5 实拍覆盖被石墙遮住的水与玻璃、前置水和树叶缝隙。Metal 候选仍待同场景验证。[像素证据](../dist/m1-water-occlusion/result.json)

本轮用现有工具链分别解析两个 Metal 探针的 feature。共享 Cargo 清单的 Bevy 缓存条目缺失，两次均返回 101。共享场景及定时两项离线测试通过。当前 Macroquad OpenGL 保留为已投入运行的基线，Bevy 与 winit + wgpu 的架构决策待等条件 Metal 实测。批准下载后，两套探针使用相同网格、物理分辨率和 FIFO，以相同的预热与持续时间测量帧间隔、CPU、RSS，并做深度、透明、窗口和缓冲复核。[本轮离线预检](../dist/m1-water-metal-preflight/result.json) · [场景与运行说明](../experiments/render/README.md)

两个探针现使用同一片玻璃在远近两个深度切换。玻璃落在两片不透明几何之间时，近处几何遮住重叠部分，远处的非重叠部分仍显示混合。两态保持同一投影范围，可直接比较截图中同一像素。共享几何与计时的两项测试通过，窗口后端仍待依赖下载后编译和验证。[更新后的场景](../experiments/render/README.md) · [离线验证](../dist/m1-metal-depth.snPW3r/result.json)

两个窗口改用同一份 1536 × 1024 物理像素目标，保留 2 倍 Retina 缩放下的 768 × 512 逻辑点窗口大小。采样脚本核对每轮的目标分辨率、缩放、Metal 适配器和 FIFO。九项日志校验包含两个窗口同时误用逻辑尺寸的负例。实际窗口配置与两套 GPU 行为需在依赖到位后实测。[物理尺寸预检](../dist/m1-metal-physical-size/result.json)

当前 Macroquad 游戏渲染路径另在共用房间通过三次静态 GPU 缓冲复用和退出释放测试。与 Java 26.3 的场景截图保留了光照及界面的差异。该组结果对应 1140 × 720 OpenGL 游戏窗口，Metal 候选继续使用独立探针验收。[共用房间基准](../BENCHMARKS.md#共用房间实测) · [Metal 离线预检](../dist/m1-metal-physical-size/result.json)

独立 Macroquad 探针已按候选场景在 1536 × 1024 实拍验证近处不透明面遮挡玻璃和远处混合，并归档三轮帧循环样本。该 OpenGL 路径使用 CVDisplayLink 与静态缓冲，候选 Metal 实验仍须统一 FIFO 并复现实绘与缓冲生命周期后才能选型。[实拍与统计](../dist/m1-macroquad-shared-scene/result.json)

使用同版本、同特性的两个临时独立清单复查离线解析。Bevy 首个缺失依赖为 `bevy`，winit + wgpu 首个缺失依赖为 `pollster`。两次均返回 101，后续依赖是否齐全待解析。[Bevy 解析日志](../dist/m1-look-resize/metal-resolution/bevy/resolution.log) · [winit + wgpu 解析日志](../dist/m1-look-resize/metal-resolution/winit-wgpu/resolution.log)
