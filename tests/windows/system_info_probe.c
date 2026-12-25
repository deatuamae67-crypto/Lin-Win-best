#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
int main(void){
 SYSTEM_POWER_STATUS p;
 if(!GetSystemPowerStatus(&p))return 1;
 printf("AC_STATUS=%u BATTERY_FLAG=%u\n",(unsigned)p.ACLineStatus,(unsigned)p.BatteryFlag);
 WCHAR root[MAX_PATH],fs[64];
 if(!GetWindowsDirectoryW(root,MAX_PATH))return 2;
 root[3]=0;
 if(!GetVolumeInformationW(root,NULL,0,NULL,NULL,NULL,fs,64))return 3;
 wprintf(L"SYSTEM_FS=%ls\n",fs);
 puts("LINWIN_SYSTEM_INFO_READY");return 0;
}
