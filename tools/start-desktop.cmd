@echo off
setlocal
cd /d "%~dp0" || exit /b 1
if not exist "desktop.qcow2" (
  echo Falta o disco desktop.qcow2. Extrai primeiro o ZIP completo.
  pause
  exit /b 1
)
set "MODE="
if not "%~2"=="" goto usage
if "%~1"=="" goto launch
if /I not "%~1"=="--snapshot" goto usage
echo Modo temporario. As alteracoes serao descartadas ao sair do QEMU.
set "MODE=-snapshot"
:launch
set "QEMU=%ProgramFiles%\qemu\qemu-system-x86_64.exe"
if not exist "%QEMU%" (
  echo Instala o QEMU para Windows em "%ProgramFiles%\qemu".
  echo Para outra pasta, consulta LEIA-ME.txt.
  pause
  exit /b 1
)
"%QEMU%" -machine pc -accel tcg -m 1024 -smp 1 -vga std %MODE% -nic none -monitor none -serial null -serial null -drive file=desktop.qcow2,format=qcow2,if=ide,index=0 -boot order=c
if errorlevel 1 (
  echo O QEMU nao conseguiu iniciar ou terminou com um erro.
  pause
  exit /b 1
)

exit /b 0

:usage
echo Uso: start-desktop.cmd [--snapshot]
exit /b 2
