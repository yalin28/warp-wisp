"""Launch Services registration for local Warp Lite builds."""

import subprocess


LSREGISTER = (
    "/System/Library/Frameworks/CoreServices.framework/Frameworks/"
    "LaunchServices.framework/Support/lsregister"
)


def unregister(app):
    result = subprocess.run([LSREGISTER, "-u", app], capture_output=True, text=True)
    # A bundle that Spotlight never indexed is already absent (kLSApplicationNotFoundErr).
    if result.returncode and "-10814" not in result.stdout + result.stderr:
        raise RuntimeError(f"Could not unregister {app}: {result.stdout}{result.stderr}")
