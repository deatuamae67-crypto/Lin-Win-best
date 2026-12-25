#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
int main(void){
 const WCHAR *dlls[]={L"d3d9.dll",L"d3d11.dll",L"d3d12.dll",L"vulkan-1.dll"};
 const char *names[]={"Direct3DCreate9","D3D11CreateDevice","D3D12CreateDevice","vkGetInstanceProcAddr"};
 for(unsigned i=0;i<4;i++){
 HMODULE m=LoadLibraryW(dlls[i]);
 printf("%s=%s\n",names[i],m && GetProcAddress(m,names[i])?"present":"missing");
 if(m)FreeLibrary(m);
 }
 puts("LINWIN_GRAPHICS_INVENTORY_COMPLETE");return 0;
}
