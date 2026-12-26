#include <assert.h>
#include "../native/process_sample.h"

int main(void)
{
    LWProcessTime a = {81, 900, 9000}, b = {81, 900, 9250};
    assert(lw_process_cpu(&a, &b, 1000, 2000) == 250);
    assert(lw_process_cpu(&a, &b, 1000, 1000) == -1);
    assert(lw_process_cpu(&b, &a, 1000, 2000) == -1);
    assert(lw_process_cpu(0, &b, 1000, 2000) == -1);
    b.created++;
    assert(lw_process_cpu(&a, &b, 1000, 2000) == -1);
    b.created--;
    b.pid++;
    assert(lw_process_cpu(&a, &b, 1000, 2000) == -1);
    assert(lw_busy_cpu(100, 200, 30, 60) == 700);
    assert(lw_busy_cpu(100, 200, 30, 130) == 0);
    assert(lw_busy_cpu(100, 200, 30, 131) == -1);
    assert(lw_busy_cpu(100, 200, 30, 20) == -1);
    assert(lw_cpu_tenths(100, 103, 1) == 333);
    assert(lw_cpu_tenths(100, 103, 4) == 1000);
    assert(lw_cpu_tenths(0, UINT64_MAX, UINT64_MAX/2) == 500);
    return 0;
}
