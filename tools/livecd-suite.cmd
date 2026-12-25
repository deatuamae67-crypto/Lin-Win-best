@echo off
setlocal
set FAIL=0
for %%P in (behavior storage network graphics audio device system_info opengl d3d memory performance desktop hardware_inventory volume_inventory) do call :probe %%P
echo LINWIN_SUITE_FAILURES=%FAIL%
exit /b %FAIL%
:probe
echo TEST=%1
"%~dp0%1.exe"
if errorlevel 1 set /a FAIL+=1
exit /b 0
