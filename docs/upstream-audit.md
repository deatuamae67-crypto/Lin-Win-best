# Preliminary upstream audit

Based on README files at the pinned commits in upstream/sources.lock.json. Not a complete source or license audit.

| Project | Build prerequisites / target | Declared license |
|---|---|---|
| ReactOS | RosBE or MSVC 2019+, configure, Ninja bootcd | GPL-2.0 |
| LiberNT | Git, CMake, Ninja, host C/C++ compiler, RosBE; configure.sh -a amd64 --clang; Ninja liberntiso | GPL-3.0 |
| WinRust | Windows 10/11 native Rust shell; inspect Cargo manifests and build workflow before building | MIT OR Apache-2.0 |

LiberNT configure may fetch external feeds and submodules; audit and pin those before claiming reproducibility. Do not run remote bootstrap scripts blindly. ReactOS GPL-2.0-only files cannot automatically be merged into GPL-3.0 code. Inspect individual headers and notices. WinRust installer modifies Windows services and shell settings; do not run on the host. Test components in disposable guests.

Next: materialize sources, verify checkout, inventory dependencies and licenses, then build each independently. No builds have been verified yet.
