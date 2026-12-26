/* Offline catalog trust diagnostic; not kernel driver signing policy. */
#define UNICODE
#define _UNICODE
#include <windows.h>
#include <mscat.h>
#include <wintrust.h>
#include <softpub.h>
#include <stdio.h>
#include "linwin_text.h"
typedef BOOL (WINAPI *Acquire2)(HCATADMIN*,const GUID*,PCWSTR,void*,DWORD);
typedef BOOL (WINAPI *Hash2)(HCATADMIN,HANDLE,DWORD*,BYTE*,DWORD);
static int query(HANDLE file,Acquire2 acquire,Hash2 hash2,BOOL modern){
 HCATADMIN admin=NULL; HCATINFO cat=NULL;
 BYTE hash[128]; DWORD len=sizeof hash;
 CATALOG_INFO info={0}; LARGE_INTEGER zero={0};
 int rc=2;
 if(!SetFilePointerEx(file,zero,NULL,FILE_BEGIN))return 2;
 if(modern){if(!acquire(&admin,NULL,L"SHA256",NULL,0))goto done;}
 else if(!CryptCATAdminAcquireContext(&admin,NULL,0))goto done;
 if(!(modern?hash2(admin,file,&len,hash,0):CryptCATAdminCalcHashFromFileHandle(file,&len,hash,0))||!len||len>sizeof hash)goto done;
 cat=CryptCATAdminEnumCatalogFromHash(admin,hash,len,0,NULL);
 if(!cat){wprintf(L"%ls: no match returned (error %lu)\n",modern?L"SHA256":L"Legacy",GetLastError());rc=1;goto done;}
 info.cbStruct=sizeof info;
 if(!CryptCATCatalogInfoFromContext(cat,&info,0))goto done;
 {
  GUID policy=WINTRUST_ACTION_GENERIC_VERIFY_V2;
  WINTRUST_CATALOG_INFO member={0};
  WINTRUST_DATA trust={0};
  wchar_t tag[257]; DWORD i; LONG status;
  for(i=0;i<len;i++)lw_format(tag+2*i,257-2*i,L"%02X",(unsigned)hash[i]);
  member.cbStruct=sizeof member;
  member.pcwszCatalogFilePath=info.wszCatalogFile;
  member.pcwszMemberTag=tag;
  member.pcwszMemberFilePath=NULL;
  member.hMemberFile=file;
  member.pbCalculatedFileHash=hash;
  member.cbCalculatedFileHash=len;
  member.hCatAdmin=admin;
  trust.cbStruct=sizeof trust;
  trust.dwUIChoice=WTD_UI_NONE;
  trust.fdwRevocationChecks=WTD_REVOKE_WHOLECHAIN;
  trust.dwUnionChoice=WTD_CHOICE_CATALOG;
  trust.pCatalog=&member;
  trust.dwStateAction=WTD_STATEACTION_VERIFY;
  trust.dwProvFlags=WTD_CACHE_ONLY_URL_RETRIEVAL|WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT;
  status=WinVerifyTrust(NULL,&policy,&trust);
  trust.dwStateAction=WTD_STATEACTION_CLOSE;
  WinVerifyTrust(NULL,&policy,&trust);
  wprintf(L"%ls catalog: %ls | offline trust status=0x%08lX\n",modern?L"SHA256":L"Legacy",info.wszCatalogFile,(unsigned long)status);
  rc=status==ERROR_SUCCESS?0:2;
 }
 done:
 if(cat)CryptCATAdminReleaseCatalogContext(admin,cat,0);
 if(admin)CryptCATAdminReleaseContext(admin,0);
 return rc;
}
int wmain(int argc,wchar_t **argv){
 HANDLE file; HMODULE module; Acquire2 acquire; Hash2 hash2;
 int modern=2,legacy;
 if(argc!=2){fwprintf(stderr,L"Usage: catalog-membership <file>\n");return 2;}
 file=CreateFileW(argv[1],GENERIC_READ,FILE_SHARE_READ,NULL,OPEN_EXISTING,FILE_ATTRIBUTE_NORMAL,NULL);
 if(file==INVALID_HANDLE_VALUE)return 2;
 module=GetModuleHandleW(L"wintrust.dll");
 acquire=module?(Acquire2)GetProcAddress(module,"CryptCATAdminAcquireContext2"):NULL;
 hash2=module?(Hash2)GetProcAddress(module,"CryptCATAdminCalcHashFromFileHandle2"):NULL;
 if(acquire&&hash2)modern=query(file,acquire,hash2,TRUE);
 else wprintf(L"SHA256 catalog API unavailable\n");
 legacy=query(file,NULL,NULL,FALSE);
 CloseHandle(file);
 if(modern==0||legacy==0)return 0;
 return modern==2||legacy==2?2:1;
}
