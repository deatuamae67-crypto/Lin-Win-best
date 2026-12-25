#define UNICODE
#define _UNICODE
#include <windows.h>
#include <setupapi.h>
#include <wchar.h>
static void refresh(HWND h) {
    HWND list=GetDlgItem(h,101);
    HDEVINFO devices=SetupDiGetClassDevsW(NULL,NULL,NULL,DIGCF_ALLCLASSES|DIGCF_PRESENT);
    DWORD i;
    SendMessageW(list,LB_RESETCONTENT,0,0);
    if(devices==INVALID_HANDLE_VALUE) {
        SendMessageW(list,LB_ADDSTRING,0,(LPARAM)L"Device enumeration unavailable");return;
    }
    for(i=0;i<16384;i++) {
        SP_DEVINFO_DATA info={0};
        wchar_t name[512]={0};
        DWORD type=0;
        info.cbSize=sizeof info;
        if(!SetupDiEnumDeviceInfo(devices,i,&info)) {
            if(GetLastError()!=ERROR_NO_MORE_ITEMS) SendMessageW(list,LB_ADDSTRING,0,(LPARAM)L"Enumeration incomplete");
            break;
        }
        if(!SetupDiGetDeviceRegistryPropertyW(devices,&info,SPDRP_FRIENDLYNAME,&type,(PBYTE)name,sizeof name,NULL) || type!=REG_SZ) {
            if(!SetupDiGetDeviceRegistryPropertyW(devices,&info,SPDRP_DEVICEDESC,&type,(PBYTE)name,sizeof name,NULL) || type!=REG_SZ)
                wcscpy_s(name,512,L"Unnamed device");
        }
        name[511]=0;
        if(SendMessageW(list,LB_ADDSTRING,0,(LPARAM)name)<0)break;
    }
    if(i==16384)SendMessageW(list,LB_ADDSTRING,0,(LPARAM)L"Enumeration limit reached");
    SetupDiDestroyDeviceInfoList(devices);
}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l) {
    switch(m) {
    case WM_CREATE:
        if(!CreateWindowW(L"LISTBOX",L"",WS_CHILD|WS_VISIBLE|WS_BORDER|WS_VSCROLL,8,8,550,260,h,(HMENU)(INT_PTR)101,NULL,NULL))return -1;
        if(!CreateWindowW(L"BUTTON",L"Refresh",WS_CHILD|WS_VISIBLE,8,278,100,30,h,(HMENU)(INT_PTR)102,NULL,NULL))return -1;
        refresh(h);return 0;
    case WM_COMMAND:if(LOWORD(w)==102)refresh(h);return 0;
    case WM_DESTROY:PostQuitMessage(0);return 0;
    default:return DefWindowProcW(h,m,w,l);
    }
}
int WINAPI wWinMain(HINSTANCE i,HINSTANCE p,LPWSTR c,int show) {
    WNDCLASSW wc={0};HWND h;MSG msg;BOOL r;
    (void)p;(void)c;
    wc.lpfnWndProc=proc;wc.hInstance=i;wc.lpszClassName=L"LinWinDeviceViewer";
    wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);
    if(!RegisterClassW(&wc))return 1;
    h=CreateWindowW(wc.lpszClassName,L"Lin-Win Devices",WS_OVERLAPPED|WS_CAPTION|WS_SYSMENU|WS_MINIMIZEBOX,CW_USEDEFAULT,CW_USEDEFAULT,590,370,NULL,NULL,i,NULL);
    if(!h)return 2;
    ShowWindow(h,show);
    while((r=GetMessageW(&msg,NULL,0,0))>0){TranslateMessage(&msg);DispatchMessageW(&msg);}
    return r<0?3:(int)msg.wParam;
}
