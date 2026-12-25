# PE security gate
LiveCD payload executables must declare dynamic base and NX compatibility; C probes explicitly use /GS. CFG and high entropy are reported only. Header flags do not prove actual relocation availability, kernel enforcement, stack protection coverage or exploit resistance. Legacy CPU/NT compatibility must be tested separately. The gate does not cover upstream kernel or drivers.
