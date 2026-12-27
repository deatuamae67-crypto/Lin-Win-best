# Live IRQ0 context switching

Command `k` suspends the monitor and runs two kernel worker loops on the
guarded stacks. The loops increment their own R14 registers and never
yield. The timer runs at nominal 1000 Hz only during this diagnostic.
The first IRQ saves the monitor. Each of the next 10000 delivered IRQs
ends a worker slice. The single CPU then returns to the monitor and
restores the nominal 100 Hz rate. Ticks are counts, not wall time.

The dispatcher saves 15 integer registers, the hardware frame and FXSAVE64
state before Rust can use the SIMD registers. It checks the fixed stack
addresses, RIP range, task-specific register patterns, monotonic R14 and all
16 XMM registers on every worker interrupt. AVX and SMP are outside this
contract. Background applications do not yet run under this dispatcher.

One task sleeps on ticks 201 through 300. The test checks the actual
wake tick and the exact per-worker totals. It requires positive counter
progress on more than half of each worker's slices because back-to-back
interrupts may arrive before another instruction executes. After the test
the host must obtain a fresh selection of task 1 and the usual exception
report. Use a disposable VM. Loss of all IRQ delivery during the exercise
can leave a worker running until the external guest timeout.

Source `7a613e6` passed 106 Rust tests in each profile, 13 host checks and
the C ABI check. Two clean EFI builds produced SHA-256
`bb69cd8072a81d81f6f365b01436f0c0dfad8dd0e152d798c30a7e1529b96d89`.
All six OVMF boots passed. In the 512 MiB headless guest the workers got
4950 and 5050 slices, progressed on 4941 and 5043, and completed 1126104820
and 1143619903 increments. Task 2 woke at tick 301.
