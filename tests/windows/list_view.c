#define UNICODE
#define _UNICODE
#include <assert.h>
#include "../../native/list_view.h"

int main(void)
{
    LWLocation view = {0};
    wchar_t entry[16];
    int i;
    HWND parent = CreateWindowW(L"STATIC", L"", WS_OVERLAPPEDWINDOW,
                                0, 0, 320, 240, NULL, NULL, NULL, NULL);
    HWND list = CreateWindowW(L"LISTBOX", NULL, WS_CHILD | WS_VISIBLE | WS_VSCROLL,
                              0, 0, 280, 100, parent, NULL, NULL, NULL);
    assert(parent && list);
    for (i = 0; i < 80; ++i) {
        assert(lw_format(entry, 16, L"file%d", i) > 0);
        assert(SendMessageW(list, LB_ADDSTRING, 0, (LPARAM)entry) == i);
    }
    view.top = 40;
    assert(!lw_copy(view.selection, LW_NAV_PATH, L"file1"));
    lw_restore_view(list, &view);
    assert(SendMessageW(list, LB_GETCURSEL, 0, 0) == 1);
    assert(SendMessageW(list, LB_GETTOPINDEX, 0, 0) == 40);
    view.top = 0;
    assert(!lw_copy(view.selection, LW_NAV_PATH, L"file73"));
    lw_restore_view(list, &view);
    assert(SendMessageW(list, LB_GETCURSEL, 0, 0) == 73);
    assert(SendMessageW(list, LB_GETTOPINDEX, 0, 0) == 0);
    SendMessageW(list, LB_RESETCONTENT, 0, 0);
    lw_restore_view(list, &view);
    assert(SendMessageW(list, LB_GETCURSEL, 0, 0) == LB_ERR);
    DestroyWindow(parent);
    return 0;
}
