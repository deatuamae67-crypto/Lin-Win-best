# Neutral executive architecture
The current bootable-media pipeline remains ReactOS-based. The independent Rust executive library is a prototype, not a replacement kernel or a running ring-0 component.
## Contracts
- Per-domain opaque handles with generation checks, explicit rights, attenuation on duplication and retirement on generation exhaustion.
- Bounded FIFO IPC messages, validated length, cleared unused payload. No allocation or unsafe Rust in this library.
- Trusted executive owns object creation and tables. Do not expose insert to user-mode. Object lifetime, cross-domain transfer, synchronization, authenticated sender identity, blocking and scheduling remain to implement.
- Future HAL C ABI uses repr(C), fixed-width fields, explicit status codes and no unwinding. No direct user pointers in these primitives.
- NT and POSIX personalities translate to shared resources; path projection and ABI-specific signals stay outside the executive.
## Milestones
v0.1 boot and FFI; v0.2 memory protection and ring 3; v0.3 isolated drivers and VFS; v0.4 NT; v0.5 POSIX; v0.6 desktop; v0.7 expanded compatibility; v0.8 hardening; v0.9 hardware stabilization; v1.0 signed release.
Preserve x86 and x64; ARM64 is future work. No mandatory store, project-added telemetry or unnecessary resident services. ReactOS, LiberNT and WinRust are architectural references; no code from the latter two is incorporated here. Audit licenses before reuse.
