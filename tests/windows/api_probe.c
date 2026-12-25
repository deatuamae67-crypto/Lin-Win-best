#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
int main(void) {
    const char *names[]={"WaitOnAddress","GetSystemTimePreciseAsFileTime","CreateJobObjectW","SetInformationJobObject","CreateRestrictedToken"};
    const char *libs[]={"kernel32.dll","kernel32.dll","kernel32.dll","kernel32.dll","advapi32.dll"};
    for(unsigned i=0;i<sizeof(names)/sizeof(names[0]);i++){
        HMODULE m=LoadLibraryA(libs[i]);
        printf("%s=%s\n",names[i],m && GetProcAddress(m,names[i])?"present":"missing");
        if(m) FreeLibrary(m);
    }
    HMODULE b=LoadLibraryA("bcrypt.dll");
    printf("BCryptGenRandom=%s\n",b && GetProcAddress(b,"BCryptGenRandom")?"present":"missing");
    if(b) FreeLibrary(b);
    puts("LINWIN_WIN_API_PROBE_COMPLETE");
    return 0;
}
