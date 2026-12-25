# Integration priorities
1. Diagnose installed ReactOS guest and repeat equivalent installed LiberNT tests.
2. Select baseline by reproducible installed guest behavior, not number of exported names.
3. Build a minimal native launcher and verify PE execution inside selected NT guest.
4. Connect the verified guest protocol to a host virtualization backend; retain authentication and resource limits as release gates.
5. Launch WinRust in disposable guest, retain original shell fallback.
6. Validate graphics, storage, network, audio and update recovery independently.
7. Produce an integrated image only after gates 1–5. Keep x86 and x64 build paths distinct.
No public release until licensing and security review. Do not equate reference Windows tests with Lin-Win-best tests.
