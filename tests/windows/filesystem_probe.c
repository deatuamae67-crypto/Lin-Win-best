#include <windows.h>
#include <stdio.h>
#include <string.h>
int main(void) {
 WCHAR dir[MAX_PATH], file[MAX_PATH], moved[MAX_PATH];
 DWORD n=GetTempPathW(MAX_PATH,dir), count=0;
 HANDLE h; char data[8]={0}; int ok=0;
 if (!n || n>=MAX_PATH || !GetTempFileNameW(dir,L"LW",0,file)) return 1;
 h=CreateFileW(file,GENERIC_READ|GENERIC_WRITE,0,NULL,OPEN_EXISTING,FILE_ATTRIBUTE_NORMAL,NULL);
 if(h==INVALID_HANDLE_VALUE){DeleteFileW(file);return 2;}
 if(WriteFile(h,"LinWin",6,&count,NULL)&&count==6&&FlushFileBuffers(h)&&SetFilePointer(h,0,NULL,FILE_BEGIN)==0&&ReadFile(h,data,6,&count,NULL)&&count==6&&memcmp(data,"LinWin",6)==0) ok=1;
 CloseHandle(h);
 if(!GetTempFileNameW(dir,L"LW",0,moved)){DeleteFileW(file);return 3;}
 if(!MoveFileExW(file,moved,MOVEFILE_REPLACE_EXISTING)) ok=0;
 DeleteFileW(file); if(!DeleteFileW(moved)) ok=0;
 printf("filesystem read/write/flush/rename: %s\n",ok?"PASS":"FAIL");
 return ok?0:4;
}
