#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
int main(void) {
    MEMORYSTATUSEX mem = {0};
    SYSTEM_INFO si;
    mem.dwLength = sizeof(mem);
    if (!GlobalMemoryStatusEx(&mem)) return 1;
    GetNativeSystemInfo(&si);
    if (!si.dwNumberOfProcessors || !mem.ullTotalPhys) return 2;
    printf("RAM_MIB=%llu\nTHREADS=%lu\nARCH=%u\n", (unsigned long long)(mem.ullTotalPhys/1048576), (unsigned long)si.dwNumberOfProcessors, (unsigned)si.wProcessorArchitecture);
    printf("VIRTUALIZATION_VERIFIED=0\n");
    return 0;
}
