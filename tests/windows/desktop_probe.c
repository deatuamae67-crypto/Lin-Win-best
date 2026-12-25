#include <windows.h>
#include <stdio.h>
int main(void){
    HWND shell=GetShellWindow(),desktop=GetDesktopWindow();
    DWORD pid=0;
    if(!shell||!desktop||!IsWindow(shell)||!IsWindow(desktop))return 1;
    GetWindowThreadProcessId(shell,&pid);
    if(!pid||GetSystemMetrics(SM_CXSCREEN)<=0||GetSystemMetrics(SM_CYSCREEN)<=0)return 2;
    printf("SHELL_PID=%lu SCREEN=%dx%d\n",(unsigned long)pid,GetSystemMetrics(SM_CXSCREEN),GetSystemMetrics(SM_CYSCREEN));
    return 0;
}
