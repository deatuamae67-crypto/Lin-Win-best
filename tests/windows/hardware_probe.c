#include <windows.h>
#include <stdio.h>
int main(void) {
    MEMORYSTATUSEX m = {0};
    SYSTEM_INFO s;
    m.dwLength = sizeof(m);
    if (!GlobalMemoryStatusEx(&m)) return 1;
    GetNativeSystemInfo(&s);
    if (!s.dwNumberOfProcessors || !m.ullTotalPhys) return 2;
    printf("RAM_MIB=%llu\nTHREADS=%lu\nARCH=%u\n", (unsigned long long)(m.ullTotalPhys/1048576), (unsigned long)s.dwNumberOfProcessors, (unsigned)s.wProcessorArchitecture);
    puts("LINWIN_HARDWARE_PROBE_READY");
    return 0;
}
