## [当前源码 / Current source · v0.4.0-Relink](relink/BUILD.md)

`monster-corpses` · [源码 / Code](relink/01_plugins/monster_corpses/src/lib.rs) · [构建说明 / Build guide](relink/BUILD.md)

本次更新仅同步 Relink 正式版源码和构建资料。安装包与 Release 保持原样，下方既有下载对应各自标注的版本。构建所需的游戏资源、工具链和私有输入请在本地准备。

This update adds the current Relink source and build notes only. Existing packages and releases retain their listed versions. Supply the required game assets, toolchain and private inputs locally.

---

# MHGU 怪物尸体受击

v0.4.0-Recomp 支持 MHGU 1.4.0，已在 Windows Recomp 0.18.1（Forge 2.0.0）单人模式实测。

武器可以继续命中场上的怪物尸体，触发原生打击反馈和卡肉。尸体消失、剥取和后续怪物刷新按原版规则执行。

[下载安装包](https://github.com/Akumi-xu/MHGU-Monster-Corpses/releases/download/v0.4.0-Recomp/MHGU_Monster_Corpses_v0.4.0-Recomp.zip) · [版本发布页](https://github.com/Akumi-xu/MHGU-Monster-Corpses/releases/tag/v0.4.0-Recomp)

## 安装与卸载

退出游戏，将包内的 `romfs` 解压到 `mods/MHGU_MONSTER_CORPSES/`，用同名 NRO 覆盖旧版。启用后重启游戏。无需配置，加载日志可搜索 `[monster-corpses]`。卸载时停用或移走 MOD 文件夹。其他平台与联机尚未验证。

## 构建

准备 Rust nightly、rust-src、cargo-forge 和 ARM GNU Toolchain，将 arm-none-eabi-gcc 加入 PATH。在仓库根目录运行 `cargo forge build --release`，输出 `monster_corpses.nro`。依赖版本由 Cargo.lock 锁定。

## 致谢

MOD 作者 Akumi-xu，使用 Fexty12573 的 MHGU Forge，由 OpenAI Codex 协助开发和测试。
