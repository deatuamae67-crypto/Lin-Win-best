"""Compatibility entry for the disposable, run-specific installed probe builder."""
if __package__:
    from .stage_vm_disk import main
else:
    from stage_vm_disk import main


if __name__ == "__main__":
    main()
