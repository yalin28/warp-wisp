"""Preview a WarpWisp version from the local installation or published Git tags."""

import os
import plistlib
import re
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path


INSTALL_PATH = Path("/Applications/WarpWisp.app")


def release_prefix(build):
    if not re.fullmatch(r"[0-9]{8}\.[0-9]{6}", build):
        raise ValueError(f"Unexpected WarpWisp build number: {build}")
    timestamp = datetime.strptime(build, "%Y%m%d.%H%M%S").replace(tzinfo=timezone.utc)
    return timestamp.astimezone().strftime("%y.%m%d")


def release_number(prefix, version):
    match = re.fullmatch(re.escape(prefix) + r"\.([1-9][0-9]*)", version)
    return int(match[1]) if match else 0


def version_for_tags(build, tags):
    prefix = release_prefix(build)
    numbers = (release_number(prefix, tag[1:]) for tag in tags if tag.startswith("v"))
    return f"{prefix}.{max(numbers, default=0) + 1}"


def version_for_build(build, installed_app):
    prefix = release_prefix(build)
    if not installed_app.exists():
        return f"{prefix}.1"

    # The installer's atomic swap and rollback also commit or restore the release number.
    info = plistlib.loads((installed_app / "Contents/Info.plist").read_bytes())
    if info.get("CFBundleIdentifier") != "io.github.yalin28.WarpWisp":
        raise SystemExit(f"Not a WarpWisp installation: {installed_app}")
    version = info["CFBundleShortVersionString"]
    number = release_number(prefix, version)
    if number and info["CFBundleVersion"] == build:
        return version
    return f"{prefix}.{number + 1}"


if __name__ == "__main__":
    build = sys.argv[1]
    if os.environ.get("GITHUB_ACTIONS") == "true":
        tags = subprocess.check_output(["git", "tag", "--list", "v*"], text=True)
        print(version_for_tags(build, tags.splitlines()))
    else:
        print(version_for_build(build, INSTALL_PATH))
