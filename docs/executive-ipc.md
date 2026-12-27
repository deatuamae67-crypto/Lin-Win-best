# User-mode message transfer

The independent Executive monitor's `n` command starts two built-in user
programs in succession. They have separate stacks and private page tables.
A kernel queue lives across their lifetimes. The sender exits before the
receiver starts. There is no concurrent user scheduling here.

Each binding duplicates a kernel-owned handle into a write-only endpoint
for PID 8 and a read-only endpoint for PID 9. The original authority is
closed. The endpoints have no transfer right. A generation and slot select
the handle inside the assigned channel. The kernel checks the active PID
as well as the handle. Application input cannot choose the sender field.

The private INT 0x80 interface gives each program its token in R9. The
program presents that token in R8 with its stack address in RCX and length
or capacity in RDX. Operation 3 copies up to 64 bytes into the FIFO.
Operation 4 copies the front message to a validated user stack interval.
On successful receive the upper 32 bits of RAX hold the sender and the
lower 32 bits hold the byte count. Invalid calls return -1, a full queue
returns -2, and an empty queue returns -3.

## Checks

The sender cannot receive. It sends PING, edits the same buffer, sends
PONG, verifies queue exhaustion and exits. Closing its endpoint preserves
the queued copies. The receiver cannot send. An invalid receive crossing
the stack boundary must leave the message in the queue. Both messages must
then arrive intact, in order, and with the correct sender. The receiver
checks empty-queue handling and writes the combined bytes back to the
monitor. Closing the channel drains residual data and retires all handles.

The guest checks 16 cycles per command, stale endpoints across rebinds and
the free-page count after every pair. The headless boot repeats the test
after the preemption run. Host tests cover a further 1024 bind/teardown
cycles including unread data.

At `05e915f`, 114 Rust tests passed per profile, 15 host tests passed,
the C ABI check compiled and six OVMF boots completed. Seven IPC reports
confirmed all 112 pairs with no net loss of physical frames. Two clean
EFI builds produced SHA-256
`5e553618a8450d4215db92c912f4a218e63f8077f0dfb83ed3f788dd8e1be550`.
These tests cover the built-in programs and one bounded channel only.
