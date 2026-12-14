// Standalone Windows 11 x64 lab translation unit. No process creation entry point.
// Build as an object only. Keep SDK layouts and ownership outside the Rust graph.
#define WIN32_LEAN_AND_MEAN
#define _WIN32_WINNT 0x0A00
#include <windows.h>
#include <userenv.h>

namespace {
struct Profile final {
    HANDLE job = nullptr;
    PSID sid = nullptr;
    SECURITY_CAPABILITIES capabilities{};
    DWORD children = PROCESS_CREATION_CHILD_PROCESS_RESTRICTED;
    DWORD64 mitigations = PROCESS_CREATION_MITIGATION_POLICY_DEP_ENABLE |
                          PROCESS_CREATION_MITIGATION_POLICY_EXTENSION_POINT_DISABLE_ALWAYS_ON |
                          PROCESS_CREATION_MITIGATION_POLICY_PROHIBIT_DYNAMIC_CODE_ALWAYS_ON;
    LPPROC_THREAD_ATTRIBUTE_LIST attributes = nullptr;
    bool initialized = false;

    // Attribute values are borrowed by the SDK until list destruction.
    // No copying or relocation. The job handle is private and non-inheritable.
    Profile() = default;
    Profile(const Profile&) = delete;
    Profile& operator=(const Profile&) = delete;

    ~Profile() {
        if (initialized) DeleteProcThreadAttributeList(attributes);
        if (attributes) HeapFree(GetProcessHeap(), 0, attributes);
        if (sid) FreeSid(sid);
        if (job) CloseHandle(job);
    }

    HRESULT add(DWORD_PTR key, void* value, SIZE_T length) {
        if (UpdateProcThreadAttribute(attributes, 0, key, value, length, nullptr, nullptr))
            return S_OK;
        return failure();
    }

    static HRESULT failure() {
        const DWORD code = GetLastError();
        return code ? HRESULT_FROM_WIN32(code) : E_FAIL;
    }

    HRESULT prepare() {
        // Derivation does not create a profile or establish directory ACLs.
        HRESULT hr = DeriveAppContainerSidFromAppContainerName(L"ProjectIV.SyntheticProbe", &sid);
        if (FAILED(hr)) return hr;
        capabilities.AppContainerSid = sid; // empty capabilities, including network

        job = CreateJobObjectW(nullptr, nullptr);
        if (!job) return failure();
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits{};
        auto& basic = limits.BasicLimitInformation;
        basic.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE |
                           JOB_OBJECT_LIMIT_ACTIVE_PROCESS |
                           JOB_OBJECT_LIMIT_PROCESS_MEMORY;
        basic.ActiveProcessLimit = 1;
        limits.ProcessMemoryLimit = 128u * 1024u * 1024u;
        if (!SetInformationJobObject(job, JobObjectExtendedLimitInformation,
                                     &limits, sizeof(limits))) return failure();

        JOBOBJECT_EXTENDED_LIMIT_INFORMATION actual{};
        if (!QueryInformationJobObject(job, JobObjectExtendedLimitInformation,
                                       &actual, sizeof(actual), nullptr)) return failure();
        if (actual.BasicLimitInformation.LimitFlags != basic.LimitFlags ||
            actual.BasicLimitInformation.ActiveProcessLimit != 1 ||
            actual.ProcessMemoryLimit != limits.ProcessMemoryLimit) return E_ACCESSDENIED;

        SIZE_T bytes = 0;
        if (InitializeProcThreadAttributeList(nullptr, 4, 0, &bytes) ||
            GetLastError() != ERROR_INSUFFICIENT_BUFFER || bytes == 0 || bytes > 65536)
            return E_UNEXPECTED;
        attributes = static_cast<LPPROC_THREAD_ATTRIBUTE_LIST>(
            HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, bytes));
        if (!attributes) return E_OUTOFMEMORY;
        if (!InitializeProcThreadAttributeList(attributes, 4, 0, &bytes)) return failure();
        initialized = true;
        hr = add(PROC_THREAD_ATTRIBUTE_JOB_LIST, &job, sizeof(job));
        if (FAILED(hr)) return hr;
        hr = add(PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, &capabilities, sizeof(capabilities));
        if (FAILED(hr)) return hr;
        hr = add(PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY, &children, sizeof(children));
        if (FAILED(hr)) return hr;
        return add(PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY, &mitigations, sizeof(mitigations));
    }
};
} // namespace

// This result describes attribute preparation only. All objects die before return.
HRESULT prepare_isolation_experiment() {
    Profile profile;
    return profile.prepare();
}
