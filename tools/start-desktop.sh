#!/bin/sh
# Extract the private desktop bundle first. This opens only its local disk.
set -eu
cd -P -- "$(dirname -- "$0")"
if [ ! -f desktop.qcow2 ]; then
    echo "Falta o disco desktop.qcow2. Extrai primeiro o ZIP completo." >&2
    exit 1
fi
case "$#:${1-}" in
    0:) ;;
    1:--snapshot)
        echo "Modo temporário. As alterações serão descartadas ao sair do QEMU."
        set -- -snapshot
        ;;
    *) echo "Uso: sh start-desktop.sh [--snapshot]" >&2; exit 2 ;;
esac
exec qemu-system-x86_64 -machine pc -accel tcg -m 1024 -smp 1 -vga std \
    "$@" -nic none -monitor none -serial null -serial null \
    -drive file=desktop.qcow2,format=qcow2,if=ide,index=0 -boot order=c
