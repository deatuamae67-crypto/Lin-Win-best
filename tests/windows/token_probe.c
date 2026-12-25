#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
int main(void) {
    HANDLE token = NULL;
    DWORD size = 0, i;
    TOKEN_PRIVILEGES *privs = NULL;
    LUID traverse;
    int result = 1;
    if (!OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &token)) goto done;
    if (!LookupPrivilegeValueW(NULL, L"SeChangeNotifyPrivilege", &traverse)) goto done;
    GetTokenInformation(token, TokenPrivileges, NULL, 0, &size);
    if (!size || GetLastError() != ERROR_INSUFFICIENT_BUFFER) goto done;
    privs = (TOKEN_PRIVILEGES *)malloc(size);
    if (!privs || !GetTokenInformation(token, TokenPrivileges, privs, size, &size)) goto done;
    for (i = 0; i < privs->PrivilegeCount; ++i) {
        LUID_AND_ATTRIBUTES p = privs->Privileges[i];
        if ((p.Attributes & SE_PRIVILEGE_ENABLED) &&
            (p.Luid.LowPart != traverse.LowPart || p.Luid.HighPart != traverse.HighPart)) {
            fprintf(stderr, "Unexpected enabled privilege\n");
            goto done;
        }
    }
    puts("LINWIN_RESTRICTED_PRIVILEGES_OK");
    result = 0;
done:
    free(privs);
    if (token) CloseHandle(token);
    return result;
}
