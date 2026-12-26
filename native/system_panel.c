#define UNICODE
#define _UNICODE
#include <windows.h>
#include <wchar.h>
#include "linwin_text.h"

static void refresh(HWND hwnd) {
    MEMORYSTATUSEX mem = {0};
    SYSTEM_INFO cpu;
    SYSTEM_POWER_STATUS power;
    wchar_t text[512];
    mem.dwLength = sizeof mem;
    GetSystemInfo(&cpu);
    if (!GlobalMemoryStatusEx(&mem)) {
        SetWindowTextW(GetDlgItem(hwnd, 101), L"Memory information unavailable");
        return;
    }
    lw_format(text, 512, L"Logical processors: %lu\r\nMemory: %llu MiB total / %llu MiB available\r\nMemory load: %lu%%",
        cpu.dwNumberOfProcessors, (unsigned long long)(mem.ullTotalPhys >> 20),
        (unsigned long long)(mem.ullAvailPhys >> 20), mem.dwMemoryLoad);
    if (GetSystemPowerStatus(&power)) {
        size_t n = wcslen(text);
        lw_format(text+n, 512-n, L"\r\nAC status: %u (255 = unknown)\r\nBattery: %u (255 = unknown)", (unsigned)power.ACLineStatus, (unsigned)power.BatteryLifePercent);
    }
    SetWindowTextW(GetDlgItem(hwnd,101),text);
}
static LRESULT CALLBACK proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    switch(msg) {
    case WM_CREATE:
        if (!CreateWindowW(L"STATIC",L"",WS_CHILD|WS_VISIBLE,16,16,440,130,hwnd,(HMENU)(INT_PTR)101,NULL,NULL)) return -1;
        if (!CreateWindowW(L"BUTTON",L"Refresh",WS_CHILD|WS_VISIBLE|BS_PUSHBUTTON,16,155,100,30,hwnd,(HMENU)(INT_PTR)102,NULL,NULL)) return -1;
        refresh(hwnd);
        return 0;
    case WM_COMMAND:
        if (LOWORD(wp)==102) refresh(hwnd);
        return 0;
    case WM_DESTROY: PostQuitMessage(0); return 0;
    default: return DefWindowProcW(hwnd,msg,wp,lp);
    }
}
int WINAPI wWinMain(HINSTANCE inst,HINSTANCE prev,LPWSTR cmd,int show) {
    WNDCLASSW wc={0};
    HWND hwnd;
    MSG msg;
    BOOL r;
    (void)prev; (void)cmd;
    wc.lpfnWndProc=proc; wc.hInstance=inst; wc.lpszClassName=L"LinWinSystemPanel";
    wc.hCursor=LoadCursorW(NULL,IDC_ARROW); wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);
    if (!RegisterClassW(&wc)) return 1;
    hwnd=CreateWindowW(wc.lpszClassName,L"Lin-Win System Information",WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,500,260,NULL,NULL,inst,NULL);
    if (!hwnd) return 2;
    ShowWindow(hwnd,show);
    while ((r=GetMessageW(&msg,NULL,0,0))>0) { TranslateMessage(&msg); DispatchMessageW(&msg); }
    return r<0?3:(int)msg.wParam;
}
