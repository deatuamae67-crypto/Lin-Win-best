# Engineering roadmap

Prioritize verified working functionality over claims of universal compatibility.

| Workstream | Acceptance milestone |
|---|---|
| Repository governance | Accurate README, component ownership, contribution and security policies, reproducible dependency pins and license inventory |
| Boot and installation | Image-bound BIOS and UEFI boot evidence, desktop arrival, installation, reboot and recovery |
| Kernel and drivers | Qualified storage, USB, input, graphics, audio, networking, ACPI and power management on documented physical machines |
| Windows runtime | Native x86/x64 execution, WOW64 where supported, API conformance and regression tests |
| Linux runtime | Actual ELF execution with documented syscall/runtime coverage and isolation |
| Mobile and Apple runtimes | Legally distributable components, explicit ABI coverage, verified application execution |
| Desktop | Responsive shell, settings, file manager, accessibility and localization |
| Security | Verified least privilege, filesystem/network boundaries, memory protection, signed updates and rollback |
| Performance | Reproducible benchmarks across low-, mid- and high-end hardware |
| Release engineering | SBOM, checksums, signed artifacts, CI gates, upgrade and recovery tests |

Each change should record its scope, test evidence, limitations and regressions. Do not equate compilation, file parsing, API presence or a boot banner with working application support. Do not publish production-ready claims until release evidence is verified.
