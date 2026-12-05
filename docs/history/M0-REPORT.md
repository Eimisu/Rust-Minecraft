# RustCraft M0 验收记录

M0 的可运行原型、锁定构建、存档恢复和初始基准已有实测证据。渲染候选的 Metal 实验仍缺，完整验收保留该缺项。M1 已获单独授权。[M1 验收记录](M1-REPORT.md)

| 项目 | 状态与证据 |
| --- | --- |
| A 构建和运行 | 已完成 macOS arm64 离线锁定构建并打包。从空构建目录复验时，为本机临时工具链直接提供 LLVM 库路径。构建与签名校验通过。[M0 构建](../../dist/m0/retest.JZMZNP/build.log) · [空目录复验](../../dist/m1-audit.FUZXFE/build-verified.log) · [工具链记录](../../dist/m1-audit.FUZXFE/toolchain.log) |
| B M5 实机 | 当前键位版通过移动、跳跃、选择、跨区块放置与破坏、保存和重启的窗口自动化。隔离的鼠标视角验证确认两个轴变化，角色位置和编辑一致，重载后视角保留。[玩法复验](../../dist/m1-windows-keys/final/native-play/result.json) · [键位更新实测](../../dist/m1-windows-keys/final/native/result.json) · [视角实测](../../dist/m1-mouse-isolated/result.json) |
| C 退出和恢复 | 改键前分别通过菜单退出、窗口关闭、强制终止后重启及损坏副本从备份恢复。更新键位后通过窗口关闭与回放重开。M1 早期实机也验证了保存报错后的重试和明确放弃两种流程。[M0 恢复](../../dist/m0/retest.JZMZNP/recovery/verification.json) · [菜单和窗口出口](../../dist/m01-autonomous.KUSDoT/native-repeat.wOZaZE/result.json) · [强制终止与损坏恢复](../../dist/m01-autonomous.KUSDoT/save-process/result.json) · [故障复验](M1-REPORT.md) |
| D 原版行为 | M0 建立了 RustCraft 的命中面、相邻格、交互距离及存档回归。M1 的 Java 26.3 官方客户端补测覆盖玻璃放置、顺序破坏、两种墙体阻挡和完全重启。十项固定射线用例使用官方类和 RustCraft 定点对照，结果匹配。侧向贴身放置几何和层架蘑菇碰撞形状存在差异。[M0 测试](../../dist/m1-audit.FUZXFE/test-headless.log) · [原版验证状态](../../COMPATIBILITY.md) |
| E 基准 | M0 的 8 秒预检产生帧循环原始数据。该轮 CPU 字段因时间单位有误而失效。M1 的短基准和 30 分钟压力样本使用修正口径。Java 26.3 已完成同机采集短测，工作负载对齐的多轮比较待验证。[M0 预检与命令](../../dist/m0/retest.JZMZNP/smoke) · [基准说明](../../BENCHMARKS.md) |
| F 渲染选型 | Bevy 和 winit + wgpu 的最小窗口代码已实现，共享场景和计时测试通过。离线缓存缺少实验依赖，编译和 Metal 窗口实测待验证。当前 Macroquad 实机结果记录现有 OpenGL 路径。[实验说明](../../experiments/render/README.md) · [离线复核](../../dist/m1-metal-probes.TIGrhv/bevy-offline-check.log) |
| G 风险与后续验收 | M1 已归档早期构建的长测和当前包的桌面故障验证。剩余缺口包括干净环境离线重建、键鼠自动化边界、原版行为与性能对照，以及 Metal 窗口实测。[技术债台账](../../TECHNICAL_DEBT.md) |
