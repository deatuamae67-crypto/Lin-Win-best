#include <winsock2.h>
#include <stdio.h>
#include <string.h>
int main(void){WSADATA w; SOCKET listener=INVALID_SOCKET,client=INVALID_SOCKET,peer=INVALID_SOCKET;struct sockaddr_in a;int len=sizeof(a),ok=0;char buf[4];DWORD timeout=3000;
if(WSAStartup(MAKEWORD(2,2),&w))return 1;
memset(&a,0,sizeof(a));a.sin_family=AF_INET;a.sin_addr.s_addr=htonl(INADDR_LOOPBACK);
listener=socket(AF_INET,SOCK_STREAM,IPPROTO_TCP);client=socket(AF_INET,SOCK_STREAM,IPPROTO_TCP);
if(listener==INVALID_SOCKET||client==INVALID_SOCKET)goto done;
if(bind(listener,(struct sockaddr*)&a,sizeof(a))||listen(listener,1)||getsockname(listener,(struct sockaddr*)&a,&len)||connect(client,(struct sockaddr*)&a,sizeof(a)))goto done;
peer=accept(listener,NULL,NULL);if(peer==INVALID_SOCKET)goto done;
if(setsockopt(peer,SOL_SOCKET,SO_RCVTIMEO,(const char*)&timeout,sizeof(timeout)))goto done;
if(send(client,"LWIN",4,0)==4){int total=0;while(total<4){int n=recv(peer,buf+total,4-total,0);if(n<=0)break;total+=n;}ok=total==4&&!memcmp(buf,"LWIN",4);}
done:if(peer!=INVALID_SOCKET)closesocket(peer);if(client!=INVALID_SOCKET)closesocket(client);if(listener!=INVALID_SOCKET)closesocket(listener);WSACleanup();printf("TCP loopback: %s\n",ok?"PASS":"FAIL");return ok?0:2;}
