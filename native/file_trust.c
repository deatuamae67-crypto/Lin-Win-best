/* Offline Authenticode trust diagnostic, not a driver installation gate. */
#define UNICODE
#define _UNICODE
#include <windows.h>
#include <wintrust.h>
#include <softpub.h>
#include <stdio.h>
int wmain(int argc,wchar_t **argv){
 GUID policy=WINTRUST_ACTION_GENERIC_VERIFY_V2;
 WINTRUST_FILE_INFO file={0};
 WINTRUST_DATA data={0};
 LONG status;
 if(argc!=2){fwprintf(stderr,L"Usage: file-trust <file>\n");return 2;}
 file.cbStruct=sizeof file;file.pcwszFilePath=argv[1];
 data.cbStruct=sizeof data;data.dwUIChoice=WTD_UI_NONE;
 data.fdwRevocationChecks=WTD_REVOKE_WHOLECHAIN;
 data.dwUnionChoice=WTD_CHOICE_FILE;data.pFile=&file;
 data.dwStateAction=WTD_STATEACTION_VERIFY;
 data.dwProvFlags=WTD_CACHE_ONLY_URL_RETRIEVAL|WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT;
 status=WinVerifyTrust(NULL,&policy,&data);
 data.dwStateAction=WTD_STATEACTION_CLOSE;
 WinVerifyTrust(NULL,&policy,&data);
 wprintf(L"Offline Authenticode status: 0x%08lX\n",(unsigned long)status);
 return status==ERROR_SUCCESS?0:1;
}
