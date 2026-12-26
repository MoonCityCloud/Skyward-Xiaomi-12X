# 验证记录 · Verification

[返回 / Back](../README.md) · 2026-12-26 · Skyward 0.6.1 · Xiaomi 12X (psyche)

<a id="eng52"></a>

## ENG52 FULL · 2026-12-26

本次比对使用国行 12X 的 `OS4.0.100.1.XLDCNXM Beta` 工程包。内核基于 [psyche 6.18.32 的 3d76c57d6d33 提交](https://github.com/hanliu660-gif/android_kernel_xiaomi_psyche/tree/3d76c57d6d335e9c13b1efcba6882f262c2017ab) 及本地适配。原版和 FULL 版使用相同的 `vendor_boot.img`。下方 ENG17 WLAN 版的三个构建产物与本次 ramdisk 内对应文件完全相同。

We checked the Chinese 12X engineering packages for `OS4.0.100.1.XLDCNXM Beta`. Their kernel derives from [psyche 6.18.32 at 3d76c57d6d33](https://github.com/hanliu660-gif/android_kernel_xiaomi_psyche/tree/3d76c57d6d335e9c13b1efcba6882f262c2017ab) with local changes. Both packages contain the same vendor boot image. Its recovery binary, adapter and profile match the three WLAN build outputs listed below.

| 文件 · File | SHA-256 |
| --- | --- |
| ENG52 / FULL `vendor_boot.img` (96 MiB) | `9fc1ba4fedbd14b6e210b697836e8e32eb841f25c87b71b19ed9ccff3804c276` |
| `out/eng52/vendor_boot.unsigned.img` (41,566,208 bytes) | `550e1ba782945e411ee06d55a9cc75ed4a0ecf3580abf0bc4166f9159aebf1d2` |
| FULL `META-INF/com/google/android/update-binary` | `b38d457b74685a79cfe5f539e4c5140642f91f084e43801891d93a65b405128a` |
| FULL ZIP64 (10,090,103,823 bytes) | `e5dff4ebb50229dcde5b860dfbbeba1a5a4ae0d0cb4e19074d1259faebb9b056` |

- **源码复现**　Windows x64 使用 NDK r29 编译的 ARM64 安装器与原包逐字节一致。`--profile eng52` 生成的未签名文件与签名镜像的有效载荷一致。默认配置仍拒绝 ENG52 输入。改动过的输入与覆盖已有输出的尝试都被拒绝。
- **原包校验**　[校验工具](../tools/eng52-full/installer.py)读取完整 ZIP、内置安装器和 23 个镜像，核对摘要、起始偏移、存储方式与大小。17 个底包固件来自机主提供的 Miao 12X OS4.0.31 参考包，与此前两份该机 A 槽回读记录吻合。仓库只包含布局和摘要。
- **模拟测试**　隔离 ARM64 QEMU 使用原包的 ZIP64 头与目录、真实安装器和模拟镜像内容。Skyward 识别安装包，正式安装器的校验模式拒绝损坏样本。另以 `LAB_FIXTURE` 测试入口验证按键事件、在临时文件登记恢复出厂请求、23 个样本的复制及回读。独立回归套件共通过 289 项。没有在真机上执行 FULL 写入、清除或首次启动。

- **Reproduction.** The Windows x64 NDK r29 build matched the original ARM64 installer byte for byte. The explicit `eng52` profile reproduced the unsigned payload. The default profile rejected the ENG52 image. Modified input and attempts to overwrite existing output also failed as expected.
- **Archive.** The [offline verifier](../tools/eng52-full/installer.py) checked the complete ZIP, installer and all 23 stored image ranges, including offsets, lengths and hashes. The 17 firmware images came from the device owner's Miao 12X OS4.0.31 reference package and matched two earlier slot A readbacks. Only their layout and digests are published.
- **Simulation.** An isolated ARM64 QEMU guest used the original ZIP64 headers, directory and installer with simulated image contents. Skyward identified the ZIP. The production installer rejected a corrupt fixture in verification mode. A separate `LAB_FIXTURE` build exercised key events, a reset request in a temporary file and copying and reading back 23 samples. The regression suites passed 289 tests. No FULL flash, reset or first boot was performed on hardware.

[构建及校验命令 · Build and verification commands](../README.md#installer)

## ENG17 · 2026-12-20 · 实机范围 · Hardware scope

仅测试一台国行 2112123AC。ENG17 使用 Android 17、HyperOS `OS4.0.6.0.XLDCNXM` 和 Linux `6.18.32-android17-5-gb1e96f99cc54-psyche`。A 槽测试期间，WLAN 版只更新了 `vendor_boot_a` 和配套的 `vbmeta_a`。原有系统、基带、内核和 Data 均保留。

One Chinese 2112123AC handset was used. The WLAN revision replaced `vendor_boot_a` and its matching `vbmeta_a` on ENG17. The kernel, system, modem and user data were retained.

| 检查 · Check | 结果 · Result |
| --- | --- |
| 芯片与固件 · Hardware | QCA6390 hw2.0 appeared on PCIe after both power sequencing modules loaded. |
| 无线服务 · WLAN | `wlan0` and the supplicant control socket appeared. A network was selected on the device. DHCP and the connectivity probe passed. |
| 重连 · Reconnect | A second temporary boot rejoined the saved network. DHCP and the connectivity probe passed again. |
| 署名 · Credits | Device owner confirmed the original author in About and the two device credits under full specifications. |
| 分区回读 · Readback | All five SHA-256 checks matched the expected images for `boot`, `vendor_boot`, `dtbo`, `vbmeta` and `vbmeta_system` on slot A. |
| 返回系统 · Android | Boot completed. The reported AVB digest matched the rebuilt chain. Both SIMs registered for voice and data. |

无线测试使用相同主程序和配置的临时镜像，附带仅供实验的只读诊断程序。正式镜像排除了这些测试文件。分区回读后直接重启进入系统，未再次关机冷启动进入正式 Recovery。Data 解密在此前适配中验证，网络复测没有要求用户再次解密。

Temporary boots used the same recovery executable and device profile with extra diagnostic support. The installed pair omitted that support. After readback the phone rebooted into Android. A separate cold boot directly into the installed recovery was not repeated. Credential unlock was verified earlier in the port, independently of the WLAN checks.

## 离线测试 · Offline checks

公开目录在 Windows x64（Rust GNU 1.100.0、NDK r29、Python 3.13.7）重新编译。以下测试程序在隔离的 ARM64 QEMU 环境中运行。没有外部网卡，网络用例使用回环接口。UI 测试使用本地已有字体。`--tests` 只负责编译，下列执行环境需另外准备。

We rebuilt from the public source tree and ran the following test groups in an isolated ARM64 QEMU guest with loopback networking. The UI tests used locally supplied fonts. The test runner and the ROM-specific guest environment are separate from the build command.

| Test target | Selection | Passed | Failed |
| --- | --- | ---: | ---: |
| `skyward-config` | library | 30 | 0 |
| `skyward-net` | library | 64 | 0 |
| `skyward-crypto` | library | 63 | 0 |
| `skyward-ui` | `wlan` | 16 | 0 |
| `skyward-ui` | `about` | 5 | 0 |
| **Total** | **Selected tests** | **178** | **0** |

另用 Android 动态链接器检查 ENG17 的 `wpa_supplicant` 依赖，返回值为 0。此检查与实机无线测试分开进行。

The Android linker also resolved the dependencies of ENG17’s `wpa_supplicant` with exit status 0. Wi-Fi radio behavior was checked on hardware.

## 构建比对 · Build comparison

**构建路径复查**　在 Windows x64 上换盘符后，Rust 依赖里有 521 处绝对路径跟着变化，重新编译的 `recovery` 摘要也发生变化。保持工具链与依赖版本不变，用 Rust 的 `--remap-path-prefix` 将新的工程根目录映射到原来的路径后，三个构建产物都与 ENG52 包内的文件逐字节一致。下方给出的是原始构建的摘要。

**Build paths.** Moving the Windows x64 workspace to a different drive changed 521 embedded path prefixes and the digest of `recovery`. With the same toolchain and dependencies, Rust's `--remap-path-prefix` option mapped the new workspace root back to the original path. All three rebuilt files then matched the ENG52 ramdisk byte for byte. The table below gives the original build hashes.

以下 SHA-256 是此次验证的参考值。其他编译器、路径、压缩库或本地修改可能改变结果。构建主程序不需要提供底包。

Reference SHA-256 values for this build follow. Compiler, path or compression changes can affect reproducibility. The three output files were byte-identical to those in the tested WLAN ramdisk.

| File | SHA-256 |
| --- | --- |
| `system/bin/recovery` | `7a901a93c98180dfe57aeecf988794c6338abf414b04985aaafc01b57208f9be` |
| `system/bin/psyche-km-compat` | `6c27933e7773d6ae1db192c5fe94988345ba917ed255f30997822fb5061fa053` |
| `skyward/device.toml` | `a20270d46602894a07f929d7223f0662b6f5206ea0d720ad3b85f4a233726b5f` |
| Original ENG17 `vendor_boot.img` input (96 MiB) | `1bae31cbaa4043cc0eedc7733b3676d2070bbb98891eb6ab40597ca8e9c9d956` |
| `vendor_boot.unsigned.img` (41,566,208 bytes) | `550e1ba782945e411ee06d55a9cc75ed4a0ecf3580abf0bc4166f9159aebf1d2` |

离线打包输出与本次签名镜像的原始有效载荷逐字节一致。用已更新的镜像作为输入时，默认 ENG17 配置按预期拒绝重复打包。原始底包所含 DTB 沿用参考 ROM，和内核工程的独立 DTB 并不相同。本仓库不分发两者。

The unsigned output matched the payload of the signed image byte for byte. The default ENG17 profile rejected the already-updated image. The vendor boot DTB comes from the base ROM and differs from the standalone kernel build’s DTB. Both are excluded from this repository.

## 内核来源 · Kernel provenance

[hanliu660-gif/android_kernel_xiaomi_psyche at cf192bb](https://github.com/hanliu660-gif/android_kernel_xiaomi_psyche/tree/cf192bbd054c0c05580c0e91381025edbe2c9e98) · [License](https://github.com/hanliu660-gif/android_kernel_xiaomi_psyche/blob/cf192bbd054c0c05580c0e91381025edbe2c9e98/COPYING)

本次内核构建在 `psyche/defconfig` 中将 `CONFIG_LOCALVERSION` 改为 `"-android17-5-gb1e96f99cc54-psyche"`，使用该提交的 `build-psyche.sh`。内核版本字符串中的 `b1e96f99cc54` 是 Android Common Kernel 的基线标识，复现设备适配请使用上面的提交。

The test kernel was built with the pinned project’s `build-psyche.sh` and `CONFIG_LOCALVERSION="-android17-5-gb1e96f99cc54-psyche"` in `psyche/defconfig`. The embedded `b1e96f99cc54` identifies the Android Common Kernel base. The linked device-port commit identifies the actual source snapshot.

## 报告问题 · Reporting a problem

请附机型、ROM 版本、内核版本、触发步骤、预期与实际结果。日志仅保留相关片段并去除设备标识、账号和网络信息。请勿提交锁屏凭据、Wi-Fi 密码、密钥或分区转储。

Include the model, ROM, kernel, steps, expected result and observed behavior. Share only relevant redacted log excerpts. Exclude device IDs, accounts, network names, passwords, keys and partition dumps.
