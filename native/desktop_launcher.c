#define UNICODE
#define _UNICODE
#include <windows.h>
#include <wchar.h>
#include "linwin_text.h"
static const wchar_t *names[]={L"Files",L"Settings",L"Processes",L"Network",L"Power",L"Services"};
static const wchar_t *apps[]={L"file-browser.exe",L"control-center.exe",L"process-viewer.exe",L"network-viewer.exe",L"power-manager.exe",L"service-viewer.exe"};
static HWND buttons[6],clockLabel,taskList;
static HANDLE processes[6];
static void launch(HWND h,int n){
 wchar_t path[32768],*end;STARTUPINFOW si={0};PROCESS_INFORMATION pi={0};
 DWORD len=GetModuleFileNameW(NULL,path,32768);
 if(!len||len>=32768)goto fail;
 end=wcsrchr(path,L'\\');if(!end||lw_copy(end+1,32768-(end+1-path),apps[n]))goto fail;
 si.cb=sizeof(si);if(!CreateProcessW(path,NULL,NULL,NULL,FALSE,0,NULL,NULL,&si,&pi))goto fail;
 CloseHandle(pi.hThread);if(processes[n])CloseHandle(processes[n]);processes[n]=pi.hProcess;return;
 fail:MessageBoxW(h,L"Application unavailable.",L"Lin-Win",MB_OK|MB_ICONERROR);
}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l){
 int i;SYSTEMTIME t;wchar_t time[32];
 switch(m){
 case WM_CREATE:
 for(i=0;i<6;i++){buttons[i]=CreateWindowW(L"BUTTON",names[i],WS_CHILD|WS_VISIBLE|WS_TABSTOP,8,8,100,32,h,(HMENU)(INT_PTR)(100+i),NULL,NULL);if(!buttons[i])return -1;}
 clockLabel=CreateWindowW(L"STATIC",L"",WS_CHILD|WS_VISIBLE,8,50,120,24,h,NULL,NULL,NULL);if(!clockLabel)return -1;
 taskList=CreateWindowW(L"LISTBOX",NULL,WS_CHILD|WS_VISIBLE|WS_VSCROLL|LBS_NOINTEGRALHEIGHT,8,130,340,100,h,NULL,NULL,NULL);
 if(!taskList||!CreateWindowW(L"BUTTON",L"Start",WS_CHILD|WS_VISIBLE|WS_TABSTOP,180,96,100,24,h,(HMENU)(INT_PTR)200,NULL,NULL))return -1;
 if(!SetTimer(h,1,1000,NULL))return -1;return 0;
 case WM_SIZE:for(i=0;i<6;i++)if(buttons[i])MoveWindow(buttons[i],8+(i%3)*112,8+(i/3)*40,104,32,TRUE);if(clockLabel)MoveWindow(clockLabel,8,96,150,24,TRUE);return 0;
 case WM_TIMER:GetLocalTime(&t);lw_format(time,32,L"%02u:%02u:%02u",t.wHour,t.wMinute,t.wSecond);SetWindowTextW(clockLabel,time);SendMessageW(taskList,LB_RESETCONTENT,0,0);for(i=0;i<6;i++)if(processes[i]){if(WaitForSingleObject(processes[i],0)==WAIT_TIMEOUT)SendMessageW(taskList,LB_ADDSTRING,0,(LPARAM)names[i]);else{CloseHandle(processes[i]);processes[i]=NULL;}}return 0;
 case WM_COMMAND:if(LOWORD(w)==200){HMENU menu=CreatePopupMenu();POINT pt;UINT chosen;if(!menu)return 0;for(i=0;i<6;i++)AppendMenuW(menu,MF_STRING,100+i,names[i]);GetCursorPos(&pt);chosen=TrackPopupMenu(menu,TPM_RETURNCMD|TPM_NONOTIFY,pt.x,pt.y,0,h,NULL);DestroyMenu(menu);if(chosen>=100&&chosen<106)launch(h,chosen-100);return 0;}if(LOWORD(w)>=100&&LOWORD(w)<106)launch(h,LOWORD(w)-100);return 0;
 case WM_DESTROY:for(i=0;i<6;i++)if(processes[i])CloseHandle(processes[i]);KillTimer(h,1);PostQuitMessage(0);return 0;
 default:return DefWindowProcW(h,m,w,l);}
}
int WINAPI wWinMain(HINSTANCE i,HINSTANCE p,LPWSTR c,int s){WNDCLASSW wc={0};MSG m;HWND h;BOOL r;(void)p;(void)c;wc.lpfnWndProc=proc;wc.hInstance=i;wc.lpszClassName=L"LinWinLauncher";wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);if(!RegisterClassW(&wc))return 1;h=CreateWindowW(wc.lpszClassName,L"Lin-Win Desktop Launcher",WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,380,300,NULL,NULL,i,NULL);if(!h)return 2;ShowWindow(h,s);while((r=GetMessageW(&m,NULL,0,0))>0){if(!IsDialogMessageW(h,&m)){TranslateMessage(&m);DispatchMessageW(&m);}}return r<0?3:(int)m.wParam;}
