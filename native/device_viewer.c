#define UNICODE
#define _UNICODE
#include <windows.h>
#include <setupapi.h>
#include <cfgmgr32.h>
#include <wchar.h>
#include "linwin_text.h"
static void property(HWND list,HDEVINFO devices,SP_DEVINFO_DATA *info,DWORD prop,const wchar_t *label) {
    wchar_t value[4096]={0}, line[4300];
    DWORD type=0, bytes=0;
    size_t pos=0, count;
    if(!SetupDiGetDeviceRegistryPropertyW(devices,info,prop,&type,(PBYTE)value,sizeof value,&bytes))return;
    if((type!=REG_SZ && type!=REG_MULTI_SZ)||bytes>sizeof value||bytes%sizeof(wchar_t))return;
    count=bytes/sizeof(wchar_t);
    value[4095]=0;
    while(pos<count && value[pos]) {
        size_t end=pos;
        while(end<count && value[end])++end;
        if(end==count)break;
        lw_format(line,4300,L"    %ls: %ls",label,value+pos);
        if(SendMessageW(list,LB_ADDSTRING,0,(LPARAM)line)<0)break;
        if(type==REG_SZ)break;
        pos=end+1;
    }
}
static void driver_metadata(HWND list,HDEVINFO devices,SP_DEVINFO_DATA *info) {
    static const wchar_t *keys[]={L"DriverVersion",L"ProviderName",L"DriverDate",L"InfPath",L"InfSection"};
    HKEY key=SetupDiOpenDevRegKey(devices,info,DICS_FLAG_GLOBAL,0,DIREG_DRV,KEY_QUERY_VALUE);
    unsigned i;
    if(key==INVALID_HANDLE_VALUE)return;
    for(i=0;i<sizeof keys/sizeof keys[0];++i) {
        wchar_t value[512]={0},line[600];
        DWORD bytes=sizeof value,type=0;
        if(RegQueryValueExW(key,keys[i],NULL,&type,(LPBYTE)value,&bytes)!=ERROR_SUCCESS ||
           type!=REG_SZ || bytes>sizeof value || bytes%sizeof(wchar_t))continue;
        value[511]=0;
        lw_format(line,600,L"    %ls: %ls",keys[i],value);
        if(SendMessageW(list,LB_ADDSTRING,0,(LPARAM)line)<0)break;
    }
    RegCloseKey(key);
}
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
                lw_copy(name,512,L"Unnamed device");
        }
        name[511]=0;
        {
            ULONG status=0, problem=0;
            wchar_t line[1024], instance[512]={0};
            CONFIGRET result=CM_Get_DevNode_Status(&status,&problem,info.DevInst,0);
            if(result==CR_SUCCESS)
                lw_format(line,1024,L"%ls | status=0x%08lX | problem=%lu",name,status,problem);
            else
                lw_format(line,1024,L"%ls | status unavailable (CR=%lu)",name,(unsigned long)result);
            if(SendMessageW(list,LB_ADDSTRING,0,(LPARAM)line)<0)break;
            if(SetupDiGetDeviceInstanceIdW(devices,&info,instance,512,NULL)) {
                instance[511]=0;
                lw_format(line,1024,L"    Instance: %ls",instance);
                if(SendMessageW(list,LB_ADDSTRING,0,(LPARAM)line)<0)break;
            }
        }
        property(list,devices,&info,SPDRP_HARDWAREID,L"Hardware ID");
        property(list,devices,&info,SPDRP_COMPATIBLEIDS,L"Compatible ID");
        property(list,devices,&info,SPDRP_SERVICE,L"Service");
        property(list,devices,&info,SPDRP_DRIVER,L"Driver key");
        property(list,devices,&info,SPDRP_MFG,L"Manufacturer");
        driver_metadata(list,devices,&info);
    }
    if(i==16384)SendMessageW(list,LB_ADDSTRING,0,(LPARAM)L"Enumeration limit reached");
    SendMessageW(list,LB_SETHORIZONTALEXTENT,2400,0);
    SetupDiDestroyDeviceInfoList(devices);
}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l) {
    switch(m) {
    case WM_CREATE:
        if(!CreateWindowW(L"LISTBOX",L"",WS_CHILD|WS_VISIBLE|WS_BORDER|WS_VSCROLL|WS_HSCROLL,8,8,550,260,h,(HMENU)(INT_PTR)101,NULL,NULL))return -1;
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
