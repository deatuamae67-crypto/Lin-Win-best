#define UNICODE
#define _UNICODE
#include <windows.h>
#include <wchar.h>
static HWND address,list;
static wchar_t current[MAX_PATH];
static void browse(HWND h,const wchar_t *path){
 wchar_t full[MAX_PATH],pattern[MAX_PATH];WIN32_FIND_DATAW data;HANDLE f;DWORD n=GetFullPathNameW(path,MAX_PATH,full,NULL);
 if(!n||n>=MAX_PATH||GetFileAttributesW(full)==INVALID_FILE_ATTRIBUTES||!(GetFileAttributesW(full)&FILE_ATTRIBUTE_DIRECTORY)){MessageBoxW(h,L"Directory unavailable",L"Lin-Win Files",MB_OK|MB_ICONERROR);return;}
 if(_snwprintf_s(pattern,MAX_PATH,_TRUNCATE,L"%ls%ls*",full,full[wcslen(full)-1]==L'\\'?L"":L"\\")<0)return;
 wcscpy_s(current,MAX_PATH,full);SetWindowTextW(address,current);SendMessageW(list,LB_RESETCONTENT,0,0);
 f=FindFirstFileW(pattern,&data);if(f==INVALID_HANDLE_VALUE){if(GetLastError()!=ERROR_FILE_NOT_FOUND)MessageBoxW(h,L"Unable to enumerate directory",L"Lin-Win Files",MB_OK|MB_ICONERROR);return;}
 do{LRESULT index;if(!wcscmp(data.cFileName,L".")||!wcscmp(data.cFileName,L".."))continue;
 index=SendMessageW(list,LB_ADDSTRING,0,(LPARAM)data.cFileName);
 if(index>=0)SendMessageW(list,LB_SETITEMDATA,index,(LPARAM)data.dwFileAttributes);
 }while(FindNextFileW(f,&data));if(GetLastError()!=ERROR_NO_MORE_FILES)MessageBoxW(h,L"Directory listing incomplete",L"Lin-Win Files",MB_OK|MB_ICONWARNING);FindClose(f);
}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l){
 wchar_t path[MAX_PATH],name[MAX_PATH];LRESULT index;
 switch(m){
 case WM_CREATE:
 address=CreateWindowExW(WS_EX_CLIENTEDGE,L"EDIT",L"",WS_CHILD|WS_VISIBLE|WS_TABSTOP|ES_AUTOHSCROLL,8,8,420,26,h,(HMENU)(INT_PTR)10,NULL,NULL);
 list=CreateWindowW(L"LISTBOX",NULL,WS_CHILD|WS_VISIBLE|WS_VSCROLL|WS_TABSTOP|LBS_NOTIFY|LBS_SORT,8,44,600,300,h,(HMENU)(INT_PTR)11,NULL,NULL);
 if(!address||!list||!CreateWindowW(L"BUTTON",L"Go",WS_CHILD|WS_VISIBLE|WS_TABSTOP,436,8,64,26,h,(HMENU)(INT_PTR)1,NULL,NULL)||!CreateWindowW(L"BUTTON",L"Up",WS_CHILD|WS_VISIBLE|WS_TABSTOP,508,8,64,26,h,(HMENU)(INT_PTR)2,NULL,NULL))return -1;
 {UINT n=GetWindowsDirectoryW(path,MAX_PATH);if(n&&n<MAX_PATH)browse(h,path);}return 0;
 case WM_SIZE:if(list)MoveWindow(list,8,44,LOWORD(l)>16?LOWORD(l)-16:0,HIWORD(l)>52?HIWORD(l)-52:0,TRUE);return 0;
 case WM_COMMAND:
 if(LOWORD(w)==1){if(GetWindowTextLengthW(address)<MAX_PATH){GetWindowTextW(address,path,MAX_PATH);browse(h,path);}}
 if(LOWORD(w)==2&&current[0]&&_snwprintf_s(path,MAX_PATH,_TRUNCATE,L"%ls\\..",current)>=0)browse(h,path);
 if(LOWORD(w)==11&&HIWORD(w)==LBN_DBLCLK){index=SendMessageW(list,LB_GETCURSEL,0,0);if(index>=0&&(SendMessageW(list,LB_GETITEMDATA,index,0)&FILE_ATTRIBUTE_DIRECTORY)&&SendMessageW(list,LB_GETTEXTLEN,index,0)<MAX_PATH){SendMessageW(list,LB_GETTEXT,index,(LPARAM)name);if(_snwprintf_s(path,MAX_PATH,_TRUNCATE,L"%ls%ls%ls",current,current[wcslen(current)-1]==L'\\'?L"":L"\\",name)>=0)browse(h,path);}}
 return 0;
 case WM_DESTROY:PostQuitMessage(0);return 0;
 default:return DefWindowProcW(h,m,w,l);}
}
int WINAPI wWinMain(HINSTANCE i,HINSTANCE p,LPWSTR c,int s){WNDCLASSW wc={0};HWND h;MSG m;BOOL r;(void)p;(void)c;wc.lpfnWndProc=proc;wc.hInstance=i;wc.lpszClassName=L"LinWinFiles";wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);if(!RegisterClassW(&wc))return 1;h=CreateWindowW(wc.lpszClassName,L"Lin-Win Files",WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,720,480,NULL,NULL,i,NULL);if(!h)return 2;ShowWindow(h,s);while((r=GetMessageW(&m,NULL,0,0))>0){if(!IsDialogMessageW(h,&m)){TranslateMessage(&m);DispatchMessageW(&m);}}return r<0?3:(int)m.wParam;}
