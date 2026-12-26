# Lin-Win-best

Experimental general-purpose operating system project combining an NT-compatible foundation with Rust and C/C++ components. The goal is a lightweight Windows 10-like desktop with Windows and Linux application compatibility, extending to other ecosystems where technically and legally feasible.

**Development status: experimental foundation. Not a production OS.** Do not install on a primary computer or use to execute untrusted software.

## Current implementation

- ReactOS-based experimental x86 and x64 boot media pipeline.
- Native Windows API, hardware inventory, storage, network, graphics, audio and performance probes.
- Rust executable format classification and backend planning.
- Explicit trusted native PE execution through a C launcher with Job Object resource limits and a restricted token.
- Pinned upstream research dependencies, including Linux, Android and Apple compatibility projects.
- PE mitigation checks, VM diagnostics and release evidence tooling.

These components do not establish full application compatibility, hardware support, security isolation or successful desktop boot. Upstream dependencies are not necessarily integrated runtimes.

## Development targets

| Area | Target | Current status |
|---|---|---|
| Boot | BIOS/UEFI, installation and recovery | Experimental CI; end-to-end validation pending |
| Windows | Native Win32/NT, x86/x64 and WOW64 | Partial foundation; runtime validation pending |
| Linux | ELF applications and isolated Linux runtime | Routing plans; execution pending |
| Android | APK runtime | Research and package inspection |
| macOS/iOS | Supported Mach-O applications | Research and metadata inspection |
| Desktop | Lightweight Windows-like shell | Integration pending |
| Hardware | Legacy and modern Intel/AMD PCs | Inventory probes; driver qualification pending |
| Security | Least privilege, isolation, signed updates | Partial mechanisms; enforcement validation pending |
| Performance | Adaptive resource management | Baseline probes; benchmarking pending |

## Build and validation

See the [experimental LiveCD workflow](.github/workflows/linwin-livecd.yml) for the current build procedure. CI artifacts are experimental and may not boot. The workflow cancels superseded builds on the same concurrency group.

The original foundation was merged in [PR #2](https://github.com/deatuamae67-crypto/Lin-Win-best/pull/2). See [Actions](https://github.com/deatuamae67-crypto/Lin-Win-best/actions) for actual build results and [engineering roadmap](docs/engineering-roadmap.md) for acceptance criteria.

## Licensing

Upstream components retain their respective licenses. Inclusion of a reference or submodule does not grant rights to proprietary operating system components, frameworks or applications. Distribution requires a component-level license audit.

## Neutral executive development

See [architecture and milestones](docs/executive-architecture.md). The independent [Rust executive prototype](kernel/executive-rs/) implements bounded handle tables and message queues; it is not yet connected to the ReactOS boot path.

The [independent x64 EFI monitor](boot/uefi-rs/) boots under QEMU/OVMF and exercises the C++ HAL, memory map, RAM filesystem, scheduler selection and IPC. The [UEFI workflow](.github/workflows/executive-uefi.yml) checks live responses on three VM configurations.
