"""Preview the next local Warp Lite release without reserving a number."""

import plistlib
import re
import sys
from datetime import datetime, timezone
from pathlib import Path


INSTALL_PATH = Path("/Applications/Warp Lite.app")


def release_prefix(build):
    if not re.fullmatch(r"[0-9]{8}\.[0-9]{6}", build):
        raise ValueError(f"Unexpected Warp Lite build number: {build}")
    timestamp = datetime.strptime(build, "%Y%m%d.%H%M%S").replace(tzinfo=timezone.utc)
    return timestamp.astimezone().strftime("%y.%m%d")


def release_number(prefix, version):
    match = re.fullmatch(re.escape(prefix) + r"\.([1-9][0-9]*)", version)
    return int(match[1]) if match else 0


def version_for_build(build, installed_app):
    prefix = release_prefix(build)
    if not installed_app.exists():
        return f"{prefix}.1"

    # The installer's atomic swap and rollback also commit or restore the release number.
    info = plistlib.loads((installed_app / "Contents/Info.plist").read_bytes())
    if info.get("CFBundleIdentifier") != "dev.warp.WarpLite":
        raise SystemExit(f"Not a Warp Lite installation: {installed_app}")
    version = info["CFBundleShortVersionString"]
    number = release_number(prefix, version)
    if number and info["CFBundleVersion"] == build:
        return version
    return f"{prefix}.{number + 1}"


if __name__ == "__main__":
    print(version_for_build(sys.argv[1], INSTALL_PATH))
