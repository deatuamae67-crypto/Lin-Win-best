#include <assert.h>
#include "../native/filename.h"
int main(void)
{
    const wchar_t *bad[] = {L"", L".", L"..", L"..\\x", L"file:stream", L"abc.", L"x ",
                            L"a\tb", L"con", L"con .txt", L"LpT2.log", L"com\u00b9",
                            L"nul.txt", L"prn.bak", L"AUX", L"conout$.txt"};
    const wchar_t *ok[] = {L".hidden", L"notes.txt", L"COM10.txt", L"prnt", L"Mem\u00f3ria 1.txt"};
    size_t i;
    for (i = 0; i < sizeof bad / sizeof *bad; ++i) assert(!lw_valid_name(bad[i]));
    for (i = 0; i < sizeof ok / sizeof *ok; ++i) assert(lw_valid_name(ok[i]));
    return 0;
}
