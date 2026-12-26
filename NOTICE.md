# 来源与修改声明 · Source and modification notice

**2026-12-20 / 2026-12-26 · Xiaomi 12X (psyche) · Skyward 0.6.1**

本仓库由 Selenopolis Nephele 维护，Codex Astra 辅助开发。基于 [Kirk Lin 的原始版本](https://github.com/kirklin/skyward/tree/99785c206255ca791ecbda7babbb6be8f42b0d2b) 修改，保留 © 2026 Kirk Lin、原许可及无担保声明。此为社区机型适配，未获上游或小米官方认证。

Maintained by Selenopolis Nephele with development assistance from Codex Astra. This community port modifies [kirklin/skyward at 99785c206255ca791ecbda7babbb6be8f42b0d2b](https://github.com/kirklin/skyward/tree/99785c206255ca791ecbda7babbb6be8f42b0d2b). Skyward copyright © 2026 Kirk Lin. This project is independent of the upstream maintainers and Xiaomi.

## ENG52 FULL · 2026-12-26

[卡刷安装器及离线工具](tools/eng52-full/)沿用本仓库的 AGPL-3.0-or-later。安装器由 ROM 的 ZIP 携带，与 Skyward 的 Rust 主程序分开构建。`parts.h` 只记录该版本的目标名、偏移、长度和 SHA-256。此次同时更新了 [vendor ramdisk 打包工具](tools/repack.py)。

The [recovery installer and offline tools](tools/eng52-full/) use this repository’s AGPL-3.0-or-later license. The ROM ZIP carries the installer, which builds separately from the Skyward Rust binary. `parts.h` contains only target names, byte offsets, lengths and SHA-256 values for this release. This revision also updates the [vendor ramdisk repacker](tools/repack.py).

## 许可范围 · License scope

- **Recovery** — [GNU Affero General Public License v3.0 or later](LICENSE) (`AGPL-3.0-or-later`). Includes the 12X changes and new project tools. The original copyright, license and warranty notices remain in the UI. Redistribution of binaries requires compliance with the corresponding-source provisions. This software comes without warranty. See [Cargo.lock](Cargo.lock) for pinned dependencies, which retain their respective licenses.
- **Kernel** — [hanliu660-gif/android_kernel_xiaomi_psyche](https://github.com/hanliu660-gif/android_kernel_xiaomi_psyche/tree/cf192bbd054c0c05580c0e91381025edbe2c9e98) is an external project. Its [COPYING](https://github.com/hanliu660-gif/android_kernel_xiaomi_psyche/blob/cf192bbd054c0c05580c0e91381025edbe2c9e98/COPYING) specifies GPL-2.0-only with the Linux syscall exception. Respect individual file notices. The kernel, its modules and device tree are not shipped here.
- **Kirk Mono** — Copyright 2020 The JetBrains Mono Project Authors and 2026 The Kirk Mono Project Authors. The unmodified font is bundled under the [SIL Open Font License 1.1](resources/fonts/KirkMono-OFL.txt).
- **MiSans** — The integrated UI uses MiSans. Obtain the font from [Xiaomi](https://hyperos.mi.com/font/download) under Xiaomi’s separate terms. This repository omits the font binary. Preserve its credit when integrating the UI.
- **Device files** — ROM images, vendor libraries, firmware, signing credentials and device captures are excluded. Obtain the required files separately and verify their distribution terms. Upstream test certificates, tiny signed ZIPs and sample partition metadata under `crates/*/tests` are unchanged test inputs.

本仓库仅发布 Recovery 源码与工具。内核、固件、厂商库、MiSans 和 ROM 底包需要按各自许可单独获取。分发二进制时请同时履行对应源码等义务，保留第三方许可及版权信息。

## 12X 修改范围 · Port changes

适配内容包括显示、触摸、启动分区布局、解密挂载、WLAN、设备信息、USB 默认设置和测试。新增独立的 Keymaster 兼容服务及离线构建工具。原上游演示资料和其他发行资源不在此源码快照中。

The list below identifies the Rust and TOML files added or modified for the device port relative to the pinned source archive. It covers panel selection and input, encrypted storage, service startup, WLAN, USB defaults, device credits and test support. The early `psyche-probe` binary is an opt-in bring-up tool and is excluded from the normal build. Project documentation and build tooling live separately.

- [crates/skyward/Cargo.toml](crates/skyward/Cargo.toml)
- [crates/skyward/src/bin/psyche-probe.rs](crates/skyward/src/bin/psyche-probe.rs)
- [crates/skyward/src/decrypt.rs](crates/skyward/src/decrypt.rs)
- [crates/skyward/src/main.rs](crates/skyward/src/main.rs)
- [crates/skyward/src/ui.rs](crates/skyward/src/ui.rs)
- [crates/skyward/src/wipe.rs](crates/skyward/src/wipe.rs)
- [crates/skyward-block/src/mount.rs](crates/skyward-block/src/mount.rs)
- [crates/skyward-config/src/lib.rs](crates/skyward-config/src/lib.rs)
- [crates/skyward-crypto/src/data.rs](crates/skyward-crypto/src/data.rs)
- [crates/skyward-crypto/src/encryption.rs](crates/skyward-crypto/src/encryption.rs)
- [crates/skyward-crypto/src/fscrypt.rs](crates/skyward-crypto/src/fscrypt.rs)
- [crates/skyward-crypto/src/keymint.rs](crates/skyward-crypto/src/keymint.rs)
- [crates/skyward-crypto/src/sharedsecret.rs](crates/skyward-crypto/src/sharedsecret.rs)
- [crates/skyward-programs/src/secure.rs](crates/skyward-programs/src/secure.rs)
- [crates/skyward-sys/src/ueventd.rs](crates/skyward-sys/src/ueventd.rs)
- [crates/skyward-ui/src/app/act.rs](crates/skyward-ui/src/app/act.rs)
- [crates/skyward-ui/src/app/decrypt.rs](crates/skyward-ui/src/app/decrypt.rs)
- [crates/skyward-ui/src/app/state.rs](crates/skyward-ui/src/app/state.rs)
- [crates/skyward-ui/src/pages.rs](crates/skyward-ui/src/pages.rs)
- [crates/skyward-ui/src/surface.rs](crates/skyward-ui/src/surface.rs)
- [crates/skyward-vab/src/partitions.rs](crates/skyward-vab/src/partitions.rs)
- [devices/psyche.toml](devices/psyche.toml)
- [tools/psyche-km-compat.c](tools/psyche-km-compat.c)
- [tools/build.py](tools/build.py)
- [tools/repack.py](tools/repack.py)
