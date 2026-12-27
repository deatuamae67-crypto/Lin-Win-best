# Lin-Win-best

Experimental general-purpose operating system project combining an NT-compatible foundation with Rust and C/C++ components. The goal is a lightweight Windows 10-like desktop with Windows and Linux application compatibility, extending to other ecosystems where technically and legally feasible.

**Experimental virtual-machine build.** Keep personal disks, shared folders and network access disconnected. Use trusted software and disposable data.

## Current implementation

- ReactOS-based x86 and x64 LiveCDs with a searchable desktop, 15 shortcuts and a Portuguese/English launcher.
- A separate persistent x64 QEMU disk with a verified installation path, a Documents workflow and [backup, recovery and offline desktop updates](docs/desktop-recovery.md).
- Two fixed Linux document operations in an offline x64 guest, mediated by the Rust guest protocol.
- Native Windows API, hardware inventory, storage, network, graphics, audio and performance probes.
- Rust executable format classification and backend planning.
- Explicit trusted native PE execution through a C launcher with Job Object resource limits and a restricted token.
- Pinned upstream research dependencies, including Linux, Android and Apple compatibility projects.
- PE mitigation checks, VM diagnostics and release evidence tooling.

[Desktop setup and test records](docs/livecd-integration.md) cover the LiveCDs, the installed VM and ISO tags. [Offline document processing](docs/linux-documents.md) describes the separate Linux guest. Full application compatibility, physical hardware support and security isolation remain unverified.

## Development targets

| Area | Target | Current status |
|---|---|---|
| Boot | BIOS/UEFI, installation and recovery | BIOS x86/x64 and UEFI x64 Live boots in QEMU. BIOS x64 disk tested across a restart. |
| Windows | Native Win32/NT, x86/x64 and WOW64 | Native Win32 desktop and x64 installed behavior probe tested. WOW64 pending. |
| Linux | ELF applications and isolated Linux runtime | Static Linux x64 guest tools tested on selected documents. No integrated Linux desktop runtime. |
| Android | APK runtime | Research and package inspection |
| macOS/iOS | Supported Mach-O applications | Research and metadata inspection |
| Desktop | Lightweight Windows-like shell | Live and persistent launchers. Explorer, Notepad, Calculator and Paint tested on the x64 VM. |
| Hardware | Legacy and modern Intel/AMD PCs | Inventory probes; driver qualification pending |
| Security | Least privilege, isolation, signed updates | Partial mechanisms; enforcement validation pending |
| Performance | Adaptive resource management | Baseline probes; benchmarking pending |

## Build and validation

See the [experimental LiveCD workflow](.github/workflows/linwin-livecd.yml) for the current build procedure. The [tag workflow](.github/workflows/manage-version-tags.yml) binds a pair of Actions artifacts to their tested SHA-256 values before updating Git tags. A development tag conveys no physical-hardware certification.

The original foundation was merged in [PR #2](https://github.com/deatuamae67-crypto/Lin-Win-best/pull/2). See [Actions](https://github.com/deatuamae67-crypto/Lin-Win-best/actions) for actual build results and [engineering roadmap](docs/engineering-roadmap.md) for acceptance criteria.

## Licensing

Upstream components retain their respective licenses. Inclusion of a reference or submodule does not grant rights to proprietary operating system components, frameworks or applications. Distribution requires a component-level license audit.

## Neutral executive development

See [architecture and milestones](docs/executive-architecture.md). The independent [Rust executive prototype](kernel/executive-rs/) uses a private address space, guarded kernel stacks, timer-driven preemption and bounded messaging between fixed user-mode tasks. It runs separately from the ReactOS desktop.

The [x64 EFI monitor](boot/uefi-rs/) includes an interactive PS/2 console, a RAM filesystem and the C++ HAL. The [UEFI workflow](.github/workflows/executive-uefi.yml) builds `linwin-executive-x64.iso` and exports the ISO with its checksum after six VirtIO boots and three CD-only boots under QEMU/OVMF. This experimental monitor has no desktop or general application loader. The LiveCD tags above cover the separate NT-compatible images.
