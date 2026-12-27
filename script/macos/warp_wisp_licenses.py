"""Generate notices for the macOS WarpWisp dependency graph."""

import hashlib
import json
import subprocess
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"

# cargo-about selects a crate license, but vendored libraries and data have their own terms.
COMPONENT_NOTICES = {
    "arborium-tree-sitter": ("src/unicode/LICENSE",),
    "bstr": ("src/unicode/data/LICENSE-UNICODE",),
    "bzip2-sys": ("bzip2-1.0.8/LICENSE",),
    "is-terminal": ("LICENSE-MIT-atty",),
    "libgit2-sys": ("libgit2/COPYING", "libgit2/deps/pcre/LICENCE"),
    "libz-sys": ("src/zlib/LICENSE",),
    "lzma-sys": ("xz-5.2/COPYING",),
    "onig_sys": ("oniguruma/COPYING",),
    "regex-syntax": ("src/unicode_tables/LICENSE-UNICODE",),
    "rust-stemmers": ("LICENSE", "algorithms/LICENSE"),
}

# cargo-about can fall back to the manifest even with --fail if a
# clarification no longer matches. Check the actual texts selected for these crates.
CLARIFIED_FILES = {
    "adler32": ("LICENSE",),
    "libm": ("LICENSE.txt",),
    "lzma-sys": ("LICENSE-MIT",),
    "sha1_smol": ("LICENSE",),
    "unicode-ident": ("LICENSE-UNICODE",),
    "zstd-sys": (
        "LICENSE", "LICENSE.BSD-2-Clause", "LICENSE.BSD-3-Clause",
        "zstd/LICENSE", "zstd/lib/dictBuilder/divsufsort.c",
    ),
}

CORRECTIONS_REV = "eae08c8c51d9bc9741fcb17eef2c21f696aebbeb"
CORRECTIONS_LICENSE_SHA256 = "df50fdee3fcfa11e9d56dbc6ba717e220afddc4965cc3576139d9c3104bd1f99"


def package_key(crate):
    # Cargo tree abbreviates the commit after '#'. The URL retains the pinned rev.
    return crate["name"], crate["version"], (crate["source"] or "").partition("#")[0]


def dependency_packages(args, edges):
    tree = subprocess.check_output(
        ["cargo", "tree", *args, "--edges", edges, "--prefix", "none"],
        cwd=ROOT, text=True,
    )
    packages = set()
    for line in tree.splitlines():
        if not line.strip():
            continue
        label = line.removesuffix(" (*)").replace(" (proc-macro)", "", 1)
        name, version, *origin = label.split(maxsplit=2)
        if not origin:
            source = CRATES_IO
        elif origin[0].startswith("(/"):
            continue
        elif origin[0].startswith("(https://"):
            source = "git+" + origin[0][1:-1].partition("#")[0]
        else:
            raise SystemExit(f"Unknown dependency source in {line}")
        packages.add((name, version.removeprefix("v"), source))
    return packages


def print_notice(title, packages, text, authors=None):
    if not text.strip():
        raise SystemExit(f"Empty license text for {packages}")
    print()
    print(title)
    for name, version, source in sorted(packages):
        origin = " (Git)" if source.startswith("git+") else ""
        print(f"  - {name} {version}{origin}")
        if authors and (names := authors.get((name, version, source))):
            print(f"    Cargo authors — {', '.join(names)}")
    print("-" * 80)
    print(text)


def notice_text(license_info):
    text = license_info["text"]
    if license_info["source_path"] is None:
        # Keep upstream files verbatim. Only generated SPDX templates have empty fields.
        text = text.replace("Copyright (c) <year> <copyright holders>\n\n", "")
        text = text.removeprefix("Copyright (C) YEAR by AUTHOR EMAIL\n\n")
    return text


def reachability_license():
    directory = ROOT / "crates/warpui/src/platform/mac/objc"
    notices = set()
    for filename in ("reachability.h", "reachability.m"):
        text = (directory / filename).read_text()
        header, end, _ = text.partition("*/")
        if not header.startswith("/*") or not end or "Tony Million" not in header:
            raise SystemExit(f"Review the license in {filename}")
        notices.add(header[2:].strip())
    if len(notices) != 1:
        raise SystemExit("Reachability license headers differ")
    return notices.pop()


def check_clarification(name, directory, texts):
    for filename in CLARIFIED_FILES.get(name, ()):
        expected = (directory / filename).read_text().strip()
        if filename.endswith("divsufsort.c"):
            expected = expected.partition("*/")[0] + "*/"
        if expected not in texts:
            raise SystemExit(f"Missing verified license for {name}/{filename}. Review about.toml.")


def git_license(crate, directory):
    root = Path(subprocess.check_output(
        ["git", "rev-parse", "--show-toplevel"], cwd=directory, text=True,
    ).strip())
    for path in (root / "LICENSE", root / "LICENSE.md"):
        if path.is_file():
            break
    else:
        raise SystemExit(f"Missing upstream license file for {crate['source']}")

    if crate["name"] == "command-corrections":
        # Upstream PR 78 changed LICENSE.md and README.md but left the old Cargo field.
        if (
            not crate["source"].endswith(f"#{CORRECTIONS_REV}")
            or hashlib.sha256(path.read_bytes()).hexdigest() != CORRECTIONS_LICENSE_SHA256
        ):
            raise SystemExit("Review command-corrections licensing for the new revision")
    return path


def source_url(crate):
    source = crate["source"]
    if source.startswith("git+https://github.com/"):
        url, revision = source[4:].split("#")
        return f"{url.split('?')[0].removesuffix('.git')}/tree/{revision}"
    if source == CRATES_IO:
        return f"https://crates.io/api/v1/crates/{crate['name']}/{crate['version']}/download"
    raise SystemExit(f"No source download URL for {source}")


def include_runtime_notices(metadata, runtime, licensed):
    crates = {package_key(c): c for c in metadata["packages"]}
    if missing := runtime - crates.keys():
        raise SystemExit(f"Missing Cargo metadata for {sorted(missing)}")
    notices = {}
    sources = []
    for package in sorted(runtime):
        crate = crates[package]
        name, version, source = package
        directory = Path(crate["manifest_path"]).parent
        sources.append(f"{name} {version}  {source_url(crate)}")
        # about.toml ignores publish=false crates even when supplied by other repositories.
        if package not in licensed:
            if not source.startswith("git+") or crate["publish"] != []:
                raise SystemExit(f"Missing dependency license for {package}")
            path = git_license(crate, directory)
            notices.setdefault(path, []).append(package)
        else:
            check_clarification(name, directory, licensed[package])
        for filename in COMPONENT_NOTICES.get(name, ()):
            path = directory / filename
            if path.read_text().strip() not in licensed.get(package, ()):
                notices.setdefault(path, []).append(package)
        for filename in ("NOTICE", "NOTICE.txt", "NOTICE.md", "COPYRIGHT", "AUTHORS"):
            path = directory / filename
            if path.is_file():
                notices.setdefault(path, []).append(package)

    for path, packages in notices.items():
        if packages[0][0] == "command-corrections" and path.name == "LICENSE.md":
            print(f"\ncommand-corrections at {CORRECTIONS_REV}")
            print("Upstream switched to MIT in https://github.com/warpdotdev/command-corrections/pull/78")
            print("README.md and LICENSE.md specify MIT. Cargo.toml still declares AGPL-3.0-only.")
        directory = Path(crates[packages[0]]["manifest_path"]).parent
        label = path.relative_to(directory) if path.is_relative_to(directory) else path.name
        print_notice(f"Upstream notice ({label})", packages, path.read_text())
    print_notice("Reachability (BSD-2-Clause)", [], reachability_license())
    print()
    print((ROOT / "app/channels/oss/THIRD_PARTY_NOTICES.txt").read_text())
    print("\nExternal runtime dependency sources (versions pinned in Cargo.lock)")
    print("\n".join(sources))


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
    runtime = dependency_packages(tree_args, "normal,no-proc-macro")
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", *metadata_args],
        cwd=ROOT, text=True,
    )
    report = subprocess.check_output(
        ["cargo", "about", "generate", "--fail", *tree_args, "-c", "about.toml", "--format", "json"],
        cwd=ROOT, text=True,
    )
    print("Third-Party Licenses for WarpWisp")
    print("=" * 80)
    print("WarpWisp is an unofficial fork of https://github.com/warpdotdev/warp")
    print("Warp and the Warp logo are trademarks of Denver Technologies, Inc.")
    print("No affiliation or endorsement. See FORK_NOTICE.md for modifications and credits.")
    print("The client uses AGPL-3.0-only (LICENSE-AGPL) and WarpUI uses MIT (LICENSE-MIT). No warranty.")
    if (ROOT / ".git").exists():
        revision, date = subprocess.check_output(
            ["git", "log", "-1", "--format=%H %cs"], cwd=ROOT, text=True,
        ).split()
        print(f"Source and build scripts ({date})  https://github.com/yalin28/warp-wisp/tree/{revision}")
    else:
        print("Source and build scripts  https://github.com/yalin28/warp-wisp")
    licensed = {}
    for license_info in json.loads(report)["licenses"]:
        included = []
        authors = {}
        for entry in license_info["used_by"]:
            crate = entry["crate"]
            package = package_key(crate)
            if package in packages:
                included.append(package)
                licensed.setdefault(package, set()).add(license_info["text"].strip())
                if license_info["source_path"] is None and license_info["id"] == "MIT":
                    authors[package] = [a.split("<")[0].strip() for a in crate["authors"]]
        if included:
            print_notice(license_info["name"], included, notice_text(license_info), authors)
    if not licensed:
        raise SystemExit("No third-party licenses found for WarpWisp")
    include_runtime_notices(json.loads(metadata), runtime, licensed)


if __name__ == "__main__":
    generate(sys.argv[1])
