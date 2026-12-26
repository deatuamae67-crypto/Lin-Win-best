# Recover or update the installed x64 desktop

Use only a trusted, standalone Lin-Win desktop disk with a **2 GiB** virtual size. Shut down the guest and close QEMU first. The tool does not support physical disks, backing chains, external data, encrypted images or internal snapshots. Keep your backup private. It contains the entire user profile.

## Temporary sessions

The launchers in this revision retain changes by default. To discard all writes when QEMU exits, run `sh start-desktop.sh --snapshot` on Linux or `start-desktop.cmd --snapshot` on Windows. The launchers still disable networking. Use these only when the VM is off. Copy both updated launchers next to the disk if using an older bundle.

## Backup and recovery

Run from the repository root with Python 3.11 or newer and qemu-img. Choose a filesystem with hard links and a fresh destination directory. The tool creates each destination itself.

```sh
python3 tools/desktop_recovery.py backup vm/desktop.qcow2 backup-01
python3 tools/desktop_recovery.py verify backup-01
python3 tools/desktop_recovery.py restore backup-01 recovered
sh recovered/start-desktop.sh --snapshot
```

The backup contains a byte copy and a recovery record with its SHA-256. Keep a separate copy of the expected hash. The record detects unintended changes but cannot authenticate an untrusted source. Recovery checks the backup and copies the disk into a new folder with both launchers from this checkout. Only a backup record is accepted for restore. The recovered disk can change independently. Once checked, remove the `--snapshot` option for persistent use.

## Update applications without reinstalling

```sh
python3 tools/desktop_recovery.py upgrade vm/desktop.qcow2 updated
sh updated/start-desktop.sh --snapshot
```

Use a reviewed checkout, x64 MinGW GCC, mtools and pefile on Linux. Allow space for a 2 GiB raw scratch disk, the new compressed image and extracted DLLs. The tool checks the installed boot menu and all three startup entries. It builds the managed desktop programs from the current checkout, verifies architecture, NX, dynamic base and imports against the guest DLLs, then writes only the managed application names under `extras/linwin` in the scratch copy. It checks every executable byte, rechecks the startup files, compares the resulting qcow2 with the updated raw disk and rehashes the original. The final disk and a report appear in a new directory. Changes to managed applications in the old guest do not carry over. The kernel, drivers and package database are outside the scope of this update.

Keep the original disk until the new one has booted and your documents have been checked. To roll back, shut down the updated VM and launch the original. Files created only in the new session will stay on that separate disk.

## Measured scope

On Linux with QEMU 10, a 74,312,704-byte desktop image survived backup, verification and recovery byte for byte. QMP reported one backing layer in temporary mode and zero in persistent mode. A separate update of a test disk preserved a marker in Documents, read back 17 native executables and left the input SHA-256 unchanged. These checks cover image integrity. They do not prove that every upgraded system boots. The Windows host script needs a Windows host test.
