#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Replace three files in a known Xiaomi 12X vendor ramdisk. Offline, unsigned output only."""
import argparse
import gzip
import hashlib
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parents[1]
BASES = {
    "eng17": "1bae31cbaa4043cc0eedc7733b3676d2070bbb98891eb6ab40597ca8e9c9d956",
    "eng52": "9fc1ba4fedbd14b6e210b697836e8e32eb841f25c87b71b19ed9ccff3804c276",
}
MODES = {
    "system/bin/recovery": 0o100755,
    "system/bin/psyche-km-compat": 0o100755,
    "skyward/device.toml": 0o100644,
}
PAGE = 4096
PARTITION = 96 * 1024 * 1024


def aligned(n, alignment=4):
    return (n + alignment - 1) // alignment * alignment


def records(raw):
    """Read the known newc layout without ever extracting paths to the host."""
    pos = 0
    while pos < len(raw):
        if raw[pos:pos+6] != b"070701":
            raise ValueError("Unexpected CPIO format")
        header = raw[pos:pos+110]
        size = int(header[54:62], 16)
        name_size = int(header[94:102], 16)
        end = pos + 110 + name_size
        if not name_size or raw[end-1:end] != b"\0":
            raise ValueError("Bad CPIO name")
        name = raw[pos+110:end-1].decode()
        start = aligned(end)
        if start + size > len(raw):
            raise ValueError("Short CPIO record")
        yield name, header, raw[start:start+size]
        pos = aligned(start + size)
        if name == "TRAILER!!!":
            if any(raw[pos:]):
                raise ValueError("Multiple archives are not supported")
            return
    raise ValueError("Missing CPIO trailer")


def replace_files(raw, overlay):
    result = bytearray()
    seen = set()
    for name, header, data in records(raw):
        if name in MODES:
            if name in seen or int(header[14:22], 16) != MODES[name]:
                raise ValueError(f"Unexpected entry for {name}")
            seen.add(name)
            data = (overlay / name).read_bytes()
            if not data or (name.startswith("system/") and data[:4] != b"\x7fELF"):
                raise ValueError(f"Invalid overlay file {name}")
            header = header[:54] + f"{len(data):08x}".encode() + header[62:]
        result.extend(header + name.encode() + b"\0")
        result.extend(bytes(-len(result) % 4))
        result.extend(data)
        result.extend(bytes(-len(result) % 4))
    if seen != set(MODES):
        raise ValueError("Base lacks a required file")
    result.extend(bytes(-len(result) % 512))
    return bytes(result)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path, help="locally supplied vendor_boot.img")
    parser.add_argument("--profile", choices=BASES, default="eng17",
                        help="exact base image to accept (default: eng17)")
    args = parser.parse_args()
    if args.base.stat().st_size != PARTITION:
        parser.error("expected a 96 MiB vendor_boot partition")
    raw = args.base.read_bytes()
    if hashlib.sha256(raw).hexdigest() != BASES[args.profile]:
        parser.error("unknown base image, refusing to repack")
    if raw[:8] != b"VNDRBOOT" or struct.unpack_from("<II", raw, 8) != (3, PAGE):
        parser.error("expected vendor boot v3")
    size = struct.unpack_from("<I", raw, 24)[0]
    dtb_offset = PAGE + aligned(size, PAGE)
    dtb_size = struct.unpack_from("<I", raw, 2100)[0]
    dtb = raw[dtb_offset:dtb_offset+dtb_size]
    overlay = ROOT / "out/ramdisk"
    if not all((overlay / name).is_file() for name in MODES):
        parser.error("run tools/build.py first")
    archive = gzip.decompress(raw[PAGE:PAGE+size])
    packed = gzip.compress(replace_files(archive, overlay), compresslevel=6, mtime=0)
    result = bytearray(raw[:PAGE])
    struct.pack_into("<I", result, 24, len(packed))
    result.extend(packed)
    result.extend(bytes(-len(result) % PAGE))
    result.extend(dtb)
    result.extend(bytes(-len(result) % PAGE))
    if len(result) >= PARTITION - 65536:
        parser.error("insufficient space for AVB metadata")
    directory = ROOT / "out"
    if args.profile == "eng52":
        directory = directory / "eng52"
    directory.mkdir(parents=True, exist_ok=True)
    target = directory / "vendor_boot.unsigned.img"
    if target.exists():
        parser.error(f"move the previous output before rerunning: {target}")
    with target.open("xb") as stream:
        stream.write(result)
    print(hashlib.sha256(result).hexdigest(), target.relative_to(ROOT))
    print("Unsigned intermediate only. Do not flash. The ROM build must regenerate AVB metadata.")


if __name__ == "__main__":
    main()
