// Windissect exact-build RVA call helpers. DO NOT EDIT.
// Configure set_resolver() with a loader that validates the expected build.
#pragma once
#include <cstddef>
#include <cstdint>
#include <cstdlib>

#if defined(_M_IX86) || defined(__i386__)
#error "Windissect typed direct calls currently require the Windows x64 ABI"
#endif

namespace windissect_calls {
using ResolveRva = const void* (*)(std::uint32_t);
#if defined(_WIN32)
extern "C" __declspec(dllimport) void* __stdcall GetModuleHandleW(const wchar_t*);
[[nodiscard]] inline const void* default_resolver(std::uint32_t rva) {
static constexpr wchar_t module_name[13] = {0x006F, 0x006C, 0x0065, 0x0061, 0x0075, 0x0074, 0x0033, 0x0032, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000};
const auto base = static_cast<const std::uint8_t*>(GetModuleHandleW(module_name));
if (base == nullptr) return nullptr;
const auto pe = *reinterpret_cast<const std::uint32_t*>(base + 0x3c);
const auto live_timestamp = *reinterpret_cast<const std::uint32_t*>(base + pe + 8);
const auto image_size = *reinterpret_cast<const std::uint32_t*>(base + pe + 80);
if (live_timestamp != 1588641742U || rva >= image_size) return nullptr;
return base + rva;
}
inline ResolveRva resolver = nullptr; // Explicit identity/lifetime-validating resolver required.
#else
inline ResolveRva resolver = nullptr;
#endif
inline void set_resolver(ResolveRva value) noexcept { resolver = value; }
[[nodiscard]] inline const void* require(std::uint32_t rva) {
if (resolver == nullptr) std::abort();
const void* address = resolver(rva);
if (address == nullptr) std::abort();
return address;
}
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "7055dddc746e2c251d373e55b3a67248966f5a76dd001e7f40b64cf18843c762"; }

// RVA 0x19F4; ?Div96By32@@YAKPEAKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_Div96By32(void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19F4U)));
    return target(p0, p1);
}

// RVA 0x1C70; ?GetImplTypeFlags@CTypeInfo2@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C70U)));
    return target(self, p0, p1);
}

// RVA 0x1D10; ?GetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D10U)));
    return target(self, p0, p1);
}

// RVA 0x1D54; ?GetItemCustomData@CTypeLib2@@QEAAJKPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetItemCustomData(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D54U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1DF0; ?DecFixInt@@YAKPEAUtagDEC@@0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_DecFixInt(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DF0U)));
    return target(p0, p1);
}

// RVA 0x1E28; ?GetFuncIndexOfMemidInvkind@ElemInfoTable@@QEAAJJIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetFuncIndexOfMemidInvkind(void* self, std::int32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E28U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1E80; ?GetFuncIndexOfElemInvkind@ElemInfoTable@@QEAAJIIHPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetFuncIndexOfElemInvkind(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E80U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2268; ?DpMul@@YAXAEAUDBLPREC@@0@Z; PDB internal.
inline void global_DpMul(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2268U)));
    target(p0, p1);
}

// RVA 0x2358; ?fnDblPower10@@YANH@Z; PDB internal.
[[nodiscard]] inline double global_fnDblPower10(std::int32_t p0) {
    using Fn = double (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2358U)));
    return target(p0);
}

// RVA 0x384C; ?MulPower10@@YAJPEANNH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_MulPower10(void* p0, double p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x384CU)));
    return target(p0, p1, p2);
}

// RVA 0x3C88; ?ISOADIGIT@@YAHKG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ISOADIGIT(std::uint32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C88U)));
    return target(p0, p1);
}

// RVA 0x3CBC; ?Create@CNumInfo@@SAJKKPEAPEAV1@PEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CNumInfo_Create(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CBCU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x3E6C; ?GETOADIGIT@@YAHKG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GETOADIGIT(std::uint32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E6CU)));
    return target(p0, p1);
}

// RVA 0x3E9C; ?Release@CNumInfo@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CNumInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E9CU)));
    return target(self);
}

// RVA 0x3F00; ?Init@CNumInfo@@AEAAJKKPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CNumInfo_Init(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4A14; ?OpenTypeLibKey@@YAJPEBGGGHPEAUTLIBKEY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenTypeLibKey(const void* p0, std::uint16_t p1, std::uint16_t p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(const void*, std::uint16_t, std::uint16_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A14U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x4F70; ?CloseTypeLibKey@@YAXPEAUTLIBKEY@@@Z; PDB internal.
inline void global_CloseTypeLibKey(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F70U)));
    target(p0);
}

// RVA 0x4FA4; ?GetBestLcidMatch@@YAJPEAUHKEY__@@KPEAKPEAPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetBestLcidMatch(void* p0, std::uint32_t p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FA4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x50A4; ?_RecordDllGetClassObject@@YAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__RecordDllGetClassObject(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50A4U)));
    return target(p0, p1);
}

// RVA 0x50E0; ?QueryInterface@CStubRecordInfoCF@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50E0U)));
    return target(self, p0, p1);
}

// RVA 0x510C; ?InitDateInfo@@YAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InitDateInfo(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x510CU)));
    return target(p0);
}

// RVA 0x5170; ?InitNumInfo@@YAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InitNumInfo(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5170U)));
    return target(p0);
}

// RVA 0x51D0; ?FExistsRegisteredTypelib@@YAHPEAUHKEY__@@PEBGPEAPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FExistsRegisteredTypelib(void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51D0U)));
    return target(p0, p1, p2);
}

// RVA 0x5290; ?ReleaseProcessData@@YAXXZ; PDB internal.
inline void global_ReleaseProcessData() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5290U)));
    target();
}

// RVA 0x5320; ?InitProcessData@@YAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_InitProcessData() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5320U)));
    return target();
}

// RVA 0x54E8; ?OaGetEnv@@YAPEADPEBD@Z; PDB internal.
[[nodiscard]] inline void* global_OaGetEnv(const void* p0) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54E8U)));
    return target(p0);
}

// RVA 0x5580; ?Invoke@CUnivStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CUnivStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5580U)));
    return target(self, p0, p1);
}

// RVA 0x56E4; ?SplitResID@@YAJPEAGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SplitResID(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56E4U)));
    return target(p0, p1);
}

// RVA 0x5744; ?TiperrOfOFErr@@YAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TiperrOfOFErr(std::uint32_t p0) {
    using Fn = std::int32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5744U)));
    return target(p0);
}

// RVA 0x5794; ?EmptyTheList@InfodefOffsetsPatched@@QEAAXXZ; PDB internal.
inline void InfodefOffsetsPatched_EmptyTheList(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5794U)));
    target(self);
}

// RVA 0x5990; ?Disconnect@CProxyWrapper@@UEAAXXZ; PDB internal.
inline void CProxyWrapper_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5990U)));
    target(self);
}

// RVA 0x59E0; ?Connect@CProxyWrapper@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxyWrapper_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59E0U)));
    return target(self, p0);
}

// RVA 0x5AB0; ?Release@CProxyWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CProxyWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AB0U)));
    return target(self);
}

// RVA 0x5B30; ?QueryInterface@CProxyWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxyWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B30U)));
    return target(self, p0, p1);
}

// RVA 0x5C44; ?FIsLCID@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FIsLCID(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C44U)));
    return target(p0);
}

// RVA 0x5CE4; ?GetTypeInfoOfIIDFwd@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfIIDFwd(const void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CE4U)));
    return target(p0, p1, p2);
}

// RVA 0x6190; ?SzLibIdOfIID@@YAJAEBU_GUID@@PEAGJ11PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SzLibIdOfIID(const void* p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6190U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x6314; ?ProxyStubCLSIDOfInterface@@YAJAEBU_GUID@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ProxyStubCLSIDOfInterface(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6314U)));
    return target(p0, p1);
}

// RVA 0x6584; ?IsAutomationCLSID@@YAHAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsAutomationCLSID(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6584U)));
    return target(p0);
}

// RVA 0x6660; ?QueryInterface@CPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6660U)));
    return target(self, p0, p1);
}

// RVA 0x66B0; ?CreateStub@CPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_CreateStub(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6940; ?CreateProxy@CPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_CreateProxy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6940U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6BB0; ?Release@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BB0U)));
    return target(self);
}

// RVA 0x6C00; ?Invoke@CStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C00U)));
    return target(self, p0, p1);
}

// RVA 0x6CC0; ?Disconnect@CStubWrapper@@UEAAXXZ; PDB internal.
inline void CStubWrapper_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CC0U)));
    target(self);
}

// RVA 0x6D20; ?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D20U)));
    return target(self, p0);
}

// RVA 0x6D80; ?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D80U)));
    return target(self, p0, p1);
}

// RVA 0x6EA4; ?MapIIDToFusionTypeInfo@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_MapIIDToFusionTypeInfo(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EA4U)));
    return target(p0, p1);
}

// RVA 0x6F84; ?GetOffsetOfResource@@YAJHPEADHPEAU_IMAGE_DOS_HEADER@@PEAJ2@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetOffsetOfResource(std::int32_t p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(std::int32_t, void*, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F84U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x7200; ?GetRsrcDirEntry@@YAJHKPEAGKPEAU_IMAGE_RESOURCE_DIRECTORY_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRsrcDirEntry(std::int32_t p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(std::int32_t, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7200U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x7500; ?VerifyIsExeOrTlb@@YAJPEAULoadInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VerifyIsExeOrTlb(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7500U)));
    return target(p0);
}

// RVA 0x75B4; ?CreateFileLockBytesOnHFILE@@YAJHHKKPEAPEAXPEAPEAUILockBytes@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateFileLockBytesOnHFILE(std::int32_t p0, std::int32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75B4U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x76F8; ?FindTypeLib@@YAJPEBGPEAULoadInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindTypeLib(const void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76F8U)));
    return target(p0, p1, p2);
}

// RVA 0x77F8; ?ErrOpen@@YAJPEBGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ErrOpen(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77F8U)));
    return target(p0, p1);
}

// RVA 0x7854; ?UninitLoadInfo@@YAXPEAULoadInfo@@@Z; PDB internal.
inline void global_UninitLoadInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7854U)));
    target(p0);
}

// RVA 0x7DCC; ?LookupRefdTypeLib@OLE_TYPEMGR@@QEAAPEAUITypeLib@@PEAUREFLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline void* OLE_TYPEMGR_LookupRefdTypeLib(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DCCU)));
    return target(self, p0);
}

// RVA 0x8114; ?Release@OLE_TYPEMGR@@QEAAXXZ; PDB internal.
inline void OLE_TYPEMGR_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8114U)));
    target(self);
}

// RVA 0x816C; ?TypeLibUnloaded@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@@Z; PDB internal.
inline void OLE_TYPEMGR_TypeLibUnloaded(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x816CU)));
    target(self, p0);
}

// RVA 0x82E0; ?Create@OLE_TYPEMGR@@SAJPEAPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t OLE_TYPEMGR_Create(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82E0U)));
    return target(p0);
}

// RVA 0x8618; ?SetReadWriteFlags@HEAP@@QEAAXPEAVCTypeLib2@@@Z; PDB internal.
inline void HEAP_SetReadWriteFlags(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8618U)));
    target(self, p0);
}

// RVA 0x8648; ?Unload@HEAP@@QEAAXXZ; PDB internal.
inline void HEAP_Unload(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8648U)));
    target(self);
}

// RVA 0x86E0; ?Map32To64@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Map32To64(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86E0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x92C0; ?AllocChunk2@HEAP@@AEAAJPEAKKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_AllocChunk2(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x92C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9470; ?ReadHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_ReadHeap(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9470U)));
    return target(self, p0);
}

// RVA 0x9590; ?ReadBytes@CTypeLib2@@QEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadBytes(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9590U)));
    return target(self, p0, p1);
}

// RVA 0x9608; ?InfoDefOfIndex@CTypeLib2@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_InfoDefOfIndex(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9608U)));
    return target(self, p0, p1);
}

// RVA 0x9634; ?DeleteCTypeInfo2@CTypeLib2@@QEAAXPEAVCTypeInfo2@@@Z; PDB internal.
inline void CTypeLib2_DeleteCTypeInfo2(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9634U)));
    target(self, p0);
}

// RVA 0x9670; ?AllocCTypeInfo2@CTypeLib2@@QEAAJPEAPEAVCTypeInfo2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_AllocCTypeInfo2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9670U)));
    return target(self, p0);
}

// RVA 0x9704; ?BstrOfHname@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BstrOfHname(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9704U)));
    return target(self, p0, p1);
}

// RVA 0x9738; ?GetTypeInfoOfInfoRef@CTypeLib2@@QEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfInfoRef(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9738U)));
    return target(self, p0, p1);
}

// RVA 0x9AA0; ?ReleaseTLibAttr@CTypeLib2@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void CTypeLib2_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AA0U)));
    target(self, p0);
}

// RVA 0x9AE0; ?GetLibAttr@CTypeLib2@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AE0U)));
    return target(self, p0);
}

// RVA 0x9BC0; ?GetTypeInfoOfGuid@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BC0U)));
    return target(self, p0, p1);
}

// RVA 0x9D00; ?GetTypeInfoType@CTypeLib2@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D00U)));
    return target(self, p0, p1);
}

// RVA 0x9D50; ?GetTypeInfo@CTypeLib2@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D50U)));
    return target(self, p0, p1);
}

// RVA 0x9DC0; ?Release@CTypeLib2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DC0U)));
    return target(self);
}

// RVA 0x9E70; ?AddRef@CTypeLib2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E70U)));
    return target(self);
}

// RVA 0x9F90; ?ReadGuids@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadGuids(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9F90U)));
    return target(self);
}

// RVA 0x9FC4; ?ReadNames@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadNames(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FC4U)));
    return target(self);
}

// RVA 0x9FFC; ?GetTypeInfoOfInfoDef@CTypeLib2@@QEAAJKPEAPEAVCTypeInfo2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfInfoDef(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9FFCU)));
    return target(self, p0, p1);
}

// RVA 0xA224; ?MarkAllForReLayout@CTypeLib2@@AEAAXXZ; PDB internal.
inline void CTypeLib2_MarkAllForReLayout(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA224U)));
    target(self);
}

// RVA 0xAF20; ?ReadTypeDescrs@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadTypeDescrs(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAF20U)));
    return target(self);
}

// RVA 0xB21C; ?Layout@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUITypeInfo@@G@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_Layout(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB21CU)));
    return target(self, p0, p1, p2);
}

// RVA 0xB490; ?LookupVarDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_LookupVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB490U)));
    return target(self, p0, p1);
}

// RVA 0xB4BC; ?IndexOfMemid@ElemInfoTable@@QEAAIJI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ElemInfoTable_IndexOfMemid(void* self, std::int32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB4BCU)));
    return target(self, p0, p1);
}

// RVA 0xB5C0; ?IndexOfName@ElemInfoTable@@QEAAIKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ElemInfoTable_IndexOfName(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB5C0U)));
    return target(self, p0, p1);
}

// RVA 0xB600; ?Read@ElemInfoTable@@QEAAJPEAVCTypeLib2@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_Read(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB600U)));
    return target(self, p0, p1);
}

// RVA 0xB9E0; ?Release@FileLockBytesMemory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytesMemory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB9E0U)));
    return target(self);
}

// RVA 0xBDE0; ?IsLegalVartype@@YAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsLegalVartype(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBDE0U)));
    return target(p0);
}

// RVA 0xC190; ?Invoke@CTypeInfo2@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xC190U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xCD00; ?ReleaseVarDesc@CTypeInfo2@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCD00U)));
    target(self, p0);
}

// RVA 0xCD30; ?ReleaseFuncDesc@CTypeInfo2@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCD30U)));
    target(self, p0);
}

// RVA 0xCDB0; ?ReleaseTypeAttr@CTypeInfo2@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCDB0U)));
    target(self, p0);
}

// RVA 0xCDC0; ?GetDocumentation@CTypeInfo2@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xCDC0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xD080; ?GetRefTypeOfImplType@CTypeInfo2@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD080U)));
    return target(self, p0, p1);
}

// RVA 0xD148; ?GetNamesInternal@CTypeInfo2@@QEAAJJPEAPEAGIPEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetNamesInternal(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD148U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xD2D0; ?GetNames@CTypeInfo2@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD2D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xD340; ?GetVarDesc@CTypeInfo2@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD340U)));
    return target(self, p0, p1);
}

// RVA 0xD460; ?GetFuncDescInternal@CTypeInfo2@@QEAAJIPEAPEAUtagFUNCDESC@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncDescInternal(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD460U)));
    return target(self, p0, p1, p2);
}

// RVA 0xD850; ?GetFuncDesc@CTypeInfo2@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD850U)));
    return target(self, p0, p1);
}

// RVA 0xD8E0; ?GetTypeAttr@CTypeInfo2@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD8E0U)));
    return target(self, p0);
}

// RVA 0xDAB0; ?AddRef@CTypeInfo2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeInfo2_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDAB0U)));
    return target(self);
}

// RVA 0xDAF0; ?QueryInterface@CTypeInfo2@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDAF0U)));
    return target(self, p0, p1);
}

// RVA 0xDC30; ?MakeDual@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_MakeDual(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDC30U)));
    return target(self, p0);
}

// RVA 0xDCAC; ?GetBaseTypeInfo@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAPEAUITypeInfo@@PEAPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetBaseTypeInfo(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDCACU)));
    return target(self, p0, p1, p2);
}

// RVA 0xDD70; ?GetInvokeArgs@CTypeInfo2@@QEAAJPEAUtagFuncDescr@@PEAVInfoDef@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetInvokeArgs(void* self, void* p0, void* p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t, void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDD70U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0xE610; ?GetIDsOfNamesHname@CTypeInfo2@@QEAAJKPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNamesHname(void* self, std::uint32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE610U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xE838; ?GetIDsOfNamesHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@KPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNamesHnameBase(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE838U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0xE900; ?GetIDsOfNames@CTypeInfo2@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE900U)));
    return target(self, p0, p1, p2);
}

// RVA 0xE950; ?Destroy@CTypeInfo2@@QEAAXXZ; PDB internal.
inline void CTypeInfo2_Destroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE950U)));
    target(self);
}

// RVA 0xEC30; ?GetRefTypeInfo@CTypeInfo2@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xEC30U)));
    return target(self, p0, p1);
}

// RVA 0xED70; ?Release@CTypeInfo2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeInfo2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xED70U)));
    return target(self);
}

// RVA 0x10EB0; ?AllocCachedMem@APP_DATA@@QEAAPEAXK@Z; PDB internal.
[[nodiscard]] inline void* APP_DATA_AllocCachedMem(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10EB0U)));
    return target(self, p0);
}

// RVA 0x10F3C; ?FlushMemCache@APP_DATA@@QEAAXXZ; PDB internal.
inline void APP_DATA_FlushMemCache(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10F3CU)));
    target(self);
}

// RVA 0x10FE0; ?FreeCachedMem@APP_DATA@@QEAAXPEAXK@Z; PDB internal.
inline void APP_DATA_FreeCachedMem(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10FE0U)));
    target(self, p0, p1);
}

// RVA 0x11120; ?GetAppData@@YAJPEAPEAUAPP_DATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAppData(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11120U)));
    return target(p0);
}

// RVA 0x11170; ?GetMalloc@@YAJPEAPEAUIMalloc@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetMalloc(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11170U)));
    return target(p0);
}

// RVA 0x111D0; ?_SafeArrayDestroyData@@YAJPEAUtagSAFEARRAY@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__SafeArrayDestroyData(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x111D0U)));
    return target(p0, p1);
}

// RVA 0x11570; ?SafeArraySize3@@YAKGKPEAUtagSAFEARRAYBOUND@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_SafeArraySize3(std::uint16_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(std::uint16_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11570U)));
    return target(p0, p1, p2);
}

// RVA 0x11620; ?SafeArrayElementSizeFeatures@@YAJGPEAG0PEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeArrayElementSizeFeatures(std::uint16_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11620U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x11880; ?ReleaseResources@@YAXPEAUtagSAFEARRAY@@PEAXKGK@Z; PDB internal.
inline void global_ReleaseResources(void* p0, void* p1, std::uint32_t p2, std::uint16_t p3, std::uint32_t p4) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint16_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11880U)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0x11A00; ?_SafeArrayDestroy@@YAJPEAUtagSAFEARRAY@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__SafeArrayDestroy(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11A00U)));
    return target(p0, p1);
}

// RVA 0x125C0; ?Variant_ValidateBuffer@@YAXPEAKPEAEH@Z; PDB internal.
inline void global_Variant_ValidateBuffer(void* p0, void* p1, std::int32_t p2) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x125C0U)));
    target(p0, p1, p2);
}

// RVA 0x1317C; ?GetNumInfo@@YAJKKPEAPEAUtagNUMINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetNumInfo(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1317CU)));
    return target(p0, p1, p2);
}

// RVA 0x13588; ?ReleaseAppData@@YAXXZ; PDB internal.
inline void global_ReleaseAppData() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13588U)));
    target();
}

// RVA 0x13CB4; ?Mul@SafeBuffer@@QEAAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t SafeBuffer_Mul(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13CB4U)));
    return target(self, p0, p1);
}

// RVA 0x13D1C; ??$Read@G@SafeBuffer@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t SafeBuffer_Read_unsigned_short(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13D1CU)));
    return target(self);
}

// RVA 0x13D4C; ??$Read@I@SafeBuffer@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SafeBuffer_Read_unsigned_int(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13D4CU)));
    return target(self);
}

// RVA 0x13DAC; ?_Confirm@SafeBuffer@@QEAAXH@Z; PDB internal.
inline void SafeBuffer__Confirm(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13DACU)));
    target(self, p0);
}

// RVA 0x14B80; ?SafeArray_ValidateBuffer@@YAXPEAKPEAEPEBUtagSAFEARRAY@@H@Z; PDB internal.
inline void global_SafeArray_ValidateBuffer(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14B80U)));
    target(p0, p1, p2, p3);
}

// RVA 0x15258; ?SafeArray_ValidateFFeatures@@YAXAEAVSafeBuffer@@GG@Z; PDB internal.
inline void global_SafeArray_ValidateFFeatures(void* p0, std::uint16_t p1, std::uint16_t p2) {
    using Fn = void (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15258U)));
    target(p0, p1, p2);
}

// RVA 0x152F4; ?ShieldActivated@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_ShieldActivated() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x152F4U)));
    return target();
}

// RVA 0x15314; ?SafeArray_ValidateVt@@YAXAEAVSafeBuffer@@GG@Z; PDB internal.
inline void global_SafeArray_ValidateVt(void* p0, std::uint16_t p1, std::uint16_t p2) {
    using Fn = void (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15314U)));
    target(p0, p1, p2);
}

// RVA 0x16A40; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16A40U)));
    target(p0);
}

// RVA 0x16C8C; ?CalculateHklmOnlyClassicCOMCatalogGlobalOptionStatus@@YAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_CalculateHklmOnlyClassicCOMCatalogGlobalOptionStatus() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16C8CU)));
    return target();
}

// RVA 0x16D58; ?IsUserHiveOK@@YAJPEAXPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUserHiveOK(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16D58U)));
    return target(p0, p1);
}

// RVA 0x16E30; ?RegOpenOtherKeyEx@@YAJPEAUHKEY__@@PEBGKKPEAPEAU1@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RegOpenOtherKeyEx(void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16E30U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x16FC8; ?IsUIAccessToken@@YAJPEAXPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUIAccessToken(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16FC8U)));
    return target(p0, p1);
}

// RVA 0x17270; ?IsDBCS@@YAHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsDBCS(std::uint32_t p0) {
    using Fn = std::int32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17270U)));
    return target(p0);
}

// RVA 0x17C8C; ?ExtractValueProperty@@YAJPEAUIDispatch@@KPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ExtractValueProperty(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17C8CU)));
    return target(p0, p1, p2);
}

// RVA 0x17D14; ?BstrFromRgbData@@YAJPEAEKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_BstrFromRgbData(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17D14U)));
    return target(p0, p1, p2);
}

// RVA 0x180C0; ?AddRef@CDispWrapper@CDispStubWrapper@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CDispWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x180C0U)));
    return target(self);
}

// RVA 0x180C0; ?AddRef@CPSFactory@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CPSFactory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x180C0U)));
    return target(self);
}

// RVA 0x180C0; ?AddRef@CStubRecordInfo@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x180C0U)));
    return target(self);
}

// RVA 0x180C0; ?AddRef@CStubRecordInfoCF@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfoCF_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x180C0U)));
    return target(self);
}

// RVA 0x180C0; ?Release@CPSFactory@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CPSFactory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x180C0U)));
    return target(self);
}

// RVA 0x180C0; ?Release@CStubRecordInfo@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x180C0U)));
    return target(self);
}

// RVA 0x180C0; ?Release@CStubRecordInfoCF@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfoCF_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x180C0U)));
    return target(self);
}

// RVA 0x180EC; ?RequiredDcomProtocolVersion@@YAHPEAKKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RequiredDcomProtocolVersion(void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x180ECU)));
    return target(p0, p1, p2);
}

// RVA 0x183F0; ?RecordClear@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordClear(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x183F0U)));
    return target(self, p0);
}

// RVA 0x18718; ?Release@CDateInfo@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDateInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18718U)));
    return target(self);
}

// RVA 0x1874C; ?Init@CDateInfo@@AEAAJKKPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDateInfo_Init(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1874CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x19524; ?SafeGetLocaleInfoPooled@@YAJPEAUtagDATEINFO@@KPEAPEAGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeGetLocaleInfoPooled(void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19524U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x195D4; ?SafeGetLocaleInfo@@YAJKKPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeGetLocaleInfo(std::uint32_t p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x195D4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x19EEC; ?Create@CDateInfo@@SAJKKPEAPEAV1@PEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDateInfo_Create(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19EECU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x1A070; ?GetDateWindow@@YAJKPEAUtagDATEINFO@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetDateWindow(std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A070U)));
    return target(p0, p1, p2);
}

// RVA 0x1A17C; ?InitializeUserCalendars@@YAXXZ; PDB internal.
inline void global_InitializeUserCalendars() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A17CU)));
    target();
}

// RVA 0x1A308; ?SetLcidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@K@Z; PDB internal.
inline void OLE_TYPEMGR_SetLcidOfLoadedTypelib(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A308U)));
    target(self, p0, p1);
}

// RVA 0x1A364; ?SetGuidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@AEBU_GUID@@@Z; PDB internal.
inline void OLE_TYPEMGR_SetGuidOfLoadedTypelib(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A364U)));
    target(self, p0, p1);
}

// RVA 0x1A3C4; ?RefLibAttrOfLoadedTypeLib@OLE_TYPEMGR@@QEAAPEAUREFLIBATTR@@PEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline void* OLE_TYPEMGR_RefLibAttrOfLoadedTypeLib(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A3C4U)));
    return target(self, p0);
}

// RVA 0x1A404; ?GetPathOfLoadedTypelib@OLE_TYPEMGR@@QEAAPEBGPEAUITypeLib@@H@Z; PDB internal.
[[nodiscard]] inline const void* OLE_TYPEMGR_GetPathOfLoadedTypelib(void* self, void* p0, std::int32_t p1) {
    using Fn = const void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A404U)));
    return target(self, p0, p1);
}

// RVA 0x1A510; ?SetVersion@CTypeInfo2@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A510U)));
    return target(self, p0, p1);
}

// RVA 0x1A580; ?SetTypeInfoName@CTypeInfo2@@QEAAXPEAVInfoDef@@KPEAUNameEntry@@@Z; PDB internal.
inline void CTypeInfo2_SetTypeInfoName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A580U)));
    target(self, p0, p1, p2);
}

// RVA 0x1A5D0; ?SetFuncAndParamNames@CTypeInfo2@@UEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A5D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1A764; ?UpdateInfoDefOfName@CTypeInfo2@@QEAAXK@Z; PDB internal.
inline void CTypeInfo2_UpdateInfoDefOfName(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A764U)));
    target(self, p0);
}

// RVA 0x1A7F0; ?AddFuncDesc@CTypeInfo2@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A7F0U)));
    return target(self, p0, p1);
}

// RVA 0x1ABA0; ?AddImplType@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ABA0U)));
    return target(self, p0, p1);
}

// RVA 0x1AD90; ?AddRefTypeInfo@CTypeInfo2@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AD90U)));
    return target(self, p0, p1);
}

// RVA 0x1AE80; ?SetDocString@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AE80U)));
    return target(self, p0);
}

// RVA 0x1AEF0; ?SetGuid@CTypeInfo2@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AEF0U)));
    return target(self, p0);
}

// RVA 0x1AFC0; ?LayOut@CTypeInfo2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AFC0U)));
    return target(self);
}

// RVA 0x1AFDC; ?TypeDescrFromTYPEDESC@CTypeInfo2@@QEAAJPEAUtagTYPEDESC@@PEATHTYPE@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_TypeDescrFromTYPEDESC(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AFDCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x1B08C; ?LookupGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_LookupGuidEntry(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B08CU)));
    return target(self, p0, p1);
}

// RVA 0x1B0F8; ?HnameOfStrAIfExists@CTypeLib2@@QEBAKPEADPEAI1@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_HnameOfStrAIfExists(const void* self, void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B0F8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1B198; ?HnameOfBucket@CTypeLib2@@AEBAKPEADII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_HnameOfBucket(const void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(const void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B198U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1B234; ?HstringOfStr@CTypeLib2@@QEAAJPEAGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HstringOfStr(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B234U)));
    return target(self, p0, p1);
}

// RVA 0x1B358; ?CreateInfoRef@CTypeLib2@@QEAAJPEAUITypeLib@@PEAUITypeInfo@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_CreateInfoRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B358U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1B6B0; ?HnameOfStrW@CTypeLib2@@QEAAJPEAGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HnameOfStrW(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B6B0U)));
    return target(self, p0, p1);
}

// RVA 0x1B820; ?SetLibFlags@CTypeLib2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetLibFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B820U)));
    return target(self, p0);
}

// RVA 0x1B840; ?SetLcid@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetLcid(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B840U)));
    return target(self, p0);
}

// RVA 0x1B8C0; ?SetDocString@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B8C0U)));
    return target(self, p0);
}

// RVA 0x1B8F0; ?SetGuid@CTypeLib2@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B8F0U)));
    return target(self, p0);
}

// RVA 0x1B940; ?SetVersion@CTypeLib2@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B940U)));
    return target(self, p0, p1);
}

// RVA 0x1B9C0; ?SetName@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9C0U)));
    return target(self, p0);
}

// RVA 0x1BE88; ?AllocGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_AllocGuidEntry(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE88U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BF70; ?InitNew@ElemInfoTable@@QEAAXXZ; PDB internal.
inline void ElemInfoTable_InitNew(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BF70U)));
    target(self);
}

// RVA 0x1BFA4; ?AddElemDescr@ElemInfoTable@@QEAAJIGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddElemDescr(void* self, std::uint32_t p0, std::uint16_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BFA4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1C0A4; ?AddFuncDescr@ElemInfoTable@@QEAAJIGHPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddFuncDescr(void* self, std::uint32_t p0, std::uint16_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C0A4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1C1DC; ?LookupFuncDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_LookupFuncDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C1DCU)));
    return target(self, p0, p1);
}

// RVA 0x1C218; ?Realloc@HEAP@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Realloc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C218U)));
    return target(self, p0);
}

// RVA 0x1C258; ?ConvertStringFree@@YAXPEAD@Z; PDB internal.
inline void global_ConvertStringFree(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C258U)));
    target(p0);
}

// RVA 0x1C298; ?ConvertStringToA@@YAJPEBGPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringToA(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C298U)));
    return target(p0, p1);
}

// RVA 0x1C358; ?ConvertStringAlloc@@YAJKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringAlloc(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C358U)));
    return target(p0, p1);
}

// RVA 0x1C798; ?ProcessElemMatch@ElemInfoTable@@QEAAJIIPEAPEAUtagFuncDescr@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_ProcessElemMatch(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C798U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1C804; ?VerifyPropFuncs@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUtagFuncDescr@@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_VerifyPropFuncs(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C804U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1C910; ?GetContainingTypeLib@CTypeInfo2@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C910U)));
    return target(self, p0, p1);
}

// RVA 0x1C970; ?QueryInterface@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C970U)));
    return target(self, p0, p1);
}

// RVA 0x1EDC8; ?ParseFormatString@@YAJPEAGHPEAEHHHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseFormatString(void* p0, std::int32_t p1, void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::int32_t, std::int32_t, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EDC8U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x202A4; ??_V@YAXPEAX@Z; PDB internal.
inline void global_operator_delete_2(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202A4U)));
    target(p0);
}

// RVA 0x202C0; ?DebugServerRelease@CStubDisp@@UEAAXPEAX@Z; PDB internal.
inline void CStubDisp_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202C0U)));
    target(self, p0);
}

// RVA 0x202C0; ?DebugServerRelease@CStubEnumVARIANT@@UEAAXPEAX@Z; PDB internal.
inline void CStubEnumVARIANT_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202C0U)));
    target(self, p0);
}

// RVA 0x202C0; ?DebugServerRelease@CStubSupportErrorInfo@@UEAAXPEAX@Z; PDB internal.
inline void CStubSupportErrorInfo_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202C0U)));
    target(self, p0);
}

// RVA 0x202C0; ?DebugServerRelease@CStubTypeComp@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeComp_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202C0U)));
    target(self, p0);
}

// RVA 0x202C0; ?DebugServerRelease@CStubTypeInfo@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeInfo_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202C0U)));
    target(self, p0);
}

// RVA 0x202C0; ?DebugServerRelease@CStubTypeLib@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeLib_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202C0U)));
    target(self, p0);
}

// RVA 0x202C0; ?DebugServerRelease@CStubUniv@@UEAAXPEAX@Z; PDB internal.
inline void CStubUniv_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202C0U)));
    target(self, p0);
}

// RVA 0x202C0; ?PrepareForDestruction@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_PrepareForDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202C0U)));
    target(self);
}

// RVA 0x202C0; ?PrepareForDestruction@STL_TYPEINFO@@UEAAXXZ; PDB internal.
inline void STL_TYPEINFO_PrepareForDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202C0U)));
    target(self);
}

// RVA 0x202C0; ?ReleaseFuncDesc@STL_TYPEINFO@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202C0U)));
    target(self, p0);
}

// RVA 0x202C0; ?ReleaseTypeAttr@STL_TYPEINFO@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202C0U)));
    target(self, p0);
}

// RVA 0x202C0; ?ReleaseVarDesc@CDispTypeInfo@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202C0U)));
    target(self, p0);
}

// RVA 0x202C0; ?ReleaseVarDesc@STL_TYPEINFO@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x202C0U)));
    target(self, p0);
}

// RVA 0x21860; ?AddFuncDesc@STL_TYPEINFO@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?AddImplType@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?AddRefTypeInfo@STL_TYPEINFO@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?AddVarDesc@STL_TYPEINFO@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?AllDepReady@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AllDepReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self);
}

// RVA 0x21860; ?BeginDepIteration@GEN_DTINFO@@UEAAJPEAPEAUTINODE@@PEAPEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_BeginDepIteration(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?BindType@DEFN_TYPEBIND@@UEAAJKPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DEFN_TYPEBIND_BindType(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1, p2);
}

// RVA 0x21860; ?Commit@GTLibStream@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?CreateInstance@STL_TYPEINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1, p2);
}

// RVA 0x21860; ?DefineFuncAsDllEntry@STL_TYPEINFO@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1, p2);
}

// RVA 0x21860; ?DisconnectObject@CStubRecordInfo@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?Flush@FileLockBytes@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self);
}

// RVA 0x21860; ?Flush@FileLockBytesMemory@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self);
}

// RVA 0x21860; ?GetCbSizeVft@DEFN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DEFN_TYPEBIND_GetCbSizeVft(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self);
}

// RVA 0x21860; ?GetDocumentation@STL_TYPEINFO@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x21860; ?GetFuncDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?GetIDsOfNames@STL_TYPEINFO@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1, p2);
}

// RVA 0x21860; ?GetImplTypeFlags@STL_TYPEINFO@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?GetMops@STL_TYPEINFO@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?GetNames@STL_TYPEINFO@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x21860; ?GetRefTypeInfo@STL_TYPEINFO@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?GetRefTypeOfImplType@STL_TYPEINFO@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?GetTypeAttr@STL_TYPEINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?GetTypeComp@STL_TYPEINFO@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?GetTypeFixups@GEN_DTINFO@@UEAAJPEAPEAVTYPEFIXUPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeFixups(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?GetVarDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?Invoke@STL_TYPEINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x21860; ?IsProtocol@GENPROJ_TYPEBIND@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_IsProtocol(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self);
}

// RVA 0x21860; ?LayOut@STL_TYPEINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self);
}

// RVA 0x21860; ?LockServer@CStubRecordInfoCF@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_LockServer(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?ReleaseMarshalData@CStubRecordInfo@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?SetAlignment@STL_TYPEINFO@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?SetDocString@STL_TYPEINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?SetFuncAndParamNames@STL_TYPEINFO@@UEAAJIPEAPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1, p2);
}

// RVA 0x21860; ?SetFuncDocString@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?SetFuncHelpContext@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?SetGuid@STL_TYPEINFO@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?SetHelpContext@STL_TYPEINFO@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?SetImplTypeFlags@STL_TYPEINFO@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?SetMops@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?SetSchema@STL_TYPEINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?SetTypeDescAlias@STL_TYPEINFO@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?SetTypeFlags@STL_TYPEINFO@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?SetTypeIdldesc@STL_TYPEINFO@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0);
}

// RVA 0x21860; ?SetVarDocString@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?SetVarHelpContext@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?SetVarName@STL_TYPEINFO@@UEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21860; ?SetVersion@STL_TYPEINFO@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21860U)));
    return target(self, p0, p1);
}

// RVA 0x21B30; ?GetTypeInfoCount@GenericTypeLibOLE@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21B30U)));
    return target(self);
}

// RVA 0x21B60; ?SetGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21B60U)));
    return target(self, p0);
}

// RVA 0x21B70; ?SetHelpContext@GenericTypeLibOLE@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21B70U)));
    return target(self, p0);
}

// RVA 0x21B80; ?SetVersion@GenericTypeLibOLE@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21B80U)));
    return target(self, p0, p1);
}

// RVA 0x21BA0; ?Clone@GTLibStream@@UEAAJPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self, p0);
}

// RVA 0x21BA0; ?CopyTo@GTLibStorage@@UEAAJKPEBU_GUID@@PEAPEAGPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CopyTo(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x21BA0; ?CreateStorage@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CreateStorage(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x21BA0; ?DestroyElement@GTLibStorage@@UEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_DestroyElement(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self, p0);
}

// RVA 0x21BA0; ?EnumElements@GTLibStorage@@UEAAJKPEAXKPEAPEAUIEnumSTATSTG@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_EnumElements(void* self, std::uint32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x21BA0; ?MoveElementTo@GTLibStorage@@UEAAJPEBGPEAUIStorage@@0K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_MoveElementTo(void* self, const void* p0, void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x21BA0; ?OpenStorage@GTLibStorage@@UEAAJPEBGPEAUIStorage@@KPEAPEAGKPEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenStorage(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x21BA0; ?RenameElement@GTLibStorage@@UEAAJPEBG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_RenameElement(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self, p0, p1);
}

// RVA 0x21BA0; ?Revert@GTLibStorage@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self);
}

// RVA 0x21BA0; ?Revert@GTLibStream@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self);
}

// RVA 0x21BA0; ?SetElementTimes@GTLibStorage@@UEAAJPEBGPEBU_FILETIME@@11@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetElementTimes(void* self, const void* p0, const void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x21BA0; ?SetStateBits@GTLibStorage@@UEAAJKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetStateBits(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self, p0, p1);
}

// RVA 0x21BA0; ?Stat@FileLockBytes@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self, p0, p1);
}

// RVA 0x21BA0; ?Stat@FileLockBytesMemory@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self, p0, p1);
}

// RVA 0x21BA0; ?Stat@GTLibStream@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BA0U)));
    return target(self, p0, p1);
}

// RVA 0x21BB0; ?SetClass@GTLibStorage@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetClass(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BB0U)));
    return target(self, p0);
}

// RVA 0x21BC0; ?Stat@GTLibStorage@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21BC0U)));
    return target(self, p0, p1);
}

// RVA 0x21C00; ?AddRef@CDispTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispTypeInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C00; ?AddRef@COleAutomationPSFactory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t COleAutomationPSFactory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C00; ?AddRef@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C00; ?AddRef@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C00; ?AddRef@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C00; ?AddRef@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C00; ?AddRef@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C00; ?AddRef@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C00; ?AddRef@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C00; ?AddRef@FileLockBytes@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytes_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C00; ?AddRef@FileLockBytesMemory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytesMemory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C00; ?AddRef@GEN_CONNECTIONPOINT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CONNECTIONPOINT_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C00; ?AddRef@GEN_CPCONTAINER@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CPCONTAINER_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C00; ?AddRef@GTLibStorage@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStorage_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C00; ?AddRef@GTLibStream@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStream_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C00U)));
    return target(self);
}

// RVA 0x21C10; ?GetAlignment@GENPROJ_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t GENPROJ_TYPEBIND_GetAlignment(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C10U)));
    return target(self);
}

// RVA 0x21C10; ?GetCbSize@GENPROJ_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t GENPROJ_TYPEBIND_GetCbSize(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C10U)));
    return target(self);
}

// RVA 0x21C20; ?GetTypeInfo@GENPROJ_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C20U)));
    return target(self, p0);
}

// RVA 0x21C40; ?EndDepIteration@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_EndDepIteration(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C40U)));
    target(self);
}

// RVA 0x21C50; ?GetCbSizeVft@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetCbSizeVft(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C50U)));
    return target(self);
}

// RVA 0x21C60; ?InitializeIteration@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_InitializeIteration(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C60U)));
    return target(self);
}

// RVA 0x21C70; ?NotReady@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_NotReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21C70U)));
    return target(self);
}

// RVA 0x21CC0; ?SetAlignment@GEN_DTINFO@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21CC0U)));
    return target(self, p0);
}

// RVA 0x21CD0; ?GetAlignment@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetAlignment(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21CD0U)));
    return target(self);
}

// RVA 0x21CE0; ?GetCbSize@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetCbSize(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21CE0U)));
    return target(self);
}

// RVA 0x21CF0; ?GetOPvft@DYN_TYPEBIND@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_GetOPvft(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21CF0U)));
    return target(self);
}

// RVA 0x21D20; ?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DEFN_TYPEBIND_GetOPvft(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21D20U)));
    return target(self);
}

// RVA 0x21D50; ?IsLaidOut@DYN_TYPEMEMBERS@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_IsLaidOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21D50U)));
    return target(self);
}

// RVA 0x21DC0; ?Clone@CStreamOnBuffer@@UEAAJPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0);
}

// RVA 0x21DC0; ?Commit@CStreamOnBuffer@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0);
}

// RVA 0x21DC0; ?CreateInstance@CDispTypeInfo@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x21DC0; ?DisconnectObject@CRecordInfo@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0);
}

// RVA 0x21DC0; ?GetContainingTypeLib@CDispTypeInfo@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1);
}

// RVA 0x21DC0; ?GetEmbeddedTypeInfo@GEN_DTINFO@@UEAAJPEAGPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetEmbeddedTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1);
}

// RVA 0x21DC0; ?GetIDsOfNames@CPTITypeInfoImpl@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x21DC0; ?GetImplTypeFlags@CDispTypeInfo@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1);
}

// RVA 0x21DC0; ?GetMarshalSizeMax@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x21DC0; ?GetMops@CDispTypeInfo@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1);
}

// RVA 0x21DC0; ?GetTypeComp@CDispTypeInfo@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0);
}

// RVA 0x21DC0; ?GetUnmarshalClass@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x21DC0; ?Invoke@CPTITypeInfoImpl@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x21DC0; ?MarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x21DC0; ?ReadTextLine@DOCFILE_STREAM@@UEAAJPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_ReadTextLine(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1);
}

// RVA 0x21DC0; ?ReleaseMarshalData@CRecordInfo@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0);
}

// RVA 0x21DC0; ?Revert@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self);
}

// RVA 0x21DC0; ?SetMops@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1);
}

// RVA 0x21DC0; ?SetMops@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1);
}

// RVA 0x21DC0; ?SetSchema@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0);
}

// RVA 0x21DC0; ?SetSchema@GEN_DTINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0);
}

// RVA 0x21DC0; ?SetTypeIdldesc@CTypeInfo2@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0);
}

// RVA 0x21DC0; ?SetTypeIdldesc@GEN_DTINFO@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0);
}

// RVA 0x21DC0; ?Stat@CStreamOnBuffer@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1);
}

// RVA 0x21DC0; ?UnmarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x21DF0; ?GetTypeInfoCount@CTypeLib2@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21DF0U)));
    return target(self);
}

// RVA 0x21E40; ?SetHelpContext@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21E40U)));
    return target(self, p0);
}

// RVA 0x21E50; ?SetHelpStringContext@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpStringContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21E50U)));
    return target(self, p0);
}

// RVA 0x21E70; ?GetVarDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21E70U)));
    return target(self, p0, p1);
}

// RVA 0x21E80; ?AddRef@CStdDispUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDispUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21E80U)));
    return target(self);
}

// RVA 0x21ED0; ?GetMarshalSizeMax@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21ED0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x21EE0; ?GetUnmarshalClass@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21EE0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x21FD0; ?AddRef@CDefnTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDefnTypeComp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21FD0U)));
    return target(self);
}

// RVA 0x21FD0; ?AddRef@CPriv@CProxUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPriv_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21FD0U)));
    return target(self);
}

// RVA 0x21FD0; ?AddRef@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21FD0U)));
    return target(self);
}

// RVA 0x21FF0; ?DebugServerQueryInterface@CStubUniv@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21FF0U)));
    return target(self, p0);
}

// RVA 0x22040; ?AddRef@CPDProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22040U)));
    return target(self);
}

// RVA 0x22060; ?AddRef@CPDUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22060U)));
    return target(self);
}

// RVA 0x22080; ?AddRef@CPEVProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22080U)));
    return target(self);
}

// RVA 0x22080; ?AddRef@CPSupErrProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22080U)));
    return target(self);
}

// RVA 0x22080; ?AddRef@CPTIProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22080U)));
    return target(self);
}

// RVA 0x220A0; ?AddRef@CPEVUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x220A0U)));
    return target(self);
}

// RVA 0x220A0; ?AddRef@CPSupErrUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x220A0U)));
    return target(self);
}

// RVA 0x220A0; ?AddRef@CPTIUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x220A0U)));
    return target(self);
}

// RVA 0x220C0; ?AddRef@CPTCompProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x220C0U)));
    return target(self);
}

// RVA 0x220C0; ?AddRef@CPTLibProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x220C0U)));
    return target(self);
}

// RVA 0x220E0; ?AddRef@CPTCompUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x220E0U)));
    return target(self);
}

// RVA 0x220E0; ?AddRef@CPTLibUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x220E0U)));
    return target(self);
}

// RVA 0x22100; ?DebugServerQueryInterface@CStubDisp@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22100U)));
    return target(self, p0);
}

// RVA 0x22100; ?DebugServerQueryInterface@CStubEnumVARIANT@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22100U)));
    return target(self, p0);
}

// RVA 0x22100; ?DebugServerQueryInterface@CStubSupportErrorInfo@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22100U)));
    return target(self, p0);
}

// RVA 0x22100; ?DebugServerQueryInterface@CStubTypeComp@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22100U)));
    return target(self, p0);
}

// RVA 0x22100; ?DebugServerQueryInterface@CStubTypeInfo@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22100U)));
    return target(self, p0);
}

// RVA 0x22100; ?DebugServerQueryInterface@CStubTypeLib@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22100U)));
    return target(self, p0);
}

// RVA 0x22110; ?AddRef@CProxyWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CProxyWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22110U)));
    return target(self);
}

// RVA 0x22120; ?AddRef@CStreamOnBuffer@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStreamOnBuffer_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22120U)));
    return target(self);
}

// RVA 0x2CDD0; ?HnameOfStrAIfExistsWithHashVal@CTypeLib2@@QEAAKPEADKPEAI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_HnameOfStrAIfExistsWithHashVal(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CDD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2CE74; ?HnameOfStrWIfExists@CTypeLib2@@QEAAJPEAGKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HnameOfStrWIfExists(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CE74U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2D07C; ?InternalAddRef@CTypeInfo2@@QEAAXXZ; PDB internal.
inline void CTypeInfo2_InternalAddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D07CU)));
    target(self);
}

// RVA 0x2D0B0; ?FieldClear@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_FieldClear(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D0B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2D30C; ?AddChunkToFreeList@HEAP@@AEAAXKK@Z; PDB internal.
inline void HEAP_AddChunkToFreeList(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D30CU)));
    target(self, p0, p1);
}

// RVA 0x2D40C; ?Unload@ElemInfoTable@@QEAAXXZ; PDB internal.
inline void ElemInfoTable_Unload(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D40CU)));
    target(self);
}

// RVA 0x2D978; ?Add@GenericTypeLibOLE@@QEAAJPEAVGEN_DTINFO@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Add(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D978U)));
    return target(self, p0, p1);
}

// RVA 0x2DA78; ?AddNameToCache@GenericTypeLibOLE@@QEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_AddNameToCache(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DA78U)));
    return target(self, p0, p1);
}

// RVA 0x2DAE0; ?AddRef@GenericTypeLibOLE@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DAE0U)));
    return target(self);
}

// RVA 0x2DB04; ?AddTypeEntry@GenericTypeLibOLE@@IEAAJPEADPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_AddTypeEntry(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DB04U)));
    return target(self, p0, p1);
}

// RVA 0x2DD74; ?Create@GenericTypeLibOLE@@SAJPEAUIStorage@@PEAPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DD74U)));
    return target(p0, p1);
}

// RVA 0x2DE0C; ?CreateHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_CreateHsz(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DE0CU)));
    return target(self, p0, p1);
}

// RVA 0x2DF30; ?DeleteHsz@GenericTypeLibOLE@@IEAAXI@Z; PDB internal.
inline void GenericTypeLibOLE_DeleteHsz(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DF30U)));
    target(self, p0);
}

// RVA 0x2DF6C; ?FindMembers@GenericTypeLibOLE@@QEAAJPEADKPEAPEAUITypeInfo@@PEAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_FindMembers(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DF6CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2E2F0; ?FindName@GenericTypeLibOLE@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E2F0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2E484; ?Free@BLK_DESC@@QEAAXXZ; PDB internal.
inline void BLK_DESC_Free(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E484U)));
    target(self);
}

// RVA 0x2E4E4; ?GetBinddescOfSzName@GenericTypeLibOLE@@QEAAJPEADPEAUGENPROJ_BIND_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetBinddescOfSzName(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E4E4U)));
    return target(self, p0, p1);
}

// RVA 0x2E5A0; ?GetCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAUITypeInfo@@PEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetCompressedTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E5A0U)));
    return target(self, p0, p1);
}

// RVA 0x2E7A0; ?GetDocumentation@GenericTypeLibOLE@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E7A0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2EAB0; ?GetDstrMgr@GenericTypeLibOLE@@QEAAJPEAPEAVDOCSTR_MGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetDstrMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EAB0U)));
    return target(self, p0);
}

// RVA 0x2EB7C; ?GetGdtiOfItyp@GenericTypeLibOLE@@QEAAJIPEAPEAVGEN_DTINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetGdtiOfItyp(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EB7CU)));
    return target(self, p0, p1);
}

// RVA 0x2EBB0; ?GetLibAttr@GenericTypeLibOLE@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EBB0U)));
    return target(self, p0);
}

// RVA 0x2EC50; ?GetNamMgr@GenericTypeLibOLE@@QEAAJPEAPEAVNAMMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetNamMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EC50U)));
    return target(self, p0);
}

// RVA 0x2ED44; ?GetSampleHashVal@GenericTypeLibOLE@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_GetSampleHashVal(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2ED44U)));
    return target(self);
}

// RVA 0x2ED88; ?GetStorage@GenericTypeLibOLE@@QEAAJKPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetStorage(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2ED88U)));
    return target(self, p0, p1);
}

// RVA 0x2EF54; ?GetTypeBind@GenericTypeLibOLE@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeBind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EF54U)));
    return target(self);
}

// RVA 0x2F050; ?GetTypeComp@GenericTypeLibOLE@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F050U)));
    return target(self, p0);
}

// RVA 0x2F0E0; ?GetTypeInfo@GenericTypeLibOLE@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F0E0U)));
    return target(self, p0, p1);
}

// RVA 0x2F230; ?GetTypeInfoOfGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F230U)));
    return target(self, p0, p1);
}

// RVA 0x2F2A0; ?GetTypeInfoType@GenericTypeLibOLE@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F2A0U)));
    return target(self, p0, p1);
}

// RVA 0x2F2E0; ?Init@GenericTypeLibOLE@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F2E0U)));
    return target(self);
}

// RVA 0x2F3F4; ?InvalidateNameCache@GenericTypeLibOLE@@QEAAXI@Z; PDB internal.
inline void GenericTypeLibOLE_InvalidateNameCache(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F3F4U)));
    target(self, p0);
}

// RVA 0x2F424; ?IsDualDispinterface@GEN_DTINFO@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IsDualDispinterface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F424U)));
    return target(self);
}

// RVA 0x2F450; ?IsName@GenericTypeLibOLE@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F450U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2F564; ?IsNameInCache@GenericTypeLibOLE@@QEBAHIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsNameInCache(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F564U)));
    return target(self, p0, p1);
}

// RVA 0x2F5B0; ?IsValidNameCache@GenericTypeLibOLE@@QEBAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsValidNameCache(const void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F5B0U)));
    return target(self, p0);
}

// RVA 0x2F5E0; ?LoadNameCache@GenericTypeLibOLE@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_LoadNameCache(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F5E0U)));
    return target(self);
}

// RVA 0x2F6DC; ?MakeLocalTypeId@GenericTypeLibOLE@@IEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_MakeLocalTypeId(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F6DCU)));
    return target(self, p0);
}

// RVA 0x2F870; ?QHteRef@GenericTypeLibOLE@@IEAAPEAGG@Z; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QHteRef(void* self, std::uint16_t p0) {
    using Fn = void* (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F870U)));
    return target(self, p0);
}

// RVA 0x2F944; ?QszLibIdOrFile@GenericTypeLibOLE@@IEAAPEAGXZ; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QszLibIdOrFile(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F944U)));
    return target(self);
}

// RVA 0x2F960; ?QszOfHsz@GenericTypeLibOLE@@IEAAPEAGI@Z; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QszOfHsz(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F960U)));
    return target(self, p0);
}

// RVA 0x2F980; ?QueryInterface@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F980U)));
    return target(self, p0, p1);
}

// RVA 0x2FA54; ?Read@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FA54U)));
    return target(self, p0);
}

// RVA 0x2FEF0; ?Read@GenericTypeLibOLE@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Read_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FEF0U)));
    return target(self);
}

// RVA 0x2FF80; ?ReadNameCacheArray@GenericTypeLibOLE@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ReadNameCacheArray(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FF80U)));
    return target(self);
}

// RVA 0x3008C; ?ReadString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ReadString(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3008CU)));
    return target(self, p0, p1);
}

// RVA 0x301E4; ?RegDeleteEntireKey@@YAJPEAUHKEY__@@PEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RegDeleteEntireKey(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x301E4U)));
    return target(p0, p1);
}

// RVA 0x30320; ?Release@GenericTypeLibOLE@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30320U)));
    return target(self);
}

// RVA 0x303B0; ?ReleaseTLibAttr@GenericTypeLibOLE@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void GenericTypeLibOLE_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x303B0U)));
    target(self, p0);
}

// RVA 0x303CC; ?ResetHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ResetHsz(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x303CCU)));
    return target(self, p0, p1);
}

// RVA 0x30420; ?SaveAllChanges@GenericTypeLibOLE@@UEAAJPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveAllChanges(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30420U)));
    return target(self, p0);
}

// RVA 0x30430; ?SaveAllChanges@GenericTypeLibOLE@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveAllChanges_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30430U)));
    return target(self);
}

// RVA 0x30600; ?SaveOrCopyChanges@GenericTypeLibOLE@@QEAAJPEAUIStorage@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveOrCopyChanges(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30600U)));
    return target(self, p0, p1);
}

// RVA 0x30764; ?SetDirectory@GenericTypeLibOLE@@IEAAJPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetDirectory(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30764U)));
    return target(self, p0, p1);
}

// RVA 0x307E0; ?SetDocString@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x307E0U)));
    return target(self, p0);
}

// RVA 0x30810; ?SetHelpFileName@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetHelpFileName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30810U)));
    return target(self, p0);
}

// RVA 0x30900; ?SetLcid@GenericTypeLibOLE@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLcid(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30900U)));
    return target(self, p0);
}

// RVA 0x30990; ?SetLibFlags@GenericTypeLibOLE@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLibFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30990U)));
    return target(self, p0);
}

// RVA 0x309B8; ?SetLibId@GenericTypeLibOLE@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLibId(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x309B8U)));
    return target(self, p0);
}

// RVA 0x309E8; ?SetModified@GenericTypeLibOLE@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetModified(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x309E8U)));
    return target(self, p0);
}

// RVA 0x30A00; ?SetName@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30A00U)));
    return target(self, p0);
}

// RVA 0x30A9C; ?SetTypeDocString@GenericTypeLibOLE@@QEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetTypeDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30A9CU)));
    return target(self, p0, p1);
}

// RVA 0x30B1C; ?TypeInfoFromCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAGPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_TypeInfoFromCompressedTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30B1CU)));
    return target(self, p0, p1);
}

// RVA 0x30C48; ?UnAddTypeEntry@GenericTypeLibOLE@@IEAAXI@Z; PDB internal.
inline void GenericTypeLibOLE_UnAddTypeEntry(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30C48U)));
    target(self, p0);
}

// RVA 0x30CD0; ?UpdateTypeId@GenericTypeLibOLE@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_UpdateTypeId(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30CD0U)));
    return target(self, p0);
}

// RVA 0x30DB4; ?Write@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30DB4U)));
    return target(self, p0);
}

// RVA 0x313C0; ?WriteString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_WriteString(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x313C0U)));
    return target(self, p0, p1);
}

// RVA 0x31518; ?WriteTypeId@GenericTypeLibOLE@@QEAAJPEAVSTREAM@@PEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_WriteTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31518U)));
    return target(self, p0, p1);
}

// RVA 0x329A0; ?ConvertPathToUNC@@YAJPEBGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertPathToUNC(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x329A0U)));
    return target(p0, p1);
}

// RVA 0x32C54; ?ErrOpenFile@@YAJPEBGPEAHPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ErrOpenFile(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32C54U)));
    return target(p0, p1, p2);
}

// RVA 0x32D6C; ?FFileExists@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FFileExists(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32D6CU)));
    return target(p0);
}

// RVA 0x32DF8; ?FastRegCreateKey@@YAJPEAUHKEY__@@PEBGPEAPEAU1@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegCreateKey(void* p0, const void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32DF8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x32E70; ?FastRegCreateSubKey@@YAJPEAUHKEY__@@PEAG1HK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegCreateSubKey(void* p0, void* p1, void* p2, std::int32_t p3, std::uint32_t p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32E70U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x32EE4; ?FastRegSetValueEx@@YAJPEAUHKEY__@@PEBGK1K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegSetValueEx(void* p0, const void* p1, std::uint32_t p2, const void* p3, std::uint32_t p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32EE4U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x32FB0; ?FindTypeLibUnqual@@YAJPEBGPEAULoadInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindTypeLibUnqual(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32FB0U)));
    return target(p0, p1);
}

// RVA 0x330E0; ?GetRsrcIdList@@YAJHKPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRsrcIdList(std::int32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::int32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x330E0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x331E0; ?GetTypeLibResIdList@@YAJPEBGPEAK1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeLibResIdList(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x331E0U)));
    return target(p0, p1, p2);
}

// RVA 0x333A8; ?HrCurPos@@YAJHPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HrCurPos(std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x333A8U)));
    return target(p0, p1);
}

// RVA 0x333DC; ?HrRead@@YAJHPEAXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HrRead(std::int32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(std::int32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x333DCU)));
    return target(p0, p1, p2);
}

// RVA 0x33400; ?HrSeek@@YAJHJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HrSeek(std::int32_t p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33400U)));
    return target(p0, p1, p2);
}

// RVA 0x34560; ?Commit@GTLibStorage@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34560U)));
    return target(self, p0);
}

// RVA 0x34740; ?Create@GTLibStorage@@SAJPEAUILockBytes@@IPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Create(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34740U)));
    return target(p0, p1, p2);
}

// RVA 0x3486C; ?Create@GTLibStream@@SAJPEAUILockBytes@@KPEAVGTLibStorage@@PEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Create(void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3486CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x34940; ?CreateStream@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CreateStream(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34940U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x34A54; ?LookupStream@GTLibStorage@@IEAAPEAUStreamInfo@@PEBD@Z; PDB internal.
[[nodiscard]] inline void* GTLibStorage_LookupStream(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34A54U)));
    return target(self, p0);
}

// RVA 0x34AE0; ?Open@GTLibStream@@SAJPEAUILockBytes@@KKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Open(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34AE0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x34B84; ?OpenForReadOnly@GTLibStorage@@SAJPEAUILockBytes@@PEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenForReadOnly(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34B84U)));
    return target(p0, p1);
}

// RVA 0x34E40; ?OpenStream@GTLibStorage@@UEAAJPEBGPEAXKKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenStream(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34E40U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x34F10; ?QueryInterface@GTLibStorage@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34F10U)));
    return target(self, p0, p1);
}

// RVA 0x34F70; ?QueryInterface@GTLibStream@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34F70U)));
    return target(self, p0, p1);
}

// RVA 0x34FB0; ?Read@GTLibStream@@UEAAJPEAXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Read(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34FB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x35010; ?Release@GTLibStorage@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStorage_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35010U)));
    return target(self);
}

// RVA 0x35070; ?Release@GTLibStream@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStream_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35070U)));
    return target(self);
}

// RVA 0x3510C; ?SortStreamInfo@GTLibStorage@@IEAAXPEAUStreamInfo@@I@Z; PDB internal.
inline void GTLibStorage_SortStreamInfo(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3510CU)));
    target(self, p0, p1);
}

// RVA 0x35260; ?SwapStreamInfos@GTLibStorage@@IEAAXPEAUStreamInfo@@0@Z; PDB internal.
inline void GTLibStorage_SwapStreamInfos(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35260U)));
    target(self, p0, p1);
}

// RVA 0x352F0; ?Write@GTLibStream@@UEAAJPEBXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Write(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x352F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3539C; ?Create@SHEAP_MGR@@SAJPEAPEAV1@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t SHEAP_MGR_Create(void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3539CU)));
    return target(p0, p1);
}

// RVA 0x353D8; ?Init@BLK_DESC@@QEAAJPEAVSHEAP_MGR@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Init(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x353D8U)));
    return target(self, p0, p1);
}

// RVA 0x3545C; ?Read@BLK_DESC@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3545CU)));
    return target(self, p0);
}

// RVA 0x354C8; ?Realloc@BLK_DESC@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Realloc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x354C8U)));
    return target(self, p0);
}

// RVA 0x35534; ?Write@BLK_DESC@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35534U)));
    return target(self, p0);
}

// RVA 0x356BC; ?OpenFileLockBytes@@YAJHPEAGPEAPEAUILockBytes@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenFileLockBytes(std::int32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x356BCU)));
    return target(p0, p1, p2);
}

// RVA 0x357E0; ?QueryInterface@FileLockBytes@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x357E0U)));
    return target(self, p0, p1);
}

// RVA 0x357E0; ?QueryInterface@FileLockBytesMemory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x357E0U)));
    return target(self, p0, p1);
}

// RVA 0x358C0; ?Release@FileLockBytes@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytes_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x358C0U)));
    return target(self);
}

// RVA 0x35B08; ?AddEntry@NAMMGR@@AEAAXI@Z; PDB internal.
inline void NAMMGR_AddEntry(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35B08U)));
    target(self, p0);
}

// RVA 0x35BBC; ?BstrOfHlnam@NAMMGR@@QEBAJIPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_BstrOfHlnam(const void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35BBCU)));
    return target(self, p0, p1);
}

// RVA 0x35C08; ?BstrWOfHlnam@NAMMGR@@QEBAJIPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_BstrWOfHlnam(const void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35C08U)));
    return target(self, p0, p1);
}

// RVA 0x35CBC; ?FindTextNam@NAMMGR@@AEAAIPEBDIHPEAHH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_FindTextNam(void* self, const void* p0, std::uint32_t p1, std::int32_t p2, void* p3, std::int32_t p4) {
    using Fn = std::uint32_t (*)(void*, const void*, std::uint32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35CBCU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x35E3C; ?GenerateSortKey@NAMMGR@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_GenerateSortKey(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35E3CU)));
    return target(self);
}

// RVA 0x35EBC; ?GetHgnamOfStrLhash@NAMMGR@@QEAAJPEADKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_GetHgnamOfStrLhash(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35EBCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x35F6C; ?HashOfHlnam@NAMMGR@@QEAAKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_HashOfHlnam(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35F6CU)));
    return target(self, p0);
}

// RVA 0x35FA0; ?HgnamOfHlnam@NAMMGR@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HgnamOfHlnam(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35FA0U)));
    return target(self, p0, p1);
}

// RVA 0x35FD4; ?HgnamOfStr@NAMMGR@@QEAAJPEADPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HgnamOfStr(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35FD4U)));
    return target(self, p0, p1);
}

// RVA 0x36024; ?HlnamOfStr@NAMMGR@@QEAAJPEBDPEAIHPEAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HlnamOfStr(void* self, const void* p0, void* p1, std::int32_t p2, void* p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::int32_t, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36024U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x36194; ?HlnamOfStrIfExist@NAMMGR@@QEAAIPEBD@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_HlnamOfStrIfExist(void* self, const void* p0) {
    using Fn = std::uint32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36194U)));
    return target(self, p0);
}

// RVA 0x361EC; ?HlnamOfStrW@NAMMGR@@QEAAJPEBGPEAIHPEAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HlnamOfStrW(void* self, const void* p0, void* p1, std::int32_t p2, void* p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::int32_t, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x361ECU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x3624C; ?Init@NAMMGR@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3624CU)));
    return target(self, p0, p1);
}

// RVA 0x362F0; ?IsName@NAMMGR@@QEAAJPEADKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x362F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x36398; ?Read@NAMMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36398U)));
    return target(self, p0);
}

// RVA 0x363F0; ?StriEq@NAMMGR@@QEAAHPEBD0@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_StriEq(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x363F0U)));
    return target(self, p0, p1);
}

// RVA 0x364D0; ?Write@NAMMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x364D0U)));
    return target(self, p0);
}

// RVA 0x36530; ?AddChunkToFreeList@BLK_MGR@@AEAAXII@Z; PDB internal.
inline void BLK_MGR_AddChunkToFreeList(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36530U)));
    target(self, p0, p1);
}

// RVA 0x36648; ?AllocChunk2@BLK_MGR@@AEAAJPEAIII@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_AllocChunk2(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36648U)));
    return target(self, p0, p1, p2);
}

// RVA 0x36718; ?CbSizeChunkTrue@BLK_MGR@@AEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t BLK_MGR_CbSizeChunkTrue(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36718U)));
    return target(self, p0);
}

// RVA 0x36748; ?CreateStandalone@BLK_MGR@@SAJPEAPEAV1@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_CreateStandalone(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36748U)));
    return target(p0, p1);
}

// RVA 0x367F0; ?Free@BLK_MGR@@QEAAXXZ; PDB internal.
inline void BLK_MGR_Free(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x367F0U)));
    target(self);
}

// RVA 0x36820; ?FreeChunk@BLK_MGR@@QEAAXII@Z; PDB internal.
inline void BLK_MGR_FreeChunk(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36820U)));
    target(self, p0, p1);
}

// RVA 0x3684C; ?HfreechunkOfCbSize@BLK_MGR@@AEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t BLK_MGR_HfreechunkOfCbSize(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3684CU)));
    return target(self, p0);
}

// RVA 0x368F0; ?Init@BLK_MGR@@QEAAJPEAVSHEAP_MGR@@HH@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Init(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x368F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x36960; ?Read@BLK_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36960U)));
    return target(self, p0);
}

// RVA 0x369E0; ?Trim@BLK_MGR@@AEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Trim(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x369E0U)));
    return target(self, p0);
}

// RVA 0x36AC0; ?Write@BLK_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36AC0U)));
    return target(self, p0);
}

// RVA 0x36C1C; ?AddNameToTable@GENPROJ_TYPEBIND@@QEAAJPEADIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_AddNameToTable(void* self, void* p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36C1CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x36CD0; ?AddRef@GENPROJ_TYPEBIND@@UEAAXXZ; PDB internal.
inline void GENPROJ_TYPEBIND_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36CD0U)));
    target(self);
}

// RVA 0x3780C; ?Init@GENPROJ_TYPEBIND@@QEAAJPEAVSHEAP_MGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_Init(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3780CU)));
    return target(self, p0);
}

// RVA 0x37860; ?QueryProtocol@GENPROJ_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* GENPROJ_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37860U)));
    return target(self, p0);
}

// RVA 0x378AC; ?Read@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x378ACU)));
    return target(self, p0);
}

// RVA 0x37910; ?Release@GENPROJ_TYPEBIND@@UEAAXXZ; PDB internal.
inline void GENPROJ_TYPEBIND_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37910U)));
    target(self);
}

// RVA 0x37924; ?RemoveNameFromTable@GENPROJ_TYPEBIND@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_RemoveNameFromTable(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37924U)));
    return target(self, p0);
}

// RVA 0x379B0; ?Write@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x379B0U)));
    return target(self, p0);
}

// RVA 0x37B6C; ?AddNewWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_AddNewWord(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37B6CU)));
    return target(self, p0, p1);
}

// RVA 0x37C4C; ?AddWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_AddWord(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37C4CU)));
    return target(self, p0, p1);
}

// RVA 0x37CE4; ?BuildCmptHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_BuildCmptHuffmanTree(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37CE4U)));
    return target(self, p0);
}

// RVA 0x37DB8; ?BuildHuffmanTree@DOCSTR_MGR@@AEAAJPEAPEAUWORD_ENTRY@@PEAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_BuildHuffmanTree(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37DB8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x37F94; ?CreateSubTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@0PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_CreateSubTree(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37F94U)));
    return target(self, p0, p1, p2);
}

// RVA 0x38038; ?GetDecodedDocStrOfHst@DOCSTR_MGR@@QEAAJPEAEPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetDecodedDocStrOfHst(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38038U)));
    return target(self, p0, p1);
}

// RVA 0x381F0; ?GetEncodedDocStrOfHst@DOCSTR_MGR@@QEAAJIPEAPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetEncodedDocStrOfHst(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x381F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x382C0; ?GetHstOfHelpString@DOCSTR_MGR@@QEAAJPEBDPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetHstOfHelpString(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x382C0U)));
    return target(self, p0, p1);
}

// RVA 0x3850C; ?GetWord@DOCSTR_MGR@@AEAAJPEAXPEAEPEAIPEADH@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetWord(void* self, void* p0, void* p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3850CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x38580; ?Init@DOCSTR_MGR@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38580U)));
    return target(self);
}

// RVA 0x38620; ?ParseString@DOCSTR_MGR@@AEAAJPEBDPEAPEAPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_ParseString(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38620U)));
    return target(self, p0, p1, p2);
}

// RVA 0x38788; ?ProcessDocStrings@DOCSTR_MGR@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_ProcessDocStrings(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38788U)));
    return target(self);
}

// RVA 0x389F4; ?Read@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x389F4U)));
    return target(self, p0);
}

// RVA 0x38B54; ?ReleaseHuffmanTree@DOCSTR_MGR@@AEAAXPEAUHUFFMAN_TREE_MEM@@@Z; PDB internal.
inline void DOCSTR_MGR_ReleaseHuffmanTree(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38B54U)));
    target(self, p0);
}

// RVA 0x38CD0; ?TraverseHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@PEAEI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_TraverseHuffmanTree(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38CD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x38D8C; ?Write@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38D8CU)));
    return target(self, p0);
}

// RVA 0x38E60; ?FlushBuffer@DOCFILE_STREAM@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_FlushBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38E60U)));
    return target(self);
}

// RVA 0x38EE0; ?GetPos@DOCFILE_STREAM@@UEAAJPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_GetPos(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38EE0U)));
    return target(self, p0);
}

// RVA 0x39130; ?Read@DOCFILE_STREAM@@UEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Read(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39130U)));
    return target(self, p0, p1);
}

// RVA 0x39220; ?Release@DOCFILE_STREAM@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Release(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39220U)));
    return target(self);
}

// RVA 0x39300; ?SetPos@DOCFILE_STREAM@@UEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_SetPos(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39300U)));
    return target(self, p0);
}

// RVA 0x39380; ?Write@DOCFILE_STREAM@@UEAAJPEBXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Write(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39380U)));
    return target(self, p0, p1);
}

// RVA 0x395C0; ?AddFuncDesc@GEN_DTINFO@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x395C0U)));
    return target(self, p0, p1);
}

// RVA 0x39680; ?AddImplType@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39680U)));
    return target(self, p0, p1);
}

// RVA 0x39830; ?AddRefTypeInfo@GEN_DTINFO@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39830U)));
    return target(self, p0, p1);
}

// RVA 0x39A70; ?AddVarDesc@GEN_DTINFO@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39A70U)));
    return target(self, p0, p1);
}

// RVA 0x39C7C; ?AllocDllentrydefnByName@ENTRYMGR@@QEAAJIPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_AllocDllentrydefnByName(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39C7CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x39EB0; ?CreateInstance@GEN_DTINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39EB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x39FD0; ?DefineFuncAsDllEntry@GEN_DTINFO@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39FD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3A134; ?EnsureInDeclaredState@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsureInDeclaredState(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A134U)));
    return target(self);
}

// RVA 0x3A1B0; ?EnsureInSemiDeclaredState@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsureInSemiDeclaredState(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A1B0U)));
    return target(self);
}

// RVA 0x3A210; ?EnsurePartsRead@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsurePartsRead(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A210U)));
    return target(self);
}

// RVA 0x3A290; ?EnsurePartsRead@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_EnsurePartsRead(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A290U)));
    return target(self);
}

// RVA 0x3A2A0; ?GetDefnTypeBind@GEN_DTINFO@@UEAAJPEAPEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDefnTypeBind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A2A0U)));
    return target(self, p0);
}

// RVA 0x3A590; ?GetDocumentation@GEN_DTINFO@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A590U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x3A750; ?GetDtmbrs@DYN_TYPEROOT@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetDtmbrs(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A750U)));
    return target(self, p0);
}

// RVA 0x3A8A0; ?GetDynTypeMembers@GEN_DTINFO@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDynTypeMembers(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A8A0U)));
    return target(self, p0);
}

// RVA 0x3A8D8; ?GetEntMgr@DYN_TYPEROOT@@QEAAJPEAPEAVENTRYMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetEntMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A8D8U)));
    return target(self, p0);
}

// RVA 0x3AA60; ?GetFuncDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AA60U)));
    return target(self, p0, p1);
}

// RVA 0x3AC40; ?GetImpMgr@DYN_TYPEROOT@@QEAAJPEAPEAVIMPMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetImpMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AC40U)));
    return target(self, p0);
}

// RVA 0x3AE10; ?GetImplTypeFlags@GEN_DTINFO@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AE10U)));
    return target(self, p0, p1);
}

// RVA 0x3AEC0; ?GetNames@GEN_DTINFO@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AEC0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3B100; ?GetNextDepTypeInfo@GEN_DTINFO@@UEAAJPEAPEAVDYNTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetNextDepTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B100U)));
    return target(self, p0);
}

// RVA 0x3B1B0; ?GetRefTypeInfo@GEN_DTINFO@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B1B0U)));
    return target(self, p0, p1);
}

// RVA 0x3B490; ?GetRefTypeOfImplType@GEN_DTINFO@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B490U)));
    return target(self, p0, p1);
}

// RVA 0x3B590; ?GetTypeAttr@GEN_DTINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B590U)));
    return target(self, p0);
}

// RVA 0x3B8C0; ?GetTypeComp@GEN_DTINFO@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B8C0U)));
    return target(self, p0);
}

// RVA 0x3B95C; ?GetTypeInfoOfImplType@@YAJPEAVGEN_DTINFO@@IPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfImplType(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B95CU)));
    return target(p0, p1, p2);
}

// RVA 0x3BAB0; ?GetVarDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BAB0U)));
    return target(self, p0, p1);
}

// RVA 0x3BB44; ?Hdllentrydefn@FUNC_DEFN@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FUNC_DEFN_Hdllentrydefn(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BB44U)));
    return target(self);
}

// RVA 0x3BC7C; ?InterfaceFuncdescToDispatch@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_InterfaceFuncdescToDispatch(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BC7CU)));
    target(p0);
}

// RVA 0x3BD3C; ?IsFunkyDispinterface@@YAJPEAVGEN_DTINFO@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsFunkyDispinterface(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BD3CU)));
    return target(p0, p1);
}

// RVA 0x3BD94; ?IsIdMungable@DYN_TYPEROOT@@QEAAHKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_IsIdMungable(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BD94U)));
    return target(self, p0, p1);
}

// RVA 0x3BEA8; ?IsInterfaceSupported@@YAJPEAUITypeInfo@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsInterfaceSupported(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BEA8U)));
    return target(p0, p1);
}

// RVA 0x3BF60; ?IsReady@GEN_DTINFO@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IsReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BF60U)));
    return target(self);
}

// RVA 0x3BF80; ?IterationNotInProgress@GEN_DTINFO@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IterationNotInProgress(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BF80U)));
    return target(self);
}

// RVA 0x3BF90; ?LayOut@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BF90U)));
    return target(self);
}

// RVA 0x3C1FC; ?MakeDual@GEN_DTINFO@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_MakeDual(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C1FCU)));
    return target(self);
}

// RVA 0x3C3A8; ?MakeHimptypeLevels@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_MakeHimptypeLevels(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C3A8U)));
    return target(self);
}

// RVA 0x3C4D4; ?PdfntbindSemiDeclared@DYN_TYPEROOT@@QEAAJPEAPEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_PdfntbindSemiDeclared(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C4D4U)));
    return target(self, p0);
}

// RVA 0x3C528; ?QtdefnResultOfHfdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z; PDB internal.
[[nodiscard]] inline void* TYPE_DATA_QtdefnResultOfHfdefn(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void* (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C528U)));
    return target(self, p0, p1);
}

// RVA 0x3C560; ?QueryInterface@GEN_DTINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C560U)));
    return target(self, p0, p1);
}

// RVA 0x3C5E0; ?Read@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_Read(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C5E0U)));
    return target(self);
}

// RVA 0x3C6F0; ?Read@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Read(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C6F0U)));
    return target(self);
}

// RVA 0x3C700; ?ReadFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_ReadFixed(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C700U)));
    return target(self, p0);
}

// RVA 0x3C7D0; ?ReleaseFuncDesc@GEN_DTINFO@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C7D0U)));
    target(self, p0);
}

// RVA 0x3C7E0; ?ReleasePublicResources@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_ReleasePublicResources(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C7E0U)));
    target(self);
}

// RVA 0x3C820; ?ReleaseTypeAttr@GEN_DTINFO@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C820U)));
    target(self, p0);
}

// RVA 0x3C870; ?ReleaseVarDesc@GEN_DTINFO@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C870U)));
    target(self, p0);
}

// RVA 0x3C880; ?RemoveInternalRefs@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_RemoveInternalRefs(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C880U)));
    target(self);
}

// RVA 0x3C8B0; ?SetDocString@GEN_DTINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C8B0U)));
    return target(self, p0);
}

// RVA 0x3C8F0; ?SetFuncAndParamNames@GEN_DTINFO@@UEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C8F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3C990; ?SetFuncDocString@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C990U)));
    return target(self, p0, p1);
}

// RVA 0x3CA40; ?SetFuncHelpContext@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CA40U)));
    return target(self, p0, p1);
}

// RVA 0x3CAB0; ?SetGuid@GEN_DTINFO@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CAB0U)));
    return target(self, p0);
}

// RVA 0x3CAF0; ?SetHelpContext@GEN_DTINFO@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CAF0U)));
    return target(self, p0);
}

// RVA 0x3CB30; ?SetImplTypeFlags@GEN_DTINFO@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CB30U)));
    return target(self, p0, p1);
}

// RVA 0x3CBB0; ?SetTypeDescAlias@GEN_DTINFO@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CBB0U)));
    return target(self, p0);
}

// RVA 0x3CC30; ?SetTypeFlags@GEN_DTINFO@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CC30U)));
    return target(self, p0);
}

// RVA 0x3CE20; ?SetVarDocString@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CE20U)));
    return target(self, p0, p1);
}

// RVA 0x3CEB0; ?SetVarHelpContext@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CEB0U)));
    return target(self, p0, p1);
}

// RVA 0x3CF20; ?SetVarName@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CF20U)));
    return target(self, p0, p1);
}

// RVA 0x3CFB0; ?SetVersion@GEN_DTINFO@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CFB0U)));
    return target(self, p0, p1);
}

// RVA 0x3D010; ?Write@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_Write(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D010U)));
    return target(self);
}

// RVA 0x3D0D0; ?Write@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Write(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D0D0U)));
    return target(self);
}

// RVA 0x3D0E0; ?WriteFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteFixed(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D0E0U)));
    return target(self, p0);
}

// RVA 0x3D1D0; ?WriteParts@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteParts(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D1D0U)));
    return target(self, p0);
}

// RVA 0x3D2E0; ?WriteToStream@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteToStream(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D2E0U)));
    return target(self, p0);
}

// RVA 0x3D3B0; ?WriteToStream@GEN_DTINFO@@UEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_WriteToStream(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D3B0U)));
    return target(self, p0);
}

// RVA 0x3D3C0; ?ClearTypeDesc@@YAXPEAUtagTYPEDESC@@@Z; PDB internal.
inline void global_ClearTypeDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D3C0U)));
    target(p0);
}

// RVA 0x3D400; ?CompareHimptypes@@YAJQEAVTYPE_DATA@@I0IPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CompareHimptypes(const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D400U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x3D49C; ?FreeFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_FreeFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D49CU)));
    target(p0);
}

// RVA 0x3D508; ?FreeVarDesc@@YAXPEAUtagVARDESC@@@Z; PDB internal.
inline void global_FreeVarDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D508U)));
    target(p0);
}

// RVA 0x3D588; ?GetLibIdOfRegLib@@YAJPEAGGGK00PEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetLibIdOfRegLib(void* p0, std::uint16_t p1, std::uint16_t p2, std::uint32_t p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D588U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x3D78C; ?GetLibIdOfTypeLib@@YAJPEAUITypeLib@@PEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetLibIdOfTypeLib(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D78CU)));
    return target(p0, p1);
}

// RVA 0x3D8C8; ?GetRegLibOfLibId@@YAJPEAGPEAPEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRegLibOfLibId(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D8C8U)));
    return target(p0, p1);
}

// RVA 0x3D98C; ?GetTimeStamp@@YAXPEAG@Z; PDB internal.
inline void global_GetTimeStamp(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D98CU)));
    target(p0);
}

// RVA 0x3D9D4; ?GetTypeInfoOfTypeId@@YAJPEAGPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfTypeId(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D9D4U)));
    return target(p0, p1);
}

// RVA 0x3DAAC; ?IsUnqualifiable@@YAHPEAVGEN_DTINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUnqualifiable(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DAACU)));
    return target(p0);
}

// RVA 0x3DADC; ?QuickSortIndex@@YAXPEAKPEAII@Z; PDB internal.
inline void global_QuickSortIndex(void* p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DADCU)));
    target(p0, p1, p2);
}

// RVA 0x3DBFC; ?SplitGuidLibId@@YAJPEAGPEAPEAG100PEAK11@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SplitGuidLibId(void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DBFCU)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x3DD18; ?SwapElementIndex@@YAXPEAKPEAIII@Z; PDB internal.
inline void global_SwapElementIndex(void* p0, void* p1, std::uint32_t p2, std::uint32_t p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DD18U)));
    target(p0, p1, p2, p3);
}

// RVA 0x3DD4C; ?SzLibIdLocalTypeIdOfTypeId@@YAJPEAGPEAPEAG1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SzLibIdLocalTypeIdOfTypeId(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DD4CU)));
    return target(p0, p1, p2);
}

// RVA 0x3DDE4; ?ConvertBstrAlloc@@YAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrAlloc(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DDE4U)));
    return target(p0, p1);
}

// RVA 0x3DE14; ?ConvertBstrToA@@YAJPEAGPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToA(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DE14U)));
    return target(p0, p1);
}

// RVA 0x3DEBC; ?ConvertBstrToAInPlace@@YAJPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToAInPlace(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DEBCU)));
    return target(p0);
}

// RVA 0x3DF00; ?ConvertBstrToWInPlace@@YAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToWInPlace(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DF00U)));
    return target(p0);
}

// RVA 0x3DF9C; ?ConvertStringToW@@YAJPEBDPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringToW(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DF9CU)));
    return target(p0, p1);
}

// RVA 0x3E0D0; ?AddRef@STL_TYPEINFO@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t STL_TYPEINFO_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E0D0U)));
    return target(self);
}

// RVA 0x3E120; ?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E120U)));
    return target(self, p0, p1);
}

// RVA 0x3E180; ?QueryInterface@STL_TYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E180U)));
    return target(self, p0, p1);
}

// RVA 0x3E214; ?RelInternalRef@STL_TYPEINFO@@QEAAXXZ; PDB internal.
inline void STL_TYPEINFO_RelInternalRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E214U)));
    target(self);
}

// RVA 0x3E2B0; ?Release@STL_TYPEINFO@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t STL_TYPEINFO_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E2B0U)));
    return target(self);
}

// RVA 0x3E354; ?ReleasePartner@STL_TYPEINFO@@QEAAXXZ; PDB internal.
inline void STL_TYPEINFO_ReleasePartner(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E354U)));
    target(self);
}

// RVA 0x3E37C; ?SetContainingTypeLib@STL_TYPEINFO@@IEAAXPEAVGenericTypeLibOLE@@@Z; PDB internal.
inline void STL_TYPEINFO_SetContainingTypeLib(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E37CU)));
    target(self, p0);
}

// RVA 0x3E3F0; ?SetModified@STL_TYPEINFO@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetModified(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E3F0U)));
    return target(self, p0);
}

// RVA 0x3E4A0; ?Bind@CDefnTypeComp@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E4A0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x3E7F0; ?BindType@CDefnTypeComp@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E7F0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3E9E8; ?Create@CDefnTypeComp@@SAJPEAPEAV1@PEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E9E8U)));
    return target(p0, p1);
}

// RVA 0x3EA60; ?QueryInterface@CDefnTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EA60U)));
    return target(self, p0, p1);
}

// RVA 0x3EBA0; ?Release@CDefnTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDefnTypeComp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EBA0U)));
    return target(self);
}

// RVA 0x3EBF0; ?AddNameToTable@GENPROJ_BINDNAME_TABLE@@QEAAJIIHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_AddNameToTable(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EBF0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3ECB0; ?AddQgpbinddesc@GENPROJ_BINDNAME_TABLE@@IEAAXPEAUGENPROJ_BIND_DESC@@@Z; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_AddQgpbinddesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3ECB0U)));
    target(self, p0);
}

// RVA 0x3ED5C; ?AllocCaches@GENPROJ_BINDNAME_TABLE@@IEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_AllocCaches(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3ED5CU)));
    return target(self, p0, p1);
}

// RVA 0x3EE04; ?FreeCaches@GENPROJ_BINDNAME_TABLE@@IEAAXXZ; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_FreeCaches(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EE04U)));
    target(self);
}

// RVA 0x3EE50; ?GetBucketOfHlnam@GENPROJ_BINDNAME_TABLE@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BINDNAME_TABLE_GetBucketOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EE50U)));
    return target(self, p0);
}

// RVA 0x3EE88; ?Hlnam@GENPROJ_BIND_DESC@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BIND_DESC_Hlnam(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EE88U)));
    return target(self);
}

// RVA 0x3EEAC; ?IndexOfHlnam@GENPROJ_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BINDNAME_TABLE_IndexOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EEACU)));
    return target(self, p0);
}

// RVA 0x3EF34; ?Init@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSHEAP_MGR@@PEAVNAMMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EF34U)));
    return target(self, p0, p1);
}

// RVA 0x3EF94; ?Read@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EF94U)));
    return target(self, p0);
}

// RVA 0x3F070; ?ReleaseResources@GENPROJ_BINDNAME_TABLE@@QEAAXXZ; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_ReleaseResources(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F070U)));
    target(self);
}

// RVA 0x3F0F8; ?RemoveNameFromTableOfIbucket@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_RemoveNameFromTableOfIbucket(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F0F8U)));
    return target(self, p0);
}

// RVA 0x3F1C4; ?SetTableSize@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_SetTableSize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F1C4U)));
    return target(self, p0);
}

// RVA 0x3F354; ?Write@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F354U)));
    return target(self, p0);
}

// RVA 0x3F4D0; ?AddRef@DYN_TYPEBIND@@UEAAXXZ; PDB internal.
inline void DYN_TYPEBIND_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F4D0U)));
    target(self);
}

// RVA 0x3FBF4; ?GetImplTypeFlags@VAR_DEFN@@QEBAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t VAR_DEFN_GetImplTypeFlags(const void* self) {
    using Fn = std::uint16_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FBF4U)));
    return target(self);
}

// RVA 0x3FC20; ?GetTypeInfo@DYN_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FC20U)));
    return target(self, p0);
}

// RVA 0x3FC4C; ?HdefnOfIndex@DYN_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_HdefnOfIndex(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FC4CU)));
    return target(self, p0);
}

// RVA 0x3FC78; ?IndexFirstOfHlnam@DYN_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_IndexFirstOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FC78U)));
    return target(self, p0);
}

// RVA 0x3FCAC; ?IndexNextOfHlnam@DYN_BINDNAME_TABLE@@QEBAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_IndexNextOfHlnam(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FCACU)));
    return target(self, p0, p1);
}

// RVA 0x3FCE0; ?QueryProtocol@DYN_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* DYN_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FCE0U)));
    return target(self, p0);
}

// RVA 0x3FD2C; ?Read@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FD2CU)));
    return target(self, p0);
}

// RVA 0x3FE70; ?Release@DYN_TYPEBIND@@UEAAXXZ; PDB internal.
inline void DYN_TYPEBIND_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FE70U)));
    target(self);
}

// RVA 0x3FE84; ?Write@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FE84U)));
    return target(self, p0);
}

// RVA 0x3FFEC; ?ReadSz@STREAM@@QEAAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_ReadSz(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FFECU)));
    return target(self, p0);
}

// RVA 0x4008C; ?AddFuncDesc@TYPE_DATA@@QEAAJIPEAUtagFUNCDESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddFuncDesc(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4008CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x405F4; ?AddImplType@TYPE_DATA@@QEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x405F4U)));
    return target(self, p0, p1);
}

// RVA 0x406F4; ?AddVarDesc@TYPE_DATA@@QEAAJIPEAUtagVARDESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddVarDesc(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x406F4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x40A6C; ?AllocConstValOfVariant@TYPE_DATA@@AEAAJPEAUtagVARIANT@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocConstValOfVariant(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40A6CU)));
    return target(self, p0, p1);
}

// RVA 0x40CE4; ?AllocTypeDefnOfTypeDesc@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@IPEAGHPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocTypeDefnOfTypeDesc(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40CE4U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x41198; ?AllocTypeDescOfTypeDefn@TYPE_DATA@@QEAAJIHPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocTypeDescOfTypeDefn(void* self, std::uint32_t p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41198U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41454; ?CArgsOpt@FUNC_TYPE_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_TYPE_DEFN_CArgsOpt(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41454U)));
    return target(self);
}

// RVA 0x4147C; ?EquivTypeDefnsIgnoreByRef@@YAJPEAVTYPE_DATA@@HG0HGGPEAHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EquivTypeDefnsIgnoreByRef(void* p0, std::int32_t p1, std::uint16_t p2, void* p3, std::int32_t p4, std::uint16_t p5, std::uint16_t p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t, void*, std::int32_t, std::uint16_t, std::uint16_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4147CU)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x41628; ?GetDocumentation@TYPE_DATA@@QEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41628U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x417B8; ?GetDynTypeBindOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAVDYN_TYPEBIND@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetDynTypeBindOfHvdefn(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x417B8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41878; ?GetEncodedHelpContext@TYPE_DATA@@QEAAJKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetEncodedHelpContext(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41878U)));
    return target(self, p0, p1);
}

// RVA 0x41918; ?GetFuncDefnForDoc@TYPE_DATA@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_GetFuncDefnForDoc(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41918U)));
    return target(self, p0);
}

// RVA 0x41A14; ?GetFuncDesc@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41A14U)));
    return target(self, p0, p1);
}

// RVA 0x41A78; ?GetFuncDescOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetFuncDescOfHfdefn(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41A78U)));
    return target(self, p0, p1);
}

// RVA 0x41D40; ?GetNames@TYPE_DATA@@QEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41D40U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x41F30; ?GetRefTypeOfImplType@TYPE_DATA@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F30U)));
    return target(self, p0, p1);
}

// RVA 0x41FBC; ?GetTypeInfoOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUITypeInfo@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetTypeInfoOfHvdefn(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41FBCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x420F0; ?GetVarDesc@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x420F0U)));
    return target(self, p0, p1);
}

// RVA 0x42158; ?GetVarDescOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetVarDescOfHvdefn(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42158U)));
    return target(self, p0, p1);
}

// RVA 0x4255C; ?HchunkConstMbrVal@MBR_VAR_DEFN@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t MBR_VAR_DEFN_HchunkConstMbrVal(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4255CU)));
    return target(self);
}

// RVA 0x4258C; ?HchunkOfString@TYPE_DATA@@AEAAJPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_HchunkOfString(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4258CU)));
    return target(self, p0, p1);
}

// RVA 0x425E8; ?HfdefnNextOfHlnam@TYPE_DATA@@QEAAIIIPEAW4tagINVOKEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HfdefnNextOfHlnam(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x425E8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x42628; ?HfdefnOfIndex@TYPE_DATA@@QEAAJIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_HfdefnOfIndex(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42628U)));
    return target(self, p0, p1);
}

// RVA 0x4265C; ?HmvdefnOfIndex@TYPE_DATA@@AEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HmvdefnOfIndex(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4265CU)));
    return target(self, p0);
}

// RVA 0x4267C; ?HvdefnOfHlnam@TYPE_DATA@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HvdefnOfHlnam(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4267CU)));
    return target(self, p0);
}

// RVA 0x426B0; ?IsSub@FUNC_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_DEFN_IsSub(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x426B0U)));
    return target(self);
}

// RVA 0x426F0; ?PbConstVal@@YAPEAEPEAVTYPE_DATA@@PEAVVAR_DEFN@@@Z; PDB internal.
[[nodiscard]] inline void* global_PbConstVal(void* p0, void* p1) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x426F0U)));
    return target(p0, p1);
}

// RVA 0x4273C; ?QtdefnOfHvdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z; PDB internal.
[[nodiscard]] inline void* TYPE_DATA_QtdefnOfHvdefn(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void* (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4273CU)));
    return target(self, p0, p1);
}

// RVA 0x42770; ?SetFuncAndParamNamesOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetFuncAndParamNamesOfHfdefn(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42770U)));
    return target(self, p0, p1, p2);
}

// RVA 0x428F0; ?SetFuncDocString@TYPE_DATA@@QEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x428F0U)));
    return target(self, p0, p1);
}

// RVA 0x4295C; ?SetFuncHelpContext@TYPE_DATA@@QEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4295CU)));
    return target(self, p0, p1);
}

// RVA 0x42A60; ?SetTypeDefnAlias@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetTypeDefnAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42A60U)));
    return target(self, p0);
}

// RVA 0x42AB8; ?SetVarDocString@TYPE_DATA@@QEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42AB8U)));
    return target(self, p0, p1);
}

// RVA 0x42B24; ?SetVarHelpContext@TYPE_DATA@@QEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42B24U)));
    return target(self, p0, p1);
}

// RVA 0x42B8C; ?SetVarName@TYPE_DATA@@QEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42B8CU)));
    return target(self, p0, p1);
}

// RVA 0x42C40; ?StringOfHchunk@TYPE_DATA@@QEAAJIPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_StringOfHchunk(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42C40U)));
    return target(self, p0, p1);
}

// RVA 0x42CB8; ?UHelpContextOfEncoding@TYPE_DATA@@QEAAKG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_UHelpContextOfEncoding(void* self, std::uint16_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42CB8U)));
    return target(self, p0);
}

// RVA 0x42D04; ?UpdateADocString@TYPE_DATA@@QEAAJPEAVDOCSTR_MGR@@IPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_UpdateADocString(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42D04U)));
    return target(self, p0, p1, p2);
}

// RVA 0x42D98; ?UpdateDocStrings@TYPE_DATA@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_UpdateDocStrings(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42D98U)));
    return target(self);
}

// RVA 0x430B0; ?QueryProtocol@DEFN_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* DEFN_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x430B0U)));
    return target(self, p0);
}

// RVA 0x43198; ?CheckRemainingDep@IMPMGR@@QEAAJPEAW4DEPEND_KIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_CheckRemainingDep(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43198U)));
    return target(self, p0);
}

// RVA 0x43414; ?GetHimptypeIfExists@IMPMGR@@QEAAIPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t IMPMGR_GetHimptypeIfExists(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43414U)));
    return target(self, p0);
}

// RVA 0x434A4; ?HimptypeAlloc@IMPMGR@@AEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_HimptypeAlloc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x434A4U)));
    return target(self, p0);
}

// RVA 0x435D4; ?Init@IMPMGR@@QEAAJPEAVSHEAP_MGR@@PEAVBLK_DESC@@1PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Init(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x435D4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x43664; ?NewEntry@IMPMGR@@AEAAJPEAPEAVUB_IMPTYPE@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_NewEntry(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43664U)));
    return target(self, p0, p1);
}

// RVA 0x436C8; ?Read@IMPMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x436C8U)));
    return target(self, p0);
}

// RVA 0x4381C; ?RegisterDeclRefDep@IMPMGR@@QEAAJPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_RegisterDeclRefDep(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4381CU)));
    return target(self, p0);
}

// RVA 0x43880; ?ReleasePtinfo@IMPMGR@@AEAAXI@Z; PDB internal.
inline void IMPMGR_ReleasePtinfo(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43880U)));
    target(self, p0);
}

// RVA 0x4390C; ?RemoveInternalRefs@IMPMGR@@QEAAXXZ; PDB internal.
inline void IMPMGR_RemoveInternalRefs(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4390CU)));
    target(self);
}

// RVA 0x43978; ?SetPtinfo@IMPMGR@@AEAAJIPEAUITypeInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_SetPtinfo(void* self, std::uint32_t p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43978U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43A7C; ?Unref@IMPMGR@@QEAAXI@Z; PDB internal.
inline void IMPMGR_Unref(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43A7CU)));
    target(self, p0);
}

// RVA 0x43A9C; ?Write@IMPMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43A9CU)));
    return target(self, p0);
}

// RVA 0x43BC0; ?WriteLayoutEntries@IMPMGR@@QEAAJPEAVSTREAM@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_WriteLayoutEntries(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43BC0U)));
    return target(self, p0, p1);
}

// RVA 0x43DF0; ?AddRef@DYN_TYPEMEMBERS@@UEAAXXZ; PDB internal.
inline void DYN_TYPEMEMBERS_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43DF0U)));
    target(self);
}

// RVA 0x43E60; ?AllocHmembers@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_AllocHmembers(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43E60U)));
    return target(self);
}

// RVA 0x44190; ?BuildBindNameTable@DYN_TYPEMEMBERS@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_BuildBindNameTable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44190U)));
    return target(self);
}

// RVA 0x44284; ?BuildNameCache@DYN_TYPEMEMBERS@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_BuildNameCache(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44284U)));
    return target(self, p0);
}

// RVA 0x44500; ?GenerateOverrides@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_GenerateOverrides(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44500U)));
    return target(self);
}

// RVA 0x445C0; ?GetSize@DYN_TYPEMEMBERS@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_TYPEMEMBERS_GetSize(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x445C0U)));
    return target(self);
}

// RVA 0x449DC; ?GetSizeAlignmentOfHtdefnUdt@DYN_TYPEMEMBERS@@QEAAJIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_GetSizeAlignmentOfHtdefnUdt(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x449DCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x44ABC; ?Init@DYN_TYPEMEMBERS@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44ABCU)));
    return target(self, p0, p1);
}

// RVA 0x44BBC; ?IsHresultSub@FUNC_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_DEFN_IsHresultSub(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44BBCU)));
    return target(self);
}

// RVA 0x44C00; ?Layout@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Layout(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44C00U)));
    return target(self);
}

// RVA 0x44EAC; ?LayoutMembers@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_LayoutMembers(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44EACU)));
    return target(self);
}

// RVA 0x451B0; ?MakeLaidOut@DYN_TYPEMEMBERS@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_MakeLaidOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x451B0U)));
    return target(self);
}

// RVA 0x45204; ?PnodeOfHlnam@PROPERTY_NODE@@QEAAPEAU1@I@Z; PDB internal.
[[nodiscard]] inline void* PROPERTY_NODE_PnodeOfHlnam(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45204U)));
    return target(self, p0);
}

// RVA 0x45220; ?Read@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45220U)));
    return target(self, p0);
}

// RVA 0x452A0; ?Release@DYN_TYPEMEMBERS@@UEAAXXZ; PDB internal.
inline void DYN_TYPEMEMBERS_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x452A0U)));
    target(self);
}

// RVA 0x452B8; ?UpdateBinderOptimization@DYN_TYPEMEMBERS@@IEAAJIIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_UpdateBinderOptimization(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x452B8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4545C; ?UpdateNameCacheOfBaseClass@DYN_TYPEMEMBERS@@IEAAJPEAUITypeInfo@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_UpdateNameCacheOfBaseClass(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4545CU)));
    return target(self, p0, p1);
}

// RVA 0x4587C; ?VerifyProperties@@YAJPEAVDYN_TYPEROOT@@PEAUPROPERTY_NODE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VerifyProperties(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4587CU)));
    return target(p0, p1);
}

// RVA 0x45E5C; ?Write@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45E5CU)));
    return target(self, p0);
}

// RVA 0x45EDC; ?AllocArrayDescriptor@TYPE_DATA@@AEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocArrayDescriptor(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45EDCU)));
    return target(self, p0, p1);
}

// RVA 0x45F58; ?AllocFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocFuncDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45F58U)));
    return target(self, p0, p1);
}

// RVA 0x46000; ?AllocMbrVarDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocMbrVarDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46000U)));
    return target(self, p0, p1);
}

// RVA 0x46098; ?AllocTypeDefn@TYPE_DATA@@AEAAJIQEAW4TYPEDESCKIND@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocTypeDefn(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46098U)));
    return target(self, p0, p1, p2);
}

// RVA 0x46118; ?AllocVardefnPredeclared@TYPE_DATA@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocVardefnPredeclared(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46118U)));
    return target(self);
}

// RVA 0x462DC; ?AllocVirtualFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocVirtualFuncDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x462DCU)));
    return target(self, p0, p1);
}

// RVA 0x46384; ?AppendMbrVarDefn@TYPE_DATA@@AEAAXI@Z; PDB internal.
inline void TYPE_DATA_AppendMbrVarDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46384U)));
    target(self, p0);
}

// RVA 0x46400; ?DefnSize@TYPE_DEFN@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DEFN_DefnSize(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46400U)));
    return target(self);
}

// RVA 0x46460; ?FreeArrayDescriptor@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeArrayDescriptor(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46460U)));
    target(self, p0);
}

// RVA 0x46498; ?FreeFuncDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeFuncDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46498U)));
    target(self, p0);
}

// RVA 0x46618; ?FreeMbrVarDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeMbrVarDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46618U)));
    target(self, p0);
}

// RVA 0x466E8; ?FreeTypeDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeTypeDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x466E8U)));
    target(self, p0);
}

// RVA 0x46730; ?FreeTypeDefnResources@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeTypeDefnResources(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46730U)));
    target(self, p0);
}

// RVA 0x467B8; ?HdefnOfHmember@TYPE_DATA@@QEAAIKPEAI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HdefnOfHmember(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x467B8U)));
    return target(self, p0, p1);
}

// RVA 0x46828; ?HfdefnOfHmember@TYPE_DATA@@QEBAIKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HfdefnOfHmember(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46828U)));
    return target(self, p0, p1);
}

// RVA 0x46888; ?Init@TYPE_DATA@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46888U)));
    return target(self, p0, p1);
}

// RVA 0x4691C; ?Read@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4691CU)));
    return target(self, p0);
}

// RVA 0x46B0C; ?ReleaseDllentrydefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_ReleaseDllentrydefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46B0CU)));
    target(self, p0);
}

// RVA 0x46BA0; ?SizeofConstVal@TYPE_DATA@@QEAAIPEAVVAR_DEFN@@I@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_SizeofConstVal(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46BA0U)));
    return target(self, p0, p1);
}

// RVA 0x46C0C; ?Write@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46C0CU)));
    return target(self, p0);
}

// RVA 0x46EE0; ?AllocDllentrydefn@ENTRYMGR@@AEAAJPEAIIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_AllocDllentrydefn(void* self, void* p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46EE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x46F68; ?DllEntryNameOfHchunk@ENTRYMGR@@QEAAJIPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_DllEntryNameOfHchunk(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46F68U)));
    return target(self, p0, p1, p2);
}

// RVA 0x46FB0; ?GetAddressOfDllentry@ENTRYMGR@@QEAAJIPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_GetAddressOfDllentry(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46FB0U)));
    return target(self, p0, p1);
}

// RVA 0x471A8; ?Read@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x471A8U)));
    return target(self, p0);
}

// RVA 0x47260; ?Write@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47260U)));
    return target(self, p0);
}

// RVA 0x47300; ?GetIDsOfNames@GEN_DTINFO@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47300U)));
    return target(self, p0, p1, p2);
}

// RVA 0x477C0; ?GetInvokeArgs@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetInvokeArgs(void* self, std::uint32_t p0, void* p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint16_t, void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x477C0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x47E90; ?Invoke@GEN_DTINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47E90U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x48810; ?VariantVtOfHtdefn@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@HPEAGPEAU_GUID@@PEAPEAUIRecordInfo@@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_VariantVtOfHtdefn(void* self, std::uint32_t p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48810U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x488C4; ?AddHdefn@DYN_BINDNAME_TABLE@@QEAAXI@Z; PDB internal.
inline void DYN_BINDNAME_TABLE_AddHdefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x488C4U)));
    target(self, p0);
}

// RVA 0x48930; ?FindIndexOfHlnam@DYN_BINDNAME_TABLE@@IEBAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_FindIndexOfHlnam(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48930U)));
    return target(self, p0, p1);
}

// RVA 0x48998; ?GetBucketOfHlnam@DYN_BINDNAME_TABLE@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_GetBucketOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48998U)));
    return target(self, p0);
}

// RVA 0x489D0; ?Read@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x489D0U)));
    return target(self, p0);
}

// RVA 0x48A40; ?ReleaseTable@DYN_BINDNAME_TABLE@@QEAAXXZ; PDB internal.
inline void DYN_BINDNAME_TABLE_ReleaseTable(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48A40U)));
    target(self);
}

// RVA 0x48A78; ?SetTableSize@DYN_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_SetTableSize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48A78U)));
    return target(self, p0);
}

// RVA 0x48B0C; ?TraverseDefnList@DYN_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_TraverseDefnList(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48B0CU)));
    return target(self, p0);
}

// RVA 0x48CA0; ?Write@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48CA0U)));
    return target(self, p0);
}

// RVA 0x48F24; ?ConstDataFromVariant@CTypeLib2@@QEAAJPEAUtagVARIANT@@PEATHCONST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ConstDataFromVariant(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48F24U)));
    return target(self, p0, p1);
}

// RVA 0x49424; ?SetItemCustomData@CTypeLib2@@QEAAJAEBU_GUID@@PEAUtagVARIANT@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetItemCustomData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49424U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4959C; ?MakeWriteable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_MakeWriteable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4959CU)));
    return target(self);
}

// RVA 0x497A4; ?ReadInfoRefs@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadInfoRefs(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x497A4U)));
    return target(self);
}

// RVA 0x497D8; ?WriteBytes@CTypeLib2@@QEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteBytes(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x497D8U)));
    return target(self, p0, p1);
}

// RVA 0x4983C; ?WriteLibHeader@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteLibHeader(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4983CU)));
    return target(self);
}

// RVA 0x49CD4; ?WriteSeek@CTypeLib2@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteSeek(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49CD4U)));
    return target(self, p0);
}

// RVA 0x49D30; ?ReleaseOutParamResources@@YAJPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ReleaseOutParamResources(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49D30U)));
    return target(p0);
}

// RVA 0x49DF0; ?FreeChunk@HEAP@@QEAAXKK@Z; PDB internal.
inline void HEAP_FreeChunk(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49DF0U)));
    target(self, p0, p1);
}

// RVA 0x49E1C; ?Map64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Map64To32(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49E1CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4A518; ?Trim@HEAP@@AEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Trim(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A518U)));
    return target(self, p0);
}

// RVA 0x4A5C8; ?Trim@HEAP@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Trim_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A5C8U)));
    return target(self);
}

// RVA 0x4A5FC; ?UnMap64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_UnMap64To32(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A5FCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4AAE8; ?WriteHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_WriteHeader(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AAE8U)));
    return target(self, p0);
}

// RVA 0x4AB14; ?WriteHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_WriteHeap(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AB14U)));
    return target(self, p0);
}

// RVA 0x4AB60; ?AddVarDesc@CTypeInfo2@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AB60U)));
    return target(self, p0, p1);
}

// RVA 0x4AE84; ?AddressOfModuleFunc@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAUtagFuncDescr@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddressOfModuleFunc(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AE84U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4B194; ?AllocVardescPredeclared@CTypeInfo2@@QEAAJPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AllocVardescPredeclared(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B194U)));
    return target(self, p0);
}

// RVA 0x4B220; ?Bind@CTypeInfo2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B220U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4B2B0; ?BindHname@CTypeInfo2@@QEAAJPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindHname(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, std::uint16_t p3, std::int32_t p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, std::uint16_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B2B0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x4B5F8; ?BindHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@HPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindHnameBase(void* self, void* p0, std::int32_t p1, void* p2, std::uint32_t p3, std::uint32_t p4, std::uint16_t p5, std::int32_t p6, void* p7, void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::uint32_t, std::uint32_t, std::uint16_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B5F8U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// RVA 0x4B7B0; ?BindType@CTypeInfo2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B7B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4B7E0; ?CreateInstance@CTypeInfo2@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B7E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4B8F0; ?DefineFuncAsDllEntry@CTypeInfo2@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B8F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4BAD0; ?DeleteFuncDesc@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteFuncDesc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BAD0U)));
    return target(self, p0);
}

// RVA 0x4BBF0; ?DeleteImplType@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteImplType(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BBF0U)));
    return target(self, p0);
}

// RVA 0x4BCE0; ?DeleteVarDesc@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteVarDesc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BCE0U)));
    return target(self, p0);
}

// RVA 0x4BD70; ?DeleteVarDescByMemId@CTypeInfo2@@UEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteVarDescByMemId(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BD70U)));
    return target(self, p0);
}

// RVA 0x4BDB4; ?EnsureStringsReadable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_EnsureStringsReadable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BDB4U)));
    return target(self);
}

// RVA 0x4BDE0; ?GetAllCustData@CTypeInfo2@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BDE0U)));
    return target(self, p0);
}

// RVA 0x4BE20; ?GetAllFuncCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllFuncCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BE20U)));
    return target(self, p0, p1);
}

// RVA 0x4BE60; ?GetAllImplTypeCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllImplTypeCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BE60U)));
    return target(self, p0, p1);
}

// RVA 0x4BEA0; ?GetAllParamCustData@CTypeInfo2@@UEAAJIIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BEA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4BF00; ?GetAllVarCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllVarCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BF00U)));
    return target(self, p0, p1);
}

// RVA 0x4C0F0; ?GetDocumentation2@CTypeInfo2@@UEAAJJKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C0F0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4C390; ?GetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C390U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C3D0; ?GetFuncCustDataInternal@CTypeInfo2@@QEAAJIKIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncCustDataInternal(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C3D0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4C5D0; ?GetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C5D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C600; ?GetImplTypeCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeCustDataInternal(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C600U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4C6B0; ?GetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C6B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4C710; ?GetTypeComp@CTypeInfo2@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C710U)));
    return target(self, p0);
}

// RVA 0x4C750; ?GetTypeFlags@CTypeInfo2@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeFlags(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C750U)));
    return target(self, p0);
}

// RVA 0x4C780; ?GetTypeKind@CTypeInfo2@@UEAAJPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeKind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C780U)));
    return target(self, p0);
}

// RVA 0x4C7A0; ?GetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C7A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C7D0; ?GetVarCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarCustDataInternal(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C7D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4C880; ?GetVarIndexOfMemId@CTypeInfo2@@UEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarIndexOfMemId(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C880U)));
    return target(self, p0, p1);
}

// RVA 0x4C8F0; ?Invalidate@CTypeInfo2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Invalidate(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C8F0U)));
    return target(self);
}

// RVA 0x4C938; ?IsNameHname@CTypeInfo2@@QEAAJPEAGKKHPEAPEAUNameEntry@@PEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_IsNameHname(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, std::int32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C938U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4CB10; ?SetAlignment@CTypeInfo2@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CB10U)));
    return target(self, p0);
}

// RVA 0x4CBB0; ?SetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CBB0U)));
    return target(self, p0, p1);
}

// RVA 0x4CC40; ?SetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CC40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4CD50; ?SetFuncDocString@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CD50U)));
    return target(self, p0, p1);
}

// RVA 0x4CE60; ?SetFuncHelpContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CE60U)));
    return target(self, p0, p1);
}

// RVA 0x4CF40; ?SetFuncHelpStringContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncHelpStringContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CF40U)));
    return target(self, p0, p1);
}

// RVA 0x4D020; ?SetHelpContext@CTypeInfo2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D020U)));
    return target(self, p0);
}

// RVA 0x4D090; ?SetHelpStringContext@CTypeInfo2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetHelpStringContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D090U)));
    return target(self, p0);
}

// RVA 0x4D100; ?SetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D100U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4D1D0; ?SetImplTypeFlags@CTypeInfo2@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D1D0U)));
    return target(self, p0, p1);
}

// RVA 0x4D280; ?SetName@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D280U)));
    return target(self, p0);
}

// RVA 0x4D390; ?SetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D390U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4D4B0; ?SetTypeDescAlias@CTypeInfo2@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D4B0U)));
    return target(self, p0);
}

// RVA 0x4D570; ?SetTypeFlags@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D570U)));
    return target(self, p0);
}

// RVA 0x4D6E0; ?SetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D6E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4D7B0; ?SetVarDocString@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D7B0U)));
    return target(self, p0, p1);
}

// RVA 0x4D880; ?SetVarHelpContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D880U)));
    return target(self, p0, p1);
}

// RVA 0x4D940; ?SetVarHelpStringContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarHelpStringContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D940U)));
    return target(self, p0, p1);
}

// RVA 0x4DA00; ?SetVarName@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DA00U)));
    return target(self, p0, p1);
}

// RVA 0x4DB40; ?Bind@CTypeLib2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DB40U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4E010; ?BindType@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E010U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4E110; ?DeleteTypeInfo@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_DeleteTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E110U)));
    return target(self, p0);
}

// RVA 0x4E28C; ?FindAllNamesSlowly@CTypeLib2@@QEAAJPEAGKKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_FindAllNamesSlowly(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E28CU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4E470; ?FindName@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E470U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4E690; ?GetAllCustData@CTypeLib2@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E690U)));
    return target(self, p0);
}

// RVA 0x4E6D0; ?GetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E6D0U)));
    return target(self, p0, p1);
}

// RVA 0x4E710; ?GetDocumentation2@CTypeLib2@@UEAAJHKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E710U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4E7B8; ?GetDocumentation2Helper@CTypeLib2@@QEAAJKKKKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation2Helper(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E7B8U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x4EB70; ?GetDocumentation@CTypeLib2@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EB70U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4ED40; ?GetHelpFile@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetHelpFile(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ED40U)));
    return target(self, p0, p1);
}

// RVA 0x4EEB0; ?GetLibStatistics@CTypeLib2@@UEAAJPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetLibStatistics(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EEB0U)));
    return target(self, p0, p1);
}

// RVA 0x4EEE0; ?GetTypeComp@CTypeLib2@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EEE0U)));
    return target(self, p0);
}

// RVA 0x4EF10; ?IsName@CTypeLib2@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EF10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4F0BC; ?ReleaseDesc@@YAXPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
inline void global_ReleaseDesc(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F0BCU)));
    target(p0, p1, p2);
}

// RVA 0x4F100; ?SaveAllChanges@CTypeLib2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SaveAllChanges(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F100U)));
    return target(self);
}

// RVA 0x4F63C; ?SetAFileName@CTypeLib2@@QEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetAFileName(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F63CU)));
    return target(self, p0, p1);
}

// RVA 0x4F700; ?SetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F700U)));
    return target(self, p0, p1);
}

// RVA 0x4F720; ?SetHelpFileName@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpFileName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F720U)));
    return target(self, p0);
}

// RVA 0x4F740; ?SetHelpStringDll@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpStringDll(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F740U)));
    return target(self, p0);
}

// RVA 0x4F758; ?UpdateNameBindingInfo@CTypeLib2@@QEAAXKPEAUNameEntry@@@Z; PDB internal.
inline void CTypeLib2_UpdateNameBindingInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F758U)));
    target(self, p0, p1);
}

// RVA 0x4F804; ?BstrOfHstring@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BstrOfHstring(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F804U)));
    return target(self, p0, p1);
}

// RVA 0x4F860; ?GetPtlibStdole2@CTypeLib2@@QEAAJPEAPEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetPtlibStdole2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F860U)));
    return target(self, p0);
}

// RVA 0x4F950; ?AddVarDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F950U)));
    return target(self, p0, p1);
}

// RVA 0x4F9C8; ?AdjustElemDescrs@ElemInfoTable@@QEAAXKIH@Z; PDB internal.
inline void ElemInfoTable_AdjustElemDescrs(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F9C8U)));
    target(self, p0, p1, p2);
}

// RVA 0x4FC70; ?DeleteAllNames@ElemInfoTable@@QEAAXPEAVCTypeLib2@@@Z; PDB internal.
inline void ElemInfoTable_DeleteAllNames(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FC70U)));
    target(self, p0);
}

// RVA 0x4FCEC; ?DeleteElemDescr@ElemInfoTable@@QEAAXPEAVCTypeLib2@@I@Z; PDB internal.
inline void ElemInfoTable_DeleteElemDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FCECU)));
    target(self, p0, p1);
}

// RVA 0x4FD78; ?DeleteFuncDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_DeleteFuncDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD78U)));
    return target(self, p0, p1);
}

// RVA 0x4FDE8; ?DeleteVarDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_DeleteVarDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FDE8U)));
    return target(self, p0, p1);
}

// RVA 0x4FE28; ?ExpandFuncDescr@ElemInfoTable@@QEAAJKPEAPEAUtagFuncDescr@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_ExpandFuncDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FE28U)));
    return target(self, p0, p1);
}

// RVA 0x4FF8C; ?ExpandVarDescr@ElemInfoTable@@QEAAJKPEAPEAUtagVarDescr@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_ExpandVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FF8CU)));
    return target(self, p0, p1);
}

// RVA 0x50038; ?GetVarIndexOfMemid@ElemInfoTable@@QEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetVarIndexOfMemid(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50038U)));
    return target(self, p0, p1);
}

// RVA 0x5007C; ?Write@ElemInfoTable32Bit@@QEAAJPEAVCTypeLib2@@PEAVElemInfoTable@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable32Bit_Write(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5007CU)));
    return target(self, p0, p1);
}

// RVA 0x51028; ?GetBstr@@YAJAEAPEAG0PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetBstr(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51028U)));
    return target(p0, p1, p2);
}

// RVA 0x54ACC; ?Div128By96@@YAKPEAK0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_Div128By96(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54ACCU)));
    return target(p0, p1);
}

// RVA 0x54CA0; ?FullDiv64By32@@YAKPEA_KK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_FullDiv64By32(void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54CA0U)));
    return target(p0, p1);
}

// RVA 0x54D20; ?ScaleResult@@YAHPEAKHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScaleResult(void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54D20U)));
    return target(p0, p1, p2);
}

// RVA 0x54EF0; ?SearchScale@@YAHKKH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SearchScale(std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54EF0U)));
    return target(p0, p1, p2);
}

// RVA 0x556E0; ?BRECORD_GetCbRec@@YAXPEAKPEAE0@Z; PDB internal.
inline void global_BRECORD_GetCbRec(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x556E0U)));
    target(p0, p1, p2);
}

// RVA 0x56A68; ?nls_number_to_bstr@@YAJKKPEAGPEAPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_nls_number_to_bstr(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56A68U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x58838; ?AllocInvokeArgs@CDispTypeInfo@@AEAAJIPEAPEAUtagINVOKEARGS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_AllocInvokeArgs(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58838U)));
    return target(self, p0, p1);
}

// RVA 0x589D0; ?GetDocumentation@CDispTypeInfo@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x589D0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x58A40; ?GetFuncDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58A40U)));
    return target(self, p0, p1);
}

// RVA 0x58BE0; ?GetIDsOfNames@CDispTypeInfo@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58BE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x58D50; ?GetInvokeArgs@CDispTypeInfo@@AEAAJPEAUtagMETHODDATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagINVOKEARGS@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetInvokeArgs(void* self, void* p0, std::uint16_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58D50U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x58F60; ?GetNames@CDispTypeInfo@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58F60U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x59050; ?GetRefTypeInfo@CDispTypeInfo@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59050U)));
    return target(self, p0, p1);
}

// RVA 0x590A0; ?GetRefTypeOfImplType@CDispTypeInfo@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x590A0U)));
    return target(self, p0, p1);
}

// RVA 0x590C0; ?GetTypeAttr@CDispTypeInfo@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x590C0U)));
    return target(self, p0);
}

// RVA 0x59190; ?Invoke@CDispTypeInfo@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59190U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x59404; ?PmdataOfDispid@CDispTypeInfo@@AEAAJJGPEAPEAUtagMETHODDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_PmdataOfDispid(void* self, std::int32_t p0, std::uint16_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59404U)));
    return target(self, p0, p1, p2);
}

// RVA 0x59440; ?QueryInterface@CDispTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59440U)));
    return target(self, p0, p1);
}

// RVA 0x594A0; ?Release@CDispTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispTypeInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x594A0U)));
    return target(self);
}

// RVA 0x594D0; ?ReleaseFuncDesc@CDispTypeInfo@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x594D0U)));
    target(self, p0);
}

// RVA 0x59500; ?ReleaseInvokeArgs@CDispTypeInfo@@AEAAXPEAUtagINVOKEARGS@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseInvokeArgs(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59500U)));
    target(self, p0);
}

// RVA 0x59590; ?ReleaseTypeAttr@CDispTypeInfo@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59590U)));
    target(self, p0);
}

// RVA 0x595A4; ?StrICmp@CDispTypeInfo@@QEAAHPEAGH0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_StrICmp(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x595A4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x59680; ?AddRef@CStdDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDisp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59680U)));
    return target(self);
}

// RVA 0x59698; ?Create@CStdDisp@@SAJPEAUIUnknown@@PEAXPEAUITypeInfo@@PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_Create(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59698U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x59780; ?GetIDsOfNames@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetIDsOfNames(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59780U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x597D0; ?GetTypeInfo@CStdDisp@@UEAAJIKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetTypeInfo(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x597D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x59810; ?GetTypeInfoCount@CStdDisp@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59810U)));
    return target(self, p0);
}

// RVA 0x59830; ?Invoke@CStdDisp@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_Invoke(void* self, std::int32_t p0, const void* p1, std::uint32_t p2, std::uint16_t p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, const void*, std::uint32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59830U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x598B0; ?QueryInterface@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x598B0U)));
    return target(self, p0, p1);
}

// RVA 0x598D0; ?QueryInterface@CStdDispUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDispUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x598D0U)));
    return target(self, p0, p1);
}

// RVA 0x59950; ?Release@CStdDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDisp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59950U)));
    return target(self);
}

// RVA 0x59970; ?Release@CStdDispUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDispUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59970U)));
    return target(self);
}

// RVA 0x59A9C; ?Create@COleAutomationPSFactory@@SAPEAUIPSFactoryBuffer@@XZ; PDB internal.
[[nodiscard]] inline void* COleAutomationPSFactory_Create() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59A9CU)));
    return target();
}

// RVA 0x59AE0; ?CreateProxy@COleAutomationPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_CreateProxy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59AE0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x59D80; ?CreateStub@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_CreateStub(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59D80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x59FD0; ?QueryInterface@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59FD0U)));
    return target(self, p0, p1);
}

// RVA 0x5A030; ?Release@COleAutomationPSFactory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t COleAutomationPSFactory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A030U)));
    return target(self);
}

// RVA 0x5B060; ?ActualSize@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ActualSize(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B060U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5B200; ?AddRef@CRecordInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CRecordInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B200U)));
    return target(self);
}

// RVA 0x5B77C; ?CanPack@?$LinearCookieSegManager@$0BN@@@AEAAHAEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__CanPack(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B77CU)));
    return target(self, p0, p1);
}

// RVA 0x5B7D4; ?CopyTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAVCRecordInfo@@1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CopyTypeDesc(void* p0, void* p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B7D4U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x5BA10; ?CreateInstance@CStubRecordInfoCF@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BA10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5BA5C; ?DispUDT@@YAHPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DispUDT(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BA5CU)));
    return target(p0);
}

// RVA 0x5BC30; ?FieldCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_FieldCopy(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BC30U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5BEE0; ?Free@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Free(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BEE0U)));
    return target(self, p0);
}

// RVA 0x5BF80; ?GetField@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetField(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BF80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5C020; ?GetFieldNames@CRecordInfo@@UEAAJPEAKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetFieldNames(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C020U)));
    return target(self, p0, p1);
}

// RVA 0x5C130; ?GetFieldNoCopy@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetFieldNoCopy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C130U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5C1E0; ?GetGuid@CRecordInfo@@UEAAJPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetGuid(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C1E0U)));
    return target(self, p0);
}

// RVA 0x5C220; ?GetHRefOfRecordInfo@CRecordInfo@@UEAAJPEAUIRecordInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetHRefOfRecordInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C220U)));
    return target(self, p0, p1);
}

// RVA 0x5C290; ?GetName@CRecordInfo@@UEAAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C290U)));
    return target(self, p0);
}

// RVA 0x5C2E0; ?GetRefRecordInfo@CRecordInfo@@UEAAJKPEAPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetRefRecordInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C2E0U)));
    return target(self, p0, p1);
}

// RVA 0x5C35C; ?GetRpcTypeMarshal@@YAJPEAUITypeInfo@@PEAPEAUITypeMarshal@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRpcTypeMarshal(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C35CU)));
    return target(p0, p1);
}

// RVA 0x5C3F0; ?GetSize@CRecordInfo@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetSize(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C3F0U)));
    return target(self, p0);
}

// RVA 0x5C410; ?GetTypeInfo@CRecordInfo@@UEAAJPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C410U)));
    return target(self, p0);
}

// RVA 0x5C450; ?GrowByChunk@?$LinearCookieSegManager@$0BN@@@AEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__GrowByChunk(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C450U)));
    return target(self);
}

// RVA 0x5C518; ?GrowByOne@?$LinearCookieSegManager@$0BN@@@AEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__GrowByOne(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C518U)));
    return target(self);
}

// RVA 0x5C590; ?IndexOfField@CRecordInfo@@UEAAJPEBGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IndexOfField(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C590U)));
    return target(self, p0, p1);
}

// RVA 0x5C87C; ?IsEnum@@YAHPEAUITypeInfo@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsEnum(void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C87CU)));
    return target(p0, p1);
}

// RVA 0x5C900; ?IsMatchingType@CRecordInfo@@UEAAHPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IsMatchingType(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C900U)));
    return target(self, p0);
}

// RVA 0x5C964; ?IsTrusted@CRecordInfo@@SAHPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IsTrusted(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C964U)));
    return target(p0);
}

// RVA 0x5C9E8; ?Lookup@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* HashTable_Lookup(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C9E8U)));
    return target(self, p0);
}

// RVA 0x5CAD0; ?MakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MakeVar(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CAD0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5D160; ?MakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAPEAUtagSAFEARRAY@@PEAXKPEAUtagVARIANT@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MakeVarNoCopy(void* self, void* p0, void* p1, void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D160U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5D5A0; ?Marshal@CRecordInfo@@UEAAJPEAXK0KPEAEPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Marshal(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D5A0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5D670; ?MarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D670U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5D790; ?PutField@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_PutField(void* self, std::uint32_t p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D790U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5D840; ?PutFieldNoCopy@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_PutFieldNoCopy(void* self, std::uint32_t p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D840U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5D8F0; ?QueryInterface@CRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D8F0U)));
    return target(self, p0, p1);
}

// RVA 0x5D9D0; ?QueryInterface@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D9D0U)));
    return target(self, p0, p1);
}

// RVA 0x5DA20; ?RecordCopy@CRecordInfo@@UEAAJPEAX0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordCopy(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DA20U)));
    return target(self, p0, p1);
}

// RVA 0x5DB50; ?RecordCreate@CRecordInfo@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CRecordInfo_RecordCreate(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DB50U)));
    return target(self);
}

// RVA 0x5DB90; ?RecordCreateCopy@CRecordInfo@@UEAAJPEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordCreateCopy(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DB90U)));
    return target(self, p0, p1);
}

// RVA 0x5DCD0; ?RecordDestroy@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordDestroy(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DCD0U)));
    return target(self, p0);
}

// RVA 0x5DD10; ?RecordInit@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordInit(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DD10U)));
    return target(self, p0);
}

// RVA 0x5DD40; ?Release@CRecordInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CRecordInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DD40U)));
    return target(self);
}

// RVA 0x5DF00; ?ReleaseTdesc@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ReleaseTdesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF00U)));
    return target(self, p0);
}

// RVA 0x5DFA0; ?Remove@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* HashTable_Remove(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DFA0U)));
    return target(self, p0);
}

// RVA 0x5E054; ?RemoveInd@@YAXPEAUtagVARIANT@@@Z; PDB internal.
inline void global_RemoveInd(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E054U)));
    target(p0);
}

// RVA 0x5E160; ?Size@CRecordInfo@@UEAAJPEAXK0PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Size(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E160U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5E220; ?TakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVar(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E220U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5E890; ?TakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarNoCopy(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E890U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5ECC0; ?TakeVarNoCopyRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarNoCopyRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ECC0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5ED20; ?TakeVarRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ED20U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5EF70; ?Unmarshal@CRecordInfo@@UEAAJPEAXKKPEAEPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Unmarshal(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EF70U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5F040; ?UnmarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F040U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5F224; ?VtTdescToVar@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VtTdescToVar(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F224U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x60584; ?_SafeArrayFreeData@@YAXPEAX@Z; PDB internal.
inline void global__SafeArrayFreeData(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60584U)));
    target(p0);
}

// RVA 0x605BC; ?_SafeArrayReleaseData@@YAXPEAX_NK@Z; PDB internal.
inline void global__SafeArrayReleaseData(void* p0, bool p1, std::uint32_t p2) {
    using Fn = void (*)(void*, bool, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x605BCU)));
    target(p0, p1, p2);
}

// RVA 0x60610; ?_SafeArrayReleaseDescriptor@@YAXPEAUtagSAFEARRAY@@_NK@Z; PDB internal.
inline void global__SafeArrayReleaseDescriptor(void* p0, bool p1, std::uint32_t p2) {
    using Fn = void (*)(void*, bool, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60610U)));
    target(p0, p1, p2);
}

// RVA 0x6099C; ?SysFreeStringImpl@@YAXPEAG@Z; PDB internal.
inline void global_SysFreeStringImpl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6099CU)));
    target(p0);
}

// RVA 0x61EA0; ?DuplicateString@@YAPEAGPEAG@Z; PDB internal.
[[nodiscard]] inline void* global_DuplicateString(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61EA0U)));
    return target(p0);
}

// RVA 0x62044; ?GetUserInfo@@YAXPEAPEAD@Z; PDB internal.
inline void global_GetUserInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62044U)));
    target(p0);
}

// RVA 0x62174; ?IntAdd@@YAJHHPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IntAdd(std::int32_t p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62174U)));
    return target(p0, p1, p2);
}

// RVA 0x621A8; ?IntOfString@@YAJKPEAGPEAH1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IntOfString(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x621A8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x62CFC; ?IsIntOverflow@@YAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsIntOverflow(std::int32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62CFCU)));
    return target(p0, p1);
}

// RVA 0x62D24; ?IsPrefix@@YAIPEBGI0PEBUtagDATEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_IsPrefix(const void* p0, std::uint32_t p1, const void* p2, const void* p3) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62D24U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x630BC; ?IsSameUser@@YAHPEAD0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsSameUser(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x630BCU)));
    return target(p0, p1);
}

// RVA 0x634A4; ?ParseEraInformation@@YAPEAGPEAGG@Z; PDB internal.
[[nodiscard]] inline void* global_ParseEraInformation(void* p0, std::uint16_t p1) {
    using Fn = void* (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x634A4U)));
    return target(p0, p1);
}

// RVA 0x634FC; ?ResizeExtraPool@@YAJPEAUtagDATEINFO@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ResizeExtraPool(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x634FCU)));
    return target(p0, p1);
}

// RVA 0x650C4; ?FormatVarToNum@@YAJPEAUtagVARIANT@@0K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FormatVarToNum(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x650C4U)));
    return target(p0, p1, p2);
}

// RVA 0x652B0; ?GetMediumDateFormat@@YAXAEAPEAEK@Z; PDB internal.
inline void global_GetMediumDateFormat(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x652B0U)));
    target(p0, p1);
}

// RVA 0x65390; ?GetNlsFormat@@YAXKAEAPEAEK@Z; PDB internal.
inline void global_GetNlsFormat(std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65390U)));
    target(p0, p1, p2);
}

// RVA 0x655F8; ?TokenizeNumericFormat@@YAJPEAEHHHHHHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TokenizeNumericFormat(void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, std::int32_t p5, std::int32_t p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x655F8U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x664B0; ?IsValidDate@@YAJN@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidDate(double p0) {
    using Fn = std::int32_t (*)(double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x664B0U)));
    return target(p0);
}

// RVA 0x66A78; ?CacheFuncDescs@CProxUniv@@QEAAJPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_CacheFuncDescs(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66A78U)));
    return target(self, p0);
}

// RVA 0x66BFC; ?CanWeRemoteIt@@YAJPEAUITypeInfo@@PEAPEAU1@PEAGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CanWeRemoteIt(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66BFCU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x66D90; ?Connect@CPriv@CProxUniv@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66D90U)));
    return target(self, p0);
}

// RVA 0x66DF0; ?Connect@CStubUniv@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66DF0U)));
    return target(self, p0);
}

// RVA 0x66E50; ?CountRefs@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66E50U)));
    return target(self);
}

// RVA 0x66E6C; ?Create@CProxUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66E6CU)));
    return target(p0, p1, p2);
}

// RVA 0x67050; ?Create@CStubUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67050U)));
    return target(p0, p1, p2);
}

// RVA 0x67130; ?Disconnect@CPriv@CProxUniv@@UEAAXXZ; PDB internal.
inline void CPriv_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67130U)));
    target(self);
}

// RVA 0x67170; ?Disconnect@CStubUniv@@UEAAXXZ; PDB internal.
inline void CStubUniv_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67170U)));
    target(self);
}

// RVA 0x671BC; ?DispatchMethod@CStubUniv@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_DispatchMethod(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x671BCU)));
    return target(self, p0);
}

// RVA 0x67624; ?GetVtableSize@CVtableSizeCache@@SAJAEBU_GUID@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CVtableSizeCache_GetVtableSize(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67624U)));
    return target(p0, p1);
}

// RVA 0x67800; ?Invoke@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67800U)));
    return target(self, p0, p1);
}

// RVA 0x67960; ?IsIIDSupported@CStubUniv@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubUniv_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67960U)));
    return target(self, p0);
}

// RVA 0x6798C; ?Lookup@CVtableSizeCache@@CAPEAUVtableSize@1@AEBU_GUID@@PEAH@Z; PDB internal.
[[nodiscard]] inline void* CVtableSizeCache_Lookup(const void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6798CU)));
    return target(p0, p1);
}

// RVA 0x67A18; ?PSInit@CProxUniv@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_PSInit(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67A18U)));
    return target(self);
}

// RVA 0x67B84; ?PSInit@CStubUniv@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_PSInit(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67B84U)));
    return target(self);
}

// RVA 0x67C90; ?QueryInterface@CPriv@CProxUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67C90U)));
    return target(self, p0, p1);
}

// RVA 0x67D50; ?QueryInterface@CStubUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67D50U)));
    return target(self, p0, p1);
}

// RVA 0x67DE0; ?Release@CPriv@CProxUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPriv_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67DE0U)));
    return target(self);
}

// RVA 0x67E10; ?Release@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67E10U)));
    return target(self);
}

// RVA 0x67E70; ?ReleaseMarshalBuffer@CPriv@CProxUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67E70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67E80; ?ReleaseMarshalBuffer@CProxUniv@@QEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67E80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67FD0; ?ReleaseMarshalBuffer@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67FD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x68230; ?TryInvokeCall@@YAJPEAVCProxUniv@@PEAUIStream@@J@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TryInvokeCall(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68230U)));
    return target(p0, p1, p2);
}

// RVA 0x68284; ?VarVtOfIface@@YAJPEAUITypeInfo@@PEAUtagTYPEATTR@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfIface(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68284U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x682C4; ?VarVtOfTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfTypeDesc(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x682C4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x6849C; ?VarVtOfUDT@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfUDT(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6849CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x68C98; ?BRECORD_ValidateBuffer@@YAXPEAKPEAEIH@Z; PDB internal.
inline void global_BRECORD_ValidateBuffer(void* p0, void* p1, std::uint32_t p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68C98U)));
    target(p0, p1, p2, p3);
}

// RVA 0x68E70; ?SafeArray_RetrieveRecordSize@@YAIPEAKAEAVSafeBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_SafeArray_RetrieveRecordSize(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68E70U)));
    return target(p0, p1, p2);
}

// RVA 0x69050; ?AddRef@CPDDispImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDDispImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69050U)));
    return target(self);
}

// RVA 0x69070; ?Connect@CPDProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69070U)));
    return target(self, p0);
}

// RVA 0x690C4; ?Create@CProxDisp@@SAPEAUIUnknown@@PEAU2@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CProxDisp_Create(void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x690C4U)));
    return target(p0, p1);
}

// RVA 0x69150; ?Disconnect@CPDProxImpl@@UEAAXXZ; PDB internal.
inline void CPDProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69150U)));
    target(self);
}

// RVA 0x69190; ?GetIDsOfNames@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetIDsOfNames(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69190U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x691D0; ?GetTypeInfo@CPDDispImpl@@UEAAJIKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetTypeInfo(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x691D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x69200; ?GetTypeInfoCount@CPDDispImpl@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69200U)));
    return target(self, p0);
}

// RVA 0x69220; ?Invoke@CPDDispImpl@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_Invoke(void* self, std::int32_t p0, const void* p1, std::uint32_t p2, std::uint16_t p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, const void*, std::uint32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69220U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x69D90; ?QueryInterface@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69D90U)));
    return target(self, p0, p1);
}

// RVA 0x69DB0; ?QueryInterface@CPDProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69DB0U)));
    return target(self, p0, p1);
}

// RVA 0x69DC0; ?QueryInterface@CPDUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69DC0U)));
    return target(self, p0, p1);
}

// RVA 0x69E90; ?Release@CPDDispImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDDispImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69E90U)));
    return target(self);
}

// RVA 0x69EB0; ?Release@CPDProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69EB0U)));
    return target(self);
}

// RVA 0x69EC0; ?Release@CPDUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69EC0U)));
    return target(self);
}

// RVA 0x69F00; ?SysKind@CPDDispImpl@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69F00U)));
    return target(self);
}

// RVA 0x6A020; ?AddRef@CPEVEnumVARIANTImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVEnumVARIANTImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A020U)));
    return target(self);
}

// RVA 0x6A020; ?AddRef@CPSupErrSupImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrSupImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A020U)));
    return target(self);
}

// RVA 0x6A020; ?AddRef@CPTITypeInfoImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTITypeInfoImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A020U)));
    return target(self);
}

// RVA 0x6A040; ?Clone@CPEVEnumVARIANTImpl@@UEAAJPEAPEAUIEnumVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A040U)));
    return target(self, p0);
}

// RVA 0x6A140; ?Connect@CPEVProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A140U)));
    return target(self, p0);
}

// RVA 0x6A140; ?Connect@CPSupErrProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A140U)));
    return target(self, p0);
}

// RVA 0x6A140; ?Connect@CPTIProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A140U)));
    return target(self, p0);
}

// RVA 0x6A188; ?Create@CProxEnumVARIANT@@SAPEAUIUnknown@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* CProxEnumVARIANT_Create(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A188U)));
    return target(p0);
}

// RVA 0x6A200; ?Next@CPEVEnumVARIANTImpl@@UEAAJKPEAUtagVARIANT@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Next(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A200U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6A410; ?QueryInterface@CPEVEnumVARIANTImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A410U)));
    return target(self, p0, p1);
}

// RVA 0x6A410; ?QueryInterface@CPSupErrSupImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrSupImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A410U)));
    return target(self, p0, p1);
}

// RVA 0x6A410; ?QueryInterface@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A410U)));
    return target(self, p0, p1);
}

// RVA 0x6A430; ?QueryInterface@CPEVProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A430U)));
    return target(self, p0, p1);
}

// RVA 0x6A440; ?QueryInterface@CPEVUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A440U)));
    return target(self, p0, p1);
}

// RVA 0x6A4F0; ?Release@CPEVProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A4F0U)));
    return target(self);
}

// RVA 0x6A500; ?Release@CPEVUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A500U)));
    return target(self);
}

// RVA 0x6A570; ?Reset@CPEVEnumVARIANTImpl@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Reset(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A570U)));
    return target(self);
}

// RVA 0x6A640; ?Skip@CPEVEnumVARIANTImpl@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Skip(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A640U)));
    return target(self, p0);
}

// RVA 0x6A734; ?Create@CProxTypeInfo@@SAPEAUIUnknown@@PEAU2@H@Z; PDB internal.
[[nodiscard]] inline void* CProxTypeInfo_Create(void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A734U)));
    return target(p0, p1);
}

// RVA 0x6A7C0; ?CreateInstance@CPTITypeInfoImpl@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A7C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6A908; ?DoReleaseDanglingParamDesc@@YAXPEAUtagPARAMDESC@@@Z; PDB internal.
inline void global_DoReleaseDanglingParamDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A908U)));
    target(p0);
}

// RVA 0x6A940; ?DoReleaseDanglingTypeDesc@@YAXPEAUtagTYPEDESC@@@Z; PDB internal.
inline void global_DoReleaseDanglingTypeDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A940U)));
    target(p0);
}

// RVA 0x6A9D0; ?DoReleaseFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_DoReleaseFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A9D0U)));
    target(p0);
}

// RVA 0x6AA64; ?DoReleaseTypeAttr@@YAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void global_DoReleaseTypeAttr(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AA64U)));
    target(p0);
}

// RVA 0x6AA9C; ?DoReleaseVarDesc@@YAXPEAUtagVARDESC@@@Z; PDB internal.
inline void global_DoReleaseVarDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AA9CU)));
    target(p0);
}

// RVA 0x6AC80; ?GetAllCustData@CPTITypeInfoImpl@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AC80U)));
    return target(self, p0);
}

// RVA 0x6ACD0; ?GetAllFuncCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllFuncCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6ACD0U)));
    return target(self, p0, p1);
}

// RVA 0x6AD20; ?GetAllImplTypeCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllImplTypeCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AD20U)));
    return target(self, p0, p1);
}

// RVA 0x6AD70; ?GetAllParamCustData@CPTITypeInfoImpl@@UEAAJIIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AD70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6ADD0; ?GetAllVarCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllVarCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6ADD0U)));
    return target(self, p0, p1);
}

// RVA 0x6AE20; ?GetContainingTypeLib@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AE20U)));
    return target(self, p0, p1);
}

// RVA 0x6AFA0; ?GetCustData@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AFA0U)));
    return target(self, p0, p1);
}

// RVA 0x6AFEC; ?GetCustDataProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@KPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetCustDataProxy(void* p0, void* p1, const void* p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AFECU)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x6B500; ?GetDocumentation2@CPTITypeInfoImpl@@UEAAJJKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B500U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x6B540; ?GetDocumentation@CPTITypeInfoImpl@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B540U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x6B580; ?GetDocumentationX@CPTITypeInfoImpl@@EEAAJJPEAPEAG0PEAK0KK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentationX(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B580U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x6B8E0; ?GetFuncCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B8E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6B940; ?GetFuncDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B940U)));
    return target(self, p0, p1);
}

// RVA 0x6BC90; ?GetImplTypeCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BC90U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6BCF0; ?GetImplTypeFlags@CPTITypeInfoImpl@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BCF0U)));
    return target(self, p0, p1);
}

// RVA 0x6BE60; ?GetMops@CPTITypeInfoImpl@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BE60U)));
    return target(self, p0, p1);
}

// RVA 0x6BE60; ?GetMops@CTypeInfo2@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BE60U)));
    return target(self, p0, p1);
}

// RVA 0x6BE60; ?GetMops@GEN_DTINFO@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BE60U)));
    return target(self, p0, p1);
}

// RVA 0x6BE80; ?GetNames@CPTITypeInfoImpl@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BE80U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6C110; ?GetParamCustData@CPTITypeInfoImpl@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C110U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6C180; ?GetRefTypeInfo@CPTITypeInfoImpl@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C180U)));
    return target(self, p0, p1);
}

// RVA 0x6C2C0; ?GetRefTypeOfImplType@CPTITypeInfoImpl@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C2C0U)));
    return target(self, p0, p1);
}

// RVA 0x6C430; ?GetTypeAttr@CPTITypeInfoImpl@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C430U)));
    return target(self, p0);
}

// RVA 0x6C5E0; ?GetTypeComp@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C5E0U)));
    return target(self, p0);
}

// RVA 0x6C6F0; ?GetTypeFlags@CPTITypeInfoImpl@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeFlags(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C6F0U)));
    return target(self, p0);
}

// RVA 0x6C840; ?GetTypeKind@CPTITypeInfoImpl@@UEAAJPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeKind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C840U)));
    return target(self, p0);
}

// RVA 0x6C990; ?GetVarCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C990U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6C9F0; ?GetVarDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C9F0U)));
    return target(self, p0, p1);
}

// RVA 0x6CBB0; ?GetVarIndexOfMemId@CPTITypeInfoImpl@@UEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarIndexOfMemId(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CBB0U)));
    return target(self, p0, p1);
}

// RVA 0x6CD24; ?GetVariantProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@K1PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetVariantProxy(void* p0, void* p1, const void* p2, void* p3, std::uint32_t p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CD24U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x6D170; ?QueryInterface@CPTIProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D170U)));
    return target(self, p0, p1);
}

// RVA 0x6D180; ?QueryInterface@CPTIUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D180U)));
    return target(self, p0, p1);
}

// RVA 0x6D260; ?Release@CPTIProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D260U)));
    return target(self);
}

// RVA 0x6D270; ?Release@CPEVEnumVARIANTImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVEnumVARIANTImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D270U)));
    return target(self);
}

// RVA 0x6D270; ?Release@CPSupErrSupImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrSupImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D270U)));
    return target(self);
}

// RVA 0x6D270; ?Release@CPTITypeInfoImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTITypeInfoImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D270U)));
    return target(self);
}

// RVA 0x6D290; ?Release@CPTIUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D290U)));
    return target(self);
}

// RVA 0x6D300; ?ReleaseTypeAttr@CPTITypeInfoImpl@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D300U)));
    target(self, p0);
}

// RVA 0x6D970; ?Connect@CPTLibProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D970U)));
    return target(self, p0);
}

// RVA 0x6D9C4; ?Create@CProxTypeLib@@SAPEAUIUnknown@@PEAU2@H@Z; PDB internal.
[[nodiscard]] inline void* CProxTypeLib_Create(void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D9C4U)));
    return target(p0, p1);
}

// RVA 0x6DA50; ?Disconnect@CPTCompProxImpl@@UEAAXXZ; PDB internal.
inline void CPTCompProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DA50U)));
    target(self);
}

// RVA 0x6DA50; ?Disconnect@CPTLibProxImpl@@UEAAXXZ; PDB internal.
inline void CPTLibProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DA50U)));
    target(self);
}

// RVA 0x6DA88; ?DoGetTypeInfoCount@CPTLibTypeLibImpl@@QEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_DoGetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DA88U)));
    return target(self, p0);
}

// RVA 0x6DBA0; ?FindName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DBA0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x6DED0; ?GetAllCustData@CPTLibTypeLibImpl@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DED0U)));
    return target(self, p0);
}

// RVA 0x6DF20; ?GetCustData@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DF20U)));
    return target(self, p0, p1);
}

// RVA 0x6DF70; ?GetDocumentation2@CPTLibTypeLibImpl@@UEAAJHKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DF70U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x6DFB0; ?GetDocumentation@CPTLibTypeLibImpl@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DFB0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x6DFF0; ?GetDocumentationX@CPTLibTypeLibImpl@@EEAAJHPEAPEAG0PEAK0KK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentationX(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DFF0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x6E3A0; ?GetLibAttr@CPTLibTypeLibImpl@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E3A0U)));
    return target(self, p0);
}

// RVA 0x6E4F0; ?GetLibStatistics@CPTLibTypeLibImpl@@UEAAJPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetLibStatistics(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E4F0U)));
    return target(self, p0, p1);
}

// RVA 0x6E690; ?GetTypeComp@CPTLibTypeLibImpl@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E690U)));
    return target(self, p0);
}

// RVA 0x6E7A0; ?GetTypeInfo@CPTLibTypeLibImpl@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E7A0U)));
    return target(self, p0, p1);
}

// RVA 0x6E8E0; ?GetTypeInfoCount@CPTLibTypeLibImpl@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E8E0U)));
    return target(self);
}

// RVA 0x6E910; ?GetTypeInfoOfGuid@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E910U)));
    return target(self, p0, p1);
}

// RVA 0x6EA50; ?GetTypeInfoType@CPTLibTypeLibImpl@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EA50U)));
    return target(self, p0, p1);
}

// RVA 0x6EBC0; ?IsName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EBC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6EDD0; ?QueryInterface@CPTLibProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EDD0U)));
    return target(self, p0, p1);
}

// RVA 0x6EDE0; ?QueryInterface@CPTCompTypeCompImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EDE0U)));
    return target(self, p0, p1);
}

// RVA 0x6EDE0; ?QueryInterface@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EDE0U)));
    return target(self, p0, p1);
}

// RVA 0x6EE00; ?QueryInterface@CPTLibUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EE00U)));
    return target(self, p0, p1);
}

// RVA 0x6EED0; ?ReadLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ReadLibAttr(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EED0U)));
    return target(p0, p1);
}

// RVA 0x6F050; ?Release@CPTLibProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F050U)));
    return target(self);
}

// RVA 0x6F060; ?Release@CPTCompTypeCompImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompTypeCompImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F060U)));
    return target(self);
}

// RVA 0x6F060; ?Release@CPTLibTypeLibImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F060U)));
    return target(self);
}

// RVA 0x6F080; ?Release@CPTLibUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F080U)));
    return target(self);
}

// RVA 0x6F0F0; ?ReleaseTLibAttr@CPTLibTypeLibImpl@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void CPTLibTypeLibImpl_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F0F0U)));
    target(self, p0);
}

// RVA 0x6F114; ?SysKind@CPTLibTypeLibImpl@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F114U)));
    return target(self);
}

// RVA 0x6F25C; ?WriteLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_WriteLibAttr(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F25CU)));
    return target(p0, p1);
}

// RVA 0x6F350; ?AddRef@CPTCompTypeCompImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompTypeCompImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F350U)));
    return target(self);
}

// RVA 0x6F350; ?AddRef@CPTLibTypeLibImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F350U)));
    return target(self);
}

// RVA 0x6F370; ?Bind@CPTCompTypeCompImpl@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F370U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x6F680; ?BindType@CPTCompTypeCompImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F680U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6F860; ?Connect@CPTCompProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F860U)));
    return target(self, p0);
}

// RVA 0x6F8B4; ?Create@CProxTypeComp@@SAPEAUIUnknown@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* CProxTypeComp_Create(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F8B4U)));
    return target(p0);
}

// RVA 0x6F930; ?QueryInterface@CPTCompProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F930U)));
    return target(self, p0, p1);
}

// RVA 0x6F940; ?QueryInterface@CPTCompUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F940U)));
    return target(self, p0, p1);
}

// RVA 0x6F9E0; ?Release@CPTCompProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F9E0U)));
    return target(self);
}

// RVA 0x6F9F0; ?Release@CPTCompUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F9F0U)));
    return target(self);
}

// RVA 0x6FA5C; ?SysKind@CPTCompTypeCompImpl@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FA5CU)));
    return target(self);
}

// RVA 0x6FBA4; ?Create@CProxSupportErrorInfo@@SAPEAUIUnknown@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* CProxSupportErrorInfo_Create(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FBA4U)));
    return target(p0);
}

// RVA 0x6FC10; ?Disconnect@CPEVProxImpl@@UEAAXXZ; PDB internal.
inline void CPEVProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FC10U)));
    target(self);
}

// RVA 0x6FC10; ?Disconnect@CPSupErrProxImpl@@UEAAXXZ; PDB internal.
inline void CPSupErrProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FC10U)));
    target(self);
}

// RVA 0x6FC10; ?Disconnect@CPTIProxImpl@@UEAAXXZ; PDB internal.
inline void CPTIProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FC10U)));
    target(self);
}

// RVA 0x6FC50; ?InterfaceSupportsErrorInfo@CPSupErrSupImpl@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrSupImpl_InterfaceSupportsErrorInfo(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FC50U)));
    return target(self, p0);
}

// RVA 0x6FD80; ?QueryInterface@CPSupErrProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FD80U)));
    return target(self, p0, p1);
}

// RVA 0x6FD90; ?QueryInterface@CPSupErrUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FD90U)));
    return target(self, p0, p1);
}

// RVA 0x6FE40; ?Release@CPSupErrProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FE40U)));
    return target(self);
}

// RVA 0x6FE50; ?Release@CPSupErrUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FE50U)));
    return target(self);
}

// RVA 0x6FEC0; ?Connect@CStubDisp@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FEC0U)));
    return target(self, p0);
}

// RVA 0x6FF20; ?CountRefs@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FF20U)));
    return target(self);
}

// RVA 0x6FF20; ?CountRefs@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FF20U)));
    return target(self);
}

// RVA 0x6FF20; ?CountRefs@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FF20U)));
    return target(self);
}

// RVA 0x6FF20; ?CountRefs@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FF20U)));
    return target(self);
}

// RVA 0x6FF20; ?CountRefs@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FF20U)));
    return target(self);
}

// RVA 0x6FF20; ?CountRefs@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FF20U)));
    return target(self);
}

// RVA 0x6FF3C; ?Create@CStubDisp@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FF3CU)));
    return target(p0, p1, p2);
}

// RVA 0x6FFD0; ?Disconnect@CStubDisp@@UEAAXXZ; PDB internal.
inline void CStubDisp_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FFD0U)));
    target(self);
}

// RVA 0x6FFD0; ?Disconnect@CStubEnumVARIANT@@UEAAXXZ; PDB internal.
inline void CStubEnumVARIANT_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FFD0U)));
    target(self);
}

// RVA 0x6FFD0; ?Disconnect@CStubSupportErrorInfo@@UEAAXXZ; PDB internal.
inline void CStubSupportErrorInfo_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FFD0U)));
    target(self);
}

// RVA 0x6FFD0; ?Disconnect@CStubTypeComp@@UEAAXXZ; PDB internal.
inline void CStubTypeComp_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FFD0U)));
    target(self);
}

// RVA 0x6FFD0; ?Disconnect@CStubTypeInfo@@UEAAXXZ; PDB internal.
inline void CStubTypeInfo_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FFD0U)));
    target(self);
}

// RVA 0x6FFD0; ?Disconnect@CStubTypeLib@@UEAAXXZ; PDB internal.
inline void CStubTypeLib_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FFD0U)));
    target(self);
}

// RVA 0x70070; ?Invoke@CStubDisp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70070U)));
    return target(self, p0, p1);
}

// RVA 0x70170; ?IsIIDSupported@CStubDisp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubDisp_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70170U)));
    return target(self, p0);
}

// RVA 0x701A0; ?Release@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x701A0U)));
    return target(self);
}

// RVA 0x701EC; ?StubGetIDsOfNames@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetIDsOfNames(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x701ECU)));
    return target(p0, p1);
}

// RVA 0x70688; ?StubGetTypeInfo@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetTypeInfo(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70688U)));
    return target(p0, p1);
}

// RVA 0x7079C; ?StubGetTypeInfoCount@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetTypeInfoCount(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7079CU)));
    return target(p0, p1);
}

// RVA 0x70814; ?StubInvoke@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubInvoke(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70814U)));
    return target(p0, p1);
}

// RVA 0x70D50; ?Connect@CStubEnumVARIANT@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70D50U)));
    return target(self, p0);
}

// RVA 0x70DA8; ?Create@CStubEnumVARIANT@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70DA8U)));
    return target(p0, p1);
}

// RVA 0x71160; ?Invoke@CStubEnumVARIANT@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71160U)));
    return target(self, p0, p1);
}

// RVA 0x71260; ?IsIIDSupported@CStubEnumVARIANT@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubEnumVARIANT_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71260U)));
    return target(self, p0);
}

// RVA 0x71290; ?Release@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71290U)));
    return target(self);
}

// RVA 0x712E0; ?Connect@CStubTypeInfo@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x712E0U)));
    return target(self, p0);
}

// RVA 0x71348; ?Create@CStubTypeInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Create(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71348U)));
    return target(p0, p1, p2);
}

// RVA 0x713D8; ?CreateInstance@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_CreateInstance(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x713D8U)));
    return target(self);
}

// RVA 0x714D4; ?GetContainingTypeLib@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetContainingTypeLib(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x714D4U)));
    return target(self);
}

// RVA 0x71590; ?GetCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71590U)));
    return target(self);
}

// RVA 0x716A0; ?GetCustDataStub@CStubTypeInfo@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetCustDataStub(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x716A0U)));
    return target(self, p0);
}

// RVA 0x7193C; ?GetDllEntry@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetDllEntry(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7193CU)));
    return target(self);
}

// RVA 0x71B10; ?GetDocumentation@CStubTypeInfo@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetDocumentation(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71B10U)));
    return target(self, p0);
}

// RVA 0x71DAC; ?GetFuncCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71DACU)));
    return target(self);
}

// RVA 0x71EFC; ?GetFuncDesc@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncDesc(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71EFCU)));
    return target(self);
}

// RVA 0x72030; ?GetFuncIndexOfMemId@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncIndexOfMemId(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72030U)));
    return target(self);
}

// RVA 0x7212C; ?GetImplTypeCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetImplTypeCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7212CU)));
    return target(self);
}

// RVA 0x7227C; ?GetImplTypeFlags@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetImplTypeFlags(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7227CU)));
    return target(self);
}

// RVA 0x72338; ?GetNames@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetNames(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72338U)));
    return target(self);
}

// RVA 0x72554; ?GetParamCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetParamCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72554U)));
    return target(self);
}

// RVA 0x726EC; ?GetRefTypeInfo@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetRefTypeInfo(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x726ECU)));
    return target(self);
}

// RVA 0x727C0; ?GetRefTypeOfImplType@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetRefTypeOfImplType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x727C0U)));
    return target(self);
}

// RVA 0x72874; ?GetTypeAttr@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeAttr(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72874U)));
    return target(self);
}

// RVA 0x7296C; ?GetTypeComp@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeComp(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7296CU)));
    return target(self);
}

// RVA 0x729FC; ?GetTypeFlags@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeFlags(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x729FCU)));
    return target(self);
}

// RVA 0x72A6C; ?GetTypeKind@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72A6CU)));
    return target(self);
}

// RVA 0x72AE4; ?GetVarCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72AE4U)));
    return target(self);
}

// RVA 0x72C34; ?GetVarDesc@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarDesc(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72C34U)));
    return target(self);
}

// RVA 0x72D6C; ?GetVarIndexOfMemId@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarIndexOfMemId(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72D6CU)));
    return target(self);
}

// RVA 0x72E30; ?Invoke@CStubTypeInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72E30U)));
    return target(self, p0, p1);
}

// RVA 0x73090; ?IsIIDSupported@CStubTypeInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeInfo_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73090U)));
    return target(self, p0);
}

// RVA 0x730F0; ?QueryInterface@CStubDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x730F0U)));
    return target(self, p0, p1);
}

// RVA 0x730F0; ?QueryInterface@CStubEnumVARIANT@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x730F0U)));
    return target(self, p0, p1);
}

// RVA 0x730F0; ?QueryInterface@CStubSupportErrorInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x730F0U)));
    return target(self, p0, p1);
}

// RVA 0x730F0; ?QueryInterface@CStubTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x730F0U)));
    return target(self, p0, p1);
}

// RVA 0x730F0; ?QueryInterface@CStubTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x730F0U)));
    return target(self, p0, p1);
}

// RVA 0x730F0; ?QueryInterface@CStubTypeLib@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x730F0U)));
    return target(self, p0, p1);
}

// RVA 0x73150; ?Release@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73150U)));
    return target(self);
}

// RVA 0x731A0; ?Connect@CStubTypeLib@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x731A0U)));
    return target(self, p0);
}

// RVA 0x73208; ?Create@CStubTypeLib@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Create(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73208U)));
    return target(p0, p1, p2);
}

// RVA 0x7329C; ?FindName@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_FindName(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7329CU)));
    return target(self);
}

// RVA 0x7352C; ?GetAllCustData@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetAllCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7352CU)));
    return target(self);
}

// RVA 0x73628; ?GetCustData@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73628U)));
    return target(self);
}

// RVA 0x7373C; ?GetDocumentation@CStubTypeLib@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetDocumentation(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7373CU)));
    return target(self, p0);
}

// RVA 0x73A28; ?GetLibAttr@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetLibAttr(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73A28U)));
    return target(self);
}

// RVA 0x73AB8; ?GetLibStatistics@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetLibStatistics(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73AB8U)));
    return target(self);
}

// RVA 0x73B60; ?GetTypeComp@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeComp(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73B60U)));
    return target(self);
}

// RVA 0x73BF4; ?GetTypeInfo@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfo(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BF4U)));
    return target(self);
}

// RVA 0x73CBC; ?GetTypeInfoCount@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfoCount(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73CBCU)));
    return target(self);
}

// RVA 0x73D0C; ?GetTypeInfoOfGuid@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfoOfGuid(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73D0CU)));
    return target(self);
}

// RVA 0x73E00; ?GetTypeInfoType@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfoType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73E00U)));
    return target(self);
}

// RVA 0x73EC0; ?Invoke@CStubTypeLib@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73EC0U)));
    return target(self, p0, p1);
}

// RVA 0x74050; ?IsIIDSupported@CStubTypeLib@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeLib_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74050U)));
    return target(self, p0);
}

// RVA 0x740A4; ?IsName@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_IsName(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x740A4U)));
    return target(self);
}

// RVA 0x741B0; ?Release@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x741B0U)));
    return target(self);
}

// RVA 0x741FC; ?SysKind@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x741FCU)));
    return target(self);
}

// RVA 0x741FC; ?SysKind@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x741FCU)));
    return target(self);
}

// RVA 0x74294; ?Bind@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Bind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74294U)));
    return target(self);
}

// RVA 0x744D0; ?BindType@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_BindType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x744D0U)));
    return target(self);
}

// RVA 0x745E0; ?Connect@CStubTypeComp@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x745E0U)));
    return target(self, p0);
}

// RVA 0x74638; ?Create@CStubTypeComp@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74638U)));
    return target(p0, p1);
}

// RVA 0x746C0; ?Invoke@CStubTypeComp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x746C0U)));
    return target(self, p0, p1);
}

// RVA 0x74790; ?IsIIDSupported@CStubTypeComp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeComp_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74790U)));
    return target(self, p0);
}

// RVA 0x747C0; ?Release@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x747C0U)));
    return target(self);
}

// RVA 0x74810; ?Connect@CStubSupportErrorInfo@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74810U)));
    return target(self, p0);
}

// RVA 0x74868; ?Create@CStubSupportErrorInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74868U)));
    return target(p0, p1);
}

// RVA 0x749E0; ?Invoke@CStubSupportErrorInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x749E0U)));
    return target(self, p0, p1);
}

// RVA 0x74A90; ?IsIIDSupported@CStubSupportErrorInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubSupportErrorInfo_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74A90U)));
    return target(self, p0);
}

// RVA 0x74AC0; ?Release@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74AC0U)));
    return target(self);
}

// RVA 0x750C0; ?CountRefs@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x750C0U)));
    return target(self);
}

// RVA 0x75120; ?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75120U)));
    return target(self, p0);
}

// RVA 0x75150; ?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z; PDB internal.
inline void CStubWrapper_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75150U)));
    target(self, p0);
}

// RVA 0x75180; ?Invoke@CDispStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75180U)));
    return target(self, p0, p1);
}

// RVA 0x752C0; ?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubWrapper_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x752C0U)));
    return target(self, p0);
}

// RVA 0x75300; ?QueryInterface@CDispWrapper@CDispStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75300U)));
    return target(self, p0, p1);
}

// RVA 0x75350; ?Release@CDispWrapper@CDispStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75350U)));
    return target(self);
}

// RVA 0x81898; ?DispUnmarshalInterfaceAndRelease@@YAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DispUnmarshalInterfaceAndRelease(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81898U)));
    return target(p0);
}

// RVA 0x83C90; ?Win16ScodeFromWin32Scode@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_Win16ScodeFromWin32Scode(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83C90U)));
    return target(p0);
}

// RVA 0x83D28; ?Win32ScodeFromWin16Scode@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_Win32ScodeFromWin16Scode(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83D28U)));
    return target(p0);
}

// RVA 0x83FE0; ?Call@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Call(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83FE0U)));
    return target(self);
}

// RVA 0x840A0; ?QueryInterface@CStreamOnBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x840A0U)));
    return target(self, p0, p1);
}

// RVA 0x84100; ?Read@CStreamOnBuffer@@UEAAJPEAXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Read(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84100U)));
    return target(self, p0, p1, p2);
}

// RVA 0x84180; ?Release@CStreamOnBuffer@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStreamOnBuffer_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84180U)));
    return target(self);
}

// RVA 0x841D0; ?ResetBuffer@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_ResetBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x841D0U)));
    return target(self);
}

// RVA 0x84250; ?ResizeBuffer@CStreamOnBuffer@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_ResizeBuffer(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84250U)));
    return target(self, p0);
}

// RVA 0x842E0; ?RewindBuffer@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_RewindBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x842E0U)));
    return target(self);
}

// RVA 0x84380; ?Write@CStreamOnBuffer@@UEAAJPEBXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Write(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84380U)));
    return target(self, p0, p1, p2);
}

// RVA 0x84438; ?GetPrimaryInterface@@YAJPEAUITypeInfo@@PEAPEAU1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetPrimaryInterface(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84438U)));
    return target(p0, p1);
}

// RVA 0x84E1C; ?AtlThrowImpl@ATL@@YAXJ@Z; PDB internal.
inline void ATL_AtlThrowImpl(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84E1CU)));
    target(self, p0);
}

// RVA 0x84E48; ?BeginInitialize@InitOnceHolder@@QEAA_NPEAT_RTL_RUN_ONCE@@@Z; PDB internal.
[[nodiscard]] inline bool InitOnceHolder_BeginInitialize(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84E48U)));
    return target(self, p0);
}

// RVA 0x84E90; ?BstrRefCountGet@@YAHPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_BstrRefCountGet(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84E90U)));
    return target(p0);
}

// RVA 0x84F08; ?Decrement@?$RefCountMap@PEAG@@QEAAHPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_unsigned_short____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84F08U)));
    return target(self, p0);
}

// RVA 0x84FA4; ?Decrement@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84FA4U)));
    return target(self, p0);
}

// RVA 0x85040; ?Decrement@?$RefCountMap@PEAX@@QEAAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85040U)));
    return target(self, p0);
}

// RVA 0x850DC; ?Get@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Get(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x850DCU)));
    return target(self, p0);
}

// RVA 0x85154; ?Get@?$RefCountMap@PEAX@@QEAAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Get(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85154U)));
    return target(self, p0);
}

// RVA 0x851CC; ?Increment@?$RefCountMap@PEAG@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_unsigned_short____Increment(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x851CCU)));
    return target(self, p0);
}

// RVA 0x852FC; ?Increment@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAJPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Increment(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x852FCU)));
    return target(self, p0);
}

// RVA 0x8542C; ?Increment@?$RefCountMap@PEAX@@QEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Increment(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8542CU)));
    return target(self, p0);
}

// RVA 0x8555C; ?Lock@CCritSecLock@ATL@@QEAAXXZ; PDB internal.
inline void CCritSecLock_Lock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8555CU)));
    target(self);
}

// RVA 0x855A8; ?SafeArrayDataRefCountGet@@YAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeArrayDataRefCountGet(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x855A8U)));
    return target(p0);
}

// RVA 0x85F18; ?RtlRunOnceBeginInitializeSucceeded@@YA_NPEAT_RTL_RUN_ONCE@@KPEAPEAX@Z; PDB internal.
[[nodiscard]] inline bool global_RtlRunOnceBeginInitializeSucceeded(void* p0, std::uint32_t p1, void* p2) {
    using Fn = bool (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85F18U)));
    return target(p0, p1, p2);
}

// RVA 0x85F3C; ?IsUserHiveOK@@YAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUserHiveOK_2(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85F3CU)));
    return target(p0);
}

// RVA 0x85FC4; ?ResumeImpersonate@@YAXPEAX@Z; PDB internal.
inline void global_ResumeImpersonate(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85FC4U)));
    target(p0);
}

// RVA 0x85FF4; ?SuspendImpersonate@@YAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SuspendImpersonate(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85FF4U)));
    return target(p0);
}

// RVA 0x86060; ?OpenLongFileA@@YAHPEBDPEAU_OFLONGSTRUCTA@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenLongFileA(const void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86060U)));
    return target(p0, p1, p2);
}

// RVA 0x861F8; ?OpenLongFileW@@YAHPEBGPEAU_OFLONGSTRUCTW@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenLongFileW(const void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x861F8U)));
    return target(p0, p1, p2);
}

// RVA 0x862C0; ?Advise@GEN_CONNECTIONPOINT@@UEAAJPEAUIUnknown@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_Advise(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x862C0U)));
    return target(self, p0, p1);
}

// RVA 0x863A0; ?Create@GDTINFO_CP@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* GDTINFO_CP_Create() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x863A0U)));
    return target();
}

// RVA 0x863F0; ?EnumConnectionPoints@GEN_CPCONTAINER@@UEAAJPEAPEAUIEnumConnectionPoints@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_EnumConnectionPoints(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x863F0U)));
    return target(self, p0);
}

// RVA 0x863F0; ?EnumConnections@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIEnumConnections@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_EnumConnections(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x863F0U)));
    return target(self, p0);
}

// RVA 0x86410; ?FindConnectionPoint@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAUIConnectionPoint@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_FindConnectionPoint(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86410U)));
    return target(self, p0, p1);
}

// RVA 0x86480; ?GetConnectionInterface@GEN_CONNECTIONPOINT@@UEAAJPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_GetConnectionInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86480U)));
    return target(self, p0);
}

// RVA 0x864A0; ?GetConnectionPointContainer@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIConnectionPointContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_GetConnectionPointContainer(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x864A0U)));
    return target(self, p0);
}

// RVA 0x864D4; ?Init@GEN_CONNECTIONPOINT@@QEAAJPEAVGEN_CPCONTAINER@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_Init(void* self, void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x864D4U)));
    return target(self, p0, p1);
}

// RVA 0x865C0; ?QueryInterface@GEN_CONNECTIONPOINT@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x865C0U)));
    return target(self, p0, p1);
}

// RVA 0x86650; ?QueryInterface@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86650U)));
    return target(self, p0, p1);
}

// RVA 0x866D0; ?Release@GEN_CONNECTIONPOINT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CONNECTIONPOINT_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x866D0U)));
    return target(self);
}

// RVA 0x867B0; ?Release@GEN_CPCONTAINER@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CPCONTAINER_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x867B0U)));
    return target(self);
}

// RVA 0x867D8; ?RemoveConnectionPoint@GEN_CPCONTAINER@@QEAAJPEAVGEN_CONNECTIONPOINT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_RemoveConnectionPoint(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x867D8U)));
    return target(self, p0);
}

// RVA 0x86890; ?Unadvise@GEN_CONNECTIONPOINT@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_Unadvise(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86890U)));
    return target(self, p0);
}

// RVA 0x872D0; ?InvokeProxyPreCheck@@YAJPEAKPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAIPEAPEAIPEAPEAU2@5@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InvokeProxyPreCheck(void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x872D0U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x8743C; ?InvokeStubPostCheck@@YAJJPEAUtagDISPPARAMS@@PEAUtagEXCEPINFO@@PEAGIPEAIPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InvokeStubPostCheck(std::int32_t p0, void* p1, void* p2, void* p3, std::uint32_t p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(std::int32_t, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8743CU)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x87528; ?InvokeStubPreCheck@@YAJPEAUtagDISPPARAMS@@PEAPEAGKPEAPEAUtagVARIANT@@PEAPEAUtagEXCEPINFO@@PEAPEAIIPEAIPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InvokeStubPreCheck(void* p0, void* p1, std::uint32_t p2, void* p3, void* p4, void* p5, std::uint32_t p6, void* p7, void* p8) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87528U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x8766C; ?SecureFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_SecureFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8766CU)));
    target(p0);
}

// RVA 0x885B0; ?ReleaseFuncDesc@CPTITypeInfoImpl@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x885B0U)));
    target(self, p0);
}

// RVA 0x885C0; ?ReleaseVarDesc@CPTITypeInfoImpl@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x885C0U)));
    target(self, p0);
}

} // namespace windissect_calls
