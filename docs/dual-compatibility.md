# Dual compatibility and security targets

Target a lightweight Windows 10-like desktop, not a redistribution of proprietary Windows. Use only legally redistributable upstream code.

- Evaluate NT host (LiberNT) with isolated Linux guest; compare against Linux host with Wine before committing to a production architecture.
- WSL and WSLg require host services and virtualization interfaces; importing them does not establish compatibility.
- Keep Linux GPL-2.0-only code separate from incompatible GPL-3.0 code. Audit individual licenses and dependencies before integration.
- Track upstream stable/security branches separately from development HEAD. Maintain an SBOM, CVE triage, signed updates, rollback, and regression tests. Never claim Windows security parity from importing source or applying Linux patches.
- Default to local accounts, minimal services, no advertising or optional telemetry, and explicit opt-in for additional packages.
- Test PE/Win32 and ELF applications, graphics, networking, isolation and updates independently. Do not promise driver compatibility.

Pending sources: Linux stable, Wine and Mesa from their canonical non-GitHub repositories. Verify exact revisions before pinning. All newly referenced upstreams require checkout and license/build validation.
