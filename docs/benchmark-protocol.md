# Benchmark protocol

Compare ReactOS, LiberNT, Linux guest and eventual integrated builds using identical QEMU machine, firmware, CPU count, memory, disk and acceleration. Record host, image hash, revision, configuration and tool versions.

Boot: measure elapsed monotonic time from VM launch to guest-generated readiness marker. Kernel serial output is not desktop readiness. Report five cold runs, median and range.
Memory: measure guest memory at a defined idle interval using guest counters; report host VM RSS separately. Do not equate configured RAM with actual use.
Desktop: measure shell process private working set and total related processes after login.
Compatibility: record executable hashes, architecture, expected behavior, exit status and logs.
Security: test denied access using harmless disposable fixtures, never real user data. Report unsupported enforcement as failure, not success.
Targets are aspirational: <10 s boot, <220 MB idle, <45 MB shell.
