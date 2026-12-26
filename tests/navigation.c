#include <assert.h>
#include <limits.h>
#include "../native/navigation.h"

int main(void)
{
    LWHistory a = {0}, b = {0};
    wchar_t path[LW_NAV_PATH], too_long[LW_NAV_PATH+1];
    LWLocation *here;
    int i;

    assert(!lw_nav_at(&a, 0) && !lw_nav_seek(&a, 1));
    assert(!lw_nav_visit(&a, L""));
    here = lw_nav_visit(&a, L"C:\\");
    assert(here && !lw_nav_at(&a, -1) && !lw_nav_at(&a, 1));
    assert(!lw_copy(here->filter, LW_NAV_PATH, L"nota"));
    assert(!lw_copy(here->selection, LW_NAV_PATH, L"notas.txt"));
    here->top = 9;
    assert(lw_nav_visit(&b, here->path)->filter[0] == 0);
    assert(lw_nav_visit(&a, L"C:\\Users"));
    assert(lw_nav_at(&a, -1) == here && a.index == 1);
    assert(lw_nav_seek(&a, -1) == here && here->top == 9);
    assert(!wcscmp(here->filter, L"nota") && !wcscmp(here->selection, L"notas.txt"));
    assert(lw_nav_visit(&a, L"C:\\") == here && a.count == 2);
    wmemset(too_long, L'x', LW_NAV_PATH);
    too_long[LW_NAV_PATH] = 0;
    assert(!lw_nav_visit(&a, too_long));
    assert(!lw_nav_seek(&a, INT_MIN) && !lw_nav_seek(&a, INT_MAX));
    assert(a.index == 0 && a.count == 2);
    assert(!wcscmp(lw_nav_seek(&a, 1)->path, L"C:\\Users"));
    assert(lw_nav_seek(&a, -1));
    assert(lw_nav_visit(&a, L"D:\\"));
    assert(!lw_nav_seek(&a, 1) && b.count == 1 && a.count == 2);
    for (i = 0; i < 2*LW_NAV_DEPTH; ++i) {
        assert(lw_format(path, LW_NAV_PATH, L"C:\\%d", i) > 0);
        assert(lw_nav_visit(&a, path));
    }
    assert(a.count == LW_NAV_DEPTH && !lw_nav_at(&a, 1));
    for (i = 2*LW_NAV_DEPTH-1; i >= LW_NAV_DEPTH; --i) {
        assert(lw_format(path, LW_NAV_PATH, L"C:\\%d", i) > 0);
        assert(!wcscmp(lw_nav_at(&a, 0)->path, path));
        if (i > LW_NAV_DEPTH) assert(lw_nav_seek(&a, -1));
    }
    assert(!lw_nav_seek(&a, -1));
    assert(!wcscmp(lw_nav_at(&b, 0)->path, L"C:\\"));
    return 0;
}
