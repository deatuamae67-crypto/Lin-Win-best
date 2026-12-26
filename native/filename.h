#ifndef LINWIN_FILENAME_H
#define LINWIN_FILENAME_H
#include <wchar.h>
#include <wctype.h>

/* Win32 device basenames still refer to devices with an extension. */
static __inline int lw_valid_name(const wchar_t *s)
{
    size_t i, n, len = wcslen(s);
    wchar_t stem[8];
    if (!len || s[len - 1] == L'.' || s[len - 1] == L' ' ||
        wcspbrk(s, L"\\/:*?\"<>|")) return 0;
    for (i = 0; i < len; ++i)
        if ((unsigned)s[i] < 32) return 0;
    n = wcscspn(s, L".");
    while (n && s[n-1] == L' ') n--;
    if (n >= sizeof stem / sizeof *stem) return 1;
    for (i = 0; i < n; ++i) stem[i] = (wchar_t)towupper(s[i]);
    stem[n] = 0;
    if (!wcscmp(stem, L"CON") || !wcscmp(stem, L"PRN") ||
        !wcscmp(stem, L"AUX") || !wcscmp(stem, L"NUL") ||
        !wcscmp(stem, L"CONIN$") || !wcscmp(stem, L"CONOUT$")) return 0;
    if (n == 4 && (!wcsncmp(stem, L"COM", 3) || !wcsncmp(stem, L"LPT", 3)) &&
        wcschr(L"0123456789\u00b9\u00b2\u00b3", stem[3])) return 0;
    return 1;
}
#endif
