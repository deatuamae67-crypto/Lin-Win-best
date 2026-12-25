#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <wchar.h>
int wmain(int argc, wchar_t **argv) {
    STARTUPINFOW si = {0};
    PROCESS_INFORMATION pi = {0};
    DWORD code = 0;
    wchar_t cmd[] = L"linwin-child.exe";
    if (argc != 2) return 2;
    si.cb = sizeof(si);
    if (!CreateProcessW(argv[1], cmd, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) return 3;
    DWORD result = WaitForSingleObject(pi.hProcess, 10000);
    if (result != WAIT_OBJECT_0) {
        TerminateProcess(pi.hProcess, 1);
        CloseHandle(pi.hThread); CloseHandle(pi.hProcess); return 4;
    }
    BOOL ok = GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hThread); CloseHandle(pi.hProcess);
    if (!ok || code != 73) return 5;
    puts("LINWIN_PE_LAUNCH_READY");
    return 0;
}
