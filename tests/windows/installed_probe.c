/* A test-only RunOnce target. Its log lives beside the installed executable. */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <string.h>
#include <wchar.h>

int linwin_behavior(void);

static BOOL record(HANDLE dest, const char *line)
{
    DWORD written = 0, size = (DWORD)strlen(line);
    return dest != INVALID_HANDLE_VALUE &&
           WriteFile(dest, line, size, &written, NULL) && written == size;
}

int main(int argc, char **argv)
{
    WCHAR path[MAX_PATH], *tail;
    char line[128];
    HANDLE disk, serial;
    COMMTIMEOUTS limit = {0, 0, 0, 0, 2000};
    DWORD n;
    BOOL saved;
    int result;
    if ((argc != 3 && argc != 4) || strcmp(argv[1], "--installed") ||
        strlen(argv[2]) != 32 || strspn(argv[2], "0123456789abcdef") != 32 ||
        (argc == 4 && strcmp(argv[3], "--negative"))) return 90;
    n = GetModuleFileNameW(NULL, path, MAX_PATH);
    if (!n || n >= MAX_PATH || !(tail = wcsrchr(path, L'\\')) ||
        (tail-path) + 1 + 12 >= MAX_PATH || GetDriveTypeW(L"C:\\") != DRIVE_FIXED ||
        (path[0] != L'C' && path[0] != L'c') || path[1] != L':') return 91;
    memcpy(tail + 1, L"LWPROBE.TXT", sizeof(L"LWPROBE.TXT"));
    disk = CreateFileW(path, GENERIC_WRITE, FILE_SHARE_READ, NULL, CREATE_NEW,
                       FILE_ATTRIBUTE_NORMAL | FILE_FLAG_WRITE_THROUGH, NULL);
    if (disk == INVALID_HANDLE_VALUE) return 92;
    serial = CreateFileW(L"COM2", GENERIC_WRITE, 0, NULL, OPEN_EXISTING, 0, NULL);
    if (serial != INVALID_HANDLE_VALUE) SetCommTimeouts(serial, &limit);
    snprintf(line, sizeof(line), "LINWIN %s BEGIN\r\n", argv[2]);
    saved = record(disk, line);
    record(serial, line);
    result = argc == 4 ? 73 : linwin_behavior();
    snprintf(line, sizeof(line), "LINWIN %s EXIT %d\r\nLINWIN %s END\r\n",
             argv[2], result, argv[2]);
    saved = saved && record(disk, line) && FlushFileBuffers(disk);
    CloseHandle(disk);
    if (saved) record(serial, line);
    if (serial != INVALID_HANDLE_VALUE) CloseHandle(serial);
    return saved ? result : 93;
}
