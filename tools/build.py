#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Build the two Android ARM64 executables and the Xiaomi 12X vendor ramdisk overlay."""
import argparse
import hashlib
import os
from pathlib import Path
import platform
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
TARGET = "aarch64-linux-android"
OUTPUT = ROOT / "out" / "ramdisk"


def require_android_elf(path, static):
    header = path.read_bytes()
    if header[:6] != b"\x7fELF\x02\x01" or int.from_bytes(header[18:20], "little") != 183:
        raise SystemExit(f"Expected little-endian AArch64 ELF in {path}")
    offset = int.from_bytes(header[32:40], "little")
    size = int.from_bytes(header[54:56], "little")
    count = int.from_bytes(header[56:58], "little")
    interp = any(header[i:i + 4] == b"\x03\x00\x00\x00"
                 for i in range(offset, offset + size * count, size))
    if static == interp:
        raise SystemExit(f"Unexpected interpreter for {path}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ndk", default=os.getenv("ANDROID_NDK_HOME") or os.getenv("ANDROID_NDK_ROOT"))
    parser.add_argument("--offline", action="store_true", help="use an existing Cargo cache")
    parser.add_argument("--tests", action="store_true", help="also compile ARM64 tests without running them")
    args = parser.parse_args()
    if not args.ndk:
        parser.error("set ANDROID_NDK_HOME or pass --ndk PATH")
    host = {"Windows": "windows", "Linux": "linux", "Darwin": "darwin"}.get(platform.system())
    if not host:
        parser.error("unsupported NDK host")
    tools = Path(args.ndk).resolve() / "toolchains/llvm/prebuilt" / (host + "-x86_64") / "bin"
    ext = ".exe" if host == "windows" else ""
    clang, cxx, ar = (str(tools / (name + ext)) for name in ("clang", "clang++", "llvm-ar"))
    if not all(Path(f).is_file() for f in (clang, cxx, ar)) or not shutil.which("cargo"):
        parser.error("install Rust and check the path to Android NDK r29")
    flags = "--target=aarch64-linux-android30"
    env = os.environ.copy()
    env.update({
        "CC_aarch64_linux_android": clang, "CXX_aarch64_linux_android": cxx,
        "AR_aarch64_linux_android": ar,
        "CFLAGS_aarch64_linux_android": flags, "CXXFLAGS_aarch64_linux_android": flags,
        "CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER": clang,
        "CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS":
            f"-C link-arg={flags} -C target-feature=+crt-static",
    })
    target_dir = (ROOT / env.get("CARGO_TARGET_DIR", "target")).resolve()
    env["CARGO_TARGET_DIR"] = str(target_dir)
    shared = ["--locked", "--release", "--target", TARGET]
    if args.offline:
        shared.append("--offline")

    def run(*command):
        subprocess.run(command, cwd=ROOT, env=env, check=True)

    if args.tests:
        run("cargo", "test", *shared, "--no-run", "--lib", "-p", "skyward-config",
            "-p", "skyward-net", "-p", "skyward-crypto", "-p", "skyward-ui")
    run("cargo", "build", *shared, "-p", "skyward", "--bin", "skyward")
    programs = OUTPUT / "system/bin"
    programs.mkdir(parents=True, exist_ok=True)
    (OUTPUT / "skyward").mkdir(exist_ok=True)
    recovery = programs / "recovery"
    adapter = programs / "psyche-km-compat"
    config = OUTPUT / "skyward/device.toml"
    shutil.copyfile(target_dir / TARGET / "release/skyward", recovery)
    run(clang, flags, "-Oz", "-s", "-Wall", "-Werror", "-Wl,-z,max-page-size=16384",
        "tools/psyche-km-compat.c", "-ldl", "-o", str(adapter))
    require_android_elf(recovery, static=True)
    require_android_elf(adapter, static=False)
    shutil.copyfile(ROOT / "devices/psyche.toml", config)
    for f in (recovery, adapter, config):
        f.chmod(0o644 if f == config else 0o755)
        print(hashlib.sha256(f.read_bytes()).hexdigest(), f.relative_to(ROOT))


if __name__ == "__main__":
    main()
