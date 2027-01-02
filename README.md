# 怪物尸体保留 / Monster Corpses · v0.4-Relink

[下载通用包 / Download ZIP](https://github.com/Akumi-xu/MHGU-Monster-Corpses/releases/download/v0.4-Relink/MonsterCorpses_v0.4-Relink.zip) · [发布页 / Release](https://github.com/Akumi-xu/MHGU-Monster-Corpses/releases/tag/v0.4-Relink) · [构建说明 / Build](https://github.com/Akumi-xu/MHGU-Monster-Corpses/blob/v0.4-Relink/relink/BUILD.md)

`monster-corpses` · MHGU 1.4.0 · MHGUXX-Relink

本版改用 Relink 运行时接口，不需要 Forge。修正存档配置目录的处理。Windows x64 在 Linux Wine 下与其他模块正反序混装并进入任务，未覆盖所有玩法分支。Android ARM64 仅交叉编译。

This build uses Relink runtime services without Forge and resolves settings in the game save slot. Windows x64 entered quests in both load orders under Wine. Not every gameplay path was exercised. Android ARM64 was cross-compiled only.

退出游戏并备份存档和配置，停用同功能旧版。将 ZIP 合并到当前 Relink 数据根目录，保留个人设置和启用顺序。启用 `monster-corpses` 后重启。卸载时停用并移出该模块和随附的专用资源。

Exit the game and back up saves and settings. Disable older equivalents. Merge the ZIP into the active Relink data root, preserving personal settings and load order. Enable `monster-corpses` and restart. To uninstall, disable the module and remove its folder and dedicated resources.

[操作、设置与限制 / Controls, settings and limitations](docs/guide-v0.4-Relink.txt)

---

## 旧版资料 / Previous versions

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
