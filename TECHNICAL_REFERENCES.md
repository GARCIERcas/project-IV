# Technical references

Public HTML reviewed in excerpts on 2026-12-14 UTC. Each row gives the narrow observation and its design implication. Recheck by opening the linked API or named topic, locating the cited term and recording version, access date and differences before implementation. Live pages can change. No SDK, sample or binary incorporated.

ID | Primary source | Scope
---|---|---
M1 | [pe-format](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format) | PE/COFF headers identify a target machine. No title format inference.
M2 | [appcontainer-isolation](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation) | AppContainer isolation spans resources including devices and network. Test actual grants.
M3 | [job-objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects) | Jobs manage process groups and resource limits. File access needs separate controls.
M4 | [nf-d3d12-id3d12device-checkfeaturesupport](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/nf-d3d12-id3d12device-checkfeaturesupport) | CheckFeatureSupport queries graphics driver support. Check return status first.
M5 | [ns-dxgi1_4-dxgi_query_video_memory_info](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/ns-dxgi1_4-dxgi_query_video_memory_info) | DXGI reports Budget and CurrentUsage separately. Recheck under pressure.
M6 | [cpu-sets](https://learn.microsoft.com/en-us/windows/win32/procthread/cpu-sets) | CPU Sets express soft affinity. Compare with default scheduling.
M7 | [nf-sysinfoapi-getlogicalprocessorinformationex](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getlogicalprocessorinformationex) | RelationCache identifies logical processors sharing a cache, insufficient to identify stacked cache.
G1 | [introduction](https://learn.microsoft.com/en-us/gaming/gdk/docs/gdk-dev/intro/introduction) | Archived GDK introduction distinguishes PC and Xbox, including Xbox-specific DX12x and Game OS guarantees. Context only.
G2 | [get-started-home](https://learn.microsoft.com/en-us/gaming/gdk/docs/gdk-dev/get-started/get-started-home) | Archived getting-started index points to docs.xbox.com. Require current documentation before applicability decisions.
M11 | [dynamic-link-library-security](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-security) | DLL search order creates a substitution risk. Exclude writable lookup roots.
M12 | [nf-wintrust-winverifytrust](https://learn.microsoft.com/en-us/windows/win32/api/wintrust/nf-wintrust-winverifytrust) | WinVerifyTrust invokes a trust provider. Separately bind expected publisher and digest.
M13 | [restricted-tokens](https://learn.microsoft.com/en-us/windows/win32/secauthz/restricted-tokens) | Restricted tokens can remove privileges and restrict SID use. Audit residual rights.
M14 | [nf-processthreadsapi-updateprocthreadattribute](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute) | Process creation attributes include an explicit handle list and mitigation policy.
M15 | [reparse-points](https://learn.microsoft.com/en-us/windows/win32/fileio/reparse-points) | Reparse points carry data interpreted by file systems or filters. Treat unknown tags as denial.
M17 | [dx-graphics-hlsl-models](https://learn.microsoft.com/en-us/windows/win32/direct3dhlsl/dx-graphics-hlsl-models) | Shader models define multiple stage profiles. Record exact compile target.
M18 | [wasapi](https://learn.microsoft.com/en-us/windows/win32/coreaudio/wasapi) | WASAPI manages endpoint audio flow. Measure buffering independently.
M19 | [about-raw-input](https://learn.microsoft.com/en-us/windows/win32/inputdev/about-raw-input) | Raw Input can deliver background input with INPUTSINK. Exclude that mode.
M20 | [access-control-lists](https://learn.microsoft.com/en-us/windows/win32/secauthz/access-control-lists) | A DACL controls trustee access. Verify effective rights, including inheritance.
M25 | [user-mode-heap-synchronization](https://learn.microsoft.com/en-us/windows/win32/direct3d12/user-mode-heap-synchronization) | Queue signals and waits can order cross-engine work. Track completion per queue.
N1 | [dlss](https://developer.nvidia.com/rtx/dlss) | DLSS overview distinguishes Super Resolution and Multi Frame Generation. No SDK rights inferred.
N2 | [reflex](https://developer.nvidia.com/performance-rendering-tools/reflex) | Reflex targets click-to-photon latency. A software timestamp alone cannot demonstrate it.
A1 | [amd-ryzen-7-9800x3d.html](https://www.amd.com/en/products/processors/desktops/ryzen/9000-series/amd-ryzen-7-9800x3d.html) | 9800X3D specification lists 96 MB L3. Capacity does not prove a scheduling advantage.
R1 | [workspaces.html](https://doc.rust-lang.org/cargo/reference/workspaces.html) | Cargo permits a virtual manifest. Use one workspace lock.

## Open research queue

UNVERIFIED pending versioned primary documentation and rights review. Obtain Windows SDK contracts for DirectStorage, DXR, enhanced barriers, XAudio2, XInput and GameInput, Microsoft DXC validation rules, NVIDIA per-feature integration guides and AMD generation-specific topology guidance. Record exact sections and testable requirements separately before handoff. No current title-specific specification was supplied.

## Phase 1 excerpts · Microsoft Learn · 2026-12-14 UTC

- W1 [Creation attributes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute) and [security capabilities](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-security_capabilities) describe child policy, AppContainer identity and job assignment.
- W2 [Basic job limits](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_limit_information) describes last-handle termination. [Token information](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-gettokeninformation) describes class-based inspection.
- W3 [Handle information](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex) lists FileIdInfo, FileStandardInfo and FileAttributeTagInfo. [LoadLibraryExW](https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw) describes restricted search flags. See also M11–M12. No evidence of immutable mapping from these features alone.
