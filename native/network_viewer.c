#define UNICODE
#define _UNICODE
#include <winsock2.h>
#include <windows.h>
#include <iphlpapi.h>
#include <wchar.h>
static HWND list;
static void address_line(const wchar_t *label,SOCKET_ADDRESS addr){
 wchar_t value[128],line[256];DWORD len=128;
 if(!addr.lpSockaddr||addr.iSockaddrLength<(int)sizeof(addr.lpSockaddr->sa_family))return;
 if(WSAAddressToStringW(addr.lpSockaddr,(DWORD)addr.iSockaddrLength,NULL,value,&len)==0){
 _snwprintf_s(line,256,_TRUNCATE,L"    %ls: %ls",label,value);
 SendMessageW(list,LB_ADDSTRING,0,(LPARAM)line);}
}

static void refresh(void){
 WSADATA ws;
 ULONG size=0,rc; IP_ADAPTER_ADDRESSES *buf=NULL,*a; int tries;
 SendMessageW(list,LB_RESETCONTENT,0,0);
 if(WSAStartup(MAKEWORD(2,2),&ws)){SendMessageW(list,LB_ADDSTRING,0,(LPARAM)L"Winsock unavailable");return;}
 rc=GetAdaptersAddresses(AF_UNSPEC,0,NULL,NULL,&size);
 for(tries=0;rc==ERROR_BUFFER_OVERFLOW&&tries<3;tries++){
 if(!size||size>16*1024*1024)break;
 if(buf)HeapFree(GetProcessHeap(),0,buf);
 buf=HeapAlloc(GetProcessHeap(),0,size);if(!buf)break;
 rc=GetAdaptersAddresses(AF_UNSPEC,0,NULL,buf,&size);
 }
 if(rc==ERROR_NO_DATA){SendMessageW(list,LB_ADDSTRING,0,(LPARAM)L"No network adapters found");}
 else if(rc==NO_ERROR&&buf){
 for(a=buf;a;a=a->Next){wchar_t line[1024];_snwprintf_s(line,1024,_TRUNCATE,L"%ls | interface %lu | status %u | MTU %lu",a->FriendlyName?a->FriendlyName:L"(unnamed)",a->IfIndex,(unsigned)a->OperStatus,a->Mtu);SendMessageW(list,LB_ADDSTRING,0,(LPARAM)line);
 {IP_ADAPTER_UNICAST_ADDRESS *u;IP_ADAPTER_DNS_SERVER_ADDRESS *d;
 for(u=a->FirstUnicastAddress;u;u=u->Next)address_line(L"IP",u->Address);
 for(d=a->FirstDnsServerAddress;d;d=d->Next)address_line(L"DNS",d->Address);
 if(a->Description){_snwprintf_s(line,1024,_TRUNCATE,L"    Description: %ls",a->Description);SendMessageW(list,LB_ADDSTRING,0,(LPARAM)line);}
 _snwprintf_s(line,1024,_TRUNCATE,L"    DHCP: %ls | interface type: %lu",(a->Flags&IP_ADAPTER_DHCP_ENABLED)?L"enabled":L"not enabled",a->IfType);
 SendMessageW(list,LB_ADDSTRING,0,(LPARAM)line);}
 }
 }else {wchar_t error[128];_snwprintf_s(error,128,_TRUNCATE,L"Adapter enumeration unavailable (error %lu)",rc);SendMessageW(list,LB_ADDSTRING,0,(LPARAM)error);}
 if(buf)HeapFree(GetProcessHeap(),0,buf);
 WSACleanup();
}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l){
 switch(m){
 case WM_CREATE:
 if(!CreateWindowW(L"BUTTON",L"Refresh",WS_CHILD|WS_VISIBLE,8,8,100,28,h,(HMENU)(INT_PTR)1,NULL,NULL))return -1;
 list=CreateWindowW(L"LISTBOX",NULL,WS_CHILD|WS_VISIBLE|WS_VSCROLL|WS_HSCROLL|LBS_NOINTEGRALHEIGHT,8,44,600,300,h,NULL,NULL,NULL);
 if(!list)return -1;SendMessageW(list,LB_SETHORIZONTALEXTENT,1400,0);refresh();return 0;
 case WM_SIZE:if(list)MoveWindow(list,8,44,LOWORD(l)>16?LOWORD(l)-16:0,HIWORD(l)>52?HIWORD(l)-52:0,TRUE);return 0;
 case WM_COMMAND:if(LOWORD(w)==1&&HIWORD(w)==BN_CLICKED)refresh();return 0;
 case WM_DESTROY:PostQuitMessage(0);return 0;
 default:return DefWindowProcW(h,m,w,l);}
}
int WINAPI wWinMain(HINSTANCE i,HINSTANCE p,LPWSTR c,int s){WNDCLASSW wc={0};HWND h;MSG m;BOOL r;(void)p;(void)c;wc.lpfnWndProc=proc;wc.hInstance=i;wc.lpszClassName=L"LinWinNetwork";wc.hCursor=LoadCursorW(NULL,IDC_ARROW);wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);if(!RegisterClassW(&wc))return 1;h=CreateWindowW(wc.lpszClassName,L"Lin-Win Network Interfaces",WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,720,480,NULL,NULL,i,NULL);if(!h)return 2;ShowWindow(h,s);while((r=GetMessageW(&m,NULL,0,0))>0){TranslateMessage(&m);DispatchMessageW(&m);}return r<0?3:(int)m.wParam;}
