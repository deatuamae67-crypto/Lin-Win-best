# Task selection and stack ownership

The bootstrap run queue supports explicit blocking, early wake and timed
sleep. Each tick checks deadlines before selecting the next ready task.
Intervals are in the range 1 through 2^63 - 1. An idle queue returns no
task. Waking or retiring a task clears any old timer for its slot.

The two reserved 32 KiB stacks follow the data probe in the supervisor
mapping. They have separate physical frames, NX protection and unmapped
guards. The data probe still uses the original frame index. The test walks
all 512 leaf entries including the holes between these regions.

The scheduling policy test selects two peers over 10,000 synthetic ticks.
One sleeps for ticks 201 through 300. Their expected selection counts are
4950 and 5050. This test checks queue behaviour only. Hardware register
switching needs separate interrupt evidence.

A combined test of `7dfe4fa` and clock source `7d3ee2c` passed 106 Rust
tests per profile and 12 host tests. Two identical clean builds produced
EFI SHA-256 `d9745e89dcb85a62581dc75249c370896fbe922c40f867116e7b3a9042378d40`.
All six guests exercised the timer, RAM filesystem, allocator and terminal
exceptions with the extended page layout.
