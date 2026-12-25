/* Catalog membership diagnostic; not signature verification. */
#define UNICODE
#define _UNICODE
#include <windows.h>
#include <mscat.h>
#include <stdio.h>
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
 wprintf(L"%ls catalog match: %ls\nMembership only; trust not verified.\n",modern?L"SHA256":L"Legacy",info.wszCatalogFile);rc=0;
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
