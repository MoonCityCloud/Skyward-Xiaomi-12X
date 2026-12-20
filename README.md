# Skyward Recovery · Xiaomi 12X

[简体中文](#zh) · [English](#en) · [构建 / Build](#build) · [验证 / Verification](docs/VERIFICATION.md) · [AGPL-3.0-or-later](LICENSE)

**psyche** · Snapdragon 870 · Linux 6.18.32 · Android 17 · Boot v3

<a id="zh"></a>

## 简体中文

这是 [Kirk Lin 的 Skyward 0.6.1](https://github.com/kirklin/skyward/tree/99785c206255ca791ecbda7babbb6be8f42b0d2b) 的小米 12X 非官方适配版。我们在一台国行 12X 上实现了触摸显示、基于安全硬件的用户数据解密，以及无需启动 Android 的 Wi-Fi 连接。

> [!IMPORTANT]
> 本仓库发布源码和离线构建工具。可以直接编译 Recovery 主程序与兼容服务。仓库不提供卡刷包、线刷包或签名镜像。**不要把 GitHub 的 Download ZIP 当作刷机包。**

### 实机验证范围

测试设备为国行 **Xiaomi 12X 2112123AC**，代号 `psyche`，已解锁 Bootloader。测试系统为本项目的 **ENG17** 工程版 HyperOS 4（`OS4.0.6.0.XLDCNXM`，Android 17），配套 [hanliu660-gif 的 6.18.32 内核](https://github.com/hanliu660-gif/android_kernel_xiaomi_psyche/tree/cf192bbd054c0c05580c0e91381025edbe2c9e98)。ENG17 是本地工程版本号。原厂 4.19 内核、其他 12X ROM、小米 12 与 12 Pro 均不在此次验证范围内。

| 功能 | 实际结果 |
| --- | --- |
| 显示、触摸 | 1080 × 2400 竖屏正常显示，首页、列表滚动和点按可用。 |
| WLAN | 扫描附近热点、手动连接、获取 DHCP 地址、联网检测和重启后自动重连均通过。 |
| 设备信息 | 可查看设备、内核与分区信息。「关于」保留 Kirk Lin 原署名。「全部参数与信息」单独显示机型适配者。 |
| Data 解密 | 同一设备的适配过程中已验证使用正确锁屏凭据解密。最终 WLAN 版本没有遍测所有密码类型、多用户或其他 ROM。 |
| USB 和重启 | 调试阶段验证了授权 ADB、sideload 传输以及返回引导器和系统。正式版不带测试电脑的公钥。 |

WLAN 首次联网和自动重连使用同版程序与配置临时启动验证。正式镜像写入 A 槽后，已核对五个启动相关分区并验证系统能正常启动。更多细节见[验证记录](docs/VERIFICATION.md)。

### 如何适配

- **显示和输入**　[显示后端](crates/skyward-ui/src/surface.rs) 为 SM8250 选择原生 60 Hz 模式。早期 ramdisk 负责加载面板和 ST FTS 触控驱动，Skyward 根据输入设备报告的坐标范围换算触点。
- **加密存储**　设备提供旧版 HIDL Keymaster 4.0。启动逻辑识别服务后，通过[兼容进程](tools/psyche-km-compat.c)调用系统已有的 Keystore2 兼容库。密钥操作仍由手机的可信执行环境处理。[存储代码](crates/skyward-crypto/src/data.rs)处理元数据加密、文件系统挂载和用户解锁。
- **无线网络**　首次尝试只加载 `ath11k` 时，PCIe 总线上没有出现 QCA6390。[设备配置](devices/psyche.toml)先加载 `pwrseq-qcom-wcn` 和 `pci-pwrctrl-pwrseq`，再加载无线驱动。Recovery 从当前槽只读取得固件，使用 vendor 的 `wpa_supplicant`，由 Skyward 在 `wlan0` 上管理扫描、连接和 DHCP。
- **启动镜像**　12X 使用 A/B 槽、`boot` 和 `vendor_boot` v3。Recovery 位于 vendor ramdisk。打包时保留底包的设备树和文件权限，更新主程序、兼容服务和机型配置。

### 上游功能取舍

| 功能 | 当前情况与原因 |
| --- | --- |
| 双系统 | 未适配。上游切换与故障恢复依赖独立的 `init_boot` 和 `recovery` 分区，12X 没有这两组分区。 |
| Skyward 在线自更新、刷机后自动保留 Recovery | 未启用。上游依赖独立 Recovery 分区。这里还需要配套的 vendor ramdisk 和 AVB 元数据。 |
| 系统在线 OTA | 未配置更新源。ENG17 是移植系统，没有可验证的官方增量升级路径。 |
| 触觉反馈 | 未配置。尚未验证在 Recovery 中驱动 AW8697 所需的初始化和控制接口。 |
| 完整备份还原、格式化、通用 ROM 刷入、MTP 大文件传输、fastbootd | 保留上游相关代码，尚未在此版本完成逐项实机验收。请勿用唯一的数据副本做测试。 |

### 如何使用

已集成此版本的设备可在关机后按住音量上和电源键进入 Recovery。已授权的电脑也可以从 Android 执行 `adb reboot recovery`。

1. 在首页设备卡片下方打开 **WLAN**，选择自己的网络并在手机上输入密码。网络设置保存在手机的 `/metadata`，共享设备用完后可选择忘记网络。
2. 如需访问内部存储，打开「挂载 → Data」或「内部存储」，按提示在手机上输入锁屏凭据。刚格式化的设备可能尚未生成用户密钥，先完成系统首次设置。遇到挂载错误时请保留日志，避免反复格式化。
3. 点设备卡片进入「关于」，再打开「全部参数与信息」核对版本。USB 调试和文件传输按需在设置中开启。

准备集成到 ROM 的开发者请先阅读[构建步骤](#build)。12X 没有单独的 `recovery` 分区，切勿套用其他机型的 `fastboot flash recovery` 命令。

---

<a id="en"></a>

## English

This is an unofficial Xiaomi 12X port of [Skyward 0.6.1 by Kirk Lin](https://github.com/kirklin/skyward/tree/99785c206255ca791ecbda7babbb6be8f42b0d2b). It brings up the display and touchscreen, uses the phone’s security hardware to unlock encrypted storage, and connects to Wi-Fi while Android is offline.

> [!IMPORTANT]
> This repository ships source and offline build tools. You can build both executables without a ROM image. **GitHub’s source ZIP is not flashable.** No signed images, firmware or signing keys are included.

### Tested environment and results

We tested one unlocked **Xiaomi 12X 2112123AC** (China, `psyche`) running **ENG17**, our internal HyperOS 4 port (`OS4.0.6.0.XLDCNXM`, Android 17), with [hanliu660-gif’s Linux 6.18.32 port](https://github.com/hanliu660-gif/android_kernel_xiaomi_psyche/tree/cf192bbd054c0c05580c0e91381025edbe2c9e98). The stock 4.19 kernel, other 12X ROMs, Xiaomi 12 and 12 Pro are outside the tested scope.

| Feature | Observed on the handset |
| --- | --- |
| Display and input | The 1080 × 2400 portrait UI renders correctly. Tapping and scrolling work. |
| Wi-Fi | Scanning, joining a network, DHCP, internet reachability and automatic reconnection after a restart all passed. |
| Device information | About retains Kirk Lin’s original credit. Full specifications show the device port credits once. |
| Encrypted Data | Unlock with a valid screen credential worked during bring-up. The final WLAN build has not been tested with every credential type, user profile or ROM. |
| USB and reboot | Authorized ADB, sideload transfer and reboot to the bootloader or Android worked during bring-up. The production ramdisk omits the test host’s ADB key. |

Wi-Fi was checked in temporary boots with the same executable and device configuration. After installing the signed pair on slot A, we checked five boot-related partitions and confirmed that Android started. See [verification notes](docs/VERIFICATION.md).

### How the port works

- **Display and input.** The [KMS backend](crates/skyward-ui/src/surface.rs) selects a native 60 Hz mode on SM8250. The early ramdisk loads the panel and ST FTS drivers. Skyward scales touches using the ranges reported by the input device.
- **Encrypted storage.** When the installed vendor exposes legacy HIDL Keymaster 4.0, a [small service](tools/psyche-km-compat.c) loads the installed Keystore2 compatibility library. The trusted execution environment handles key operations. The [storage path](crates/skyward-crypto/src/data.rs) handles metadata encryption, mount options and user unlock.
- **Wi-Fi.** Loading `ath11k` alone left the QCA6390 absent from the PCIe bus. The [device profile](devices/psyche.toml) loads `pwrseq-qcom-wcn` and `pci-pwrctrl-pwrseq` first. Recovery reads the active slot’s firmware through a read-only mount and starts the vendor supplicant. Skyward manages scanning, association and DHCP on `wlan0`.
- **Boot layout.** This A/B device uses v3 `boot` and `vendor_boot` images. Recovery lives in the vendor ramdisk. The offline repacker preserves the device tree and file modes while replacing three files.

### Upstream features and limits

| Feature | Status and reason |
| --- | --- |
| Dual boot | Unsupported. The upstream switch and rescue paths require dedicated `init_boot` and `recovery` partitions. The 12X lacks both. |
| Skyward self-update and keeping recovery across installs | Disabled. Upstream targets dedicated recovery partitions. This layout needs a matching vendor ramdisk and updated AVB metadata. |
| System OTA | No update server is configured. ENG17 has no verified official incremental upgrade path. |
| Haptics | Unconfigured. AW8697 initialization and control in recovery still need hardware validation. |
| Full restore, formatting, arbitrary ROM installation, large MTP transfers and fastbootd | Upstream code remains. End-to-end tests on this build are incomplete. Always keep an independent backup. |

### Using an integrated build

With the device off, hold Volume Up and Power to enter recovery. An authorized host can also run `adb reboot recovery` from Android.

1. Open **WLAN** below the device card, choose your network and enter its password on the phone. Saved networks persist on `/metadata`. Forget the network after testing on a shared device.
2. Open **Mount → Data** or internal storage and enter the screen credential on the phone. After a fresh format, finish Android setup so it can initialize user keys. Preserve the logs if mounting fails and avoid repeated formatting.
3. Tap the device card, then open full specifications. Enable USB debugging or file transfer in Settings only when needed.

For ROM integration, follow the [build instructions](#build). There is no dedicated recovery partition on this device. Do not run `fastboot flash recovery`.

---

<a id="build"></a>

## 构建与集成 · Build and integration

**构建环境**　Python 3.10+、Git、[Rust 1.100.0](rust-toolchain.toml)、Android NDK r29。已验证 Windows x64 和 Rust GNU 主机工具链。脚本也能识别 Linux 与 macOS NDK 目录，这两个主机平台尚未实测。首次构建需要下载 Cargo 依赖。

**Host requirements.** Python 3.10+, Git, [Rust 1.100.0](rust-toolchain.toml) and Android NDK r29. Tested with the GNU Rust host toolchain on Windows x64. The script recognizes Linux and macOS NDK layouts, which remain untested. The first build needs access to Cargo dependencies.

```sh
git clone https://github.com/MoonCityCloud/Skyward-Xiaomi-12X.git
cd Skyward-Xiaomi-12X
rustup toolchain install 1.100.0 --profile minimal --component clippy
rustup target add aarch64-linux-android --toolchain 1.100.0
python tools/build.py --ndk "/path/to/android-ndk-r29"
```

将示例路径替换为本机 NDK 根目录。也可设置 `ANDROID_NDK_HOME` 后省略 `--ndk`。`--offline` 使用现有缓存。`--tests` 只编译 ARM64 测试程序，执行测试还需要 Android 或相应的 ARM64 测试环境。

Replace the example path with the NDK root, or set `ANDROID_NDK_HOME` and omit `--ndk`. Use `--offline` with a populated cache. `--tests` cross-compiles the test binaries. Running them requires a suitable ARM64 Android environment.

| `out/ramdisk/` | 用途 · Purpose | Mode |
| --- | --- | --- |
| `system/bin/recovery` | Skyward 静态主程序 · static recovery binary | `0755` |
| `system/bin/psyche-km-compat` | Keymaster 兼容进程 · dynamic compatibility service | `0755` |
| `skyward/device.toml` | 12X 配置 · device profile | `0644` |

### 可选的 ENG17 离线打包 · Optional ENG17 repack

需自行提供原版 ENG17 的 `vendor_boot.img`。脚本只接受[已记录的底包哈希](docs/VERIFICATION.md)，不连接手机。若使用其他底包，请在对应 ROM 的构建流程内集成上述三个文件，并核实 init、驱动、运行库、字体和安全策略。

Supply your own original ENG17 `vendor_boot.img`. The script checks the [recorded base hash](docs/VERIFICATION.md) and never connects to a phone. For another ROM, integrate the three files in its own build system and review init, drivers, libraries, fonts and security policy.

```sh
python tools/repack.py /path/to/ENG17/vendor_boot.img
```

> [!WARNING]
> `out/vendor_boot.unsigned.img` 是未签名中间产物，禁止直接刷入。ROM 维护者需要使用自己的签名流程重建 AVB 哈希页脚和对应的 `vbmeta`，先验证整条启动链并准备原始镜像回退。请勿回锁。
>
> Do not flash `out/vendor_boot.unsigned.img`. The ROM maintainer must regenerate the AVB hash footer and matching `vbmeta` with their signing process. Verify the chain and keep a working rollback pair before installation. Keep the bootloader unlocked.

## 署名与许可 · Credits and licensing

| 项目 · Role | 贡献者 · Contributor |
| --- | --- |
| Skyward | [Kirk Lin](https://github.com/kirklin/skyward) · © 2026 Kirk Lin |
| 小米 12X 内核移植 · Kernel port | [hanliu660-gif](https://github.com/hanliu660-gif/android_kernel_xiaomi_psyche) |
| 机型适配与实机验证 · Device port and hardware testing | Selenopolis Nephele |
| AI 辅助开发 · AI-assisted development | Codex Astra |

本项目于 **2026-12-20** 整理发布，修改自 Skyward 0.6.1，沿用 [AGPL-3.0-or-later](LICENSE)。内核单独遵循 GPL-2.0-only 与各文件声明。字体和第三方组件详见 [NOTICE](NOTICE.md)。项目不提供担保。

This community port modifies Skyward 0.6.1 and is distributed under [AGPL-3.0-or-later](LICENSE), without warranty. Modification notice dated **2026-12-20**. The separate Linux kernel follows GPL-2.0-only and its file-level notices. See [NOTICE](NOTICE.md) for attribution, dependencies and fonts.
