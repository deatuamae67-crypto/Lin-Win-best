#include <windows.h>
#include <stdio.h>
int main(void){
 DWORD mask=GetLogicalDrives(),i;
 if(!mask)return 1;
 for(i=0;i<26;i++)if(mask&(1UL<<i)){
  WCHAR root[]={L'A'+(WCHAR)i,L':',L'\\',0},fs[64];
  UINT type=GetDriveTypeW(root);
  DWORD flags=0;
  if(type==DRIVE_FIXED||type==DRIVE_RAMDISK){
   if(GetVolumeInformationW(root,NULL,0,NULL,NULL,&flags,fs,64))
    wprintf(L"VOLUME %ls TYPE=%u FS=%ls FLAGS=%08lx\n",root,type,fs,(unsigned long)flags);
   else wprintf(L"VOLUME %ls QUERY_ERROR=%lu\n",root,(unsigned long)GetLastError());
  }else wprintf(L"VOLUME %ls TYPE=%u\n",root,type);
 }
 return 0;
}
