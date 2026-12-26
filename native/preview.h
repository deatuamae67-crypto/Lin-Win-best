#ifndef LINWIN_PREVIEW_H
#define LINWIN_PREVIEW_H

#include <stddef.h>

/* Validate UTF-8 before conversion, even if a runtime ignores MB_ERR_INVALID_CHARS.
 * Read up to three bytes past the display limit to distinguish a complete
 * character crossing it from a truncated file. No embedded NUL or C0 controls. */
static __inline int lw_preview_length(const unsigned char *src, size_t count,
                                      size_t limit, size_t *used)
{
    size_t i = 0;
    *used = 0;
    while (i < count && i < limit) {
        unsigned c = src[i];
        size_t j, length;
        if (c < 0x80) {
            if (c < 32 && c != '\t' && c != '\r' && c != '\n') return 0;
            length = 1;
        } else if (c >= 0xc2 && c <= 0xdf) length = 2;
        else if (c >= 0xe0 && c <= 0xef) length = 3;
        else if (c >= 0xf0 && c <= 0xf4) length = 4;
        else return 0;
        if (length > count - i) return 0;
        for (j = 1; j < length; j++)
            if ((src[i+j] & 0xc0) != 0x80) return 0;
        if ((c == 0xe0 && src[i+1] < 0xa0) || (c == 0xed && src[i+1] >= 0xa0) ||
            (c == 0xf0 && src[i+1] < 0x90) || (c == 0xf4 && src[i+1] >= 0x90))
            return 0;
        if (length > limit - i) break;
        i += length;
    }
    *used = i;
    return 1;
}
#endif
