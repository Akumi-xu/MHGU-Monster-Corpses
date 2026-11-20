# MHGU 怪物尸体保留

适用于 MHGU 1.4.0。已在 Windows Recomp 0.17.5（内置 Forge 1.5.1）的单人任务中实测。

- 怪物倒地后，尸体保留原生武器命中、打击特效、卡肉和剥取。
- 地图有 1–3 个非营地分区时，新怪物出场后，旧尸体按原版流程淡出。斗技场已实测下一波出场及尸体移除。
- 古代森林等较大地图沿用尸体保留规则。小怪尸体随区域卸载回收。

## 下载与安装

[下载 v0.2.0-Recomp 安装包](https://github.com/Akumi-xu/MHGU-Monster-Corpses/releases/download/v0.2.0-Recomp/MHGU_Monster_Corpses_v0.2.0-Recomp.zip) · [版本发布页](https://github.com/Akumi-xu/MHGU-Monster-Corpses/releases/tag/v0.2.0-Recomp)

退出游戏，将压缩包内的 `romfs` 解压到 `mods/MHGU_MONSTER_CORPSES/`，启用 MOD 后重启。旧版直接覆盖对应 NRO。卸载时停用或移走该 MOD 文件夹。加载情况可在 Recomp 的 `log.txt` 中搜索 `[monster-corpses]`。本版无需配置。安卓、Switch、模拟器及联机尚未验证。

## 构建

安装 Rust nightly 与其 `rust-src` 组件、`cargo-forge` 和 ARM GNU Toolchain。确保 `arm-none-eabi-gcc` 在 PATH 中，在仓库根目录运行：

```powershell
cargo forge build --release
```

构建产物为 `monster_corpses.nro`。将它放入 MOD 的 `romfs/nativeNX/plugins/`。

## 致谢

MOD 作者 Akumi-xu。使用 Fexty12573 的 MHGU Forge，由 OpenAI Codex 协助开发和测试。
