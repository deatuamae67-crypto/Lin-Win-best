#define UNICODE
#define _UNICODE
#include <windows.h>
#include <shellapi.h>
#include <commdlg.h>
#include <wchar.h>
static HWND list;
static void enumerate(HKEY root,REGSAM view){
 HKEY base,key;DWORD i=0;wchar_t name[512],display[512];DWORD n,bytes,type;
 if(RegOpenKeyExW(root,L"Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall",0,KEY_READ|view,&base)!=ERROR_SUCCESS)return;
 for(;;){LONG r;n=512;r=RegEnumKeyExW(base,i++,name,&n,NULL,NULL,NULL,NULL);if(r==ERROR_NO_MORE_ITEMS)break;if(r!=ERROR_SUCCESS){if(r==ERROR_MORE_DATA)continue;break;}
 if(RegOpenKeyExW(base,name,0,KEY_QUERY_VALUE|view,&key)!=ERROR_SUCCESS)continue;
 bytes=sizeof(display);if(RegQueryValueExW(key,L"DisplayName",NULL,&type,(BYTE*)display,&bytes)==ERROR_SUCCESS&&type==REG_SZ&&bytes>=sizeof(wchar_t)){display[511]=0;display[bytes/sizeof(wchar_t)-1]=0;if(display[0]&&SendMessageW(list,LB_FINDSTRINGEXACT,(WPARAM)-1,(LPARAM)display)==LB_ERR)SendMessageW(list,LB_ADDSTRING,0,(LPARAM)display);}RegCloseKey(key);}
 RegCloseKey(base);
}
static void refresh(void){SendMessageW(list,LB_RESETCONTENT,0,0);enumerate(HKEY_CURRENT_USER,0);enumerate(HKEY_LOCAL_MACHINE,0);enumerate(HKEY_LOCAL_MACHINE,KEY_WOW64_32KEY);enumerate(HKEY_LOCAL_MACHINE,KEY_WOW64_64KEY);}
static void panel(HWND h){if((INT_PTR)ShellExecuteW(h,L"open",L"appwiz.cpl",NULL,NULL,SW_SHOWNORMAL)<=32)MessageBoxW(h,L"System application manager unavailable.",L"Lin-Win",MB_OK|MB_ICONERROR);}
static void install(HWND h){
 wchar_t path[32768]={0};OPENFILENAMEW ofn={0};const wchar_t *ext;SHELLEXECUTEINFOW se={0};
 ofn.lStructSize=sizeof(ofn);ofn.hwndOwner=h;ofn.lpstrFile=path;ofn.nMaxFile=32768;
 ofn.lpstrFilter=L"Application installers (*.exe;*.msi)\0*.exe;*.msi\0\0";
 ofn.Flags=OFN_FILEMUSTEXIST|OFN_PATHMUSTEXIST|OFN_NOCHANGEDIR|OFN_DONTADDTORECENT;
 if(!GetOpenFileNameW(&ofn))return;
 ext=wcsrchr(path,L'.');if(!ext||(_wcsicmp(ext,L".exe")&&_wcsicmp(ext,L".msi"))){MessageBoxW(h,L"Unsupported installer type.",L"Lin-Win",MB_OK|MB_ICONERROR);return;}
 if(MessageBoxW(h,L"Run the selected installer? Only install software from a trusted source.",L"Lin-Win",MB_YESNO|MB_DEFBUTTON2|MB_ICONWARNING)!=IDYES)return;
 se.cbSize=sizeof(se);se.hwnd=h;se.lpVerb=L"open";se.lpFile=path;se.nShow=SW_SHOWNORMAL;se.fMask=SEE_MASK_NOASYNC;
 if(!ShellExecuteExW(&se))MessageBoxW(h,L"Installer could not be opened.",L"Lin-Win",MB_OK|MB_ICONERROR);
}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l){switch(m){
 case WM_CREATE:
 list=CreateWindowW(L"LISTBOX",NULL,WS_CHILD|WS_VISIBLE|WS_VSCROLL|LBS_SORT,8,44,600,300,h,NULL,NULL,NULL);
 if(!list||!CreateWindowW(L"BUTTON",L"Refresh",WS_CHILD|WS_VISIBLE,8,8,100,28,h,(HMENU)(INT_PTR)1,NULL,NULL)||!CreateWindowW(L"BUTTON",L"Manage installed apps",WS_CHILD|WS_VISIBLE,116,8,200,28,h,(HMENU)(INT_PTR)2,NULL,NULL))return -1;
 if(!CreateWindowW(L"BUTTON",L"Install package",WS_CHILD|WS_VISIBLE|WS_TABSTOP,324,8,150,28,h,(HMENU)(INT_PTR)3,NULL,NULL))return -1;refresh();return 0;
 case WM_COMMAND:if(LOWORD(w)==1)refresh();if(LOWORD(w)==2)panel(h);if(LOWORD(w)==3)install(h);return 0;
 case WM_SIZE:if(list)MoveWindow(list,8,44,LOWORD(l)>16?LOWORD(l)-16:0,HIWORD(l)>52?HIWORD(l)-52:0,TRUE);return 0;
 case WM_DESTROY:PostQuitMessage(0);return 0;default:return DefWindowProcW(h,m,w,l);}}
int WINAPI wWinMain(HINSTANCE i,HINSTANCE p,LPWSTR c,int s){WNDCLASSW wc={0};HWND h;MSG m;BOOL r;(void)p;(void)c;wc.lpfnWndProc=proc;wc.hInstance=i;wc.lpszClassName=L"LinWinApps";wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);if(!RegisterClassW(&wc))return 1;h=CreateWindowW(wc.lpszClassName,L"Lin-Win Applications",WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,680,440,NULL,NULL,i,NULL);if(!h)return 2;ShowWindow(h,s);while((r=GetMessageW(&m,NULL,0,0))>0){TranslateMessage(&m);DispatchMessageW(&m);}return r<0?3:(int)m.wParam;}
