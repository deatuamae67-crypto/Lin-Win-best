#define UNICODE
#define _UNICODE
#include <windows.h>
#include <tlhelp32.h>
#include <wchar.h>
#include "linwin_text.h"
static void refresh(HWND hwnd) {
    HWND list=GetDlgItem(hwnd,101);
    HANDLE snap=CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS,0);
    PROCESSENTRY32W entry={0};
    wchar_t line[512];
    SendMessageW(list,LB_RESETCONTENT,0,0);
    if(snap==INVALID_HANDLE_VALUE) {
        SendMessageW(list,LB_ADDSTRING,0,(LPARAM)L"Process snapshot unavailable");
        return;
    }
    entry.dwSize=sizeof entry;
    if(Process32FirstW(snap,&entry)) {
        do {
            lw_format(line,512,L"%lu  |  %ls  |  threads: %lu",entry.th32ProcessID,entry.szExeFile,entry.cntThreads);
            if(SendMessageW(list,LB_ADDSTRING,0,(LPARAM)line)<0) break;
        } while(Process32NextW(snap,&entry));
    } else SendMessageW(list,LB_ADDSTRING,0,(LPARAM)L"Process enumeration unavailable");
    CloseHandle(snap);
}
static LRESULT CALLBACK proc(HWND hwnd,UINT msg,WPARAM wp,LPARAM lp) {
    switch(msg) {
    case WM_CREATE:
        if(!CreateWindowW(L"LISTBOX",L"",WS_CHILD|WS_VISIBLE|WS_VSCROLL|WS_BORDER|LBS_NOINTEGRALHEIGHT,8,8,500,300,hwnd,(HMENU)(INT_PTR)101,NULL,NULL)) return -1;
        if(!CreateWindowW(L"BUTTON",L"Refresh",WS_CHILD|WS_VISIBLE,8,316,100,30,hwnd,(HMENU)(INT_PTR)102,NULL,NULL)) return -1;
        refresh(hwnd); return 0;
    case WM_SIZE: {
        int width=LOWORD(lp),height=HIWORD(lp);
        MoveWindow(GetDlgItem(hwnd,101),8,8,width>16?width-16:0,height>54?height-54:0,TRUE);
        MoveWindow(GetDlgItem(hwnd,102),8,height>38?height-38:0,100,30,TRUE);
        return 0;
    }
    case WM_COMMAND: if(LOWORD(wp)==102) refresh(hwnd); return 0;
    case WM_DESTROY: PostQuitMessage(0); return 0;
    default: return DefWindowProcW(hwnd,msg,wp,lp);
    }
}
int WINAPI wWinMain(HINSTANCE inst,HINSTANCE prev,LPWSTR cmd,int show) {
    WNDCLASSW wc={0}; HWND hwnd; MSG msg; BOOL r;
    (void)prev; (void)cmd;
    wc.lpfnWndProc=proc; wc.hInstance=inst; wc.lpszClassName=L"LinWinProcessViewer";
    wc.hCursor=LoadCursorW(NULL,IDC_ARROW); wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);
    if(!RegisterClassW(&wc)) return 1;
    hwnd=CreateWindowW(wc.lpszClassName,L"Lin-Win Process Viewer",WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,620,440,NULL,NULL,inst,NULL);
    if(!hwnd) return 2;
    ShowWindow(hwnd,show);
    while((r=GetMessageW(&msg,NULL,0,0))>0){TranslateMessage(&msg);DispatchMessageW(&msg);}
    return r<0?3:(int)msg.wParam;
}
