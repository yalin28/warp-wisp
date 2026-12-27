"""Limit cargo-about's workspace feature union to the macOS WarpWisp dependency graph."""

import json
import subprocess
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


def dependency_packages(args, edges):
    tree = subprocess.check_output(
        ["cargo", "tree", *args, "--edges", edges, "--prefix", "none"],
        cwd=ROOT, text=True,
    )
    packages = set()
    for line in tree.splitlines():
        if line.strip():
            name, version, *_ = line.split()
            packages.add((name, version.removeprefix("v")))
    return packages


def include_missing_licenses(metadata_args, missing):
    # about.toml skips publish=false crates, including dependencies from other repositories.
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", *metadata_args],
        cwd=ROOT, text=True,
    )
    notices = {}
    for crate in json.loads(metadata)["packages"]:
        package = (crate["name"], crate["version"])
        source = crate["source"]
        if not source or package not in missing:
            continue
        if not source.startswith("git+"):
            raise SystemExit(f"Missing dependency license for {package}")
        directory = Path(crate["manifest_path"]).parent
        root = Path(subprocess.check_output(
            ["git", "rev-parse", "--show-toplevel"], cwd=directory, text=True,
        ).strip())
        for path in (root / "LICENSE", root / "LICENSE.md"):
            if path.is_file():
                notices.setdefault((source, path), []).append(package)
                break
        else:
            raise SystemExit(f"Missing upstream license file for {source}")
    for (source, path), packages in sorted(notices.items()):
        print()
        print(f"Upstream license file for {source}")
        for name, version in sorted(packages):
            print(f"  - {name} {version}")
        print("-" * 80)
        print(path.read_text())


def generate(features):
    args = [
        "--locked", "--manifest-path", "app/Cargo.toml",
        "--no-default-features", "--features", features.replace(",", " "),
    ]
    tree_args = args.copy()
    metadata_args = args.copy()
    for target in ("aarch64-apple-darwin", "x86_64-apple-darwin"):
        tree_args.extend(["--target", target])
        metadata_args.extend(["--filter-platform", target])
    packages = dependency_packages(tree_args, "normal,build")
    report = subprocess.check_output(
        ["cargo", "about", "generate", *tree_args, "-c", "about.toml", "--format", "json"],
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
    runtime = dependency_packages(tree_args, "normal,no-proc-macro")
    include_missing_licenses(metadata_args, runtime - included_packages)


if __name__ == "__main__":
    generate(sys.argv[1])
