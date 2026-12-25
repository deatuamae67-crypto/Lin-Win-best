#include <windows.h>
#include <stdio.h>
int main(void) {
    DEVMODEW mode;
    DWORD i;
    for (i=0; i<4096; ++i) {
        ZeroMemory(&mode,sizeof mode);
        mode.dmSize=sizeof mode;
        if (!EnumDisplaySettingsW(NULL,i,&mode)) break;
        printf("MODE=%lux%lu BPP=%lu HZ=%lu\n",mode.dmPelsWidth,mode.dmPelsHeight,mode.dmBitsPerPel,mode.dmDisplayFrequency);
    }
    printf("MODES=%lu\n",i);
    return i ? 0 : 1;
}
