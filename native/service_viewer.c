#define UNICODE
#define _UNICODE
#include <windows.h>
#include <winsvc.h>
#include <wchar.h>
static HWND list;
static void refresh(void){
 SC_HANDLE scm=OpenSCManagerW(NULL,NULL,SC_MANAGER_ENUMERATE_SERVICE);
 DWORD needed=0,count=0,resume=0,i; BYTE *buf; BOOL ok;
 SendMessageW(list,LB_RESETCONTENT,0,0);
 if(!scm){SendMessageW(list,LB_ADDSTRING,0,(LPARAM)L"Service manager unavailable");return;}
 buf=HeapAlloc(GetProcessHeap(),0,256*1024);
 if(!buf){CloseServiceHandle(scm);return;}
 do{
 ENUM_SERVICE_STATUS_PROCESSW *rows=(ENUM_SERVICE_STATUS_PROCESSW*)buf;
 ok=EnumServicesStatusExW(scm,SC_ENUM_PROCESS_INFO,SERVICE_WIN32|SERVICE_DRIVER,SERVICE_STATE_ALL,buf,256*1024,&needed,&count,&resume,NULL);
 if(!ok&&GetLastError()!=ERROR_MORE_DATA){SendMessageW(list,LB_ADDSTRING,0,(LPARAM)L"Enumeration failed");break;}
 for(i=0;i<count;i++){wchar_t line[1024];_snwprintf_s(line,1024,_TRUNCATE,L"%ls | state %lu | PID %lu",rows[i].lpServiceName,rows[i].ServiceStatusProcess.dwCurrentState,rows[i].ServiceStatusProcess.dwProcessId);SendMessageW(list,LB_ADDSTRING,0,(LPARAM)line);}
 if(!ok&&!count){SendMessageW(list,LB_ADDSTRING,0,(LPARAM)L"Enumeration incomplete");break;}
 }while(!ok);
 HeapFree(GetProcessHeap(),0,buf);CloseServiceHandle(scm);
}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l){
 switch(m){
 case WM_CREATE:
 if(!CreateWindowW(L"BUTTON",L"Refresh",WS_CHILD|WS_VISIBLE,8,8,100,28,h,(HMENU)(INT_PTR)1,NULL,NULL))return -1;
 list=CreateWindowW(L"LISTBOX",NULL,WS_CHILD|WS_VISIBLE|WS_VSCROLL|WS_HSCROLL|LBS_NOINTEGRALHEIGHT,8,44,600,300,h,NULL,NULL,NULL);
 if(!list)return -1;SendMessageW(list,LB_SETHORIZONTALEXTENT,1400,0);refresh();return 0;
 case WM_SIZE:if(list)MoveWindow(list,8,44,LOWORD(l)>16?LOWORD(l)-16:0,HIWORD(l)>52?HIWORD(l)-52:0,TRUE);return 0;
 case WM_COMMAND:if(LOWORD(w)==1)refresh();return 0;
 case WM_DESTROY:PostQuitMessage(0);return 0;
 default:return DefWindowProcW(h,m,w,l);}
}
int WINAPI wWinMain(HINSTANCE i,HINSTANCE p,LPWSTR c,int s){WNDCLASSW wc={0};HWND h;MSG m;BOOL r;(void)p;(void)c;wc.lpfnWndProc=proc;wc.hInstance=i;wc.lpszClassName=L"LinWinServices";wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);if(!RegisterClassW(&wc))return 1;h=CreateWindowW(wc.lpszClassName,L"Lin-Win Services and Drivers",WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,720,480,NULL,NULL,i,NULL);if(!h)return 2;ShowWindow(h,s);while((r=GetMessageW(&m,NULL,0,0))>0){TranslateMessage(&m);DispatchMessageW(&m);}return r<0?3:(int)m.wParam;}
