# Independent x64 EFI monitor

This target boots the Rust Executive and freestanding C++ HAL directly from
a FAT image or a UEFI optical disc. ReactOS media are built and tested separately. Each test boot
requires the interactive replies below followed by one deliberate processor fault.

## Reproduce the test on Linux

Install Python 3.11+, Rust 1.85.1, Clang with a Windows x64 backend, QEMU,
OVMF, dosfstools, mtools and xorriso. See the [CI recipe](../../.github/workflows/executive-uefi.yml)
for the host packages and clean-build comparison. Run from the repository root.

```sh
rustup toolchain install 1.85.1 --profile minimal --target x86_64-unknown-uefi
cargo +1.85.1 test --manifest-path kernel/executive-rs/Cargo.toml
cargo +1.85.1 test --manifest-path kernel/executive-rs/Cargo.toml --release
cc -std=c11 -c tests/boot_abi.c -o /tmp/boot_abi.o
cargo +1.85.1 build --manifest-path boot/uefi-rs/Cargo.toml --target x86_64-unknown-uefi --release
python3 tools/uefi_smoke.py boot/uefi-rs/target/x86_64-unknown-uefi/release/linwin-uefi.efi results-efi --iso
```

Set `LINWIN_CLANGXX` for a versioned compiler. Use `--code` and `--vars` to
choose a matching pair of 4 MiB OVMF files. Use a new output directory for
each invocation. No physical disk is required. Each guest has its own NVRAM
copy and an ephemeral disk overlay. Networking is disabled.

| Key | Expected COM1 reply |
| --- | --- |
| `?` | Monitor commands |
| `m` | Free pages after permanent paging allocations |
| `l` | `Lin-Win executive online` read from the RAM filesystem |
| `s` | Thread 1 selected |
| `a` | XSDT address from a checksum-validated ACPI 2 RSDP |
| `r` | Active CR3 and stack pointer sampled in the new continuation |
| `b` | Allocate a frame and report its physical address and remaining free count |
| `f` | Release the most recently held frame and report the restored count |
| `v` | GOP resolution and stride, or zeros with no display controller |
| `t` | Read the exact write target and both addresses of the test data frame |
| `w` | Attempt to write the same byte to read-only monitor code and halt |
| `x` / `y` | Attempt instruction fetch through the high / identity data alias and halt |
| `g` | Read the lower supervisor stack guard, report vector 14 and halt |
| `u` | Execute UD2, report vector 6 and halt |
| `h` | Read live heap block count and gap statistics |
| `n` | Run [two-process messaging](../../docs/executive-ipc.md) and check handle cleanup |
| `z` | Run the [user-mode diagnostic](../../docs/first-user-task.md), including two contained faults |
| `k` | Run the [10,000-interrupt context test](../../docs/irq-preemption.md) |
| `i` | Sample the transmit-ready bit on COM1 and report the IRQ clock |
| `j` | Wait up to three ticks for COM1 input without consuming it |
| `o` / `c` | Read PS/2 counters or clear the display |

The interactive monitor also accepts `p` for PCI inventory, `d` for a
legacy ATA read and `q` to halt. The default virtio disk is not an ATA disk.

## Boot the optical image

The [Executive workflow](../../.github/workflows/executive-uefi.yml) provides
a `linwin-executive-iso-x64-*` artifact with `linwin-executive-x64.iso` and
its SHA-256 file. Extract both files into a new directory. A local build
with `--iso` also puts both in the output directory. Without this option,
the six VirtIO tests need no optical mastering tool.

For an interactive QEMU session on Linux, open that directory and run the
following commands. The guest has a dedicated copy of the variable store,
a read-only CD drive, VGA, a PS/2 keyboard and COM1.

```sh
(
  set -eu
  sha256sum --check linwin-executive-x64.iso.sha256
  vars=$(mktemp)
  trap 'rm -f -- "$vars"' EXIT
  cp /usr/share/OVMF/OVMF_VARS_4M.fd "$vars"
  qemu-system-x86_64 -machine q35 -accel tcg -m 256 -smp 1 -nodefaults \
    -no-reboot -nic none -monitor none -serial stdio -device VGA \
    -drive if=pflash,unit=0,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
    -drive "if=pflash,unit=1,format=raw,file=$vars" \
    -drive if=none,id=lwcd,media=cdrom,format=raw,readonly=on,file=linwin-executive-x64.iso \
    -device ide-cd,drive=lwcd,bootindex=1 -boot strict=on
)
```

Type `MEM` and press Enter in the guest window. To try the graphical-only
configuration, replace `-serial stdio` with `-serial none` and leave VGA enabled.
The header should show `PS/2 ONLY`.

The runner independently
checks the El Torito record, UEFI catalog checksum, load extent and all
embedded FAT bytes. It compares the EFI payload inside the 8 MiB FAT image
with the input binary. All three optical runs attach only the CD and use separate
firmware variable stores. The two COM1 runs exercise user mode and IPC and
require the expected terminal exception. The graphical run without a UART
requires a visible reply, a cleared screen and a fresh matching reply. The ISO digest is checked again after the boots and
after export. The diagnostic artifact includes `ovmf/report.json`,
`ovmf/cd-video/console.ppm`, both CD serial transcripts and the three
keyboard-only screen captures in `ovmf/cd-keyboard/`.

The image targets x64 UEFI virtual machines. It has no BIOS boot entry,
installer, persistence, signed Secure Boot chain or NT desktop.
Public desktop tags remain tied to the separate pair of LiveCD images.

## Using the keyboard and screen

On a graphical VM, type a command and press Enter. Backspace removes the
last character. The command line holds 32 ASCII characters. `HELP` lists the
keyboard commands. `CLEAR` clears the display. The on-screen history scrolls
when the text area fills.

| Keyboard command | Effect |
| --- | --- |
| `MEM`, `HEAP`, `LOG` | Read the free page count, heap statistics or RAM boot log |
| `TASKS`, `TIME` | Select a runnable thread or sample the timer |
| `VIDEO`, `PCI`, `KEYS` | Inspect the display, PCI functions or PS/2 event counts |
| `USER`, `IPC` | Exercise the fixed user task or message transfer |

Deliberate kernel faults and halt remain serial-only. COM1 works without
a display. The framebuffer writer supports validated RGB and BGR modes from
640×400 through 4096×2160. It uses a fixed cell array and direct writes
after firmware exit. The keyboard uses bounded polling on the first i8042
port, translated set 1, a US QWERTY subset and a 32-event FIFO. Unsupported
extended sequences are skipped. There is no native USB HID driver yet.

The two graphical guard-page tests inject key presses and releases through
QEMU's private control socket. They type M twice while held, Backspace, E, M
and Enter before sending any COM1 request. The runner reads the resulting
page count, requires five presses, five releases, one repeat and zero dropped
events, then decodes the text pixels in `console.ppm`. The number must also
match an independent serial query. Look for the screenshots under
`ovmf/boot-1/` and `ovmf/boot-3/` in the Executive workflow artifact.

## Physical memory after firmware exit

The loader requests one bit per eligible 4 KiB frame in LoaderData. It rereads
the memory map after changing pool allocations and uses the final key for exit.
The Executive rejects overlapping usable descriptors and invalid arithmetic.
It starts with conventional memory only. Loader and firmware allocations,
including active code, stack and page table storage, stay reserved. The low
MiB, live stack window, CR3 root, map, bitmap, ACPI pointers and framebuffer
also have explicit exclusions. Holes do not enlarge the bitmap.

The current bounds are 4096 firmware descriptors, 256 managed ranges including
splits, a 64 MiB bitmap and 16 concurrent holds in the interactive monitor.
An unusable map halts boot. The single-core allocator tracks ownership after
exit. The monitor's interactive holds only track ownership. The paging setup
uses separate physical frames from this same pool.

## Stack and paging transition

The initial x64 monitor requires NX and four-level paging, with PCID and
LA57 off and an unused PML4 slot 256. It reserves 45 physical frames plus the pages for the rebuilt low
identity map after firmware exit. Four provide a new root, PDPT, directory and leaf table.
Sixteen hold a 64 KiB supervisor-only writable stack with NX and one absent
page at each end. Two groups of four frames back the 16 KiB emergency stacks
with absent guard pages between and around them. One frame backs the data
alias probe. Sixteen more frames provide two separate 32 KiB supervisor NX
task stacks, each bounded by absent pages. The continuation checks its CR3,
stack pointer, guard
entries and both boundary mappings before starting the monitor.

## Supervisor write and execute protection

The monitor reads the EFI loaded-image protocol before exiting firmware
services. Its pinned PE32+ build has one page-aligned executable section.
Malformed, overlapping, writable code sections and ambiguous entry points
stop the handoff. This parser is specific to the monitor's own image.

The new root imports no upper-half firmware mappings. A bounded walk copies
the lower identity map into private tables, rejecting other aliases and
any missing executable page. It splits 1 GiB and 2 MiB leaves around the
code, preserves effective restrictions and leaf cache attributes, then makes
code read-only and all other leaves NX. The CPU flushes global translations,
loads CR3 and sets CR0.WP. A maximum of 4096 low-map tables is supported.
The monitor fails closed on unsupported layouts. This covers the bootstrap
CPU after the handoff. It does not isolate DMA, other CPUs or future processes.

## Terminal exception diagnostics

After switching stacks, the bootstrap CPU permanently reserves one more
frame for the GDT, a 64-bit TSS, CPU exception gates, timer gates and the user call gate. The processor
switches to IST1 on entry and to a separate IST2 for a double fault. Stubs
preserve integer registers and normalize the hardware error code. Fatal
traps report vector, error, bootstrap task, RIP, CR2, saved RSP, frame
address and flags on COM1. Only a page fault gives CR2 diagnostic meaning.
The monitor normally runs on the bootstrap task. It does not resume a faulting
instruction or save a resumable SIMD context. IRQ0 uses a separate handler.

Each boot checks writes and reads through opposite addresses of the same
data frame before reporting the targets. The guest and host check each
terminal trap against the expected vector, error and saved context.
Unexpected faults, including execution of the fallback UD2 in a data
page, are rejected. The guest deliberately halts. Double faults were
not injected.

## Clock and device deadlines

On legacy PC hardware the bootstrap CPU remaps the two 8259 controllers
and enables only IRQ0. The PIT requests a nominal 100 Hz. The interrupt
handler checks the master in-service bit before incrementing a 64-bit
counter and acknowledging the interrupt. The monitor verifies three
delivered ticks before reporting that the clock is active.

The serial tests require a ready transmitter, then an idle receiver with
no input from the host. A timeout requires at least three new ticks.
Poll exhaustion or a stopped clock cannot pass as a timeout. The counter
uses modular deadlines shorter than half its range. Firmware without an
operational legacy timer gets a warning and polled serial interaction.
The automated boot check rejects that fallback.

## Evidence and limits

### CD boot without COM1

At `63231af` the guest read an unmapped UART line status as pending input.
The framebuffer did not change after typing MEM with `-serial none`. At
`fd4527a` the HAL ignores all-ones status. The 256 MiB PS/2-only guest
returned 53165 pages, cleared the output, then returned 53165 on a second
request. The runner decoded the digits from the screen each time. This test
does not depend on serial output. It does not qualify every physical UART.

The C ABI compiled, 118 Rust tests passed per profile, 19 host tests passed
and all nine QEMU/OVMF sessions succeeded. The two clean EFI files matched.
The tested ISO had SHA-256
`c1a133fd652b301d917eeee7df105e2dc3e318b05ba78f3afb61193ed88fbe63`
with the same tools as the baseline below.

### Optical boot baseline

Source `5534445` passed the 118 Rust tests per profile, 17 Python tests,
the C ABI check, two equal EFI builds and all eight QEMU 10.0.13 boots.
The graphical CD guest reported 53147 free pages at 1280×800. The headless
CD guest reported 118720. Both returned all pages after 16 IPC cycles.
Separate builds with the same EFI, mtools 4.0.48, dosfstools 4.2 and
xorriso 1.5.6 produced ISO SHA-256
`cd6dcac1a3631ca58178194029a2f22230984c13fd9fef8ff6a8e6efca562990`.
Use the included checksum for the actual download. Other toolchains may
produce different bytes.

### Keyboard and console

At `abff7f7`, both clean builds produced EFI SHA-256
`a94242e52875af05a612d16fd9144809002ecd0dba7b1e9ea3904fbcb3db0107`.
The C ABI compiled, 118 Rust tests passed per profile and all 16 host tests
passed. QEMU 10.0.13 with OVMF completed the six boot profiles. The 256 and
1024 MiB keyboard tests returned 52173 and 248775 free pages respectively.
Both screen captures passed the pixel comparison. These counts depend on
firmware and image layout.

### Earlier timer baseline

Source `5e3c743` passed 96 Rust tests per profile, 11 host tests, the C
ABI check and six QEMU/OVMF boots. Both clean EFI builds produced SHA-256
`5bb6ae4929c765d7e1696e91edd393b5ee4d1ad82e8d3a3ab4f0d035b6fa8ab2`.
A combined test with the heap at `8909f21` passed 102 Rust tests per profile,
12 host tests and all six boots. Across both sets COM1 was ready at tick 3,
and silent input timed out at tick 6. The saved exception flags showed IF
set before every deliberate fault. No elapsed wall-time accuracy is claimed.

### Earlier write and execute protection baseline

Two clean builds of `eec16c9` produced the same EFI SHA-256
`82689f29e90c234ff23ad21f24e77eb7169657285de3c49d543aeaca42fab0a2`.
All 92 Rust tests passed per profile, 10 host tests passed, and the C ABI
check compiled. All six QEMU/OVMF guests completed their dialogues.

| RAM / display | Last command | Vector | Error | Observed address (CR2) |
| --- | --- | ---: | ---: | ---: |
| 256 MiB VGA | `g` | 14 | 0 | 18446603336221196288 |
| 512 MiB headless | `u` | 6 | synthetic 0 | N/A |
| 1024 MiB VGA | `g` | 14 | 0 | 18446603336221196288 |
| 256 MiB headless | `w` | 14 | 3 | 242979382 |
| 512 MiB VGA | `x` | 14 | 17 | 18446603336221310976 |
| 512 MiB VGA | `y` | 14 | 17 | 1163264 |

The last three instruction pointers matched their reported targets. The
test reads the actual addresses each boot to accommodate relocation.

### Earlier exception baseline

Two builds of `0277811` produced the same EFI SHA-256
`f7df798aa1c8809f6b57d4a00140e4812f59991d9cfee7888f65a88e5f1a7152`.
All 88 Executive tests passed in both profiles and nine host checks passed.
QEMU 10.0.13 delivered vectors 14, 6 and 14 in the 256, 512 and 1024 MiB
boots respectively. All three used IST1 frame address 18446603336221286224.
The two guard reads reported CR2 = 18446603336221196288.

### Earlier nine-command baseline

Two clean builds of `8d4e44a` produced EFI SHA-256
`c59c0575bb10f5444fe39f0a57ace28dac5b19c2acdaf8578c17c06f89f493bd`.
All 87 Executive tests passed in both profiles. The 256, 512 and 1024 MiB
OVMF configurations completed all nine commands. On the 1024 MiB run
the private root was at 1048576 and the entry stack pointer was
18446603336221265808. Allocating a frame at 1130496 changed the free
count from 249856 to 249855 and releasing it restored 249856.

### Earlier eight-command baseline

With source `e4979a8`, two clean Rust 1.85.1 builds with Clang 19 produced EFI
SHA-256 `48bf4a6dd96cbe57d01735bbe0251024334ae4436fa17ebdb7d5c7b05ebdd001`.
All 85 Executive tests passed in both profiles. The QEMU 10.0.13 Q35 guests
completed eight live exchanges each. The same 4 KiB frame at 1048576 was
allocated and returned within each machine.

| RAM | Display | Initially free | After b | After f |
| --- | --- | ---: | ---: | ---: |
| 256 MiB | VGA | 53275 | 53274 | 53275 |
| 512 MiB | None | 118849 | 118848 | 118849 |
| 1024 MiB | VGA | 249877 | 249876 | 249877 |

### Earlier six-command baseline

On 2026-12-26 the same EFI application built twice with Rust 1.85.1 and
Clang 19.1.7 had SHA-256
`2f366a50110eca6e595f24af38468f8afb9fc0f35b9eb57c23befc163943f09b`.
QEMU 10.0.13, Q35, TCG, one vCPU and Debian OVMF completed all six exchanges
with 256 MiB and VGA, 512 MiB without VGA, and 1024 MiB with VGA. The
corresponding page counts were 53281, 118857 and 249889. Values can change
with firmware. The runner records image, EFI, firmware and transcript hashes
in `report.json`. FAT timestamps may change between builds.

The monitor keeps a restricted identity mapping. Timer-based kernel task
switching is exercised by `k`. The `z` command runs a fixed diagnostic
in user mode. There is no general application loader, persistent filesystem
or desktop on this target.
The test covers the independent VM target only. No physical PC is qualified.
