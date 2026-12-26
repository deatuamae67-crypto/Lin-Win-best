#ifndef LINWIN_NAVIGATION_H
#define LINWIN_NAVIGATION_H
#include "linwin_text.h"

/* In-memory history only. Paths and list selections are never truncated. */
#define LW_NAV_DEPTH 16
#define LW_NAV_PATH 260
#define LW_NAV_TABS 8

typedef struct {
    wchar_t path[LW_NAV_PATH];
    wchar_t filter[LW_NAV_PATH];
    wchar_t selection[LW_NAV_PATH];
    int top;
} LWLocation;

typedef struct {
    LWLocation items[LW_NAV_DEPTH];
    int count, index;
} LWHistory;

static __inline LWLocation *lw_nav_at(LWHistory *h, int offset)
{
    if (!h || offset < -h->index || offset >= h->count - h->index) return NULL;
    return &h->items[h->index + offset];
}

/* Call only after opening the new directory. A failed navigation must leave
 * the cursor, filter, selection and forward entries intact. */
static __inline LWLocation *lw_nav_visit(LWHistory *h, const wchar_t *path)
{
    LWLocation fresh = {0};
    LWLocation *here = lw_nav_at(h, 0);
    if (!h || !path || !path[0] || lw_copy(fresh.path, LW_NAV_PATH, path)) return NULL;
    if (here && !wcscmp(here->path, path)) return here;
    if (here && h->index == LW_NAV_DEPTH - 1) {
        int i;
        for (i = 1; i < LW_NAV_DEPTH; ++i) h->items[i-1] = h->items[i];
    } else if (here) {
        ++h->index;
    }
    h->count = h->index + 1;
    h->items[h->index] = fresh;
    return &h->items[h->index];
}

static __inline LWLocation *lw_nav_seek(LWHistory *h, int offset)
{
    LWLocation *target = lw_nav_at(h, offset);
    if (target) h->index += offset;
    return target;
}
#endif
