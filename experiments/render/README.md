# macOS Metal 渲染实验

Bevy 和 winit + wgpu 各自打开窗口并请求 Metal。两边共用三片矩形的尺寸、位置和颜色。两片不透明矩形重叠，半透明玻璃每 500 ms 在最前方和两片不透明矩形之间交替。玻璃在最前方时覆盖两片矩形，在中间时近处矩形挡住玻璃的重叠部分，远处仍可见玻璃混合。两个位置的屏幕投影相同，可用同一像素区域检查深度。窗口请求 1536 × 1024 物理像素并使用 FIFO，在 2 倍 Retina 缩放下对应 768 × 512 逻辑点。每轮预热 2 秒，随后采集约 10 秒的帧间隔。

实验版本由独立的 Cargo.lock 固定。获批的初次下载使用 crates.io，Cargo 缓存和构建目录都在工作区的 `dist/m1-metal-online`。RustCraft 主程序有独立的 Cargo.toml 和 Cargo.lock。以下命令在仓库根目录执行，使用已填充的实验缓存。

```sh
export CARGO_HOME="$PWD/dist/m1-metal-online/cargo"
export CARGO_TARGET_DIR="$PWD/dist/m1-metal-online/build"
cargo build --offline --locked --release --target aarch64-apple-darwin --manifest-path experiments/render/Cargo.toml \
  --features bevy-probe --bin bevy_probe
cargo build --offline --locked --release --target aarch64-apple-darwin --manifest-path experiments/render/Cargo.toml \
  --features winit-probe --bin winit_probe
python3 experiments/render/benchmark.py \
  "$CARGO_TARGET_DIR/aarch64-apple-darwin/release/bevy_probe" \
  "$CARGO_TARGET_DIR/aarch64-apple-darwin/release/winit_probe" \
  dist/metal-probes
```

脚本交替运行三组，每组执行两个程序。汇总前核对运行起止时报告的 Metal 适配器、1536 × 1024 物理尺寸、缩放和 FIFO 呈现设置。输出包含运行命令、源码与二进制 SHA-256、系统版本、进程日志、原始 CSV 和每组结果。进程采样在预热后约每秒读取 macOS 的累计 CPU 时间和 RSS，CPU 的 100% 表示占满一个逻辑核。两份帧 CSV 分别记录 Bevy 更新循环和 wgpu 提交呈现请求后的 CPU 帧间隔。先用独立运行观察遮挡、混合、缩放和窗口恢复并保存截图，再采集固定尺寸的稳态数据。区块网格上传、GPU 帧时间和资源回收用例在后续对照中验证。

M5 上已通过共享场景和计时测试、两套窗口的像素检查与三轮配对采样。Bevy 在 2× Retina 上用逻辑点请求目标窗口大小，并用直接绘制显示实验的非索引矩形。winit + wgpu 使用原生物理像素请求和直接绘制。实际 GPU 资源复用、释放及窗口调整后的行为待验证。 [编译与测试](../../dist/m1-metal-online/rebuild.log) · [像素检查脚本](../../dist/m1-metal-online/verify-pixels.py) · [对照结果](../../dist/m1-metal-online/comparison/comparison.json)

独立的 `macroquad/` 探针复用同一场景、网格和采样器，使用当前游戏依赖中的 Macroquad 0.4.16、Miniquad 0.4.11。其 OpenGL 窗口使用 CVDisplayLink。三轮帧循环数据和两张遮挡截图已归档。[结果与命令](../../dist/m1-macroquad-shared-scene/result.json)

## 实际区块网格的 Metal 缓冲复验

游戏的测试入口从种子 42 导出八列网格及各自的编辑版本。两个区块探针共用该文件，将网格提交到 768 × 512 的离屏 Metal 目标。脚本检查 GPU 读回、静态分配复用、编辑、卸载和复访。Bevy 检查失效网格在分配器中的切片，wgpu 检查直接分配的缓冲句柄和上传释放账目。两套管线的非空画面哈希不同。纹理图集、真实区块窗口呈现、GPU 帧时间及长时间资源峰值待实测。 [M5 双探针对照](../../dist/m2-bevy-chunks.srU0X4/comparison/result.json)

```sh
RUSTCRAFT_METAL_FIXTURE="$PWD/dist/chunks.bin" cargo test --release --locked --offline \
  export_metal_chunk_fixture -- --ignored
cargo build --release --locked --offline --target aarch64-apple-darwin \
  --manifest-path experiments/render/Cargo.toml --features bevy-chunk-probe,chunk-probe \
  --bin bevy_chunk_probe --bin wgpu_chunk_probe
python3 experiments/render/verify_chunk_probes.py \
  "$CARGO_TARGET_DIR/aarch64-apple-darwin/release/bevy_chunk_probe" \
  "$CARGO_TARGET_DIR/aarch64-apple-darwin/release/wgpu_chunk_probe" \
  dist/chunks.bin dist/metal-chunk-comparison
```
