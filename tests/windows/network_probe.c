#define WIN32_LEAN_AND_MEAN
#include <winsock2.h>
#include <stdio.h>
int main(void){
    WSADATA w; SOCKET s=INVALID_SOCKET; struct sockaddr_in addr={0}; int n=sizeof(addr),rc=1;
    if(WSAStartup(MAKEWORD(2,2),&w))return 1;
    s=socket(AF_INET,SOCK_STREAM,IPPROTO_TCP);
    if(s==INVALID_SOCKET)goto done;
    addr.sin_family=AF_INET;addr.sin_addr.s_addr=htonl(INADDR_LOOPBACK);
    if(bind(s,(struct sockaddr*)&addr,sizeof(addr)) || listen(s,1) || getsockname(s,(struct sockaddr*)&addr,&n) || !addr.sin_port)goto done;
    puts("LINWIN_LOOPBACK_READY");rc=0;
done:
    if(s!=INVALID_SOCKET)closesocket(s);
    WSACleanup();return rc;
}
