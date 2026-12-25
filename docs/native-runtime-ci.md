# Native runtime CI
The independent Windows x86/x64 smoke workflow builds the C launcher and Rust router, runs unit tests, checks restricted privileges and child exit propagation, and rejects missing executables. It avoids waiting for ReactOS ISO builds. Windows-host success is not evidence of ReactOS guest compatibility. Guest and physical hardware testing remain separate requirements.
