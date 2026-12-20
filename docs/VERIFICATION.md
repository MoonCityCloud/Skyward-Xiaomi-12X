# 验证记录 · Verification

[返回 / Back](../README.md) · 2026-12-20 · Skyward 0.6.1 · Xiaomi 12X (psyche)

## 实机范围 · Hardware scope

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

以下 SHA-256 是此次验证的参考值。其他编译器、路径、压缩库或本地修改可能改变结果。构建主程序不需要提供底包。

Reference SHA-256 values for this build follow. Compiler, path or compression changes can affect reproducibility. The three output files were byte-identical to those in the tested WLAN ramdisk.

| File | SHA-256 |
| --- | --- |
| `system/bin/recovery` | `7a901a93c98180dfe57aeecf988794c6338abf414b04985aaafc01b57208f9be` |
| `system/bin/psyche-km-compat` | `6c27933e7773d6ae1db192c5fe94988345ba917ed255f30997822fb5061fa053` |
| `skyward/device.toml` | `a20270d46602894a07f929d7223f0662b6f5206ea0d720ad3b85f4a233726b5f` |
| Original ENG17 `vendor_boot.img` input (96 MiB) | `1bae31cbaa4043cc0eedc7733b3676d2070bbb98891eb6ab40597ca8e9c9d956` |
| `vendor_boot.unsigned.img` (41,566,208 bytes) | `550e1ba782945e411ee06d55a9cc75ed4a0ecf3580abf0bc4166f9159aebf1d2` |

离线打包输出与本次签名镜像的原始有效载荷逐字节一致。用已更新的镜像作为输入时，脚本按预期拒绝重复打包。原始底包所含 DTB 沿用参考 ROM，和内核工程的独立 DTB 并不相同。本仓库不分发两者。

The unsigned output matched the payload of the signed image byte for byte. The repacker rejected the already-updated image as an input. The vendor boot DTB comes from the base ROM and differs from the standalone kernel build’s DTB. Both are excluded from this repository.

## 内核来源 · Kernel provenance

[hanliu660-gif/android_kernel_xiaomi_psyche at cf192bb](https://github.com/hanliu660-gif/android_kernel_xiaomi_psyche/tree/cf192bbd054c0c05580c0e91381025edbe2c9e98) · [License](https://github.com/hanliu660-gif/android_kernel_xiaomi_psyche/blob/cf192bbd054c0c05580c0e91381025edbe2c9e98/COPYING)

本次内核构建在 `psyche/defconfig` 中将 `CONFIG_LOCALVERSION` 改为 `"-android17-5-gb1e96f99cc54-psyche"`，使用该提交的 `build-psyche.sh`。内核版本字符串中的 `b1e96f99cc54` 是 Android Common Kernel 的基线标识，复现设备适配请使用上面的提交。

The test kernel was built with the pinned project’s `build-psyche.sh` and `CONFIG_LOCALVERSION="-android17-5-gb1e96f99cc54-psyche"` in `psyche/defconfig`. The embedded `b1e96f99cc54` identifies the Android Common Kernel base. The linked device-port commit identifies the actual source snapshot.

## 报告问题 · Reporting a problem

请附机型、ROM 版本、内核版本、触发步骤、预期与实际结果。日志仅保留相关片段并去除设备标识、账号和网络信息。请勿提交锁屏凭据、Wi-Fi 密码、密钥或分区转储。

Include the model, ROM, kernel, steps, expected result and observed behavior. Share only relevant redacted log excerpts. Exclude device IDs, accounts, network names, passwords, keys and partition dumps.
