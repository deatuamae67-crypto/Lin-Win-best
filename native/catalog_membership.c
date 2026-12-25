/* Legacy system catalog membership diagnostic; not signature verification. */
#define UNICODE
#define _UNICODE
#include <windows.h>
#include <mscat.h>
#include <stdio.h>
int wmain(int argc,wchar_t **argv){
 HCATADMIN admin=NULL;
 HCATINFO cat=NULL;
 HANDLE file=INVALID_HANDLE_VALUE;
 BYTE hash[128];
 DWORD len=sizeof hash;
 CATALOG_INFO info={0};
 int rc=2;
 if(argc!=2){fwprintf(stderr,L"Usage: catalog-membership <file>\n");return 2;}
 file=CreateFileW(argv[1],GENERIC_READ,FILE_SHARE_READ,NULL,OPEN_EXISTING,FILE_ATTRIBUTE_NORMAL,NULL);
 if(file==INVALID_HANDLE_VALUE)goto done;
 if(!CryptCATAdminAcquireContext(&admin,NULL,0))goto done;
 if(!CryptCATAdminCalcHashFromFileHandle(file,&len,hash,0)||!len||len>sizeof hash)goto done;
 cat=CryptCATAdminEnumCatalogFromHash(admin,hash,len,0,NULL);
 if(!cat){wprintf(L"No catalog match returned (error %lu)\n",GetLastError());rc=1;goto done;}
 info.cbStruct=sizeof info;
 if(!CryptCATCatalogInfoFromContext(cat,&info,0))goto done;
 wprintf(L"Catalog match: %ls\nMembership only; trust not verified.\n",info.wszCatalogFile);
 rc=0;
 done:
 if(cat)CryptCATAdminReleaseCatalogContext(admin,cat,0);
 if(admin)CryptCATAdminReleaseContext(admin,0);
 if(file!=INVALID_HANDLE_VALUE)CloseHandle(file);
 return rc;
}
