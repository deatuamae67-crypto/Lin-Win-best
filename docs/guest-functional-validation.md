# Guest functional validation
Run extras/linwin/run-tests.cmd in the guest and capture its complete output as UTF-8. Validate with python -m tools.guest_suite_result transcript.txt. The checker rejects missing, duplicate and failed tests. It checks transcript structure, not provenance or image binding. Guest invocation is still manual; the kernel smoke job is not a guest functional pass.
