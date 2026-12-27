# Bootstrap heap and task teardown

The independent x64 Executive uses a 16 KiB, page-aligned arena in its own
loaded image. That storage remains outside the physical frame pool. The heap
holds up to 64 concurrent blocks. This is a fixed early heap, with no global
Rust allocator, grow-on-demand or multi-CPU locking.

## Ownership

The caller supplies the task ID. Zero is reserved. The heap issues opaque,
non-recycled keys, validates the owner on access and release, and exposes
only the requested byte slice. The single scheduler retires an ID after
clearing its remaining blocks. Another task's blocks stay in place.
The allocator clears storage before reuse, including on scoped I/O errors.
These are kernel-internal checks. There are no user processes yet.

Allocation scans gaps in address order and honors power-of-two alignment.
Free and task exit compact only the block metadata. Adjacent gaps therefore
merge without copying live buffers. Statistics show unallocated bytes and
the largest contiguous gap, before alignment or metadata constraints.

## Guest checks

On boot two temporary scheduler entries fill four 4096-byte blocks in
alternating order. The guest checks exhaustion and a wrong-owner release,
retires the first entry and rejects a 4097-byte request despite 8192 bytes
free. The surviving buffer must be intact. Retiring the second entry must
allow a single zeroed 16384-byte allocation. Neither temporary task runs.

The monitor's `l` command reads the real RAM filesystem log into a scoped
256-byte buffer. Type `h` afterwards to check the live block count, free
bytes and largest gap. The automated test requires zero blocks and both
byte counts equal to 16384. See [the EFI build procedure](../boot/uefi-rs/README.md).

## Measured results

* Source `adfd352` on top of `0e72c34` passed 91 Rust tests per profile,
  8 host checks and three QEMU/OVMF boots. Both clean EFI builds produced
  SHA-256 `f27989ef29bbecf419d7337219e262d851c428b35a404c14a7adec64a12150ee`.
* The combined test tree of `adfd352` and `7dee72f` passed 98 Rust tests
  per profile, 11 host checks and all six boots including the W^X probes.
  Both clean EFI builds produced SHA-256
  `2720374b8e5b0f64e3798046a9e329c8a5e3d4cbcc1b24505d0184db62514cf7`.
* All nine guests reported 8192 free bytes with a 4096-byte maximum gap,
  then one 16384-byte gap after teardown. No boot log buffer remained live.
