# PE and networking foundations
PE32+ x64 section planning validates image ranges, entry point, page overlap and W^X. Imports, relocations and mapping are not implemented. IPv4 parser validates lengths and header checksum and rejects fragments. No NIC, routing or TCP stack is implemented. Both are safe Rust modules, not integrated runtime services.
