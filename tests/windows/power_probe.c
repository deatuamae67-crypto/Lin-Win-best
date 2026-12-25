#include <windows.h>
#include <powrprof.h>
#include <stdio.h>
int main(void) {
    SYSTEM_POWER_STATUS status;
    SYSTEM_POWER_CAPABILITIES caps;
    if (!GetSystemPowerStatus(&status)) return 1;
    printf("AC=%u BATTERY_PERCENT=%u\n", (unsigned)status.ACLineStatus, (unsigned)status.BatteryLifePercent);
    if (!GetPwrCapabilities(&caps)) return 2;
    printf("S3=%u S4=%u S5=%u BATTERY=%u\n", (unsigned)caps.SystemS3, (unsigned)caps.SystemS4, (unsigned)caps.SystemS5, (unsigned)caps.SystemBatteriesPresent);
    return 0;
}
