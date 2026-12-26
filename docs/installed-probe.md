# Installed amd64 regression test

The [installed probe workflow](../.github/workflows/reactos-installed-probe.yml) uses a dedicated regression installer. These discs erase the test VM's blank drive automatically. Never boot them on a PC with personal storage. Use the diskless LiveCDs for an interactive desktop trial.

## From staged code to a result

1. Build one reference PE for both scenarios. The workflow records its digest and checks the PE mitigation flags.
2. Stage each scenario in a fresh disposable copy of the pinned ReactOS checkout. `prepare_reactos_probe.py` now delegates to `stage_vm_disk.py`. The latter adds the probe to the CAB via the bootcd arm of the pinned CMake macro, injects a run-specific command and selects unattended setup.
3. Build bootcdregtest. Read the resulting ISO, require unambiguous directory and file mappings, validate the exact GuiRunOnce section, then compare the entire embedded program and command with the expected bytes.
4. Start an empty 2 GiB IDE drive under TCG without networking. Verify the copied program on the stopped guest volume before the second boot. The second launch attaches only that disk.
5. The regular job requires EXIT 0. The deliberate failure requires EXIT 73. Both require the correct START record, the same run ID on FAT and one complete UART transcript. The negative control can never produce a desktop. The matrix runs both scenarios with one and two vCPUs.
6. Read `install.json` for the phase, elapsed time, validation state and failure diagnosis. The QMP log and final screen assist diagnosis. Neither qualifies a run without the guest records. The workflow retains reports and diagnostic outputs for seven days and excludes the writable disk from the result artifact.

## Independent packaging check

The separate regtest verifier and the repository reader were exercised against three existing amd64 media samples. The reference PE SHA-256 was `c7e0fa551706068199b6a1a8b50b7a5af318c126f76a182994e6596564c53b16`. Expect different hashes for new builds and fresh run IDs.

| SHA-256 of ISO file | CAB entries | Result |
| --- | ---: | --- |
| `9f1d42c16cc894a2c83f11fa63df6a6c64bee1dfcebaaad848a91666c39ff967` | 1036 | Rejected. Executable missing from the INF and CAB |
| `d3f6bfd6bb6d9e1ded4c5dd2d5fb8c94d13743e1a347bbe2ea272a244acdd1ab` | 1037 | Reference matches. Installed single-CPU FAT and UART records showed 0 |
| `8bcc286857731d25a9604270d99f4fd7e6d0b512e9e528e42d9ff547799c9cc6` | 1037 | Reference matches. Installed dual-CPU negative control showed 73 |

The latter images were reconstructed test media. Validating their contents and records does not establish a successful fresh Windows CI source build. See the [desktop procedure](livecd-integration.md) for reproduction and the limits of the installed probe.
