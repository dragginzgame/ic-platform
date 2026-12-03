# Releases

[Published packages](../README.md#choose-a-published-crate) ·
[Group changelogs](../CHANGELOG.md) ·
[Earlier release and registry evidence](https://github.com/dragginzgame/ic-platform/blob/2765be25c8063ceda761e210fadeb9e6fcc97bfe/docs/releases.md#release-history)

## Current release procedure

1. Select the affected group in [the release catalog](../ci/cargo-release-groups.json).
   Give Types, Protocol, Platform, and the coordinated Runtime group their own
   versions and changelog entries. For documentation or tooling changes whose
   package contents and public dependency requirements are unaffected, run the
   focused checks and deliver the source to GitHub.
2. Prepare the selected release versions and changelogs together with the
   corresponding manifests and locks. From the exact clean release commit,
   run `make qualify-release` once. Use the `RELEASE_RECEIPT` path it prints.
   The receipt binds both fresh lockfile audits and the complete qualification
   catalog to the source, compiler, and host.
3. Deliver the qualified commit and its annotated group tag to GitHub. Use
   `make publish RELEASE_GROUP=… PACKAGE=… RELEASE_RECEIPT=…` once per package.
   In a Runtime release, publish the guard and macros before Runtime. The
   optional `make publish-check` performs a separate dry run.
4. Independently compare the registry index checksum and downloaded archive
   against the admitted package and tagged source. If upload status is uncertain,
   reconcile the retained attempt with the registry before retrying.

See [qualification and publication details](development.md#qualification-and-publication-flow--platform-26)
for prerequisites, evidence, and recovery. Hosted CI reports its results separately.
