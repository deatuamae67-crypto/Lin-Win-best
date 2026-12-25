#include <windows.h>
#include <stdio.h>
int main(void) {
    MEMORY_BASIC_INFORMATION m;
    DWORD old;
    unsigned char *p=VirtualAlloc(NULL,4096,MEM_RESERVE|MEM_COMMIT,PAGE_READWRITE);
    if(!p)return 1;
    p[0]=42;
    if(!VirtualQuery(p,&m,sizeof m)||m.Protect!=PAGE_READWRITE)return 2;
    if(!VirtualProtect(p,4096,PAGE_READONLY,&old)||old!=PAGE_READWRITE)return 3;
    if(!VirtualQuery(p,&m,sizeof m)||m.Protect!=PAGE_READONLY||p[0]!=42)return 4;
    if(!VirtualFree(p,0,MEM_RELEASE))return 5;
    puts("MEMORY_PROTECTION_API_PASS");
    return 0;
}
