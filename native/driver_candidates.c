/* Enumerate compatible installed driver candidates without installing them. */
#define UNICODE
#define _UNICODE
#include <windows.h>
#include <setupapi.h>
#include <stdio.h>
int wmain(void) {
 HDEVINFO set=SetupDiGetClassDevsW(NULL,NULL,NULL,DIGCF_PRESENT|DIGCF_ALLCLASSES);
 DWORD i; int rc=0;
 if(set==INVALID_HANDLE_VALUE)return 1;
 for(i=0;;++i){
  SP_DEVINFO_DATA dev={0}; DWORD j;
  dev.cbSize=sizeof dev;
  if(!SetupDiEnumDeviceInfo(set,i,&dev)){if(GetLastError()!=ERROR_NO_MORE_ITEMS)rc=2;break;}
  if(!SetupDiBuildDriverInfoList(set,&dev,SPDIT_COMPATDRIVER)){fwprintf(stderr,L"Device %lu: candidate query failed (%lu)\n",i,GetLastError());rc=2;continue;}
  for(j=0;;++j){
   SP_DRVINFO_DATA_W driver={0}; SP_DRVINSTALL_PARAMS params={0};
   driver.cbSize=sizeof driver;params.cbSize=sizeof params;
   if(!SetupDiEnumDriverInfoW(set,&dev,SPDIT_COMPATDRIVER,j,&driver)){if(GetLastError()!=ERROR_NO_MORE_ITEMS)rc=2;break;}
   wprintf(L"Device %lu | %.255ls | %.255ls | version=%llu",i,driver.Description,driver.ProviderName,(unsigned long long)driver.DriverVersion);
   if(SetupDiGetDriverInstallParamsW(set,&dev,&driver,&params))wprintf(L" | rank=%lu",params.Rank);
   wprintf(L"\n");
  }
  if(!SetupDiDestroyDriverInfoList(set,&dev,SPDIT_COMPATDRIVER))rc=2;
 }
 SetupDiDestroyDeviceInfoList(set);return rc;
}
