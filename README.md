# Rust Minecraft

Rust Minecraft（工程名 RustCraft）是用 Rust 编写的独立体素沙盒。目前提供 macOS 上的单人创造模式测试版，参考基线为 Minecraft Java Edition 26.3。本项目与 Mojang 或 Microsoft 无隶属关系。

## 下载测试版

在 [GitHub Releases](https://github.com/Eimisu/Rust-Minecraft/releases) 下载 `Minecraft-macOS-arm64-0.1.0-m2.zip`，解压后双击 `Minecraft.app`。本版已在 MacBook Air M5、macOS 26.5.1 实机验证。应用声明最低 macOS 12.0，其他系统版本与 Intel Mac 仍待实测。应用使用本地临时签名，首次启动可能遇到 macOS Gatekeeper 提示。

首次体验建议使用测试世界。游戏默认在 `~/Library/Application Support/RustCraft/` 写入 `world.json`、备份和设置。更换测试版本前请备份该目录。原版 Java 存档导入尚未实现。

## 当前范围

- 按需生成和卸载区块，支持跨区块探索、放置和破坏方块。
- 支持快捷栏、创造背包、第一及第三人称视角和触控板上下视角反转。
- 存档具备完整性校验、备份恢复和旧格式迁移。公开的 M2 包使用 56 格高度。M3 本地候选的新世界支持 Y=-64 至 319，旧世界按存档中的生成器版本读取。
- 完整生存、红石、生物、联机、Mod 和外部光影仍在路线图中。

## 从源码构建

根目录是主程序的 Cargo 工程。M2 使用 Rust 1.100.1、macOS SDK 26.5 和 Apple Silicon 验证。首次构建需要从 crates.io 填充 Cargo 缓存。

```sh
cargo fetch --locked
cargo test --release --locked --offline
RUSTCRAFT_DIST_DIR=dist/local-build bash scripts/build-macos.sh
```

打包会输出标准 macOS `.app` 和供下载的 `.zip`。应用附带自绘回退素材和第三方许可证声明。可选 Java 26.3 兼容资源从用户已有的本地安装读取。

[项目文档](docs/README.md) · [M0–M3 验收记录](docs/history/README.md) · [M2 发布说明](docs/releases/0.1.0-m2.md)
