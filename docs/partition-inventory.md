# Read-only partition inventory
The native monitor command d now parses the four primary MBR entries after ATA sector zero is read. It validates signature, boot flags, nonempty ranges, arithmetic and overlap. Protective GPT entries are identified by type EE only; GPT, extended partitions and filesystem mounting are not implemented. No writes. Build and execution unverified.
