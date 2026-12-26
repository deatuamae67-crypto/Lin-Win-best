#ifndef LINWIN_TEXT_H
#define LINWIN_TEXT_H
/* The target msvcrt lacks several secure CRT exports. Keep capacities in
 * wchar_t units, reject truncation and never pass partial paths to Win32. */
#include <stdarg.h>
#include <stddef.h>
#include <wchar.h>

static __inline int lw_format(wchar_t *out, size_t capacity, const wchar_t *fmt, ...)
{
    int written;
    va_list ap;
    if (!out || !capacity || !fmt) return -1;
    va_start(ap, fmt);
#ifdef __MINGW32__
    written = __mingw_vsnwprintf(out, capacity, fmt, ap);
#elif defined(_MSC_VER)
    written = _vsnwprintf_s(out, capacity, _TRUNCATE, fmt, ap);
#else
    written = vswprintf(out, capacity, fmt, ap);
#endif
    va_end(ap);
    if (written < 0 || (size_t)written >= capacity) {
        out[0] = 0;
        return -1;
    }
    out[written] = 0;
    return written;
}

static __inline int lw_copy(wchar_t *out, size_t capacity, const wchar_t *source)
{
    size_t count = 0;
    if (!out || !capacity || !source) return -1;
    while (count < capacity && source[count]) ++count;
    if (count == capacity) {
        out[0] = 0;
        return -1;
    }
    wmemmove(out, source, count + 1);
    return 0;
}
#endif
