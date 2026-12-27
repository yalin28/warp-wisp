# WarpWisp macOS releases

[WarpWisp macOS Preflight](warp-wisp-preflight.yml) checks dependencies, licenses and the arm64
build with `cargo check` on non-draft pull requests from this repository's `dev` branch to
`release`. A manual run on `dev` or a push changing Cargo manifests, the lockfile, Cargo config or
the Rust toolchain runs the full build and can save Rust caches. Preflight cannot create tags or
releases. Download the verified installer from `WarpWisp-preflight-*` within seven days.

[WarpWisp macOS Release](warp-wisp-release.yml) rebuilds the merged commit after such a pull
request merges. Both workflows call the same [read-only macOS build](warp-wisp-build.yml).
By default, one standard Intel Mac cross-compiles the arm64 app while another generates its
settings schema and Cargo license notices. The build Mac regenerates both if the auxiliary
artifact is unavailable. Set `intel_runner=false` on a manual run to build natively on ARM.
A full rerun uses the other runner pool. The run summary reports exact cache matches and
`WarpWisp-timings-*` contains the Cargo timing report.

Only the publish job can write to the repository. It checks the draft's run ID, tag and commit
before uploading and verifies all four asset digests before publishing. Rerun failed jobs in
the same workflow run to resume a partial upload while the verified artifact is available.
See the [release instructions](../../docs/warp-wisp/development.md#发布-macos-版本).

## Upstream Warp release configurations

This README file documents the format of the `release_configurations.json` file located in this directory.  The file defines Warp's various release channels, and provides values for the various variables that are necessary to run the `create_new_releases.yml` GitHub workflow.

At some point, we may want to replace this document with a JSON schema file (which could be used to validate the correctness of the configuration as part of PR presubmit).

## Fields

* **channel**: The channel's unique identifier
* **type**: The release cadence.  At present, the valid values are "nightly" or "weekly".
* **is_prerelease**: If true, the GitHub release for this channel will be marked as prerelease.
* **is_autopush**: If true, this channel uses the "latest" keyword in `channel_versions.json` to automatically deploy new release candidates.  Non-autopush channels require a manual change in order to deploy them.
* **release_base_name**: The base name of GitHub releases created for this channel.
* **release_body_text**: The body text for GitHub releases created for this channel.
* **sentry_project**: Which Sentry project should receive crash and error reports for this channel.
* **sentry_environment**: The Sentry environment that corresponds to this channel.
* **changelog_slack_channel**: The Slack channel where new changelogs will be posted whenever a new release candidates is cut.
* **gcs_cache_control_value**: The value of the cache-control response header for release DMGs.
  - **IMPORTANT!!**: the value of the cache-control header _must_ be all lowercase; uppercase values will not be respected by Cloud CDN.
