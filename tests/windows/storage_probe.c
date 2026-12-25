#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <string.h>
int main(void){
    WCHAR dir[MAX_PATH], file[MAX_PATH];
    char data[]="LINWIN_STORAGE", buf[sizeof(data)]={0};
    DWORD n=0, len=GetTempPathW(MAX_PATH,dir);
    if(!len || len>=MAX_PATH || !GetTempFileNameW(dir,L"LWB",0,file)) return 1;
    HANDLE h=CreateFileW(file,GENERIC_READ|GENERIC_WRITE,0,NULL,OPEN_EXISTING,FILE_ATTRIBUTE_TEMPORARY|FILE_FLAG_DELETE_ON_CLOSE,NULL);
    if(h==INVALID_HANDLE_VALUE){DeleteFileW(file);return 2;}
    BOOL ok=WriteFile(h,data,(DWORD)sizeof(data),&n,NULL) && n==sizeof(data) &&
        FlushFileBuffers(h) && SetFilePointer(h,0,NULL,FILE_BEGIN)==0 &&
        ReadFile(h,buf,(DWORD)sizeof(buf),&n,NULL) && n==sizeof(buf) && !memcmp(data,buf,sizeof(data));
    CloseHandle(h);
    if(!ok)return 3;
    puts("LINWIN_STORAGE_READY");return 0;
}
