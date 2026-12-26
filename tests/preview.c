#include <assert.h>
#include <string.h>
#include "../native/preview.h"
int main(void)
{
    unsigned char data[4099];
    const unsigned char four[] = {0xf0, 0x9f, 0x8c, 0x9e};
    const unsigned char invalid[][4] = {
        {0xc0, 0xaf}, {0xed, 0xa0, 0x80}, {0xff}, {0xe0, 0x80, 0x80},
        {0x80}, {0xf4, 0x90, 0x80, 0x80}, {0xf0, 0x80, 0x80, 0x80}, {0}
    };
    size_t k, used;
    memset(data, 'a', sizeof data);
    memcpy(data + 4095, four, 4);
    assert(lw_preview_length(data, 4099, 4096, &used) && used == 4095);
    assert(!lw_preview_length(data, 4098, 4096, &used));
    assert(lw_preview_length(data, 4099, 4099, &used) && used == 4099);
    assert(lw_preview_length(data, 0, 4096, &used) && !used);
    memcpy(data + 4094, "\xc3\xa7", 2);
    assert(lw_preview_length(data, 4096, 4096, &used) && used == 4096);
    assert(lw_preview_length(data, 4096, 4095, &used) && used == 4094);
    for (k = 0; k < sizeof invalid / sizeof *invalid; ++k)
        assert(!lw_preview_length(invalid[k], 4, 4, &used));
    return 0;
}
