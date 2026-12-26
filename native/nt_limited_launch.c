/* Explicit-path, resource-limited launcher. Not a security sandbox. */
#include <windows.h>
#include <stdio.h>
#include <wchar.h>
#include "linwin_text.h"
int wmain(int argc,wchar_t **argv){
 HANDLE job=NULL, token=NULL, restricted=NULL;
 STARTUPINFOW si={0};
 PROCESS_INFORMATION pi={0};
 JOBOBJECT_EXTENDED_LIMIT_INFORMATION lim={0};
 DWORD code=1;
 wchar_t cmd[32768];
 DWORD attributes;

 if(argc!=2||!((((argv[1][0]>=L'A'&&argv[1][0]<=L'Z')||(argv[1][0]>=L'a'&&argv[1][0]<=L'z'))&&argv[1][1]==L':'&&argv[1][2]==L'\\'))||wcschr(argv[1],L'"')||wcslen(argv[1])>32760){
  fwprintf(stderr,L"Usage: nt-limited-launch C:\\absolute\\program.exe\n");return 2;
 }
 attributes=GetFileAttributesW(argv[1]);
 if(attributes==INVALID_FILE_ATTRIBUTES || (attributes&(FILE_ATTRIBUTE_DIRECTORY|FILE_ATTRIBUTE_REPARSE_POINT)))return 2;
 if(lw_format(cmd,32768,L"\"%ls\"",argv[1])<0)return 2;
 job=CreateJobObjectW(NULL,NULL);
 if(!job)goto done;
 lim.BasicLimitInformation.LimitFlags=JOB_OBJECT_LIMIT_ACTIVE_PROCESS|JOB_OBJECT_LIMIT_PROCESS_MEMORY|JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
 lim.BasicLimitInformation.ActiveProcessLimit=1;
 lim.ProcessMemoryLimit=256u*1024u*1024u;
 if(!SetInformationJobObject(job,JobObjectExtendedLimitInformation,&lim,sizeof lim))goto done;
 /* Disable privileges before creating the child; never fall back to the original token. */
 if(!OpenProcessToken(GetCurrentProcess(),TOKEN_DUPLICATE|TOKEN_QUERY|TOKEN_ASSIGN_PRIMARY,&token))goto done;
 if(!CreateRestrictedToken(token,DISABLE_MAX_PRIVILEGE,0,NULL,0,NULL,0,NULL,&restricted))goto done;
 si.cb=sizeof si;
 if(!CreateProcessAsUserW(restricted,argv[1],cmd,NULL,NULL,FALSE,CREATE_SUSPENDED,NULL,NULL,&si,&pi))goto done;
 if(!AssignProcessToJobObject(job,pi.hProcess)||ResumeThread(pi.hThread)==(DWORD)-1){
  TerminateProcess(pi.hProcess,1);goto done;
 }
 if(WaitForSingleObject(pi.hProcess,60000)!=WAIT_OBJECT_0){
  TerminateJobObject(job,1);goto done;
 }
 if(!GetExitCodeProcess(pi.hProcess,&code))code=1;
 done:
 if(job)CloseHandle(job);
 if(restricted)CloseHandle(restricted);
 if(token)CloseHandle(token);
 if(pi.hThread)CloseHandle(pi.hThread);
 if(pi.hProcess)CloseHandle(pi.hProcess);
 return (int)code;
}
