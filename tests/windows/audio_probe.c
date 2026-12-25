#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <mmsystem.h>
#include <stdio.h>
int main(void){
 UINT count=waveOutGetNumDevs();
 printf("WAVEOUT_DEVICES=%u\n",count);
 for(UINT i=0;i<count;i++){
   WAVEOUTCAPSW caps={0};
   if(waveOutGetDevCapsW(i,&caps,sizeof(caps))!=MMSYSERR_NOERROR)return 1;
 }
 puts("LINWIN_AUDIO_ENUM_READY");return 0;
}
