#include <windows.h>
#include <stdio.h>
static volatile LONG counter;
static DWORD WINAPI worker(LPVOID arg){int i;(void)arg;for(i=0;i<10000;i++)InterlockedIncrement(&counter);return 0;}
int main(void){HANDLE threads[4];DWORD i,r;for(i=0;i<4;i++){threads[i]=CreateThread(NULL,0,worker,NULL,0,NULL);if(!threads[i]){while(i)CloseHandle(threads[--i]);return 1;}}
r=WaitForMultipleObjects(4,threads,TRUE,10000);for(i=0;i<4;i++)CloseHandle(threads[i]);printf("thread synchronization: %ld\n",counter);return r==WAIT_OBJECT_0&&counter==40000?0:2;}
