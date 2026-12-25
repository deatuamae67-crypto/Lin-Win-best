# Post-UEFI serial monitor
The executive retains its RAM filesystem and scheduler state in an interactive COM1 polling loop rather than halting immediately. Commands: ? help, m conventional page count, l boot log, s scheduler selection, q halt. No interrupt-driven input, process execution, or user mode. Intended for QEMU serial console; compilation and execution unverified.
