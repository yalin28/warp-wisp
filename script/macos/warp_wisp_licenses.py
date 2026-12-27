"""Limit cargo-about's workspace feature union to the macOS WarpWisp dependency graph."""

import json
import subprocess
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


def generate(features):
    args = [
        "--locked", "--manifest-path", "app/Cargo.toml",
        "--no-default-features", "--features", features.replace(",", " "),
        "--target", "aarch64-apple-darwin", "--target", "x86_64-apple-darwin",
    ]
    tree = subprocess.check_output(
        ["cargo", "tree", *args, "--edges", "normal,build", "--prefix", "none"],
        cwd=ROOT, text=True,
    )
    packages = set()
    for line in tree.splitlines():
        if line.strip():
            name, version, *_ = line.split()
            packages.add((name, version.removeprefix("v")))
    report = subprocess.check_output(
        ["cargo", "about", "generate", *args, "-c", "about.toml", "--format", "json"],
        cwd=ROOT, text=True,
    )
    included_packages = set()
    print("Third-Party Licenses for WarpWisp")
    print("=" * 80)
    for license_info in json.loads(report)["licenses"]:
        included = []
        for entry in license_info["used_by"]:
            crate = entry["crate"]
            package = (crate["name"], crate["version"])
            if package in packages:
                included.append(package)
        if included:
            included_packages.update(included)
            print()
            print(license_info["name"])
            for name, version in included:
                print(f"  - {name} {version}")
            print("-" * 80)
            print(license_info["text"])
    if not included_packages:
        raise SystemExit("No third-party licenses found for WarpWisp")


if __name__ == "__main__":
    generate(sys.argv[1])
