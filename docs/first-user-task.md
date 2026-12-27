# First x64 user-mode diagnostic

Command `z` runs a self-contained position-independent diagnostic in CPL3.
The EFI linker isolates its code in one dedicated, padded 4 KiB page.
The kernel checks the page alignment and that the entire page is inside
the read-only executable section. No external program is loaded.

Each invocation reserves four private page-table frames and a stack page.
The new PML4 keeps supervisor mappings but rejects a pre-existing user
subtree. Only one code page (user RX) and one stack page (user RW/NX) are
accessible to the task. Interrupts switch to a separate kernel stack through
the TSS. This stack is shared in time with the bounded preemption exercise.
Neither exercise runs concurrently with the other.

The diagnostic enters through IRETQ after clearing general and legacy SIMD
state. It uses INT 0x80 with a private ABI. RAX 1 copies 1 through 64 bytes
from the user stack at RCX, with length RDX. The supervisor validates the
whole interval before reading through its pinned identity mapping. RAX 2
exits with the value in RCX. This is not a Linux or Windows syscall ABI.

## Evidence required from the guest

1. A user program writes `Ring3`, gets three rejected writes (null,
   crossing the upper bound and arithmetic overflow), then exits with 7.
2. A second instance reads the absent guard. Require a user read fault
   with vector 14, code 4 and the exact missing address.
3. Another instance reads the supervisor-only probe. Require vector 14
   with code 5 and the exact protected address.
4. A new task has to complete the original write and exit again. The kernel
   must have restored CR3, scrubbed and released each private allocation,
   and recovered the original free-frame count.

Source `54f3f81` passed 109 Rust tests per profile, 14 host tests, C ABI
compilation and six QEMU/OVMF boots. The test received seven complete
sequences, including another after 10000 worker slices. The 512 MiB headless
guest reported 117762 free frames before and after each sequence.
Two clean EFI builds produced SHA-256
`1fd57623ce3c0daa9e41e089dadae6288cf6876382d07e8497b62ad961d7fa83`.

This checks fixed, trusted diagnostic instructions on a single virtual CPU.
There is no general user scheduling, process timeout, production sandbox,
dynamic loader, AVX state support or hardware qualification.
