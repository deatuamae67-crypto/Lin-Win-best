#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
int main(void) {
    HANDLE job=CreateJobObjectW(NULL,NULL);
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION lim={0};
    PROCESS_INFORMATION pi={0};
    STARTUPINFOW si={0};
    WCHAR cmd[]=L"cmd.exe /c exit 0";
    DWORD status=0;
    int result=1;
    if(!job) return 1;
    lim.BasicLimitInformation.LimitFlags=JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
    lim.BasicLimitInformation.ActiveProcessLimit=1;
    si.cb=sizeof(si);
    if(!SetInformationJobObject(job,JobObjectExtendedLimitInformation,&lim,sizeof(lim))) goto done;
    if(!CreateProcessW(NULL,cmd,NULL,NULL,FALSE,CREATE_SUSPENDED,NULL,NULL,&si,&pi)) goto done;
    if(!AssignProcessToJobObject(job,pi.hProcess)) goto done;
    if(!TerminateJobObject(job,73)) goto done;
    if(WaitForSingleObject(pi.hProcess,5000)!=WAIT_OBJECT_0) goto done;
    if(!GetExitCodeProcess(pi.hProcess,&status)||status!=73) goto done;
    puts("LINWIN_JOB_TERMINATION_READY");
    result=0;
done:
    if(pi.hProcess){TerminateProcess(pi.hProcess,1);CloseHandle(pi.hProcess);}
    if(pi.hThread)CloseHandle(pi.hThread);
    CloseHandle(job);
    return result;
}
