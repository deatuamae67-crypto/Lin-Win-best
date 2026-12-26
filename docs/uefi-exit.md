# Firmware exit

All console, configuration and GOP discovery precedes the final map read.
The loader passes the current key directly to ExitBootServices, refreshing
the map after an invalid key. It allows four exit attempts within a total
budget of twelve map queries. On terminal failure it emits a serial error
and halts. On success it enters the [Executive monitor](../boot/uefi-rs/).
The loader uses the firmware memory services described in
[UEFI 2.11 §7](https://uefi.org/specs/UEFI/2.11/07_Services_Boot_Services.html).
