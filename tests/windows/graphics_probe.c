#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
int main(void){
 HDC dc=CreateCompatibleDC(NULL);
 if(!dc)return 1;
 HBITMAP bmp=CreateBitmap(16,16,1,32,NULL);
 if(!bmp){DeleteDC(dc);return 2;}
 HGDIOBJ old=SelectObject(dc,bmp);
 int ok=0;
 if(old && old!=HGDI_ERROR){
   COLORREF c=RGB(32,64,128);
   ok=SetPixel(dc,3,4,c)!=CLR_INVALID && GetPixel(dc,3,4)==c;
   SelectObject(dc,old);
 }
 DeleteObject(bmp);DeleteDC(dc);
 if(!ok)return 3;
 puts("LINWIN_GDI_READY");return 0;
}
