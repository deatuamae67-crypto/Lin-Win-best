#define UNICODE
#define _UNICODE
#include <windows.h>
#include <winsvc.h>
#include <wchar.h>
static HWND list,serviceName;
static void change(HWND h,int action){
 wchar_t name[257],msg[400];SC_HANDLE scm,svc;SERVICE_STATUS_PROCESS st;SERVICE_STATUS result;DWORD n,err=0;BOOL ok=FALSE;
 if(!GetWindowTextW(serviceName,name,257)||GetWindowTextLengthW(serviceName)>=256)return;
 _snwprintf_s(msg,400,_TRUNCATE,L"%ls service '%ls'? This may affect system operation.",action==2?L"Start":L"Stop",name);
 if(MessageBoxW(h,msg,L"Service control",MB_YESNO|MB_DEFBUTTON2|MB_ICONWARNING)!=IDYES)return;
 scm=OpenSCManagerW(NULL,NULL,SC_MANAGER_CONNECT);if(!scm){err=GetLastError();goto done;}
 svc=OpenServiceW(scm,name,SERVICE_QUERY_STATUS|(action==2?SERVICE_START:SERVICE_STOP));
 if(!svc){err=GetLastError();CloseServiceHandle(scm);goto done;}
 if(!QueryServiceStatusEx(svc,SC_STATUS_PROCESS_INFO,(BYTE*)&st,sizeof(st),&n))err=GetLastError();
 else if(!(st.dwServiceType&SERVICE_WIN32)||(st.dwServiceType&SERVICE_DRIVER))err=ERROR_NOT_SUPPORTED;
 else {ok=action==2?StartServiceW(svc,0,NULL):ControlService(svc,SERVICE_CONTROL_STOP,&result);if(!ok)err=GetLastError();}
 CloseServiceHandle(svc);CloseServiceHandle(scm);
 done:if(ok)MessageBoxW(h,L"Request accepted; refresh to check final state.",L"Service control",MB_OK);
 else{_snwprintf_s(msg,400,_TRUNCATE,L"Request failed (error %lu).",err);MessageBoxW(h,msg,L"Service control",MB_OK|MB_ICONERROR);}
}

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
 serviceName=CreateWindowW(L"EDIT",L"",WS_CHILD|WS_VISIBLE|WS_BORDER|WS_TABSTOP|ES_AUTOHSCROLL,116,8,250,28,h,NULL,NULL,NULL);
 if(!serviceName||!CreateWindowW(L"BUTTON",L"Start service",WS_CHILD|WS_VISIBLE|WS_TABSTOP,374,8,110,28,h,(HMENU)(INT_PTR)2,NULL,NULL)||!CreateWindowW(L"BUTTON",L"Stop service",WS_CHILD|WS_VISIBLE|WS_TABSTOP,492,8,110,28,h,(HMENU)(INT_PTR)3,NULL,NULL))return -1;
 list=CreateWindowW(L"LISTBOX",NULL,WS_CHILD|WS_VISIBLE|WS_VSCROLL|WS_HSCROLL|LBS_NOINTEGRALHEIGHT,8,44,600,300,h,NULL,NULL,NULL);
 if(!list)return -1;SendMessageW(list,LB_SETHORIZONTALEXTENT,1400,0);refresh();return 0;
 case WM_SIZE:if(list)MoveWindow(list,8,44,LOWORD(l)>16?LOWORD(l)-16:0,HIWORD(l)>52?HIWORD(l)-52:0,TRUE);return 0;
 case WM_COMMAND:if(LOWORD(w)==1)refresh();if(LOWORD(w)==2||LOWORD(w)==3){change(h,LOWORD(w));refresh();}return 0;
 case WM_DESTROY:PostQuitMessage(0);return 0;
 default:return DefWindowProcW(h,m,w,l);}
}
int WINAPI wWinMain(HINSTANCE i,HINSTANCE p,LPWSTR c,int s){WNDCLASSW wc={0};HWND h;MSG m;BOOL r;(void)p;(void)c;wc.lpfnWndProc=proc;wc.hInstance=i;wc.lpszClassName=L"LinWinServices";wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);if(!RegisterClassW(&wc))return 1;h=CreateWindowW(wc.lpszClassName,L"Lin-Win Services and Drivers",WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,720,480,NULL,NULL,i,NULL);if(!h)return 2;ShowWindow(h,s);while((r=GetMessageW(&m,NULL,0,0))>0){TranslateMessage(&m);DispatchMessageW(&m);}return r<0?3:(int)m.wParam;}
