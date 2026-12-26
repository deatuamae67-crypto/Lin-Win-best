#ifndef LINWIN_PROCESS_SAMPLE_H
#define LINWIN_PROCESS_SAMPLE_H

#include <stdint.h>

typedef struct {
    uint32_t pid;
    uint64_t created;
    uint64_t used;
} LWProcessTime;

/* System and process totals are both kernel + user time in 100 ns units.
 * GetSystemTimes includes idle time in kernel time on all logical CPUs. */
static __inline int lw_cpu_tenths(uint64_t before, uint64_t after, uint64_t used)
{
    uint64_t delta;
    if (after <= before) return -1;
    delta = after - before;
    if (used >= delta) return 1000;
    return (int)(1000.0 * (double)used / (double)delta + 0.5);
}

static __inline int lw_process_cpu(const LWProcessTime *prior, const LWProcessTime *now,
                                   uint64_t before, uint64_t after)
{
    if (!prior || !now || !now->pid || !now->created || prior->pid != now->pid ||
        prior->created != now->created || now->used < prior->used) return -1;
    return lw_cpu_tenths(before, after, now->used - prior->used);
}

static __inline int lw_busy_cpu(uint64_t before, uint64_t after,
                                uint64_t idle_before, uint64_t idle_after)
{
    if (after <= before || idle_after < idle_before ||
        idle_after - idle_before > after - before) return -1;
    return lw_cpu_tenths(before, after, after - before - (idle_after - idle_before));
}
#endif
