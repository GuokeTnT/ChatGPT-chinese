#!/usr/bin/env python3
"""Read-only, independent verification of bundled patch recipes against an install.

Usage:
    python tools/verify_recipe.py --package "C:\\path\\to\\OpenAI.Codex_...\\app"

Uses only the Python standard library. Never writes to the package or creates a copy.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import mmap
import pathlib
import struct
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CLIENT = "codex"


def read_manifest() -> dict:
    return json.loads((ROOT / "patches" / CLIENT / "manifest.json").read_text(encoding="utf-8"))


def read_index(path: pathlib.Path):
    handle = path.open("rb")
    first = handle.read(8)
    if len(first) != 8:
        raise ValueError("ASAR is too short")
    magic, header_size = struct.unpack("<II", first)
    if magic != 4 or header_size < 8:
        raise ValueError("Unsupported ASAR size pickle")
    header_pickle = handle.read(header_size)
    payload_size, string_size = struct.unpack("<II", header_pickle[:8])
    if payload_size + 4 != header_size or 8 + string_size > header_size:
        raise ValueError("Unsupported ASAR header pickle")
    header_bytes = header_pickle[8 : 8 + string_size]
    tree = json.loads(header_bytes)
    return handle, tree, header_bytes, 8 + header_size


def entry(tree: dict, archive_path: str) -> dict:
    node = tree
    for part in archive_path.split("/"):
        node = node["files"][part]
    return node


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--package", required=True, help="Codex app directory containing resources/webview.asar")
    args = parser.parse_args()
    app = pathlib.Path(args.package)
    manifest = read_manifest()
    package_json = None
    handle, tree, header_bytes, data_start = read_index(app / "resources" / "app.asar")
    node = entry(tree, "package.json")
    handle.seek(data_start + int(node["offset"]))
    package_json = json.loads(handle.read(int(node["size"])))
    handle.close()
    print(f"APPLICATION BUILD  {package_json['version']} ({package_json['name']})")

    archive = app / "resources" / "webview.asar"
    handle, tree, header_bytes, data_start = read_index(archive)
    header_hash = sha(header_bytes)
    print(f"ARCHIVE HEADER     {header_hash}")
    for recipe in manifest["recipes"]:
        if recipe["build"] != package_json["version"]:
            continue
        checks = []
        checks.append(("archive header", header_hash == recipe["archive_header_sha256"]))
        exe = (app / recipe["executable"]).read_bytes()
        marker = recipe["executable_marker"].encode("ascii")
        pos = exe.find(marker)
        marker_hash = exe[pos + len(marker) : pos + len(marker) + 64].decode("ascii") if pos >= 0 else ""
        checks.append(("EXE integrity marker", marker_hash == header_hash))
        for file_patch in recipe["files"]:
            node = entry(tree, file_patch["path"])
            abs_offset = data_start + int(node["offset"])
            handle.seek(abs_offset)
            content = handle.read(int(node["size"]))
            original_ok = sha(content) == file_patch["original_sha256"]
            integrity_ok = node["integrity"]["hash"] == sha(content)
            checks.append((f"{file_patch['path']} original hash", original_ok))
            checks.append((f"{file_patch['path']} archive integrity", integrity_ok))
            patched = content
            for replacement in file_patch["replacements"]:
                find = replacement["find"].encode("utf-8")
                with_bytes = replacement["replace_with"].encode("utf-8")
                count = patched.count(find)
                checks.append((f"pattern count ({replacement['description']})", count == replacement["expected_count"]))
                checks.append((f"same byte length ({replacement['description']})", len(find) == len(with_bytes)))
                patched = patched.replace(find, with_bytes)
            checks.append(("patched script hash", sha(patched) == file_patch["patched_sha256"]))
            checks.append(("archive size unchanged by patch", len(patched) == int(node["size"])))
        print(f"RECIPE             {recipe['id']}")
        failed = 0
        for name, ok in checks:
            print(f"  {'PASS' if ok else 'FAIL'}  {name}")
            failed += 0 if ok else 1
        handle.close()
        if failed:
            print(f"RESULT: {failed} check(s) failed. This is not the expected build or the files were changed.")
            return 1
        print("RESULT: all checks passed. The recipe is byte-compatible with this installation.")
        return 0
    handle.close()
    print("RESULT: no bundled recipe matches this application build.")
    return 2


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, json.JSONDecodeError) as error:
        print(f"Verification error: {type(error).__name__}: {error}", file=sys.stderr)
        sys.exit(3)
