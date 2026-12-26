#define UNICODE
#define _UNICODE
#include <windows.h>
#include <powrprof.h>
#include <wchar.h>
static HWND status, sleepButton, hibernateButton;
static void refresh(void){
 SYSTEM_POWER_STATUS s={0}; SYSTEM_POWER_CAPABILITIES caps={0}; wchar_t text[256];
 if(GetSystemPowerStatus(&s)){
 const wchar_t *ac=s.ACLineStatus==1?L"Connected":s.ACLineStatus==0?L"Disconnected":L"Unknown";
 if(s.BatteryLifePercent<=100) _snwprintf_s(text,256,_TRUNCATE,L"AC status: %u | Battery: %u%%",(unsigned)s.ACLineStatus,(unsigned)s.BatteryLifePercent);
 else _snwprintf_s(text,256,_TRUNCATE,L"AC status: %u | Battery unavailable",(unsigned)s.ACLineStatus);
 SetWindowTextW(status,text);
 }else SetWindowTextW(status,L"Power information unavailable");
 {BOOL available=GetPwrCapabilities(&caps);EnableWindow(sleepButton,available&&(caps.SystemS1||caps.SystemS2||caps.SystemS3));EnableWindow(hibernateButton,available&&caps.SystemS4&&caps.HiberFilePresent);}
}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l){
 switch(m){
 case WM_CREATE:
 status=CreateWindowW(L"STATIC",L"",WS_CHILD|WS_VISIBLE,12,12,390,40,h,NULL,NULL,NULL);
 sleepButton=CreateWindowW(L"BUTTON",L"Suspend",WS_CHILD|WS_VISIBLE|WS_TABSTOP,12,64,140,32,h,(HMENU)(INT_PTR)1,NULL,NULL);
 if(!status||!sleepButton||!CreateWindowW(L"BUTTON",L"Refresh",WS_CHILD|WS_VISIBLE|WS_TABSTOP,164,64,140,32,h,(HMENU)(INT_PTR)2,NULL,NULL))return -1;
 hibernateButton=CreateWindowW(L"BUTTON",L"Hibernate",WS_CHILD|WS_VISIBLE|WS_TABSTOP,12,104,140,32,h,(HMENU)(INT_PTR)3,NULL,NULL);
 if(!hibernateButton)return -1;
 refresh();return 0;
 case WM_COMMAND:
 if(HIWORD(w)!=BN_CLICKED)return 0;
 if(LOWORD(w)==2)refresh();
 if(LOWORD(w)==3&&IsWindowEnabled(hibernateButton)&&MessageBoxW(h,L"Save your work. Hibernate now?",L"Lin-Win Power",MB_YESNO|MB_DEFBUTTON2|MB_ICONWARNING)==IDYES){if(!SetSuspendState(TRUE,FALSE,FALSE))MessageBoxW(h,L"Hibernation failed or is unsupported.",L"Lin-Win Power",MB_OK|MB_ICONERROR);refresh();}
 if(LOWORD(w)==1&&IsWindowEnabled(sleepButton)&&MessageBoxW(h,L"Save your work before suspending. Suspend this computer now?",L"Lin-Win Power",MB_YESNO|MB_DEFBUTTON2|MB_ICONWARNING)==IDYES){
 if(!SetSuspendState(FALSE,FALSE,FALSE))MessageBoxW(h,L"Suspend failed or is unsupported.",L"Lin-Win Power",MB_OK|MB_ICONERROR);
 refresh();}
 return 0;
 case WM_POWERBROADCAST:if(w==PBT_APMPOWERSTATUSCHANGE||w==PBT_APMRESUMEAUTOMATIC||w==PBT_APMRESUMESUSPEND)refresh();return TRUE;
 case WM_DESTROY:PostQuitMessage(0);return 0;
 default:return DefWindowProcW(h,m,w,l);}
}
int WINAPI wWinMain(HINSTANCE i,HINSTANCE p,LPWSTR c,int s){WNDCLASSW wc={0};HWND h;MSG m;BOOL r;(void)p;(void)c;wc.lpfnWndProc=proc;wc.hInstance=i;wc.lpszClassName=L"LinWinPower";wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);if(!RegisterClassW(&wc))return 1;h=CreateWindowW(wc.lpszClassName,L"Lin-Win Power Manager",WS_OVERLAPPED|WS_CAPTION|WS_SYSMENU,CW_USEDEFAULT,CW_USEDEFAULT,440,200,NULL,NULL,i,NULL);if(!h)return 2;ShowWindow(h,s);while((r=GetMessageW(&m,NULL,0,0))>0){if(!IsDialogMessageW(h,&m)){TranslateMessage(&m);DispatchMessageW(&m);}}return r<0?3:(int)m.wParam;}
