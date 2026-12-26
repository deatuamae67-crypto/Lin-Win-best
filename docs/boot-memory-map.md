# UEFI memory map

The first GetMemoryMap call requests the required size. The loader reserves
EfiLoaderData with space for eight additional descriptors and repeats the
query if the map grows. Capacity arithmetic is checked. The final buffer
remains live across ExitBootServices. Only conventional descriptors contribute
to the monitor page count. See [the handoff](uefi-exit.md).
