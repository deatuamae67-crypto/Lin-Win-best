#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <GL/gl.h>
#include <stdio.h>
int main(void){
 HMODULE m=LoadLibraryW(L"opengl32.dll");
 if(!m)return 1;
 int ok=GetProcAddress(m,"wglCreateContext")!=NULL && GetProcAddress(m,"glGetString")!=NULL;
 FreeLibrary(m);
 if(!ok)return 2;
 puts("LINWIN_OPENGL_EXPORTS_READY");return 0;
}
