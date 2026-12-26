#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Build the ENG52 FULL recovery installer or inspect the original ZIP64 offline."""
import argparse
import hashlib
import os
from pathlib import Path
import platform
import re
import struct
import subprocess
import tempfile
import zipfile

HERE = Path(__file__).resolve().parent
OUTPUT = HERE.parents[1] / "out/eng52-full/update-binary"
ENTRY = "META-INF/com/google/android/update-binary"
BINARY = "b38d457b74685a79cfe5f539e4c5140642f91f084e43801891d93a65b405128a"
ARCHIVE = "e5dff4ebb50229dcde5b860dfbbeba1a5a4ae0d0cb4e19074d1259faebb9b056"
LAYOUT = "1ad04c9400636dc09d18f841204b2a473ef93e3bacec0ea721d92422854181d3"


def digest(stream):
    h = hashlib.sha256()
    while block := stream.read(4 * 1024 * 1024):
        h.update(block)
    return h.hexdigest()


def layout():
    data = (HERE / "parts.h").read_bytes().replace(b"\r\n", b"\n")
    if hashlib.sha256(data).hexdigest() != LAYOUT:
        raise ValueError("parts.h does not match the published ENG52 FULL layout")
    rows = []
    for line in data.decode("ascii").splitlines():
        item = re.fullmatch(r'\{"(\w+)",(\d+)ULL,(\d+)ULL,"([a-f0-9]{64})"\},', line)
        if item is None:
            raise ValueError("Malformed partition entry")
        target, offset, length, sha = item.groups()
        rows.append((target, int(offset), int(length), sha))
    return rows


def build(ndk):
    layout()
    host = {"Windows": "windows", "Darwin": "darwin", "Linux": "linux"}.get(platform.system())
    if not host:
        raise ValueError("Unsupported NDK host")
    name = "clang.exe" if host == "windows" else "clang"
    clang = ndk / "toolchains/llvm/prebuilt" / (host + "-x86_64") / "bin" / name
    if not clang.is_file():
        raise ValueError("Supply the Android NDK r29 root")
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=OUTPUT.parent) as temp:
        program = Path(temp) / "update-binary"
        subprocess.run([
            str(clang), "--target=aarch64-linux-android30", "-static", "-O3", "-s",
            "-Wall", "-Werror", "-ffunction-sections", "-Wl,--gc-sections",
            "-Wl,-z,max-page-size=16384", str(HERE / "install.c"), "-o", str(program)
        ], check=True)
        data = program.read_bytes()
        if data[:6] != b"\x7fELF\x02\x01" or struct.unpack_from("<H", data, 18)[0] != 183:
            raise ValueError("Expected a little-endian AArch64 ELF")
        offset = struct.unpack_from("<Q", data, 32)[0]
        size, count = struct.unpack_from("<HH", data, 54)
        if not count or size < 56 or any(
            struct.unpack_from("<I", data, offset + i * size)[0] in (2, 3) for i in range(count)
        ):
            raise ValueError("Expected a static installer")
        value = hashlib.sha256(data).hexdigest()
        program.replace(OUTPUT)
    print(value, OUTPUT)
    if value != BINARY:
        print("This build differs from the reference installer. Check the source and toolchain.")


def verify(package):
    """Check the whole file as well as the exact byte ranges the native reader uses."""
    rows = layout()
    with package.open("rb") as f:
        if digest(f) != ARCHIVE:
            raise ValueError("Expected the original ENG52 FULL ZIP, unchanged")
        with zipfile.ZipFile(f) as z:
            if len(set(z.namelist())) != len(z.infolist()):
                raise ValueError("Duplicate ZIP members")
            if hashlib.sha256(z.read(ENTRY)).hexdigest() != BINARY:
                raise ValueError("Unexpected update-binary")
            for target, offset, length, sha in rows:
                info = z.getinfo("images/" + target.removesuffix("_a") + ".img")
                f.seek(info.header_offset)
                header = f.read(30)
                actual = f.tell() + sum(struct.unpack_from("<HH", header, 26))
                if (header[:4] != b"PK\x03\x04" or actual != offset or info.flag_bits
                        or info.compress_type != zipfile.ZIP_STORED
                        or info.file_size != length or info.compress_size != length):
                    raise ValueError(f"Unexpected image layout for {target}")
                with z.open(info) as stream:
                    if digest(stream) != sha:
                        raise ValueError(f"Image mismatch for {target}")
                print("OK", target)
    print("ENG52 FULL verified offline. No device access.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    compile_cmd = commands.add_parser("build", help="build only the installer ELF")
    compile_cmd.add_argument("--ndk", type=Path, default=os.getenv("ANDROID_NDK_HOME")
                             or os.getenv("ANDROID_NDK_ROOT"))
    commands.add_parser("verify", help="read an existing full ZIP").add_argument("zip", type=Path)
    args = parser.parse_args()
    try:
        if args.action == "verify":
            verify(args.zip)
        elif args.ndk:
            build(args.ndk.resolve())
        else:
            parser.error("set ANDROID_NDK_HOME or pass --ndk PATH")
    except (OSError, ValueError, zipfile.BadZipFile, subprocess.CalledProcessError) as exc:
        parser.error(str(exc))


if __name__ == "__main__":
    main()
