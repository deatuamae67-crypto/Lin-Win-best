#define UNICODE
#define _UNICODE
#include <windows.h>
#include <wchar.h>
#include <shellapi.h>
#include <commctrl.h>
#include <string.h>
static HWND address,list;
static wchar_t current[MAX_PATH], copied[MAX_PATH], tabs[8][MAX_PATH];
static HWND namebox, filterbox, tabbar;
static int cut, tabcount=1, active;
static BOOL busy;
static volatile LONG cancel_transfer;
#define TRANSFER_PROGRESS (WM_APP+2)
static DWORD CALLBACK progress(LARGE_INTEGER total,LARGE_INTEGER done,LARGE_INTEGER a,LARGE_INTEGER b,DWORD stream,DWORD reason,HANDLE src,HANDLE dst,LPVOID ctx){
 (void)a;(void)b;(void)stream;(void)reason;(void)src;(void)dst;
 if(total.QuadPart>0)PostMessageW((HWND)ctx,TRANSFER_PROGRESS,(WPARAM)(100.0*done.QuadPart/total.QuadPart),0);
 return InterlockedCompareExchange(&cancel_transfer,0,0)?PROGRESS_CANCEL:PROGRESS_CONTINUE;
}
#define TRANSFER_DONE (WM_APP+1)
typedef struct { HWND window; wchar_t src[MAX_PATH],dst[MAX_PATH]; BOOL move; } Transfer;
static DWORD WINAPI transfer_worker(LPVOID ptr){
 Transfer *t=ptr;
 BOOL ok=t->move?MoveFileWithProgressW(t->src,t->dst,progress,t->window,MOVEFILE_COPY_ALLOWED):CopyFileExW(t->src,t->dst,progress,t->window,NULL,COPY_FILE_FAIL_IF_EXISTS);
 PostMessageW(t->window,TRANSFER_DONE,ok,t->move);
 HeapFree(GetProcessHeap(),0,t);return 0;
}
static BOOL join(wchar_t *out,const wchar_t *base,const wchar_t *name){
 return base[0]&&_snwprintf_s(out,MAX_PATH,_TRUNCATE,L"%ls%ls%ls",base,base[wcslen(base)-1]==L'\\'?L"":L"\\",name)>=0;
}
static BOOL selected(wchar_t *out){
 wchar_t n[MAX_PATH];LRESULT i=SendMessageW(list,LB_GETCURSEL,0,0),len;
 if(i<0)return FALSE;
 len=SendMessageW(list,LB_GETTEXTLEN,i,0);if(len<0||len>=MAX_PATH)return FALSE;
 SendMessageW(list,LB_GETTEXT,i,(LPARAM)n);return join(out,current,n);
}
static BOOL valid_name(const wchar_t *n){
 size_t len=wcslen(n);return len&&wcscmp(n,L".")&&wcscmp(n,L"..")&&!wcspbrk(n,L"\\/:*?\"<>|")&&n[len-1]!=L'.'&&n[len-1]!=L' ';
}
static void error(HWND h){MessageBoxW(h,L"Operation failed or is unsupported.",L"Lin-Win Files",MB_OK|MB_ICONERROR);}
static void preview(HWND h,const wchar_t *path){
 wchar_t info[512];WIN32_FILE_ATTRIBUTE_DATA d;
 if(!GetFileAttributesExW(path,GetFileExInfoStandard,&d)){error(h);return;}
 _snwprintf_s(info,512,_TRUNCATE,L"%ls\nSize: %llu bytes\nAttributes: 0x%08lX",path,((unsigned long long)d.nFileSizeHigh<<32)|d.nFileSizeLow,d.dwFileAttributes);
 MessageBoxW(h,info,L"File properties",MB_OK);
}
static void text_preview(HWND h,const wchar_t *path){
 char bytes[4096];wchar_t out[4097];DWORD n=0,i;HANDLE f;
 DWORD attr=GetFileAttributesW(path);
 if(attr==INVALID_FILE_ATTRIBUTES||(attr&(FILE_ATTRIBUTE_DIRECTORY|FILE_ATTRIBUTE_REPARSE_POINT))){error(h);return;}
 f=CreateFileW(path,GENERIC_READ,FILE_SHARE_READ,NULL,OPEN_EXISTING,FILE_ATTRIBUTE_NORMAL,NULL);
 if(f==INVALID_HANDLE_VALUE){error(h);return;}
 if(!ReadFile(f,bytes,sizeof(bytes),&n,NULL)){CloseHandle(f);error(h);return;}CloseHandle(f);
 for(i=0;i<n;i++)if((unsigned char)bytes[i]<32&&bytes[i]!='\n'&&bytes[i]!='\r'&&bytes[i]!='\t'){MessageBoxW(h,L"Binary preview unsupported.",L"Preview",MB_OK);return;}
 {int len=MultiByteToWideChar(CP_UTF8,MB_ERR_INVALID_CHARS,bytes,(int)n,out,4096);if(n&&!len){error(h);return;}out[len]=0;}
 MessageBoxW(h,out,L"UTF-8 preview (first 4096 bytes)",MB_OK);
}
static void recycle(HWND h,const wchar_t *path){
 wchar_t from[MAX_PATH+1]={0};SHFILEOPSTRUCTW op={0};
 if(MessageBoxW(h,L"Request moving this item to the Recycle Bin? Some volumes may not support recovery.",L"Lin-Win Files",MB_YESNO|MB_DEFBUTTON2|MB_ICONWARNING)!=IDYES)return;
 wcscpy_s(from,MAX_PATH+1,path);op.hwnd=h;op.wFunc=FO_DELETE;op.pFrom=from;op.fFlags=FOF_ALLOWUNDO|FOF_WANTNUKEWARNING;
 if(SHFileOperationW(&op)||op.fAnyOperationsAborted)error(h);
}

static void browse(HWND h,const wchar_t *path){
 wchar_t full[MAX_PATH],pattern[MAX_PATH];WIN32_FIND_DATAW data;HANDLE f;DWORD n=GetFullPathNameW(path,MAX_PATH,full,NULL);
 if(!n||n>=MAX_PATH||GetFileAttributesW(full)==INVALID_FILE_ATTRIBUTES||!(GetFileAttributesW(full)&FILE_ATTRIBUTE_DIRECTORY)){MessageBoxW(h,L"Directory unavailable",L"Lin-Win Files",MB_OK|MB_ICONERROR);return;}
 if(_snwprintf_s(pattern,MAX_PATH,_TRUNCATE,L"%ls%ls*",full,full[wcslen(full)-1]==L'\\'?L"":L"\\")<0)return;
 wcscpy_s(current,MAX_PATH,full);wcscpy_s(tabs[active],MAX_PATH,full);SetWindowTextW(address,current);SendMessageW(list,LB_RESETCONTENT,0,0);
 f=FindFirstFileW(pattern,&data);if(f==INVALID_HANDLE_VALUE){if(GetLastError()!=ERROR_FILE_NOT_FOUND)MessageBoxW(h,L"Unable to enumerate directory",L"Lin-Win Files",MB_OK|MB_ICONERROR);return;}
 do{LRESULT index; wchar_t filter[MAX_PATH];GetWindowTextW(filterbox,filter,MAX_PATH);if(filter[0]&&!wcsstr(data.cFileName,filter))continue;if(!wcscmp(data.cFileName,L".")||!wcscmp(data.cFileName,L".."))continue;
 index=SendMessageW(list,LB_ADDSTRING,0,(LPARAM)data.cFileName);
 if(index>=0)SendMessageW(list,LB_SETITEMDATA,index,(LPARAM)data.dwFileAttributes);
 }while(FindNextFileW(f,&data));if(GetLastError()!=ERROR_NO_MORE_FILES)MessageBoxW(h,L"Directory listing incomplete",L"Lin-Win Files",MB_OK|MB_ICONWARNING);FindClose(f);
}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l){
 wchar_t path[MAX_PATH],name[MAX_PATH];LRESULT index;
 switch(m){
 case WM_CREATE:
 tabbar=CreateWindowW(WC_TABCONTROLW,L"",WS_CHILD|WS_VISIBLE|WS_TABSTOP,8,4,650,28,h,(HMENU)(INT_PTR)20,NULL,NULL);
 {TCITEMW item={0};item.mask=TCIF_TEXT;item.pszText=L"Tab 1";if(tabbar)TabCtrl_InsertItem(tabbar,0,&item);}
 address=CreateWindowExW(WS_EX_CLIENTEDGE,L"EDIT",L"",WS_CHILD|WS_VISIBLE|WS_TABSTOP|ES_AUTOHSCROLL,8,36,420,26,h,(HMENU)(INT_PTR)10,NULL,NULL);
 list=CreateWindowW(L"LISTBOX",NULL,WS_CHILD|WS_VISIBLE|WS_VSCROLL|WS_TABSTOP|LBS_NOTIFY|LBS_SORT,8,180,600,300,h,(HMENU)(INT_PTR)11,NULL,NULL);
 if(!address||!list||!CreateWindowW(L"BUTTON",L"Go",WS_CHILD|WS_VISIBLE|WS_TABSTOP,436,36,64,26,h,(HMENU)(INT_PTR)1,NULL,NULL)||!CreateWindowW(L"BUTTON",L"Up",WS_CHILD|WS_VISIBLE|WS_TABSTOP,508,36,64,26,h,(HMENU)(INT_PTR)2,NULL,NULL))return -1;
 namebox=CreateWindowW(L"EDIT",L"",WS_CHILD|WS_VISIBLE|WS_BORDER|WS_TABSTOP,8,68,240,24,h,NULL,NULL,NULL);
 filterbox=CreateWindowW(L"EDIT",L"",WS_CHILD|WS_VISIBLE|WS_BORDER|WS_TABSTOP,260,68,240,24,h,NULL,NULL,NULL);
 {const wchar_t *labels[]={L"New folder",L"Rename",L"Copy",L"Cut",L"Paste",L"Recycle",L"Properties",L"Open",L"Filter",L"New tab",L"Recycle Bin",L"Cancel transfer",L"Close tab",L"Text preview"};int k;
 for(k=0;k<14;k++)if(!CreateWindowW(L"BUTTON",labels[k],WS_CHILD|WS_VISIBLE|WS_TABSTOP,8+(k%6)*108,96+(k/6)*26,104,24,h,(HMENU)(INT_PTR)(30+k),NULL,NULL))return -1;}
 if(!namebox||!filterbox||!tabbar)return -1;
 {UINT n=GetWindowsDirectoryW(path,MAX_PATH);if(n&&n<MAX_PATH)browse(h,path);}return 0;
 case WM_SIZE:if(list)MoveWindow(list,8,180,LOWORD(l)>16?LOWORD(l)-16:0,HIWORD(l)>188?HIWORD(l)-188:0,TRUE);return 0;
 case WM_NOTIFY:
 if(((NMHDR*)l)->idFrom==20&&((NMHDR*)l)->code==TCN_SELCHANGE){int t=TabCtrl_GetCurSel(tabbar);if(t>=0&&t<tabcount){active=t;wcscpy_s(path,MAX_PATH,tabs[t]);browse(h,path);}}return 0;
 case TRANSFER_PROGRESS:if(busy){wchar_t title[80];_snwprintf_s(title,80,_TRUNCATE,L"Lin-Win Files - %u%%",(unsigned)w);SetWindowTextW(h,title);}return 0;
 case TRANSFER_DONE:SetWindowTextW(h,L"Lin-Win Files");busy=FALSE;if(w&&l)copied[0]=0;if(!w)error(h);wcscpy_s(path,MAX_PATH,current);browse(h,path);return 0;
 case WM_CLOSE:if(busy){MessageBoxW(h,L"Wait for the transfer to finish.",L"Lin-Win Files",MB_OK);return 0;}break;
 case WM_COMMAND:
 if(LOWORD(w)>=30&&LOWORD(w)<=43){
 int id=LOWORD(w);wchar_t dst[MAX_PATH];BOOL sel=selected(path);
 if(id==41){InterlockedExchange(&cancel_transfer,1);return 0;}
 if(busy)return 0;
 if(id==42&&tabcount>1){int k;TabCtrl_DeleteItem(tabbar,active);for(k=active;k<tabcount-1;k++)wcscpy_s(tabs[k],MAX_PATH,tabs[k+1]);tabcount--;if(active>=tabcount)active=tabcount-1;TabCtrl_SetCurSel(tabbar,active);wcscpy_s(path,MAX_PATH,tabs[active]);browse(h,path);return 0;}
 if(id==43&&sel){text_preview(h,path);return 0;}
 if(id==30||id==31){GetWindowTextW(namebox,name,MAX_PATH);if(!valid_name(name)||!join(dst,current,name)){error(h);return 0;}if(id==30?!CreateDirectoryW(dst,NULL):(!sel||!MoveFileW(path,dst)))error(h);}
 if((id==32||id==33)&&sel){DWORD attr=GetFileAttributesW(path);if(attr==INVALID_FILE_ATTRIBUTES||(attr&(FILE_ATTRIBUTE_DIRECTORY|FILE_ATTRIBUTE_REPARSE_POINT))){error(h);return 0;}wcscpy_s(copied,MAX_PATH,path);cut=id==33;}
 if(id==34&&copied[0]){const wchar_t *base=wcsrchr(copied,L'\\');Transfer *t;HANDLE thread;if(!base||!join(dst,current,base+1)||GetFileAttributesW(dst)!=INVALID_FILE_ATTRIBUTES){error(h);return 0;}t=HeapAlloc(GetProcessHeap(),HEAP_ZERO_MEMORY,sizeof(*t));if(!t){error(h);return 0;}t->window=h;t->move=cut;wcscpy_s(t->src,MAX_PATH,copied);wcscpy_s(t->dst,MAX_PATH,dst);InterlockedExchange(&cancel_transfer,0);busy=TRUE;thread=CreateThread(NULL,0,transfer_worker,t,0,NULL);if(!thread){busy=FALSE;HeapFree(GetProcessHeap(),0,t);error(h);}else CloseHandle(thread);return 0;}
 if(id==35&&sel)recycle(h,path);
 if(id==36&&sel)preview(h,path);
 if(id==37&&sel&&MessageBoxW(h,L"Open the selected item with its registered application? Only open trusted files.",L"Lin-Win Files",MB_YESNO|MB_DEFBUTTON2)==IDYES){if((INT_PTR)ShellExecuteW(h,L"open",path,NULL,NULL,SW_SHOWNORMAL)<=32)error(h);}
 if(id==39&&tabcount<8){TCITEMW item={0};wchar_t title[16];_snwprintf_s(title,16,_TRUNCATE,L"Tab %d",tabcount+1);item.mask=TCIF_TEXT;item.pszText=title;if(TabCtrl_InsertItem(tabbar,tabcount,&item)>=0){wcscpy_s(tabs[tabcount],MAX_PATH,current);active=tabcount++;TabCtrl_SetCurSel(tabbar,active);}}
 if(id==40){if((INT_PTR)ShellExecuteW(h,L"open",L"shell:RecycleBinFolder",NULL,NULL,SW_SHOWNORMAL)<=32)error(h);}
 wcscpy_s(path,MAX_PATH,current);browse(h,path);return 0;}
 if(LOWORD(w)==1){if(GetWindowTextLengthW(address)<MAX_PATH){GetWindowTextW(address,path,MAX_PATH);browse(h,path);}}
 if(LOWORD(w)==2&&current[0]&&_snwprintf_s(path,MAX_PATH,_TRUNCATE,L"%ls\\..",current)>=0)browse(h,path);
 if(LOWORD(w)==11&&HIWORD(w)==LBN_DBLCLK){index=SendMessageW(list,LB_GETCURSEL,0,0);if(index>=0&&(SendMessageW(list,LB_GETITEMDATA,index,0)&FILE_ATTRIBUTE_DIRECTORY)&&SendMessageW(list,LB_GETTEXTLEN,index,0)<MAX_PATH){SendMessageW(list,LB_GETTEXT,index,(LPARAM)name);if(_snwprintf_s(path,MAX_PATH,_TRUNCATE,L"%ls%ls%ls",current,current[wcslen(current)-1]==L'\\'?L"":L"\\",name)>=0)browse(h,path);}}
 return 0;
 case WM_DESTROY:PostQuitMessage(0);return 0;
 default:break;}return DefWindowProcW(h,m,w,l);
}
int WINAPI wWinMain(HINSTANCE i,HINSTANCE p,LPWSTR c,int s){WNDCLASSW wc={0};HWND h;MSG m;BOOL r;(void)p;(void)c;InitCommonControls();wc.lpfnWndProc=proc;wc.hInstance=i;wc.lpszClassName=L"LinWinFiles";wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);if(!RegisterClassW(&wc))return 1;h=CreateWindowW(wc.lpszClassName,L"Lin-Win Files",WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,720,480,NULL,NULL,i,NULL);if(!h)return 2;ShowWindow(h,s);while((r=GetMessageW(&m,NULL,0,0))>0){if(!IsDialogMessageW(h,&m)){TranslateMessage(&m);DispatchMessageW(&m);}}return r<0?3:(int)m.wParam;}
