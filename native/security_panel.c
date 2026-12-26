#define UNICODE
#define _UNICODE
#include <windows.h>
#include <wchar.h>
#include "linwin_text.h"
static HWND output;
static void refresh(void){
 HANDLE token=NULL;DWORD size=0;TOKEN_ELEVATION elevation;wchar_t user[257],line[512];DWORD len=257;BOOL admin=FALSE;SID_IDENTIFIER_AUTHORITY nt=SECURITY_NT_AUTHORITY;PSID sid=NULL;
 SendMessageW(output,LB_RESETCONTENT,0,0);
 if(GetUserNameW(user,&len)){lw_format(line,512,L"Current user: %ls",user);SendMessageW(output,LB_ADDSTRING,0,(LPARAM)line);}
 if(OpenProcessToken(GetCurrentProcess(),TOKEN_QUERY,&token)){
 if(GetTokenInformation(token,TokenElevation,&elevation,sizeof(elevation),&size))SendMessageW(output,LB_ADDSTRING,0,(LPARAM)(elevation.TokenIsElevated?L"Token elevated":L"Token not elevated"));
 else SendMessageW(output,LB_ADDSTRING,0,(LPARAM)L"Elevation status unavailable");
 CloseHandle(token);}
 if(AllocateAndInitializeSid(&nt,2,SECURITY_BUILTIN_DOMAIN_RID,DOMAIN_ALIAS_RID_ADMINS,0,0,0,0,0,0,&sid)){
 if(CheckTokenMembership(NULL,sid,&admin))SendMessageW(output,LB_ADDSTRING,0,(LPARAM)(admin?L"Administrators group enabled":L"Administrators group not enabled"));FreeSid(sid);}
 SendMessageW(output,LB_ADDSTRING,0,(LPARAM)L"Firewall status not verified by this panel.");
}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l){
 switch(m){case WM_CREATE:
 output=CreateWindowW(L"LISTBOX",NULL,WS_CHILD|WS_VISIBLE|WS_VSCROLL,8,44,500,200,h,NULL,NULL,NULL);
 if(!output||!CreateWindowW(L"BUTTON",L"Refresh",WS_CHILD|WS_VISIBLE|WS_TABSTOP,8,8,100,28,h,(HMENU)(INT_PTR)1,NULL,NULL))return -1;refresh();return 0;
 case WM_COMMAND:if(LOWORD(w)==1)refresh();return 0;
 case WM_SIZE:if(output)MoveWindow(output,8,44,LOWORD(l)>16?LOWORD(l)-16:0,HIWORD(l)>52?HIWORD(l)-52:0,TRUE);return 0;
 case WM_DESTROY:PostQuitMessage(0);return 0;default:return DefWindowProcW(h,m,w,l);}
}
int WINAPI wWinMain(HINSTANCE i,HINSTANCE p,LPWSTR c,int s){WNDCLASSW wc={0};HWND h;MSG m;BOOL r;(void)p;(void)c;wc.lpfnWndProc=proc;wc.hInstance=i;wc.lpszClassName=L"LinWinSecurity";wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);if(!RegisterClassW(&wc))return 1;h=CreateWindowW(wc.lpszClassName,L"Lin-Win Security",WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,600,320,NULL,NULL,i,NULL);if(!h)return 2;ShowWindow(h,s);while((r=GetMessageW(&m,NULL,0,0))>0){TranslateMessage(&m);DispatchMessageW(&m);}return r<0?3:(int)m.wParam;}
