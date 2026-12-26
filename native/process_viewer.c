#define UNICODE
#define _UNICODE
#define PSAPI_VERSION 1
#include <windows.h>
#include <tlhelp32.h>
#include <psapi.h>
#include <stdlib.h>
#include "linwin_text.h"
#include "process_sample.h"

enum { LIST = 101, REFRESH, SEARCH, ORDER, PAUSE, STATUS, SWITCH, CLOCK };
enum { BY_CPU, BY_MEMORY, BY_NAME, MAX_ROWS = 2048 };

typedef struct {
    LWProcessTime time;
    wchar_t name[MAX_PATH];
    DWORD threads;
    int cpu;
    LONGLONG kib;
} Process;

static Process rows[MAX_ROWS];
static LWProcessTime previous[MAX_ROWS];
static Process *visible[MAX_ROWS];
static int count, previous_count, order, overall = -1;
static uint64_t last_total, last_idle;
static BOOL paused, incomplete;
static HWND list, query, sort_box, status, pause_button, switch_button;

static uint64_t ticks(FILETIME value)
{
    return ((uint64_t)value.dwHighDateTime << 32) | value.dwLowDateTime;
}

static int __cdecl compare_pid(const void *lhs, const void *rhs)
{
    uint32_t a = ((const LWProcessTime *)lhs)->pid;
    uint32_t b = ((const LWProcessTime *)rhs)->pid;
    return (a > b) - (a < b);
}

static int __cdecl compare_rows(const void *lhs, const void *rhs)
{
    const Process *a = *(Process *const *)lhs, *b = *(Process *const *)rhs;
    int by_name;
    if (order == BY_CPU && a->cpu != b->cpu) return b->cpu - a->cpu;
    if (order == BY_MEMORY && a->kib != b->kib) return a->kib > b->kib ? -1 : 1;
    by_name = lstrcmpiW(a->name, b->name);
    return by_name ? by_name : compare_pid(&a->time, &b->time);
}

static BOOL process_time(HANDLE handle, LWProcessTime *sample)
{
    FILETIME created, exited, kernel, user;
    if (!GetProcessTimes(handle, &created, &exited, &kernel, &user)) return FALSE;
    sample->created = ticks(created);
    sample->used = ticks(kernel) + ticks(user);
    return sample->created != 0;
}

static void sample_process(Process *row, const PROCESSENTRY32W *entry, uint64_t total)
{
    HANDLE proc;
    PROCESS_MEMORY_COUNTERS mem = {0};
    ZeroMemory(row, sizeof *row);
    row->time.pid = entry->th32ProcessID;
    row->threads = entry->cntThreads;
    row->cpu = -1;
    row->kib = -1;
    lw_copy(row->name, MAX_PATH, entry->szExeFile[0] ? entry->szExeFile :
            (row->time.pid ? L"(name unavailable)" : L"Idle"));
    if (!row->time.pid) return;
    proc = OpenProcess(PROCESS_QUERY_INFORMATION, FALSE, row->time.pid);
    if (!proc) return;
    if (!entry->szExeFile[0]) {
        wchar_t path[1024];
        DWORD n = GetProcessImageFileNameW(proc, path, 1024);
        if (n && n < 1024) {
            const wchar_t *base;
            path[n] = 0;
            base = wcsrchr(path, L'\\');
            if (lw_copy(row->name, MAX_PATH, base ? base+1 : path))
                lw_copy(row->name, MAX_PATH, L"(long image name)");
        }
    }
    if (process_time(proc, &row->time) && last_total && total && previous_count) {
        const LWProcessTime *old = bsearch(&row->time, previous, previous_count,
                                          sizeof(previous[0]), compare_pid);
        row->cpu = lw_process_cpu(old, &row->time, last_total, total);
    }
    mem.cb = sizeof mem;
    if (GetProcessMemoryInfo(proc, &mem, sizeof mem))
        row->kib = (LONGLONG)(mem.WorkingSetSize >> 10);
    CloseHandle(proc);
}

static LWProcessTime selection(void)
{
    LWProcessTime empty = {0};
    LRESULT n = SendMessageW(list, LB_GETCURSEL, 0, 0);
    if (n >= 0) {
        LRESULT index = SendMessageW(list, LB_GETITEMDATA, n, 0);
        if (index >= 0 && index < count) return rows[index].time;
    }
    return empty;
}

static void cpu_text(wchar_t *out, int percent)
{
    if (percent < 0) lw_copy(out, 16, L"--");
    else lw_format(out, 16, L"%d.%d%%", percent / 10, percent % 10);
}

static void display(LWProcessTime keep, BOOL reset)
{
    wchar_t match[96], label[256], system_cpu[16], memory[80];
    MEMORYSTATUSEX stats = {0};
    int i, shown = 0;
    LRESULT top = reset ? 0 : SendMessageW(list, LB_GETTOPINDEX, 0, 0);
    GetWindowTextW(query, match, 96);
    CharUpperBuffW(match, (DWORD)wcslen(match));
    for (i = 0; i < count; ++i) {
        if (match[0]) {
            wchar_t key[MAX_PATH+16];
            lw_format(key, MAX_PATH+16, L"%lu %ls", (unsigned long)rows[i].time.pid, rows[i].name);
            CharUpperBuffW(key, (DWORD)wcslen(key));
            if (!wcsstr(key, match)) continue;
        }
        visible[shown++] = &rows[i];
    }
    qsort(visible, shown, sizeof visible[0], compare_rows);
    SendMessageW(list, WM_SETREDRAW, FALSE, 0);
    SendMessageW(list, LB_RESETCONTENT, 0, 0);
    for (i = 0; i < shown; ++i) {
        Process *p = visible[i];
        wchar_t line[480], cpu[16], ram[48], threads[16];
        LRESULT index;
        cpu_text(cpu, p->cpu);
        if (p->kib < 0) lw_copy(ram, 48, L"--");
        else lw_format(ram, 48, L"%llu KiB", (unsigned long long)p->kib);
        if (p->threads) lw_format(threads, 16, L"%lu", p->threads);
        else lw_copy(threads, 16, L"--");
        lw_format(line, 480, L"%-9ls%-17ls%-12lu%-10ls%ls", cpu, ram,
                  (unsigned long)p->time.pid, threads, p->name);
        index = SendMessageW(list, LB_ADDSTRING, 0, (LPARAM)line);
        if (index < 0 || SendMessageW(list, LB_SETITEMDATA, index, (LPARAM)(p - rows)) == LB_ERR) {
            incomplete = TRUE;
            shown = i;
            break;
        }
        if (keep.created && keep.pid == p->time.pid && keep.created == p->time.created)
            SendMessageW(list, LB_SETCURSEL, index, 0);
    }
    if (top >= 0 && top < shown) SendMessageW(list, LB_SETTOPINDEX, (WPARAM)top, 0);
    SendMessageW(list, WM_SETREDRAW, TRUE, 0);
    InvalidateRect(list, NULL, TRUE);
    EnableWindow(switch_button, selection().created != 0);
    stats.dwLength = sizeof stats;
    if (GlobalMemoryStatusEx(&stats))
        lw_format(memory, 80, L"RAM %lu%%    %llu MiB free", stats.dwMemoryLoad,
                  (unsigned long long)(stats.ullAvailPhys >> 20));
    else lw_copy(memory, 80, L"RAM unavailable");
    cpu_text(system_cpu, overall);
    lw_format(label, 256, L"CPU %ls    %ls    %d of %d%ls    %ls", system_cpu, memory,
              shown, count, incomplete ? L" (partial)" : L"", paused ? L"Paused" : L"Live");
    SetWindowTextW(status, label);
}

static void refresh(void)
{
    LWProcessTime keep = selection();
    PROCESSENTRY32W entry = {0};
    FILETIME idle, kernel, user;
    HANDLE snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
    uint64_t total = 0, idle_ticks = 0;
    int i;
    count = 0;
    incomplete = FALSE;
    overall = -1;
    if (GetSystemTimes(&idle, &kernel, &user)) {
        total = ticks(kernel) + ticks(user);
        idle_ticks = ticks(idle);
        if (last_total) overall = lw_busy_cpu(last_total, total, last_idle, idle_ticks);
    }
    entry.dwSize = sizeof entry;
    if (snap != INVALID_HANDLE_VALUE) {
        if (Process32FirstW(snap, &entry)) {
            do {
                if (count == MAX_ROWS) { incomplete = TRUE; break; }
                sample_process(&rows[count++], &entry, total);
            } while (Process32NextW(snap, &entry));
            if (GetLastError() != ERROR_NO_MORE_FILES) incomplete = TRUE;
        } else incomplete = TRUE;
        CloseHandle(snap);
    } else incomplete = TRUE;
    /* Some NT-compatible builds export Toolhelp but reject process snapshots.
     * PSAPI supplies IDs. Missing measurements stay unknown, never zero-filled. */
    if (!count) {
        DWORD pids[MAX_ROWS], bytes = 0;
        if (EnumProcesses(pids, sizeof pids, &bytes) && bytes && bytes <= sizeof pids &&
            bytes % sizeof pids[0] == 0) {
            incomplete = bytes == sizeof pids;
            ZeroMemory(&entry, sizeof entry);
            for (i = 0; i < (int)(bytes / sizeof pids[0]); ++i) {
                entry.th32ProcessID = pids[i];
                sample_process(&rows[count++], &entry, total);
            }
        }
    }
    for (i = 0; i < count; ++i) previous[i] = rows[i].time;
    previous_count = count;
    qsort(previous, count, sizeof previous[0], compare_pid);
    last_total = total;
    last_idle = idle_ticks;
    display(keep, FALSE);
    if (!count) SetWindowTextW(status, L"Process snapshot unavailable. Press F5 to retry.");
}

typedef struct { DWORD pid; HWND window; } WindowSearch;

static BOOL CALLBACK find_window(HWND window, LPARAM data)
{
    WindowSearch *match = (WindowSearch *)data;
    DWORD pid;
    if (!IsWindowVisible(window) || GetWindow(window, GW_OWNER) ||
        !GetWindowThreadProcessId(window, &pid) || pid != match->pid) return TRUE;
    match->window = window;
    return FALSE;
}

static void switch_to(HWND owner)
{
    LWProcessTime saved = selection(), current = {0};
    WindowSearch target = {saved.pid, NULL};
    DWORD pid = 0;
    HANDLE handle;
    if (!saved.created) return;
    handle = OpenProcess(PROCESS_QUERY_INFORMATION, FALSE, saved.pid);
    if (handle) {
        if (process_time(handle, &current) && current.created == saved.created)
            EnumWindows(find_window, (LPARAM)&target);
        if (target.window && GetWindowThreadProcessId(target.window, &pid) && pid == saved.pid) {
            HWND popup = GetLastActivePopup(target.window);
            if (IsIconic(target.window)) ShowWindowAsync(target.window, SW_RESTORE);
            SetForegroundWindow(popup && IsWindowVisible(popup) ? popup : target.window);
            CloseHandle(handle);
            return;
        }
        CloseHandle(handle);
    }
    MessageBoxW(owner, L"No visible window for this process.", L"Lin-Win Processes", MB_OK);
}

static HWND control(HWND parent, LPCWSTR type, LPCWSTR text, DWORD flags,
                    int x, int y, int width, int height, int id)
{
    return CreateWindowW(type, text, WS_CHILD | WS_VISIBLE | flags, x, y, width, height,
                         parent, (HMENU)(INT_PTR)id, NULL, NULL);
}

static BOOL setup(HWND h)
{
    HFONT font = (HFONT)GetStockObject(SYSTEM_FIXED_FONT);
    HWND header;
    wchar_t titles[96];
    query = control(h, L"EDIT", L"", WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL,
                    8, 8, 170, 26, SEARCH);
    sort_box = control(h, L"COMBOBOX", L"", CBS_DROPDOWNLIST | WS_TABSTOP,
                       186, 8, 130, 120, ORDER);
    pause_button = control(h, L"BUTTON", L"Pause", WS_TABSTOP, 324, 8, 88, 26, PAUSE);
    switch_button = control(h, L"BUTTON", L"Switch to", WS_TABSTOP, 522, 8, 105, 26, SWITCH);
    status = control(h, L"STATIC", L"", SS_NOPREFIX, 8, 44, 660, 22, STATUS);
    list = control(h, L"LISTBOX", L"", WS_VSCROLL | WS_HSCROLL | WS_TABSTOP | WS_BORDER |
                   LBS_NOINTEGRALHEIGHT | LBS_NOTIFY, 8, 94, 680, 280, LIST);
    if (!query || !sort_box || !pause_button || !switch_button || !status || !list ||
        !control(h, L"BUTTON", L"Refresh", WS_TABSTOP, 420, 8, 94, 26, REFRESH)) return FALSE;
    /* The guest's list box can ignore the first custom tab stop. A single
     * stock font and matching field widths keep the columns readable. */
    lw_format(titles, 96, L"%-9ls%-17ls%-12ls%-10ls%ls",
              L"CPU", L"Working set", L"PID", L"Threads", L"Name");
    header = control(h, L"STATIC", titles, SS_NOPREFIX, 10, 72, 600, 21, 0);
    if (!font || !header) return FALSE;
    SendMessageW(header, WM_SETFONT, (WPARAM)font, TRUE);
    SendMessageW(list, WM_SETFONT, (WPARAM)font, TRUE);
    SendMessageW(list, LB_SETHORIZONTALEXTENT, 2600, 0);
    SendMessageW(sort_box, CB_ADDSTRING, 0, (LPARAM)L"Sort by CPU");
    SendMessageW(sort_box, CB_ADDSTRING, 0, (LPARAM)L"Sort by RAM");
    SendMessageW(sort_box, CB_ADDSTRING, 0, (LPARAM)L"Sort by name");
    SendMessageW(sort_box, CB_SETCURSEL, BY_CPU, 0);
    SendMessageW(query, EM_SETLIMITTEXT, 95, 0);
    paused = !SetTimer(h, CLOCK, 2000, NULL);
    if (paused) SetWindowTextW(pause_button, L"Resume");
    refresh();
    return TRUE;
}

static LRESULT CALLBACK proc(HWND h, UINT m, WPARAM w, LPARAM l)
{
    switch (m) {
    case WM_CREATE:
        return setup(h) ? 0 : -1;
    case WM_GETMINMAXINFO:
        ((MINMAXINFO *)l)->ptMinTrackSize.x = 660;
        ((MINMAXINFO *)l)->ptMinTrackSize.y = 235;
        return 0;
    case WM_SIZE:
        if (list && w != SIZE_MINIMIZED) {
            MoveWindow(status, 8, 44, max(1, LOWORD(l)-16), 22, TRUE);
            MoveWindow(list, 8, 94, max(1, LOWORD(l)-16), max(1, HIWORD(l)-102), TRUE);
        }
        return 0;
    case WM_TIMER:
        if (w == CLOCK && !paused && !IsIconic(h)) refresh();
        return 0;
    case WM_SETFOCUS:
        if (query) SetFocus(query);
        return 0;
    case WM_COMMAND:
        if (!list) return 0;
        switch (LOWORD(w)) {
        case SEARCH:
            if (HIWORD(w) == EN_CHANGE) display(selection(), TRUE);
            break;
        case ORDER:
            if (HIWORD(w) == CBN_SELCHANGE) {
                order = (int)SendMessageW(sort_box, CB_GETCURSEL, 0, 0);
                display(selection(), TRUE);
            }
            break;
        case LIST:
            if (HIWORD(w) == LBN_SELCHANGE) EnableWindow(switch_button, selection().created != 0);
            if (HIWORD(w) == LBN_DBLCLK) switch_to(h);
            break;
        case PAUSE:
            if (paused) {
                paused = !SetTimer(h, CLOCK, 2000, NULL);
                last_total = 0;
                refresh();
            } else {
                KillTimer(h, CLOCK);
                paused = TRUE;
                display(selection(), FALSE);
            }
            SetWindowTextW(pause_button, paused ? L"Resume" : L"Pause");
            break;
        case REFRESH: refresh(); break;
        case SWITCH: switch_to(h); break;
        }
        return 0;
    case WM_DESTROY:
        KillTimer(h, CLOCK);
        PostQuitMessage(0);
        return 0;
    }
    return DefWindowProcW(h, m, w, l);
}

int WINAPI wWinMain(HINSTANCE inst, HINSTANCE prev, LPWSTR cmd, int show)
{
    WNDCLASSW wc = {0};
    HWND h;
    MSG m;
    BOOL r;
    (void)prev;
    (void)cmd;
    wc.lpfnWndProc = proc;
    wc.hInstance = inst;
    wc.lpszClassName = L"LinWinProcessViewer";
    wc.hCursor = LoadCursorW(NULL, IDC_ARROW);
    wc.hbrBackground = (HBRUSH)(COLOR_WINDOW+1);
    if (!RegisterClassW(&wc)) return 1;
    h = CreateWindowW(wc.lpszClassName, L"Lin-Win Processes    Ctrl+F search    F5 refresh",
                      WS_OVERLAPPEDWINDOW, max(0,(GetSystemMetrics(SM_CXSCREEN)-740)/2),
                      max(0,(GetSystemMetrics(SM_CYSCREEN)-440)/2), 740, 440, NULL, NULL, inst, NULL);
    if (!h) return 2;
    ShowWindow(h, show);
    SetFocus(query);
    while ((r = GetMessageW(&m, NULL, 0, 0)) > 0) {
        if (m.message == WM_KEYDOWN) {
            if (m.wParam == VK_F5) { refresh(); continue; }
            if (m.wParam == 'F' && GetKeyState(VK_CONTROL) < 0) {
                SetFocus(query);
                SendMessageW(query, EM_SETSEL, 0, -1);
                continue;
            }
            if (m.wParam == VK_ESCAPE && m.hwnd == query) { SetWindowTextW(query, L""); continue; }
            if (m.wParam == VK_RETURN && m.hwnd == list) { switch_to(h); continue; }
            if (m.wParam == VK_RETURN && m.hwnd == query) {
                SetFocus(list);
                SendMessageW(list, LB_SETCURSEL, 0, 0);
                EnableWindow(switch_button, selection().created != 0);
                continue;
            }
        }
        if (!IsDialogMessageW(h, &m)) { TranslateMessage(&m); DispatchMessageW(&m); }
    }
    return r < 0 ? 3 : (int)m.wParam;
}
