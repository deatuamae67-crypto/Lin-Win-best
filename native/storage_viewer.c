#define UNICODE
#define _UNICODE
#include <windows.h>
#include <wchar.h>
#include "linwin_text.h"
static void refresh(HWND hwnd) {
    HWND list=GetDlgItem(hwnd,101);
    DWORD mask=GetLogicalDrives();
    unsigned i;
    SendMessageW(list,LB_RESETCONTENT,0,0);
    if(!mask) { SendMessageW(list,LB_ADDSTRING,0,(LPARAM)L"Drive enumeration failed"); return; }
    for(i=0;i<26;i++) {
        wchar_t root[]={L'A',L':',L'\\',0}, line[256];
        ULARGE_INTEGER available,total,freebytes;
        UINT type;
        if(!(mask & (1UL<<i))) continue;
        root[0]=(wchar_t)(L'A'+i);
        type=GetDriveTypeW(root);
        if(type==DRIVE_FIXED && GetDiskFreeSpaceExW(root,&available,&total,&freebytes))
            lw_format(line,256,L"%ls  total %llu MiB | available %llu MiB",root,(unsigned long long)(total.QuadPart>>20),(unsigned long long)(available.QuadPart>>20));
        else lw_format(line,256,L"%ls  drive type %u (capacity not queried or unavailable)",root,type);
        SendMessageW(list,LB_ADDSTRING,0,(LPARAM)line);
    }
}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l) {
    switch(m) {
    case WM_CREATE:
        if(!CreateWindowW(L"LISTBOX",L"",WS_CHILD|WS_VISIBLE|WS_BORDER|WS_VSCROLL,8,8,550,220,h,(HMENU)(INT_PTR)101,NULL,NULL))return -1;
        if(!CreateWindowW(L"BUTTON",L"Refresh",WS_CHILD|WS_VISIBLE,8,240,100,30,h,(HMENU)(INT_PTR)102,NULL,NULL))return -1;
        refresh(h);return 0;
    case WM_COMMAND: if(LOWORD(w)==102)refresh(h);return 0;
    case WM_DESTROY:PostQuitMessage(0);return 0;
    default:return DefWindowProcW(h,m,w,l);
    }
}
int WINAPI wWinMain(HINSTANCE i,HINSTANCE p,LPWSTR c,int show) {
    WNDCLASSW wc={0}; HWND h; MSG msg; BOOL r;
    (void)p;(void)c;
    wc.lpfnWndProc=proc;wc.hInstance=i;wc.lpszClassName=L"LinWinStorageViewer";
    wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);
    if(!RegisterClassW(&wc))return 1;
    h=CreateWindowW(wc.lpszClassName,L"Lin-Win Storage Information",WS_OVERLAPPED|WS_CAPTION|WS_SYSMENU|WS_MINIMIZEBOX,CW_USEDEFAULT,CW_USEDEFAULT,590,330,NULL,NULL,i,NULL);
    if(!h)return 2;
    ShowWindow(h,show);
    while((r=GetMessageW(&msg,NULL,0,0))>0){TranslateMessage(&msg);DispatchMessageW(&msg);}
    return r<0?3:(int)msg.wParam;
}
