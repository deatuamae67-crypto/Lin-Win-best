#ifndef LINWIN_LIST_VIEW_H
#define LINWIN_LIST_VIEW_H
#include <windows.h>
#include "navigation.h"

/* LB_SETCURSEL can scroll even when redraw is disabled. Apply the saved
 * viewport last so an off-screen selected file stays off-screen. */
static __inline void lw_restore_view(HWND list, const LWLocation *view)
{
    LRESULT count = SendMessageW(list, LB_GETCOUNT, 0, 0);
    if (count <= 0) return;
    if (view->selection[0]) {
        LRESULT row = SendMessageW(list, LB_FINDSTRINGEXACT, (WPARAM)-1, (LPARAM)view->selection);
        if (row >= 0) SendMessageW(list, LB_SETCURSEL, row, 0);
    }
    if (view->top >= 0)
        SendMessageW(list, LB_SETTOPINDEX, view->top < count ? (WPARAM)view->top : (WPARAM)(count-1), 0);
}
#endif
