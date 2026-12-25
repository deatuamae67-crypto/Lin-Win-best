# Static ELF64 loading plan
Validates x86-64 ET_EXEC headers, bounded file ranges, user addresses, W^X, page overlap and executable entry point. Rejects dynamic/interpreter segments. Produces a plan only; no mapping, relocation, syscall or execution is performed.
