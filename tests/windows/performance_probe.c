#include <windows.h>
#include <stdio.h>
int main(void){
    LARGE_INTEGER f,a,b;
    MEMORYSTATUSEX m={0};
    volatile unsigned long v=1;
    unsigned long i;
    m.dwLength=sizeof m;
    if(!GlobalMemoryStatusEx(&m)||!QueryPerformanceFrequency(&f)||f.QuadPart<=0||!QueryPerformanceCounter(&a))return 1;
    for(i=0;i<10000000UL;i++)v=v*1664525UL+1013904223UL;
    if(!QueryPerformanceCounter(&b)||b.QuadPart<a.QuadPart)return 2;
    printf("CPU_LOOP_MS=%.3f TOTAL_RAM_BYTES=%llu AVAILABLE_RAM_BYTES=%llu UPTIME_MS=%lu CHECK=%lu\n",1000.0*(double)(b.QuadPart-a.QuadPart)/(double)f.QuadPart,(unsigned long long)m.ullTotalPhys,(unsigned long long)m.ullAvailPhys,(unsigned long)GetTickCount(),v);
    return 0;
}
