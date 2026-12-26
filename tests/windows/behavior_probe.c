#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
int main(void) {
    puts("LINWIN_WIN_BEHAVIOR_STARTED");
    fflush(stdout);
    HANDLE job=CreateJobObjectW(NULL,NULL);
    if(!job) return 1;
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION set={0}, got={0};
    set.BasicLimitInformation.LimitFlags=JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
    set.BasicLimitInformation.ActiveProcessLimit=1;
    if(!SetInformationJobObject(job,JobObjectExtendedLimitInformation,&set,sizeof(set))) {CloseHandle(job);return 2;}
    if(!QueryInformationJobObject(job,JobObjectExtendedLimitInformation,&got,sizeof(got),NULL)) {CloseHandle(job);return 3;}
    CloseHandle(job);
    if(!(got.BasicLimitInformation.LimitFlags&JOB_OBJECT_LIMIT_ACTIVE_PROCESS)||got.BasicLimitInformation.ActiveProcessLimit!=1) return 4;
    HANDLE token=NULL, restricted=NULL;
    if(!OpenProcessToken(GetCurrentProcess(),TOKEN_DUPLICATE|TOKEN_QUERY,&token)) return 5;
    BOOL ok=CreateRestrictedToken(token,DISABLE_MAX_PRIVILEGE,0,NULL,0,NULL,0,NULL,&restricted);
    CloseHandle(token);
    if(!ok) return 6;
    CloseHandle(restricted);
    puts("LINWIN_WIN_BEHAVIOR_READY");
    return 0;
}
