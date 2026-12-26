#define UNICODE
#define _UNICODE
#include <windows.h>
#include <wchar.h>
#include "linwin_text.h"
static void launch(HWND hwnd, const wchar_t *name) {
    wchar_t path[32768], *end;
    DWORD n=GetModuleFileNameW(NULL,path,32768);
    STARTUPINFOW si={0};
    PROCESS_INFORMATION pi={0};
    if (!n || n>=32768) goto fail;
    end=wcsrchr(path,L'\\');
    if (!end || lw_copy(end+1,32768-(size_t)(end+1-path),name)) goto fail;
    si.cb=sizeof si;
    if (!CreateProcessW(path,NULL,NULL,NULL,FALSE,0,NULL,NULL,&si,&pi)) goto fail;
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    return;
fail:
    MessageBoxW(hwnd,L"Unable to start the selected system application.",L"Lin-Win",MB_OK|MB_ICONERROR);
}
static LRESULT CALLBACK proc(HWND hwnd,UINT msg,WPARAM wp,LPARAM lp) {
    switch(msg) {
    case WM_CREATE:
        if(!CreateWindowW(L"BUTTON",L"System information",WS_CHILD|WS_VISIBLE|WS_TABSTOP,16,16,260,36,hwnd,(HMENU)(INT_PTR)101,NULL,NULL)) return -1;
        if(!CreateWindowW(L"BUTTON",L"Process viewer",WS_CHILD|WS_VISIBLE|WS_TABSTOP,16,64,260,36,hwnd,(HMENU)(INT_PTR)102,NULL,NULL)) return -1;
        if(!CreateWindowW(L"BUTTON",L"Storage information",WS_CHILD|WS_VISIBLE|WS_TABSTOP,16,112,260,36,hwnd,(HMENU)(INT_PTR)103,NULL,NULL)) return -1;
        if(!CreateWindowW(L"BUTTON",L"Devices",WS_CHILD|WS_VISIBLE|WS_TABSTOP,16,160,260,36,hwnd,(HMENU)(INT_PTR)104,NULL,NULL)) return -1;
        if(!CreateWindowW(L"BUTTON",L"Services and drivers",WS_CHILD|WS_VISIBLE|WS_TABSTOP,16,208,260,36,hwnd,(HMENU)(INT_PTR)105,NULL,NULL)) return -1;
        if(!CreateWindowW(L"BUTTON",L"Network interfaces",WS_CHILD|WS_VISIBLE|WS_TABSTOP,16,256,260,36,hwnd,(HMENU)(INT_PTR)106,NULL,NULL)) return -1;
        if(!CreateWindowW(L"BUTTON",L"Power manager",WS_CHILD|WS_VISIBLE|WS_TABSTOP,16,304,260,36,hwnd,(HMENU)(INT_PTR)107,NULL,NULL)) return -1;
        if(!CreateWindowW(L"BUTTON",L"Files",WS_CHILD|WS_VISIBLE|WS_TABSTOP,16,352,260,36,hwnd,(HMENU)(INT_PTR)108,NULL,NULL)) return -1;
        if(!CreateWindowW(L"BUTTON",L"Desktop launcher",WS_CHILD|WS_VISIBLE|WS_TABSTOP,16,400,260,36,hwnd,(HMENU)(INT_PTR)109,NULL,NULL)) return -1;
        if(!CreateWindowW(L"BUTTON",L"Security",WS_CHILD|WS_VISIBLE|WS_TABSTOP,16,448,260,36,hwnd,(HMENU)(INT_PTR)110,NULL,NULL)) return -1;
        if(!CreateWindowW(L"BUTTON",L"Applications",WS_CHILD|WS_VISIBLE|WS_TABSTOP,16,496,260,36,hwnd,(HMENU)(INT_PTR)111,NULL,NULL)) return -1;
        if(!CreateWindowW(L"BUTTON",L"Audio",WS_CHILD|WS_VISIBLE|WS_TABSTOP,16,544,260,36,hwnd,(HMENU)(INT_PTR)112,NULL,NULL)) return -1;
        return 0;
    case WM_COMMAND:
        if(LOWORD(wp)==101) launch(hwnd,L"system-panel.exe");
        if(LOWORD(wp)==102) launch(hwnd,L"process-viewer.exe");
        if(LOWORD(wp)==103) launch(hwnd,L"storage-viewer.exe");
        if(LOWORD(wp)==104) launch(hwnd,L"device-viewer.exe");
        if(LOWORD(wp)==105) launch(hwnd,L"service-viewer.exe");
        if(LOWORD(wp)==106) launch(hwnd,L"network-viewer.exe");
        if(LOWORD(wp)==107) launch(hwnd,L"power-manager.exe");
        if(LOWORD(wp)==108) launch(hwnd,L"file-browser.exe");
        if(LOWORD(wp)==109) launch(hwnd,L"desktop-launcher.exe");
        if(LOWORD(wp)==110) launch(hwnd,L"security-panel.exe");
        if(LOWORD(wp)==111) launch(hwnd,L"application-manager.exe");
        if(LOWORD(wp)==112) launch(hwnd,L"audio-manager.exe");
        return 0;
    case WM_DESTROY: PostQuitMessage(0); return 0;
    default: return DefWindowProcW(hwnd,msg,wp,lp);
    }
}
int WINAPI wWinMain(HINSTANCE inst,HINSTANCE prev,LPWSTR cmd,int show) {
    WNDCLASSW wc={0}; HWND hwnd; MSG msg; BOOL r;
    (void)prev; (void)cmd;
    wc.lpfnWndProc=proc; wc.hInstance=inst; wc.lpszClassName=L"LinWinControlCenter";
    wc.hCursor=LoadCursorW(NULL,IDC_ARROW); wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);
    if(!RegisterClassW(&wc)) return 1;
    hwnd=CreateWindowW(wc.lpszClassName,L"Lin-Win Control Center",WS_OVERLAPPED|WS_CAPTION|WS_SYSMENU|WS_MINIMIZEBOX,CW_USEDEFAULT,CW_USEDEFAULT,320,680,NULL,NULL,inst,NULL);
    if(!hwnd) return 2;
    ShowWindow(hwnd,show);
    while((r=GetMessageW(&msg,NULL,0,0))>0){if(!IsDialogMessageW(hwnd,&msg)){TranslateMessage(&msg);DispatchMessageW(&msg);}}
    return r<0?3:(int)msg.wParam;
}
