#define UNICODE
#define _UNICODE
#include <windows.h>
#include <mmsystem.h>
#include <wchar.h>
#include "linwin_text.h"
static HWND slider,status,muteButton,maxButton;
static HWAVEOUT device;
static void refresh(void){
 DWORD v;wchar_t text[128];
 if(!device||waveOutGetVolume(device,&v)!=MMSYSERR_NOERROR){SetWindowTextW(status,L"Volume control unavailable");EnableWindow(slider,FALSE);if(muteButton)EnableWindow(muteButton,FALSE);if(maxButton)EnableWindow(maxButton,FALSE);return;}
 EnableWindow(slider,TRUE);if(muteButton)EnableWindow(muteButton,TRUE);if(maxButton)EnableWindow(maxButton,TRUE);
 lw_format(text,128,L"Left: %u%%   Right: %u%%",(unsigned)(LOWORD(v)*100u/65535u),(unsigned)(HIWORD(v)*100u/65535u));SetWindowTextW(status,text);
}
static void volume(HWND h,int percent){
 DWORD v;
 if(percent<0||percent>100)return;
 v=(DWORD)percent*65535u/100u;
 if(!device||waveOutSetVolume(device,MAKELONG(v,v))!=MMSYSERR_NOERROR)MessageBoxW(h,L"Volume change unavailable.",L"Lin-Win Audio",MB_OK|MB_ICONERROR);
 refresh();
}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l){
 switch(m){
 case WM_CREATE:{
 WAVEFORMATEX fmt={0};fmt.wFormatTag=WAVE_FORMAT_PCM;fmt.nChannels=2;fmt.nSamplesPerSec=44100;fmt.wBitsPerSample=16;fmt.nBlockAlign=4;fmt.nAvgBytesPerSec=176400;
 status=CreateWindowW(L"STATIC",L"",WS_CHILD|WS_VISIBLE,12,12,340,28,h,NULL,NULL,NULL);
 slider=CreateWindowW(L"BUTTON",L"50%",WS_CHILD|WS_VISIBLE|WS_TABSTOP,120,48,90,30,h,(HMENU)(INT_PTR)2,NULL,NULL);
 if(!status||!slider||!(muteButton=CreateWindowW(L"BUTTON",L"Mute",WS_CHILD|WS_VISIBLE|WS_TABSTOP,12,48,90,30,h,(HMENU)(INT_PTR)1,NULL,NULL))||!(maxButton=CreateWindowW(L"BUTTON",L"100%",WS_CHILD|WS_VISIBLE|WS_TABSTOP,228,48,90,30,h,(HMENU)(INT_PTR)3,NULL,NULL)))return -1;
 if(waveOutOpen(&device,WAVE_MAPPER,&fmt,0,0,CALLBACK_NULL)!=MMSYSERR_NOERROR)device=NULL;
 refresh();return 0;}
 case WM_COMMAND:if(HIWORD(w)==BN_CLICKED&&LOWORD(w)>=1&&LOWORD(w)<=3)volume(h,(LOWORD(w)-1)*50);return 0;
 case WM_DESTROY:if(device)waveOutClose(device);PostQuitMessage(0);return 0;
 default:return DefWindowProcW(h,m,w,l);}
}
int WINAPI wWinMain(HINSTANCE i,HINSTANCE p,LPWSTR c,int s){WNDCLASSW wc={0};HWND h;MSG m;BOOL r;(void)p;(void)c;wc.lpfnWndProc=proc;wc.hInstance=i;wc.lpszClassName=L"LinWinAudio";wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);if(!RegisterClassW(&wc))return 1;h=CreateWindowW(wc.lpszClassName,L"Lin-Win Audio",WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,380,150,NULL,NULL,i,NULL);if(!h)return 2;ShowWindow(h,s);while((r=GetMessageW(&m,NULL,0,0))>0){if(!IsDialogMessageW(h,&m)){TranslateMessage(&m);DispatchMessageW(&m);}}return r<0?3:(int)m.wParam;}
