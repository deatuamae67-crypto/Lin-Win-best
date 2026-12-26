#define UNICODE
#define _UNICODE
#include <windows.h>
#include <wchar.h>
#include <shellapi.h>
#include <shlobj.h>
#include "filename.h"
#include "preview.h"
#include <commctrl.h>
#include <string.h>
#include "linwin_text.h"
#include "navigation.h"
enum { ID_BACK = 3, ID_FORWARD, ID_DRIVES };
static HWND drives, status_line;
static LWHistory tabs[LW_NAV_TABS];
static HWND address,list;
static wchar_t current[MAX_PATH], copied[MAX_PATH];
static HWND namebox, filterbox, tabbar;
static int cut, tabcount=1, active;
static BOOL busy;
static int pending;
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
 return base[0]&&lw_format(out,MAX_PATH,L"%ls%ls%ls",base,base[wcslen(base)-1]==L'\\'?L"":L"\\",name)>=0;
}
static BOOL selected(wchar_t *out){
 wchar_t n[MAX_PATH];LRESULT i=SendMessageW(list,LB_GETCURSEL,0,0),len;
 if(i<0)return FALSE;
 len=SendMessageW(list,LB_GETTEXTLEN,i,0);if(len<0||len>=MAX_PATH)return FALSE;
 SendMessageW(list,LB_GETTEXT,i,(LPARAM)n);return join(out,current,n);
}
static void error(HWND h){MessageBoxW(h,L"Operation failed or is unsupported.",L"Lin-Win Files",MB_OK|MB_ICONERROR);}
static void preview(HWND h,const wchar_t *path){
 wchar_t info[512];WIN32_FILE_ATTRIBUTE_DATA d;
 if(!GetFileAttributesExW(path,GetFileExInfoStandard,&d)){error(h);return;}
 lw_format(info,512,L"%ls\nSize: %llu bytes\nAttributes: 0x%08lX",path,((unsigned long long)d.nFileSizeHigh<<32)|d.nFileSizeLow,d.dwFileAttributes);
 MessageBoxW(h,info,L"File properties",MB_OK);
}
static void text_preview(HWND h,const wchar_t *path)
{
    unsigned char bytes[4099];
    wchar_t out[4097];
    size_t used, offset;
    DWORD n=0, attr=GetFileAttributesW(path);
    int chars;
    HANDLE file;
    if (attr==INVALID_FILE_ATTRIBUTES || (attr & (FILE_ATTRIBUTE_DIRECTORY|FILE_ATTRIBUTE_REPARSE_POINT))) {
        error(h);
        return;
    }
    file=CreateFileW(path,GENERIC_READ,FILE_SHARE_READ,NULL,OPEN_EXISTING,FILE_ATTRIBUTE_NORMAL,NULL);
    if (file==INVALID_HANDLE_VALUE) { error(h); return; }
    if (!ReadFile(file,bytes,sizeof bytes,&n,NULL)) { CloseHandle(file); error(h); return; }
    CloseHandle(file);
    if (!lw_preview_length(bytes,n,4096,&used)) {
        MessageBoxW(h,L"Expected UTF-8 text. Binary data or invalid encoding detected.",L"Preview",MB_OK);
        return;
    }
    offset = used>=3 && !memcmp(bytes,"\xef\xbb\xbf",3) ? 3 : 0;
    chars = used > offset ? MultiByteToWideChar(CP_UTF8,MB_ERR_INVALID_CHARS,
            (const char*)bytes+offset,(int)(used-offset),out,4096) : 0;
    if (used > offset && !chars) { error(h); return; }
    out[chars]=0;
    MessageBoxW(h,out,used<n ? L"UTF-8 preview (truncated)" : L"UTF-8 preview",MB_OK);
}

static void recycle(HWND h,const wchar_t *path){
 wchar_t from[MAX_PATH+1]={0};SHFILEOPSTRUCTW op={0};
 if(MessageBoxW(h,L"Request moving this item to the Recycle Bin? Some volumes may not support recovery.",L"Lin-Win Files",MB_YESNO|MB_DEFBUTTON2|MB_ICONWARNING)!=IDYES)return;
 lw_copy(from,MAX_PATH+1,path);op.hwnd=h;op.wFunc=FO_DELETE;op.pFrom=from;op.fFlags=FOF_ALLOWUNDO|FOF_WANTNUKEWARNING;
 if(SHFileOperationW(&op)||op.fAnyOperationsAborted)error(h);
}

static void remember_view(void)
{
    LWLocation *here = lw_nav_at(&tabs[active], 0);
    LRESULT index, len;
    if (!here) return;
    here->top = (int)SendMessageW(list, LB_GETTOPINDEX, 0, 0);
    here->selection[0] = 0;
    index = SendMessageW(list, LB_GETCURSEL, 0, 0);
    if (index < 0) return;
    len = SendMessageW(list, LB_GETTEXTLEN, index, 0);
    if (len >= 0 && len < MAX_PATH)
        SendMessageW(list, LB_GETTEXT, index, (LPARAM)here->selection);
}

static void show_status(void)
{
    wchar_t text[MAX_PATH + 96], path[MAX_PATH];
    int count = (int)SendMessageW(list, LB_GETCOUNT, 0, 0);
    WIN32_FILE_ATTRIBUTE_DATA data;
    if (selected(path) && GetFileAttributesExW(path, GetFileExInfoStandard, &data)) {
        const wchar_t *base = wcsrchr(path, L'\\');
        if (data.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY)
            lw_format(text, MAX_PATH + 96, L"%d shown    Folder    %ls", count, base ? base+1 : path);
        else
            lw_format(text, MAX_PATH + 96, L"%d shown    %llu bytes    %ls", count,
                      ((unsigned long long)data.nFileSizeHigh << 32) | data.nFileSizeLow, base ? base+1 : path);
    } else {
        lw_format(text, MAX_PATH + 96, L"%d shown    Alt+Left / Right    Alt+Up    Ctrl+L    Ctrl+F", count);
    }
    SetWindowTextW(status_line, text);
}

static void show_drives(void)
{
    DWORD mask = GetLogicalDrives();
    wchar_t drive[] = L"A:\\";
    int i, selected_drive = -1;
    SendMessageW(drives, CB_RESETCONTENT, 0, 0);
    for (i = 0; i < 26; ++i) {
        if (mask & (1UL << i)) {
            int row;
            drive[0] = (wchar_t)(L'A' + i);
            row = (int)SendMessageW(drives, CB_ADDSTRING, 0, (LPARAM)drive);
            if ((current[0] == drive[0] || current[0] == drive[0] + 32) && current[1] == L':')
                selected_drive = row;
        }
    }
    SendMessageW(drives, CB_SETCURSEL, (WPARAM)selected_drive, 0);
}

static void show_location(HWND h)
{
    TCITEMW tab = {0};
    wchar_t title[MAX_PATH+32];
    wchar_t *base = wcsrchr(current, L'\\');
    tab.mask = TCIF_TEXT;
    tab.pszText = base && base[1] ? base + 1 : current;
    TabCtrl_SetItem(tabbar, active, &tab);
    TabCtrl_SetCurSel(tabbar, active);
    SetWindowTextW(address, current);
    if (!busy && lw_format(title, MAX_PATH+32, L"Lin-Win Files - %ls", current) >= 0)
        SetWindowTextW(h, title);
    EnableWindow(GetDlgItem(h, ID_BACK), lw_nav_at(&tabs[active], -1) != NULL);
    EnableWindow(GetDlgItem(h, ID_FORWARD), lw_nav_at(&tabs[active], 1) != NULL);
    EnableWindow(GetDlgItem(h, 39), tabcount < LW_NAV_TABS);
    EnableWindow(GetDlgItem(h, 42), tabcount > 1);
    show_drives();
    show_status();
}

static BOOL matches(const wchar_t *name, const wchar_t *upper_filter)
{
    wchar_t upper[MAX_PATH];
    if (!upper_filter[0]) return TRUE;
    if (lw_copy(upper, MAX_PATH, name)) return FALSE;
    CharUpperBuffW(upper, (DWORD)wcslen(upper));
    return wcsstr(upper, upper_filter) != NULL;
}

/* Probe first. No failed path, missing removable drive or inaccessible
 * history entry can switch the active tab or discard a good listing. */
static BOOL open_view(HWND h, int target, int step, const wchar_t *path, BOOL clear_filter)
{
    wchar_t full[MAX_PATH], pattern[MAX_PATH], upper[MAX_PATH];
    LWHistory *history = &tabs[target];
    LWLocation *view = lw_nav_at(history, 0);
    WIN32_FIND_DATAW data;
    HANDLE find;
    BOOL fresh = FALSE, incomplete = FALSE;
    int offset = step;
    if (path) {
        DWORD n;
        if (!*path) goto unavailable;
        n = GetFullPathNameW(path, MAX_PATH, full, NULL);
        if (!n || n >= MAX_PATH) goto unavailable;
        while (n > 3 && full[n-1] == L'\\') full[--n] = 0;
        fresh = !view || lstrcmpiW(full, view->path) != 0;
    }
    for (;;) {
        DWORD attrs;
        if (!path) {
            view = lw_nav_at(history, offset);
            if (!view) goto unavailable;
            lw_copy(full, MAX_PATH, view->path);
        }
        attrs = GetFileAttributesW(full);
        if (attrs != INVALID_FILE_ATTRIBUTES && (attrs & FILE_ATTRIBUTE_DIRECTORY) &&
            join(pattern, full, L"*")) {
            find = FindFirstFileW(pattern, &data);
            if (find != INVALID_HANDLE_VALUE || GetLastError() == ERROR_FILE_NOT_FOUND) break;
        }
        if (!step) goto unavailable;
        offset += step;
    }
    remember_view();
    if (fresh) view = lw_nav_visit(history, full);
    else if (offset) view = lw_nav_seek(history, offset);
    if (!view) {
        if (find != INVALID_HANDLE_VALUE) FindClose(find);
        goto unavailable;
    }
    if (target == active && !fresh && !offset && !clear_filter) {
        GetWindowTextW(filterbox, upper, MAX_PATH);
        if (wcscmp(view->filter, upper)) {
            lw_copy(view->filter, MAX_PATH, upper);
            view->top = 0;
            view->selection[0] = 0;
        }
    } else {
        pending = 0;
        SetWindowTextW(namebox, L"");
    }
    if (clear_filter) view->filter[0] = 0;
    active = target;
    lw_copy(current, MAX_PATH, view->path);
    SetWindowTextW(filterbox, view->filter);
    lw_copy(upper, MAX_PATH, view->filter);
    CharUpperBuffW(upper, (DWORD)wcslen(upper));
    SendMessageW(list, WM_SETREDRAW, FALSE, 0);
    SendMessageW(list, LB_RESETCONTENT, 0, 0);
    if (find != INVALID_HANDLE_VALUE) {
        do {
            LRESULT index;
            if (!wcscmp(data.cFileName, L".") || !wcscmp(data.cFileName, L"..") ||
                !matches(data.cFileName, upper)) continue;
            index = SendMessageW(list, LB_ADDSTRING, 0, (LPARAM)data.cFileName);
            if (index < 0 || SendMessageW(list, LB_SETITEMDATA, index,
                                          (LPARAM)data.dwFileAttributes) == LB_ERR) {
                incomplete = TRUE;
                break;
            }
        } while (FindNextFileW(find, &data));
        if (GetLastError() != ERROR_NO_MORE_FILES) incomplete = TRUE;
        FindClose(find);
    }
    if (view->top > 0) SendMessageW(list, LB_SETTOPINDEX, view->top, 0);
    if (view->selection[0]) {
        LRESULT row = SendMessageW(list, LB_FINDSTRINGEXACT, (WPARAM)-1, (LPARAM)view->selection);
        if (row >= 0) SendMessageW(list, LB_SETCURSEL, row, 0);
    }
    SendMessageW(list, WM_SETREDRAW, TRUE, 0);
    InvalidateRect(list, NULL, TRUE);
    show_location(h);
    if (incomplete)
        MessageBoxW(h,L"Directory listing incomplete",L"Lin-Win Files",MB_OK|MB_ICONWARNING);
    return TRUE;
unavailable:
    TabCtrl_SetCurSel(tabbar, active);
    SetWindowTextW(address, current);
    show_drives();
    MessageBoxW(h,L"Directory unavailable",L"Lin-Win Files",MB_OK|MB_ICONERROR);
    return FALSE;
}

static void browse(HWND h, const wchar_t *path)
{
    if (open_view(h, active, 0, path, FALSE)) SetFocus(list);
}

static void new_tab(HWND h)
{
    TCITEMW tab = {0};
    LWLocation *from = lw_nav_at(&tabs[active], 0);
    LWHistory *next;
    if (tabcount >= LW_NAV_TABS || !from) return;
    remember_view();
    next = &tabs[tabcount];
    ZeroMemory(next, sizeof *next);
    next->items[0] = *from;
    next->count = 1;
    tab.mask = TCIF_TEXT;
    tab.pszText = current;
    if (TabCtrl_InsertItem(tabbar, tabcount, &tab) < 0) { error(h); return; }
    ++tabcount;
    if (!open_view(h, tabcount-1, 0, NULL, FALSE)) {
        --tabcount;
        TabCtrl_DeleteItem(tabbar, tabcount);
    }
    SetFocus(list);
}

static void close_tab(HWND h)
{
    int old = active, k;
    if (tabcount < 2) return;
    if (!open_view(h, old+1 < tabcount ? old+1 : old-1, 0, NULL, FALSE)) return;
    if (!TabCtrl_DeleteItem(tabbar, old)) { error(h); return; }
    for (k = old; k < tabcount-1; ++k) tabs[k] = tabs[k+1];
    --tabcount;
    if (active > old) --active;
    show_location(h);
    SetFocus(list);
}

static void home(HWND h)
{
    wchar_t path[MAX_PATH];
    if (SUCCEEDED(SHGetFolderPathW(NULL, CSIDL_PERSONAL, NULL, 0, path)) &&
        GetFileAttributesW(path) != INVALID_FILE_ATTRIBUTES) {
        if (open_view(h, active, 0, path, TRUE)) SetFocus(list);
    } else {
        UINT n = GetWindowsDirectoryW(path, MAX_PATH);
        if (n && n < MAX_PATH && open_view(h, active, 0, path, TRUE)) SetFocus(list);
    }
}

static void new_document(HWND h)
{
    wchar_t path[MAX_PATH], name[MAX_PATH], editor[MAX_PATH], cmd[2*MAX_PATH+8];
    HANDLE file;
    STARTUPINFOW si = {0};
    PROCESS_INFORMATION pi;
    UINT n = GetSystemDirectoryW(editor, MAX_PATH);
    if (!n || n >= MAX_PATH - 12 || !current[0]) { error(h); return; }
    lw_copy(editor + n, MAX_PATH - n, L"\\notepad.exe");
    GetWindowTextW(namebox, name, MAX_PATH);
    if (!lw_valid_name(name)) {
        MessageBoxW(h,L"Enter a valid document name in the first field.",L"New text file",MB_OK);
        SetFocus(namebox);
        return;
    }
    n = (UINT)wcslen(name);
    if ((n < 4 || lstrcmpiW(name+n-4,L".txt")) &&
        lw_copy(name+n,MAX_PATH-n,L".txt")) { error(h); return; }
    if (!join(path,current,name) ||
        lw_format(cmd,2*MAX_PATH+8,L"\"%ls\" \"%ls\"",editor,path)<0) { error(h); return; }
    file = CreateFileW(path,GENERIC_WRITE,0,NULL,CREATE_NEW,FILE_ATTRIBUTE_NORMAL,NULL);
    if (file == INVALID_HANDLE_VALUE) {
        DWORD code = GetLastError();
        MessageBoxW(h,code==ERROR_FILE_EXISTS||code==ERROR_ALREADY_EXISTS ?
                    L"Name already in use. Choose another name." :
                    L"Cannot create this file. Check the name and write access.",
                    L"New text file",MB_OK|MB_ICONWARNING);
        return;
    }
    CloseHandle(file);
    SetWindowTextW(namebox,L"");
    SetWindowTextW(filterbox,L"");
    browse(h,current);
    {
        LRESULT row = SendMessageW(list,LB_FINDSTRINGEXACT,(WPARAM)-1,(LPARAM)name);
        if (row >= 0) SendMessageW(list,LB_SETCURSEL,row,0);
        show_status();
    }
    si.cb=sizeof si;
    if (!CreateProcessW(editor,cmd,NULL,NULL,FALSE,0,NULL,NULL,&si,&pi)) {
        MessageBoxW(h,L"The file was created but Notepad could not be opened.",L"Lin-Win Files",MB_OK);
        return;
    }
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
}

static void edit_name(int action)
{
    pending=action;
    SetFocus(namebox);
    SetWindowTextW(namebox,L"");
    if (action==31) {
        wchar_t full[MAX_PATH];
        if (selected(full)) SetWindowTextW(namebox,wcsrchr(full,L'\\')+1);
    }
    SendMessageW(namebox,EM_SETSEL,0,-1);
}

static BOOL shortcut(HWND h, const MSG *m)
{
    int ctrl=GetKeyState(VK_CONTROL)<0;
    int action=0;
    if (m->message == WM_SYSKEYDOWN && (m->lParam & (1L << 29))) {
        if (m->wParam == VK_LEFT) action = ID_BACK;
        if (m->wParam == VK_RIGHT) action = ID_FORWARD;
        if (m->wParam == VK_UP) action = 2;
        if (action) {
            SendMessageW(h, WM_COMMAND, action, 0);
            return TRUE;
        }
    }
    if (m->message!=WM_KEYDOWN) return FALSE;
    if (ctrl && m->wParam=='L') {
        SetFocus(address);
        SendMessageW(address,EM_SETSEL,0,-1);
        return TRUE;
    }
    if (ctrl && m->wParam=='N') {
        edit_name(GetKeyState(VK_SHIFT)<0 ? 30 : 44);
        return TRUE;
    }
    if (ctrl && m->wParam=='F') {
        SetFocus(filterbox);
        SendMessageW(filterbox,EM_SETSEL,0,-1);
        return TRUE;
    }
    if (ctrl && m->wParam==VK_TAB && tabcount>1) {
        int next=(active+(GetKeyState(VK_SHIFT)<0 ? tabcount-1 : 1))%tabcount;
        if (open_view(h, next, 0, NULL, FALSE)) SetFocus(list);
        return TRUE;
    }
    if (m->wParam==VK_ESCAPE && m->hwnd==filterbox) {
        SetWindowTextW(filterbox,L"");
        SetFocus(list);
        action=38;
    }
    if (m->hwnd==list) {
        if (ctrl && m->wParam=='C') action=32;
        if (ctrl && m->wParam=='X') action=33;
        if (ctrl && m->wParam=='V') action=34;
        if (ctrl && m->wParam=='P') action=43;
        if (!ctrl && m->wParam==VK_BACK) action=2;
        if (!ctrl && m->wParam==VK_DELETE) action=35;
    }
    if (ctrl && m->wParam=='T') action=39;
    if (ctrl && m->wParam=='W') action=42;
    if (m->wParam==VK_F5) action=46;
    if (m->wParam==VK_F2 && m->hwnd==list) { edit_name(31); return TRUE; }
    if (m->wParam==VK_RETURN) {
        if (m->hwnd==address) action=1;
        if (m->hwnd==namebox) action=pending ? pending : 44;
        if (m->hwnd==filterbox) action=38;
        if (m->hwnd==list) {
            LRESULT index=SendMessageW(list,LB_GETCURSEL,0,0);
            if (index>=0 && (SendMessageW(list,LB_GETITEMDATA,index,0)&FILE_ATTRIBUTE_DIRECTORY)) {
                SendMessageW(h,WM_COMMAND,MAKEWPARAM(11,LBN_DBLCLK),(LPARAM)list);
                return TRUE;
            }
            action=37;
        }
    }
    if (!action) return FALSE;
    SendMessageW(h,WM_COMMAND,action,0);
    return TRUE;
}

static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l){
 wchar_t path[MAX_PATH],name[MAX_PATH];LRESULT index;
 switch(m){
 case WM_CREATE:
 tabbar=CreateWindowW(WC_TABCONTROLW,L"",WS_CHILD|WS_VISIBLE|WS_TABSTOP,8,4,650,28,h,(HMENU)(INT_PTR)20,NULL,NULL);
 {TCITEMW item={0};item.mask=TCIF_TEXT;item.pszText=L"Tab 1";if(tabbar)TabCtrl_InsertItem(tabbar,0,&item);}
 address=CreateWindowExW(WS_EX_CLIENTEDGE,L"EDIT",L"",WS_CHILD|WS_VISIBLE|WS_TABSTOP|ES_AUTOHSCROLL,198,36,380,26,h,(HMENU)(INT_PTR)10,NULL,NULL);
 list=CreateWindowW(L"LISTBOX",NULL,WS_CHILD|WS_VISIBLE|WS_VSCROLL|WS_TABSTOP|LBS_NOTIFY|LBS_SORT,8,180,600,300,h,(HMENU)(INT_PTR)11,NULL,NULL);
 if(!address||!list||!CreateWindowW(L"BUTTON",L"Go",WS_CHILD|WS_VISIBLE|WS_TABSTOP,584,36,70,26,h,(HMENU)(INT_PTR)1,NULL,NULL)||!CreateWindowW(L"BUTTON",L"Up",WS_CHILD|WS_VISIBLE|WS_TABSTOP,144,36,48,26,h,(HMENU)(INT_PTR)2,NULL,NULL))return -1;
 if (!CreateWindowW(L"BUTTON",L"Back",WS_CHILD|WS_VISIBLE|WS_TABSTOP,8,36,62,26,h,(HMENU)(INT_PTR)ID_BACK,NULL,NULL) ||
     !CreateWindowW(L"BUTTON",L"Forward",WS_CHILD|WS_VISIBLE|WS_TABSTOP,74,36,66,26,h,(HMENU)(INT_PTR)ID_FORWARD,NULL,NULL)) return -1;
 drives=CreateWindowW(L"COMBOBOX",NULL,WS_CHILD|WS_VISIBLE|WS_VSCROLL|WS_TABSTOP|CBS_DROPDOWNLIST,508,68,146,220,h,(HMENU)(INT_PTR)ID_DRIVES,NULL,NULL);
 status_line=CreateWindowW(L"STATIC",L"",WS_CHILD|WS_VISIBLE|SS_NOPREFIX|SS_PATHELLIPSIS,8,400,650,22,h,NULL,NULL,NULL);
 if (!drives || !status_line) return -1;
 namebox=CreateWindowW(L"EDIT",L"",WS_CHILD|WS_VISIBLE|WS_BORDER|WS_TABSTOP|ES_AUTOHSCROLL,8,68,240,24,h,NULL,NULL,NULL);
 filterbox=CreateWindowW(L"EDIT",L"",WS_CHILD|WS_VISIBLE|WS_BORDER|WS_TABSTOP|ES_AUTOHSCROLL,260,68,240,24,h,NULL,NULL,NULL);
 {const wchar_t *labels[]={L"New folder",L"Rename",L"Copy",L"Cut",L"Paste",L"Recycle",L"Properties",L"Open",L"Filter",L"New tab",L"Recycle Bin",L"Cancel transfer",L"Close tab",L"Text preview",L"New text file",L"Documents",L"Refresh"};int k;
 for(k=0;k<17;k++)if(!CreateWindowW(L"BUTTON",labels[k],WS_CHILD|WS_VISIBLE|WS_TABSTOP,8+(k%6)*108,96+(k/6)*26,104,24,h,(HMENU)(INT_PTR)(30+k),NULL,NULL))return -1;}
 if(!namebox||!filterbox||!tabbar)return -1;
 SendMessageW(namebox,EM_SETLIMITTEXT,MAX_PATH-1,0);
 SendMessageW(filterbox,EM_SETLIMITTEXT,MAX_PATH-1,0);
 SendMessageW(address,EM_SETLIMITTEXT,MAX_PATH-1,0);
 home(h);return 0;
 case WM_GETMINMAXINFO:
 ((MINMAXINFO *)l)->ptMinTrackSize.x=681;
 ((MINMAXINFO *)l)->ptMinTrackSize.y=300;
 return 0;
 case WM_SIZE:
 if(list && status_line && w!=SIZE_MINIMIZED){
     int width=LOWORD(l),height=HIWORD(l);
     MoveWindow(tabbar,8,4,max(1,width-16),28,TRUE);
     MoveWindow(address,198,36,max(1,width-282),26,TRUE);
     MoveWindow(GetDlgItem(h,1),width-78,36,70,26,TRUE);
     MoveWindow(list,8,180,max(1,width-16),max(1,height-208),TRUE);
     MoveWindow(status_line,8,height-25,max(1,width-16),22,TRUE);
 }
 return 0;
 case WM_NOTIFY:
 if(((NMHDR*)l)->idFrom==20&&((NMHDR*)l)->code==TCN_SELCHANGE){
     int t=TabCtrl_GetCurSel(tabbar);
     if(t>=0 && t<tabcount && t!=active) open_view(h,t,0,NULL,FALSE);
 }
 return 0;
 case TRANSFER_PROGRESS:if(busy){wchar_t title[80];lw_format(title,80,L"Lin-Win Files - %u%%",(unsigned)w);SetWindowTextW(h,title);}return 0;
 case TRANSFER_DONE:SetWindowTextW(h,L"Lin-Win Files");busy=FALSE;if(w&&l)copied[0]=0;if(!w)error(h);lw_copy(path,MAX_PATH,current);browse(h,path);return 0;
 case WM_CLOSE:if(busy){MessageBoxW(h,L"Wait for the transfer to finish.",L"Lin-Win Files",MB_OK);return 0;}break;
 case WM_COMMAND:
 if((HWND)l==namebox&&HIWORD(w)==EN_KILLFOCUS)pending=0;
 if(LOWORD(w)==11 && HIWORD(w)==LBN_SELCHANGE){show_status();return 0;}
 if(LOWORD(w)==ID_BACK || LOWORD(w)==ID_FORWARD){
     int step=LOWORD(w)==ID_BACK ? -1 : 1;
     if(lw_nav_at(&tabs[active],step) && open_view(h,active,step,NULL,FALSE))SetFocus(list);
     return 0;
 }
 if(LOWORD(w)==ID_DRIVES && HIWORD(w)==CBN_SELCHANGE){
     index=SendMessageW(drives,CB_GETCURSEL,0,0);
     if(index>=0 && SendMessageW(drives,CB_GETLBTEXT,index,(LPARAM)path)!=CB_ERR)browse(h,path);
     return 0;
 }
 if(LOWORD(w)>=30&&LOWORD(w)<=46){
 int id=LOWORD(w);wchar_t dst[MAX_PATH];BOOL sel=selected(path);
 if(id==41){InterlockedExchange(&cancel_transfer,1);return 0;}
 if(busy)return 0;
 pending=0;
 if(id==44){new_document(h);return 0;}
 if(id==45){home(h);return 0;}
 if(id==42){close_tab(h);return 0;}
 if(id==43&&sel){text_preview(h,path);return 0;}
 if(id==30||id==31){GetWindowTextW(namebox,name,MAX_PATH);if(!lw_valid_name(name)||!join(dst,current,name)){error(h);return 0;}if(id==30?!CreateDirectoryW(dst,NULL):(!sel||!MoveFileW(path,dst)))error(h);}
 if((id==32||id==33)&&sel){DWORD attr=GetFileAttributesW(path);if(attr==INVALID_FILE_ATTRIBUTES||(attr&(FILE_ATTRIBUTE_DIRECTORY|FILE_ATTRIBUTE_REPARSE_POINT))){error(h);return 0;}lw_copy(copied,MAX_PATH,path);cut=id==33;}
 if(id==34&&copied[0]){const wchar_t *base=wcsrchr(copied,L'\\');Transfer *t;HANDLE thread;if(!base||!join(dst,current,base+1)||GetFileAttributesW(dst)!=INVALID_FILE_ATTRIBUTES){error(h);return 0;}t=HeapAlloc(GetProcessHeap(),HEAP_ZERO_MEMORY,sizeof(*t));if(!t){error(h);return 0;}t->window=h;t->move=cut;lw_copy(t->src,MAX_PATH,copied);lw_copy(t->dst,MAX_PATH,dst);InterlockedExchange(&cancel_transfer,0);busy=TRUE;thread=CreateThread(NULL,0,transfer_worker,t,0,NULL);if(!thread){busy=FALSE;HeapFree(GetProcessHeap(),0,t);error(h);}else CloseHandle(thread);return 0;}
 if(id==32||id==33)return 0;
 if(id==35&&sel)recycle(h,path);
 if(id==36&&sel)preview(h,path);
 if(id==37&&sel&&MessageBoxW(h,L"Open the selected item with its registered application? Only open trusted files.",L"Lin-Win Files",MB_YESNO|MB_DEFBUTTON2)==IDYES){if((INT_PTR)ShellExecuteW(h,L"open",path,NULL,NULL,SW_SHOWNORMAL)<=32)error(h);}
 if(id==39){new_tab(h);return 0;}
 if(id==40){if((INT_PTR)ShellExecuteW(h,L"open",L"shell:RecycleBinFolder",NULL,NULL,SW_SHOWNORMAL)<=32)error(h);}
 lw_copy(path,MAX_PATH,current);browse(h,path);return 0;}
 if(LOWORD(w)==1 && GetWindowTextLengthW(address)<MAX_PATH){
     GetWindowTextW(address,path,MAX_PATH);
     if(path[0] && path[0]!=L'\\' && path[0]!=L'/' && path[1]!=L':' && current[0]){
         if(join(name,current,path))browse(h,name);else error(h);
     } else browse(h,path);
 }
 if(LOWORD(w)==2&&current[0]&&lw_format(path,MAX_PATH,L"%ls\\..",current)>=0)browse(h,path);
 if(LOWORD(w)==11&&HIWORD(w)==LBN_DBLCLK){index=SendMessageW(list,LB_GETCURSEL,0,0);if(index>=0&&(SendMessageW(list,LB_GETITEMDATA,index,0)&FILE_ATTRIBUTE_DIRECTORY)&&SendMessageW(list,LB_GETTEXTLEN,index,0)<MAX_PATH){SendMessageW(list,LB_GETTEXT,index,(LPARAM)name);if(lw_format(path,MAX_PATH,L"%ls%ls%ls",current,current[wcslen(current)-1]==L'\\'?L"":L"\\",name)>=0)browse(h,path);}}
 return 0;
 case WM_DESTROY:PostQuitMessage(0);return 0;
 default:break;}return DefWindowProcW(h,m,w,l);
}
int WINAPI wWinMain(HINSTANCE i,HINSTANCE p,LPWSTR c,int s){WNDCLASSW wc={0};HWND h;MSG m;BOOL r;(void)p;(void)c;InitCommonControls();wc.lpfnWndProc=proc;wc.hInstance=i;wc.lpszClassName=L"LinWinFiles";wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);if(!RegisterClassW(&wc))return 1;h=CreateWindowW(wc.lpszClassName,L"Lin-Win Files",WS_OVERLAPPEDWINDOW,max(0,(GetSystemMetrics(SM_CXSCREEN)-720)/2),max(0,(GetSystemMetrics(SM_CYSCREEN)-480)/2),720,480,NULL,NULL,i,NULL);if(!h)return 2;ShowWindow(h,s);while((r=GetMessageW(&m,NULL,0,0))>0){if(!shortcut(h,&m)&&!IsDialogMessageW(h,&m)){TranslateMessage(&m);DispatchMessageW(&m);}}return r<0?3:(int)m.wParam;}
