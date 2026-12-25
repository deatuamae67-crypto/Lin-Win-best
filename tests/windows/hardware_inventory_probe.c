#include <windows.h>
#include <setupapi.h>
#include <stdio.h>
int main(void){
 HDEVINFO h=SetupDiGetClassDevsW(NULL,NULL,NULL,DIGCF_ALLCLASSES|DIGCF_PRESENT);
 SP_DEVINFO_DATA d;
 DWORD i=0,err;
 if(h==INVALID_HANDLE_VALUE)return 1;
 for(;;){
  WCHAR id[1024],name[512];
  ZeroMemory(&d,sizeof d);d.cbSize=sizeof d;
  if(!SetupDiEnumDeviceInfo(h,i,&d))break;
  if(SetupDiGetDeviceInstanceIdW(h,&d,id,1024,NULL)){
   if(!SetupDiGetDeviceRegistryPropertyW(h,&d,SPDRP_DEVICEDESC,NULL,(PBYTE)name,sizeof name,NULL))name[0]=0;
   name[511]=0;
   wprintf(L"DEVICE %ls | %ls\n",id,name);
  }
  ++i;
 }
 err=GetLastError();
 SetupDiDestroyDeviceInfoList(h);
 printf("PRESENT_DEVICES=%lu\n",(unsigned long)i);
 return err==ERROR_NO_MORE_ITEMS&&i>0?0:2;
}
