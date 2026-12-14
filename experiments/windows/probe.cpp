// Synthetic child source. No arguments, device access, files, network or descendants.
// A zero exit describes these local observations only. Require external controls.
#define WIN32_LEAN_AND_MEAN
#define _WIN32_WINNT 0x0A00
#include <windows.h>

int wmain() {
    BOOL in_job = FALSE;
    if (!IsProcessInJob(GetCurrentProcess(), nullptr, &in_job) || !in_job) return 10;

    HANDLE token = nullptr;
    if (!OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &token)) return 11;
    DWORD container = 0;
    DWORD length = 0;
    const BOOL queried = GetTokenInformation(token, TokenIsAppContainer,
                                            &container, sizeof(container), &length);
    const bool restricted = IsTokenRestricted(token) != FALSE;
    if (!CloseHandle(token)) return 12;
    if (!queried || length != sizeof(container) || container != 1) return 13;
    if (!restricted) return 14;

    PROCESS_MITIGATION_CHILD_PROCESS_POLICY child{};
    if (!GetProcessMitigationPolicy(GetCurrentProcess(), ProcessChildProcessPolicy,
                                    &child, sizeof(child)) || !child.NoChildProcessCreation)
        return 15;
    PROCESS_MITIGATION_DYNAMIC_CODE_POLICY dynamic{};
    if (!GetProcessMitigationPolicy(GetCurrentProcess(), ProcessDynamicCodePolicy,
                                    &dynamic, sizeof(dynamic)) || !dynamic.ProhibitDynamicCode)
        return 16;
    return 0;
}
