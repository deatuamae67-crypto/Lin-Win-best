#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <setupapi.h>
#include <stdio.h>
int main(void){
 HDEVINFO h=SetupDiGetClassDevsW(NULL,NULL,NULL,DIGCF_ALLCLASSES|DIGCF_PRESENT);
 if(h==INVALID_HANDLE_VALUE)return 1;
 DWORD count=0; SP_DEVINFO_DATA d={0}; d.cbSize=sizeof(d);
 while(SetupDiEnumDeviceInfo(h,count,&d))count++;
 DWORD err=GetLastError();
 SetupDiDestroyDeviceInfoList(h);
 if(err!=ERROR_NO_MORE_ITEMS || !count)return 2;
 printf("DEVICES=%lu\n",(unsigned long)count);
 puts("LINWIN_DEVICE_ENUM_READY");return 0;
}
