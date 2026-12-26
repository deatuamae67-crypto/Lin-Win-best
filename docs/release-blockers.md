# ISO tags and release limits

The [tag workflow](../.github/workflows/manage-version-tags.yml) calls the [LiveCD workflow](../.github/workflows/linwin-livecd.yml). The channel advances only after the two architecture jobs, checks and three graphical VM runs succeed. The publishing job downloads only this run's artifacts and checks the images again with [iso_tags.py](../tools/iso_tags.py).

The tag job checks both SHA-256 values against the architecture manifests, the BIOS x86 and x64 reports and the OVMF x64 report. It requires the locale wizard, Live CD choice, launcher and Files evidence in order. It uploads both ISO files, SHA256SUMS and the results in a single 30-day Actions artifact before creating any tag. The version annotations contain the hashes and the artifact URL. Git tags outlive expiring build artifacts.

| Channel | Moving tag | Immutable tag |
|---|---|---|
| nightly | `nightly` | `nightly-YYYY-MM-DD-<12-character SHA>` in UTC |
| release | `release` | The explicit version, initially `v0.0.2-alpha.1` |
| both | Both aliases | Both immutable records |

The release alias may refer to an experimental alpha. Read the version before using it. Existing snapshots are never replaced with other image bytes. A single atomic Git push updates the requested refs. A lease checks each moving tag against its last observed value and a Git ancestry check blocks rewinding or switching unrelated histories. The pre-existing `v0.0.1` source tag stays intact.

Only the default branch can publish. A main push affecting the LiveCD, desktop or publication inputs now calls the build once, through the tag workflow. A successful build requests both channels when RELEASE_VERSION names a new prerelease. It requests nightly only when the prerelease already exists or the version is stable. This keeps immutable tags intact and avoids relying on the integration branch's workflow permissions. The scheduled build requests nightly at 03:17 UTC. Manual runs on main can select either or both channels. A non-prerelease version also needs reviewed `release-evidence/x86.json` and `release-evidence/x64.json` passing [release_gate.py](../tools/release_gate.py) for those exact hashes. These structural checks cannot prove the authenticity of submitted evidence.

## Remaining work

- Physical hardware coverage, performance, storage and network I/O, isolation, signed updates and rollback remain open for stable releases.
- [Desktop measurements](livecd-integration.md) supersede earlier serial-only conclusions for the specific images listed there. The old failed installed diagnostic remains historical evidence.
- This workflow creates Git tags and time-limited Actions artifacts. It does not upload binaries to a permanent public GitHub Release. Component licensing, redistribution and corresponding-source review are outstanding.
