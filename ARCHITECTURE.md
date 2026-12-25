# Architecture (provisional)

Target: x86-64 NT-based operating system with Windows and Linux application compatibility.

## Decisions
- Evaluate LiberNT as the NT baseline; retain its source layout and history. ReactOS is a selective upstream source, not a second kernel.
- Evaluate WinRust for user-space shell components only.
- Start Linux compatibility with an isolated virtual machine once virtualization support exists; investigate a native ELF/ABI translation subsystem separately. Never claim Linux driver compatibility from application compatibility.
- Start with QEMU and serial logging; UEFI and physical hardware are separate validation targets.

## Import gate
Record exact upstream URLs, commit hashes, build instructions, per-component licenses and provenance. Do not combine GPL-2.0-only and GPL-3.0 code without a compatible licensing basis. Preserve notices. Reject leaked proprietary code. No upstream import until reviewed.

## Acceptance
A reproducible build and a boot test with a positive guest-generated marker are required before claiming a bootable release. Timeout or emulator launch alone is not success.
