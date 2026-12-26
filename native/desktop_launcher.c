#define UNICODE
#define _UNICODE
#include <windows.h>
#include "linwin_text.h"

enum { APP = 100, START = 200, SEARCH, LANGUAGE, TASKS, TIMER, HEADER = 78, FOOTER = 45 };
typedef struct {
    const wchar_t *exe, *en, *pt;
    COLORREF color;
    HWND button;
    HANDLE process;
    DWORD pid;
    BOOL system;
} App;

#define TILE(exe, en, pt, color) {L##exe L".exe", L##en, L##pt, color, NULL, NULL, 0, FALSE}
#define SYSTEM_TILE(exe, en, pt, color) {L##exe L".exe", L##en, L##pt, color, NULL, NULL, 0, TRUE}
#define BLUE RGB(0,98,165)
#define TEAL RGB(0,110,115)
#define INDIGO RGB(70,69,154)
#define SLATE RGB(44,76,108)
#define INK RGB(18,34,52)
#define WHITE RGB(255,255,255)

static App apps[] = {
    TILE("file-browser", "Files", "Ficheiros", BLUE),
    TILE("control-center", "Settings", "Defini\u00e7\u00f5es", BLUE),
    TILE("process-viewer", "Processes", "Processos", TEAL),
    TILE("application-manager", "Applications", "Aplica\u00e7\u00f5es", INDIGO),
    TILE("network-viewer", "Network", "Rede", TEAL),
    TILE("audio-manager", "Audio", "Som", INDIGO),
    TILE("storage-viewer", "Storage", "Armazenamento", SLATE),
    TILE("device-viewer", "Devices", "Dispositivos", BLUE),
    TILE("system-panel", "System", "Sistema", BLUE),
    TILE("security-panel", "Security", "Seguran\u00e7a", TEAL),
    TILE("service-viewer", "Services", "Servi\u00e7os", SLATE),
    TILE("power-manager", "Power", "Energia", SLATE),
    SYSTEM_TILE("notepad", "Notepad", "Bloco de notas", TEAL),
    SYSTEM_TILE("calc", "Calculator", "Calculadora", BLUE),
    SYSTEM_TILE("mspaint", "Paint", "Pintura", INDIGO)
};
enum { COUNT = sizeof apps / sizeof apps[0] };
static HWND search, start, language, tasks;
static HFONT heading, normal;
static BOOL pt;
static int first;
static wchar_t clockText[40];

static const wchar_t *label(int i) { return pt ? apps[i].pt : apps[i].en; }

static void refresh_tasks(HWND h)
{
    int i;
    for (i = 0; i < COUNT; i++) {
        App *a = apps + i;
        if (a->process && WaitForSingleObject(a->process, 0) != WAIT_TIMEOUT) {
            CloseHandle(a->process);
            a->process = NULL;
            a->pid = 0;
            InvalidateRect(a->button, NULL, FALSE);
        }
    }
    {
        SYSTEMTIME t;
        RECT r;
        GetLocalTime(&t);
        lw_format(clockText, 40, L"%02u/%02u/%04u    %02u:%02u:%02u",
                  (unsigned)t.wDay, (unsigned)t.wMonth, (unsigned)t.wYear,
                  (unsigned)t.wHour, (unsigned)t.wMinute, (unsigned)t.wSecond);
        GetClientRect(h, &r);
        r.top = r.bottom - FOOTER;
        InvalidateRect(h, &r, FALSE);
    }
}

static BOOL CALLBACK activate(HWND window, LPARAM data)
{
    DWORD pid = 0;
    GetWindowThreadProcessId(window, &pid);
    if (pid != (DWORD)data || !IsWindowVisible(window) || GetWindow(window, GW_OWNER))
        return TRUE;
    if (IsIconic(window)) ShowWindowAsync(window, SW_RESTORE);
    SetForegroundWindow(GetLastActivePopup(window));
    return FALSE;
}

static void launch(HWND h, int index)
{
    App *a;
    wchar_t path[32768], *tail;
    STARTUPINFOW si = {0};
    PROCESS_INFORMATION pi = {0};
    DWORD n, attributes;
    if (index < 0 || index >= COUNT) return;
    refresh_tasks(h);
    a = &apps[index];
    if (a->process) {
        EnumWindows(activate, (LPARAM)a->pid);
        return;
    }
    if (a->system) {
        n = GetSystemDirectoryW(path, 32768);
        if (!n || n >= 32767) goto fail;
        path[n++] = L'\\';
        if (lw_copy(path + n, 32768 - n, a->exe)) goto fail;
    } else {
        n = GetModuleFileNameW(NULL, path, 32768);
        if (!n || n >= 32768) goto fail;
        tail = wcsrchr(path, L'\\');
        if (!tail || lw_copy(tail + 1, 32768 - (size_t)(tail + 1 - path), a->exe)) goto fail;
    }
    attributes = GetFileAttributesW(path);
    if (attributes == INVALID_FILE_ATTRIBUTES ||
        (attributes & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT))) goto fail;
    si.cb = sizeof si;
    if (!CreateProcessW(path, NULL, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) goto fail;
    CloseHandle(pi.hThread);
    a->process = pi.hProcess;
    a->pid = pi.dwProcessId;
    InvalidateRect(a->button, NULL, FALSE);
    return;
fail:
    MessageBoxW(h, pt ? L"N\u00e3o foi poss\u00edvel abrir a aplica\u00e7\u00e3o."
                      : L"Unable to open the application.", label(index), MB_OK | MB_ICONERROR);
}

static BOOL matches(const wchar_t *name, const wchar_t *query)
{
    int n = lstrlenW(query);
    if (!n) return TRUE;
    for (; *name; ++name)
        if (CompareStringW(LOCALE_USER_DEFAULT, NORM_IGNORECASE | NORM_IGNORENONSPACE,
                           name, min(n, lstrlenW(name)), query, n) == CSTR_EQUAL) return TRUE;
    return FALSE;
}

static void layout(HWND h)
{
    RECT r;
    int w, b, i, shown = 0;
    wchar_t query[80];
    if (!language || !tasks) return;
    GetClientRect(h, &r);
    w = (r.right - 32) / 3;
    b = (r.bottom - HEADER - FOOTER - 4) / ((COUNT + 2) / 3);
    GetWindowTextW(search, query, 80);
    MoveWindow(search, 195, 25, max(24, r.right - 285), 28, TRUE);
    MoveWindow(language, r.right - 76, 25, 55, 28, TRUE);
    MoveWindow(start, 18, r.bottom - 36, 98, 28, TRUE);
    MoveWindow(tasks, 124, r.bottom - 36, 112, 28, TRUE);
    first = -1;
    for (i = 0; i < COUNT; i++) {
        App *a = &apps[i];
        BOOL show = matches(a->en, query) || matches(a->pt, query);
        if (show) {
            if (first < 0) first = i;
            MoveWindow(a->button, 18 + (shown % 3) * w, HEADER + (shown / 3) * b,
                       max(1, w - 5), max(1, b - 5), TRUE);
            shown++;
        }
        ShowWindow(a->button, show ? SW_SHOWNA : SW_HIDE);
    }
    InvalidateRect(h, NULL, TRUE);
}

static const wchar_t preferences[] = L"Software\\LinWin\\Desktop";

static BOOL load_language(void)
{
    HKEY key;
    DWORD type, value, bytes = sizeof(value);
    if (RegOpenKeyExW(HKEY_CURRENT_USER, preferences, 0, KEY_QUERY_VALUE, &key) == ERROR_SUCCESS) {
        LONG status = RegQueryValueExW(key, L"Portuguese", NULL, &type, (BYTE *)&value, &bytes);
        RegCloseKey(key);
        if (status == ERROR_SUCCESS && type == REG_DWORD && bytes == sizeof(value) && value <= 1)
            return (BOOL)value;
    }
    return PRIMARYLANGID(GetUserDefaultLangID()) == LANG_PORTUGUESE;
}

static void save_language(void)
{
    HKEY key;
    DWORD value = (DWORD)pt;
    if (RegCreateKeyExW(HKEY_CURRENT_USER, preferences, 0, NULL, 0, KEY_SET_VALUE,
                        NULL, &key, NULL) == ERROR_SUCCESS) {
        RegSetValueExW(key, L"Portuguese", 0, REG_DWORD, (const BYTE *)&value, sizeof(value));
        RegCloseKey(key);
    }
}

static void translate(HWND h)
{
    int i;
    SetWindowTextW(start, pt ? L"&Iniciar" : L"&Start");
    SetWindowTextW(language, pt ? L"EN" : L"PT");
    SetWindowTextW(tasks, pt ? L"&Janelas   F8" : L"&Windows   F8");
    for (i = 0; i < COUNT; ++i) SetWindowTextW(apps[i].button, label(i));
    layout(h);
    RedrawWindow(h, NULL, NULL, RDW_INVALIDATE | RDW_ALLCHILDREN);
}

static void fill(HDC dc, RECT r, COLORREF color)
{
    HBRUSH brush = CreateSolidBrush(color);
    if (brush) {
        FillRect(dc, &r, brush);
        DeleteObject(brush);
    }
}

static void icon(HDC dc, int i, int x, int y)
{
    HPEN pen = CreatePen(PS_SOLID, 2, WHITE);
    int saved = SaveDC(dc);
    if (saved && pen) {
        SetViewportOrgEx(dc, x, y, NULL);
        SelectObject(dc, pen);
        SelectObject(dc, GetStockObject(HOLLOW_BRUSH));
        switch (i) {
        case 0: {
            POINT folder[] = {{1,22},{1,4},{10,4},{13,8},{25,8},{25,22},{1,22},{1,11},{25,11}};
            Polyline(dc, folder, 9); break;
        }
        case 1: case 10: {
            int k;
            for (k = 0; k < 3; k++) {
                int row = 5 + 8*k, pin = k == 1 ? 18 : 8;
                MoveToEx(dc, 1, row, NULL); LineTo(dc, 25, row);
                Rectangle(dc, pin-2, row-2, pin+3, row+3);
            }
            break;
        }
        case 2: {
            POINT graph[] = {{1,14},{6,14},{10,3},{15,23},{19,11},{22,14},{26,14}};
            Polyline(dc, graph, 7); break;
        }
        case 3: {
            int k;
            for (k = 0; k < 4; k++)
                Rectangle(dc, 2 + 13*(k%2), 2 + 13*(k/2), 11 + 13*(k%2), 11 + 13*(k/2));
            break;
        }
        case 4:
            Rectangle(dc, 9,1,18,8); Rectangle(dc, 1,17,10,24); Rectangle(dc, 17,17,26,24);
            MoveToEx(dc, 13,8,NULL); LineTo(dc, 13,13);
            MoveToEx(dc, 5,17,NULL); LineTo(dc, 5,12); LineTo(dc, 21,12); LineTo(dc, 21,17);
            break;
        case 5: {
            POINT speaker[] = {{2,9},{7,9},{14,3},{14,23},{7,17},{2,17},{2,9}};
            Polyline(dc, speaker, 7); Arc(dc, 8,6,21,20,20,20,20,6);
            Arc(dc, 4,1,26,25,24,24,24,1); break;
        }
        case 6:
            Rectangle(dc, 1,4,26,13); Rectangle(dc, 1,13,26,22);
            MoveToEx(dc, 5,8,NULL); LineTo(dc, 9,8); MoveToEx(dc, 5,17,NULL); LineTo(dc, 9,17);
            break;
        case 7: case 8:
            Rectangle(dc, 1,3,26,19); MoveToEx(dc, 13,19,NULL); LineTo(dc, 13,23);
            MoveToEx(dc, 6,23,NULL); LineTo(dc, 21,23);
            if (i == 8) { MoveToEx(dc, 13,9,NULL); LineTo(dc, 13,15); SetPixel(dc, 13,6,WHITE); }
            break;
        case 9: {
            POINT shield[] = {{13,1},{24,5},{22,16},{13,24},{4,16},{2,5},{13,1}};
            Polyline(dc, shield, 7); MoveToEx(dc, 8,11,NULL); LineTo(dc, 12,15); LineTo(dc, 18,8);
            break;
        }
        case 12: {
            int k;
            Rectangle(dc, 4,2,23,25);
            for (k = 7; k < 23; k += 5) { MoveToEx(dc, 8,k,NULL); LineTo(dc, 19,k); }
            break;
        }
        case 13: {
            int k;
            Rectangle(dc, 3,1,24,25);
            Rectangle(dc, 7,5,20,11);
            for (k = 0; k < 6; ++k) {
                MoveToEx(dc, 7 + 5*(k%3), 15 + 5*(k/3), NULL);
                LineTo(dc, 10 + 5*(k%3), 15 + 5*(k/3));
            }
            break;
        }
        case 14: {
            POINT pencil[] = {{2,24},{4,17},{20,1},{25,6},{9,22},{2,24}};
            Polyline(dc, pencil, 6);
            MoveToEx(dc, 16,5,NULL); LineTo(dc, 21,10);
            MoveToEx(dc, 4,17,NULL); LineTo(dc, 9,22);
            break;
        }
        case 11:
            Arc(dc, 2,3,25,25,5,1,21,1); MoveToEx(dc, 13,1,NULL); LineTo(dc, 13,14);
            break;
        }
    }
    if (saved) RestoreDC(dc, saved);
    if (pen) DeleteObject(pen);
}

static void paint_tile(const DRAWITEMSTRUCT *d)
{
    int i = (int)d->CtlID - APP, saved;
    RECT r = d->rcItem, text = r;
    HDC dc = d->hDC;
    if (i < 0 || i >= COUNT) return;
    saved = SaveDC(dc);
    if (!saved) return;
    fill(dc, r, (d->itemState & ODS_SELECTED) ? INK : apps[i].color);
    icon(dc, i, 13, (r.bottom - 26) / 2);
    text.left += 50;
    text.right -= 6;
    SetBkMode(dc, TRANSPARENT);
    SetTextColor(dc, WHITE);
    SelectObject(dc, normal);
    DrawTextW(dc, label(i), -1, &text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    if (apps[i].process) {
        RECT line = {0, r.bottom - 4, r.right, r.bottom};
        fill(dc, line, RGB(90,240,194));
    }
    if (d->itemState & ODS_FOCUS) { InflateRect(&r, -4, -4); DrawFocusRect(dc, &r); }
    RestoreDC(dc, saved);
}

static void paint(HWND h)
{
    PAINTSTRUCT ps;
    HDC dc = BeginPaint(h, &ps);
    RECT client, r;
    int i, active = 0, saved = SaveDC(dc);
    wchar_t status[80];
    GetClientRect(h, &client);
    fill(dc, client, INK);
    SetBkMode(dc, TRANSPARENT);
    SetTextColor(dc, WHITE);
    SelectObject(dc, heading);
    TextOutW(dc, 18, 12, L"Lin-Win", 7);
    SelectObject(dc, normal);
    SetTextColor(dc, RGB(170,207,234));
    lstrcpyW(status, pt ? L"Pesquisar   Ctrl+F" : L"Search   Ctrl+F");
    TextOutW(dc, 20, 46, status, lstrlenW(status));
    if (first < 0) {
        r = client;
        DrawTextW(dc, pt ? L"Sem resultados" : L"No matches", -1, &r,
                  DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }
    for (i = 0; i < COUNT; i++) if (apps[i].process) active++;
    lw_format(status, 80, pt ? L"Em execu\u00e7\u00e3o   %d" : L"Running   %d", active);
    r = client;
    r.left += 250;
    r.right -= 173;
    r.top = r.bottom - FOOTER;
    DrawTextW(dc, status, -1, &r, DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    r.right = client.right - 19;
    SetTextColor(dc, WHITE);
    DrawTextW(dc, clockText, -1, &r, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
    if (saved) RestoreDC(dc, saved);
    EndPaint(h, &ps);
}

static void start_menu(HWND h)
{
    HMENU menu = CreatePopupMenu();
    RECT r;
    int i;
    UINT id;
    if (!menu) return;
    for (i = 0; i < COUNT; i++)
        AppendMenuW(menu, MF_STRING | (apps[i].process ? MF_CHECKED : 0), APP+i, label(i));
    GetWindowRect(start, &r);
    id = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_BOTTOMALIGN,
                        r.left, r.top, 0, h, NULL);
    DestroyMenu(menu);
    if (id >= APP && id < APP + COUNT) launch(h, id - APP);
}

/* Enumerate on demand. Titles stay in memory only until this menu closes. */
enum { MAX_SWITCH_WINDOWS = 96 };
typedef struct {
    HMENU menu;
    HWND windows[MAX_SWITCH_WINDOWS];
    DWORD owners[MAX_SWITCH_WINDOWS];
    UINT count;
} WindowList;

static BOOL CALLBACK add_window(HWND w, LPARAM context)
{
    WindowList *items = (WindowList *)context;
    wchar_t title[128], escaped[256];
    DWORD pid = 0;
    int i, j = 0;
    LONG_PTR style;
    if (items->count >= MAX_SWITCH_WINDOWS) return FALSE;
    if (!IsWindowVisible(w) || w == GetShellWindow() || w == GetDesktopWindow()) return TRUE;
    if (!GetWindowThreadProcessId(w, &pid) || pid == GetCurrentProcessId()) return TRUE;
    style = GetWindowLongPtrW(w, GWL_EXSTYLE);
    if (!(style & WS_EX_APPWINDOW) && (GetWindow(w, GW_OWNER) || (style & WS_EX_TOOLWINDOW)))
        return TRUE;
    if (!GetWindowTextW(w, title, 128)) return TRUE;
    for (i = 0; title[i]; ++i) {
        if (title[i] == L'&') escaped[j++] = L'&';
        escaped[j++] = title[i] < 32 ? L' ' : title[i];
    }
    escaped[j] = 0;
    if (AppendMenuW(items->menu, MF_STRING, items->count + 1, escaped)) {
        items->windows[items->count] = w;
        items->owners[items->count++] = pid;
    }
    return TRUE;
}

static void switch_window(HWND h)
{
    WindowList items = {0};
    RECT r;
    UINT id;
    DWORD pid = 0;
    HWND target, popup;
    items.menu = CreatePopupMenu();
    if (!items.menu) return;
    EnumWindows(add_window, (LPARAM)&items);
    if (!items.count)
        AppendMenuW(items.menu, MF_DISABLED | MF_GRAYED, 0,
                    pt ? L"Sem outras janelas" : L"No other windows");
    if (items.count == MAX_SWITCH_WINDOWS)
        AppendMenuW(items.menu, MF_DISABLED | MF_GRAYED, 0,
                    pt ? L"Limite de 96 janelas" : L"Showing first 96 windows");
    GetWindowRect(tasks, &r);
    id = TrackPopupMenu(items.menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_BOTTOMALIGN,
                        r.left, r.top, 0, h, NULL);
    DestroyMenu(items.menu);
    if (!id || id > items.count) return;
    target = items.windows[id - 1];
    if (!GetWindowThreadProcessId(target, &pid) ||
        pid != items.owners[id - 1] || !IsWindowVisible(target)) return;
    if (IsIconic(target)) ShowWindowAsync(target, SW_RESTORE);
    popup = GetLastActivePopup(target);
    SetForegroundWindow(popup && IsWindowVisible(popup) ? popup : target);
}

static HWND button(HWND h, int id, DWORD style)
{
    HWND b = CreateWindowW(L"BUTTON", L"", WS_CHILD | WS_VISIBLE | WS_TABSTOP | style,
                           0, 0, 1, 1, h, (HMENU)(INT_PTR)id, NULL, NULL);
    if (b) SendMessageW(b, WM_SETFONT, (WPARAM)normal, FALSE);
    return b;
}

static LRESULT CALLBACK proc(HWND h, UINT m, WPARAM w, LPARAM l)
{
    int i;
    switch (m) {
    case WM_CREATE:
        search = CreateWindowExW(WS_EX_CLIENTEDGE, L"EDIT", L"",
                                 WS_VISIBLE | WS_CHILD | WS_TABSTOP | ES_AUTOHSCROLL,
                                 0, 0, 1, 1, h, (HMENU)(INT_PTR)SEARCH, NULL, NULL);
        if (!search) return -1;
        SendMessageW(search, EM_SETLIMITTEXT, 79, 0);
        SendMessageW(search, WM_SETFONT, (WPARAM)normal, FALSE);
        for (i = 0; i < COUNT; i++) {
            apps[i].button = button(h, APP+i, BS_OWNERDRAW);
            if (!apps[i].button) return -1;
        }
        start = button(h, START, BS_PUSHBUTTON);
        language = button(h, LANGUAGE, BS_PUSHBUTTON);
        tasks = button(h, TASKS, BS_PUSHBUTTON);
        if (!start || !language || !tasks || !SetTimer(h, TIMER, 1000, NULL)) return -1;
        pt = load_language();
        translate(h);
        refresh_tasks(h);
        return 0;
    case WM_GETMINMAXINFO:
        ((MINMAXINFO *)l)->ptMinTrackSize.x = 560;
        ((MINMAXINFO *)l)->ptMinTrackSize.y = 370;
        return 0;
    case WM_SIZE:
        if (w != SIZE_MINIMIZED) layout(h);
        return 0;
    case WM_PAINT: paint(h); return 0;
    case WM_ERASEBKGND: return 1;
    case WM_TIMER: refresh_tasks(h); return 0;
    case WM_DRAWITEM:
        paint_tile((DRAWITEMSTRUCT *)l);
        return TRUE;
    case WM_COMMAND:
        i = LOWORD(w);
        if (i == SEARCH && HIWORD(w) == EN_CHANGE) layout(h);
        if (i == START) start_menu(h);
        if (i == TASKS) switch_window(h);
        if (i == LANGUAGE) { pt = !pt; save_language(); translate(h); }
        if (i >= APP && i < APP + COUNT && HIWORD(w) == BN_CLICKED) launch(h, i - APP);
        return 0;
    case WM_DESTROY:
        KillTimer(h, TIMER);
        for (i = 0; i < COUNT; i++) if (apps[i].process) CloseHandle(apps[i].process);
        PostQuitMessage(0);
        return 0;
    default:
        return DefWindowProcW(h, m, w, l);
    }
}

static HFONT font(int size, int weight)
{
    return CreateFontW(-size, 0, 0, 0, weight, FALSE, FALSE, FALSE, DEFAULT_CHARSET,
                       OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, DEFAULT_QUALITY,
                       DEFAULT_PITCH | FF_SWISS, L"Tahoma");
}

int WINAPI wWinMain(HINSTANCE instance, HINSTANCE previous, LPWSTR cmd, int show)
{
    WNDCLASSW wc = {0};
    MSG m;
    HWND h;
    BOOL r;
    RECT work;
    int width, height, result = 2;
    (void)previous;
    (void)cmd;
    wc.lpfnWndProc = proc;
    wc.hInstance = instance;
    wc.lpszClassName = L"LinWinLauncher";
    wc.hCursor = LoadCursorW(NULL, IDC_ARROW);
    if (!RegisterClassW(&wc)) return 1;
    normal = font(15, FW_NORMAL);
    heading = font(27, FW_SEMIBOLD);
    if (!normal || !heading) goto done;
    if (!SystemParametersInfoW(SPI_GETWORKAREA, 0, &work, 0))
        SetRect(&work, 0, 0, GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
    width = min(660, work.right - work.left);
    height = min(516, work.bottom - work.top);
    h = CreateWindowW(wc.lpszClassName, L"Lin-Win Desktop", WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
                      (work.left + work.right - width) / 2, (work.top + work.bottom - height) / 2,
                      width, height, NULL, NULL, instance, NULL);
    if (!h) goto done;
    ShowWindow(h, show);
    SetFocus(search);
    while ((r = GetMessageW(&m, NULL, 0, 0)) > 0) {
        if (m.message == WM_KEYDOWN) {
            if (m.wParam == VK_F8) {
                switch_window(h);
                continue;
            }
            if (m.wParam == VK_F6) {
                SendMessageW(h, WM_COMMAND, LANGUAGE, 0);
                continue;
            }
            if (m.wParam == 'F' && GetKeyState(VK_CONTROL) < 0) {
                SetFocus(search);
                SendMessageW(search, EM_SETSEL, 0, -1);
                continue;
            }
            if (m.wParam == VK_ESCAPE) {
                SetWindowTextW(search, L"");
                SetFocus(search);
                continue;
            }
            if (m.wParam == VK_RETURN && m.hwnd == search) {
                if (first >= 0) launch(h, first);
                else MessageBeep(MB_OK);
                continue;
            }
        }
        if (!IsDialogMessageW(h, &m)) { TranslateMessage(&m); DispatchMessageW(&m); }
    }
    result = r < 0 ? 3 : (int)m.wParam;
done:
    if (normal) DeleteObject(normal);
    if (heading) DeleteObject(heading);
    return result;
}
