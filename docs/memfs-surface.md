# Memory filesystem and graphics surface
Bounded flat RAM filesystem implements neutral lookup/read/write and file creation. No deletion, persistence, directories or per-process permission enforcement. Surface supports clipped rectangle rendering into a caller-owned pixel buffer; not a window compositor. Both modules use safe Rust and are not yet wired to live kernel services.
