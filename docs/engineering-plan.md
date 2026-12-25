# Parallel engineering plan

Primary architecture: x86-64 NT host candidate (compare ReactOS and LiberNT); Linux guest first, native ABI research separately. Do not combine incompatible licenses. A standalone Rust kernel is optional research, not a replacement for existing baselines.

Parallel tracks:
- NT: build and boot both candidates; measure API availability, driver support and security.
- Desktop: WinRust compatibility tests, minimal services, local accounts, no advertising. Preserve recovery shell.
- Linux: static ELF guest tests, dynamic ELF and IPC, then host/guest integration. Native syscall interception requires an actual kernel mechanism or instruction translation; VEH alone is insufficient.
- Security: source inventory, vulnerability reports, signed updates, isolation tests; fail closed when enforcement APIs are absent.
- Release: reproducible artifacts, serial logs, boot and idle RAM measurements. Targets (not achieved): boot <10s, idle <220MB, shell <45MB.

Execution router initially classifies headers only; it is not a loader, validator or sandbox. Never execute an untrusted file based solely on magic bytes.
