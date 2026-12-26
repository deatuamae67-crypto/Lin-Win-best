#include "../native/linwin_text.h"
#include <assert.h>

int main(void)
{
    wchar_t buffer[6] = {0, 0, 0, 0, 0, L'!'};
    assert(lw_copy(buffer, 5, L"abcd") == 0 && !wcscmp(buffer, L"abcd"));
    assert(lw_copy(buffer, 5, L"abcde") < 0 && !buffer[0]);
    assert(lw_copy(buffer, 1, L"") == 0 && !buffer[0]);
    assert(lw_format(buffer, 5, L"%ls%u", L"abc", 9U) == 4);
    assert(!wcscmp(buffer, L"abc9"));
    assert(lw_format(buffer, 5, L"%ls%u", L"abc", 10U) < 0);
    assert(!buffer[0] && buffer[5] == L'!');
    assert(lw_format(buffer, 0, L"%u", 1U) < 0);
    return 0;
}
