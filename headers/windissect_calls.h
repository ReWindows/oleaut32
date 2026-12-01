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
if (live_timestamp != 1390726096U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "add3f17c0534470ec9c5527dedb729e93c10482db8a59aeb862adaab9756b1b0"; }

// RVA 0x1B60; ?Div96By32@@YAKPEAKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_Div96By32(void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B60U)));
    return target(p0, p1);
}

// RVA 0x1D60; ?Increment@?$RefCountMap@PEAG@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_unsigned_short____Increment(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D60U)));
    return target(self, p0);
}

// RVA 0x1E58; ?Lock@CCritSecLock@ATL@@QEAAXXZ; PDB internal.
inline void CCritSecLock_Lock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E58U)));
    target(self);
}

// RVA 0x1E98; ?BeginInitialize@InitOnceHolder@@QEAA_NPEAT_RTL_RUN_ONCE@@@Z; PDB internal.
[[nodiscard]] inline bool InitOnceHolder_BeginInitialize(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E98U)));
    return target(self, p0);
}

// RVA 0x2208; ?SplitResID@@YAJPEAGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SplitResID(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2208U)));
    return target(p0, p1);
}

// RVA 0x2274; ?Get@?$RefCountMap@PEAG@@QEAAHPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_unsigned_short____Get(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2274U)));
    return target(self, p0);
}

// RVA 0x22EC; ?TiperrOfOFErr@@YAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TiperrOfOFErr(std::uint32_t p0) {
    using Fn = std::int32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22ECU)));
    return target(p0);
}

// RVA 0x26A0; ?DecFixInt@@YAKPEAUtagDEC@@0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_DecFixInt(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26A0U)));
    return target(p0, p1);
}

// RVA 0x4D40; ?Invoke@CStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D40U)));
    return target(self, p0, p1);
}

// RVA 0x5350; ?GetNumInfo@@YAJKKPEAPEAUtagNUMINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetNumInfo(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5350U)));
    return target(p0, p1, p2);
}

// RVA 0x556C; ?fnDblPower10@@YANH@Z; PDB internal.
[[nodiscard]] inline double global_fnDblPower10(std::int32_t p0) {
    using Fn = double (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x556CU)));
    return target(p0);
}

// RVA 0x5D1C; ?SafeArray_ValidateBuffer@@YAXPEAKPEAEPEBUtagSAFEARRAY@@H@Z; PDB internal.
inline void global_SafeArray_ValidateBuffer(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D1CU)));
    target(p0, p1, p2, p3);
}

// RVA 0x60D0; ??$Read@I@SafeBuffer@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SafeBuffer_Read_unsigned_int(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60D0U)));
    return target(self);
}

// RVA 0x6100; ?Mul@SafeBuffer@@QEAAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t SafeBuffer_Mul(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6100U)));
    return target(self, p0, p1);
}

// RVA 0x6174; ??$Read@G@SafeBuffer@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t SafeBuffer_Read_unsigned_short(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6174U)));
    return target(self);
}

// RVA 0x61A4; ?SafeArray_ValidateVt@@YAXAEAVSafeBuffer@@GG@Z; PDB internal.
inline void global_SafeArray_ValidateVt(void* p0, std::uint16_t p1, std::uint16_t p2) {
    using Fn = void (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61A4U)));
    target(p0, p1, p2);
}

// RVA 0x621C; ?ShieldActivated@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_ShieldActivated() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x621CU)));
    return target();
}

// RVA 0x6C98; ?DpMul@@YAXAEAUDBLPREC@@0@Z; PDB internal.
inline void global_DpMul(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C98U)));
    target(p0, p1);
}

// RVA 0x6F88; ?Init@CNumInfo@@AEAAJKKPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CNumInfo_Init(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F88U)));
    return target(self, p0, p1, p2);
}

// RVA 0x747C; ?GETOADIGIT@@YAHKG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GETOADIGIT(std::uint32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x747CU)));
    return target(p0, p1);
}

// RVA 0x7648; ?LookupVarDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_LookupVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7648U)));
    return target(self, p0, p1);
}

// RVA 0x7680; ?GetVarDesc@CTypeInfo2@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7680U)));
    return target(self, p0, p1);
}

// RVA 0x7864; ?Create@CNumInfo@@SAJKKPEAPEAV1@PEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CNumInfo_Create(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7864U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x7A00; ?ISOADIGIT@@YAHKG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ISOADIGIT(std::uint32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A00U)));
    return target(p0, p1);
}

// RVA 0x7BF0; ?GetTypeAttr@CTypeInfo2@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BF0U)));
    return target(self, p0);
}

// RVA 0x7DD0; ?MulPower10@@YAJPEANNH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_MulPower10(void* p0, double p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DD0U)));
    return target(p0, p1, p2);
}

// RVA 0x9BB0; ?Invoke@CTypeInfo2@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BB0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xAA00; ?GetInvokeArgs@CTypeInfo2@@QEAAJPEAUtagFuncDescr@@PEAVInfoDef@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetInvokeArgs(void* self, void* p0, void* p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t, void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xAA00U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0xB320; ?_SafeArrayReleaseData@@YAXPEAX_NK@Z; PDB internal.
inline void global__SafeArrayReleaseData(void* p0, bool p1, std::uint32_t p2) {
    using Fn = void (*)(void*, bool, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB320U)));
    target(p0, p1, p2);
}

// RVA 0xB630; ?_SafeArrayDestroyData@@YAJPEAUtagSAFEARRAY@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__SafeArrayDestroyData(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB630U)));
    return target(p0, p1);
}

// RVA 0xB8A0; ?_SafeArrayReleaseDescriptor@@YAXPEAUtagSAFEARRAY@@_NK@Z; PDB internal.
inline void global__SafeArrayReleaseDescriptor(void* p0, bool p1, std::uint32_t p2) {
    using Fn = void (*)(void*, bool, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB8A0U)));
    target(p0, p1, p2);
}

// RVA 0xB920; ?ReleaseResources@@YAXPEAUtagSAFEARRAY@@PEAXKGK@Z; PDB internal.
inline void global_ReleaseResources(void* p0, void* p1, std::uint32_t p2, std::uint16_t p3, std::uint32_t p4) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint16_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB920U)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0xDB40; ?AllocCachedMem@APP_DATA@@QEAAPEAXK@Z; PDB internal.
[[nodiscard]] inline void* APP_DATA_AllocCachedMem(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDB40U)));
    return target(self, p0);
}

// RVA 0xDD60; ?_SafeArrayFreeData@@YAXPEAX@Z; PDB internal.
inline void global__SafeArrayFreeData(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDD60U)));
    target(p0);
}

// RVA 0xDDB0; ?GetMalloc@@YAJPEAPEAUIMalloc@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetMalloc(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDDB0U)));
    return target(p0);
}

// RVA 0xDE10; ?GetAppData@@YAJPEAPEAUAPP_DATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAppData(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDE10U)));
    return target(p0);
}

// RVA 0xDE90; ?SysFreeStringImpl@@YAXPEAG@Z; PDB internal.
inline void global_SysFreeStringImpl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDE90U)));
    target(p0);
}

// RVA 0xDFC0; ?FreeCachedMem@APP_DATA@@QEAAXPEAXK@Z; PDB internal.
inline void APP_DATA_FreeCachedMem(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDFC0U)));
    target(self, p0, p1);
}

// RVA 0xE0E0; ?ULongAdd@@YAJKKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ULongAdd(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE0E0U)));
    return target(p0, p1, p2);
}

// RVA 0xE100; ?IsLegalVartype@@YAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsLegalVartype(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE100U)));
    return target(p0);
}

// RVA 0xE150; ?SafeArraySize3@@YAKGKPEAUtagSAFEARRAYBOUND@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_SafeArraySize3(std::uint16_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(std::uint16_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE150U)));
    return target(p0, p1, p2);
}

// RVA 0xE1B0; ?SafeArrayElementSizeFeatures@@YAJGPEAG0PEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeArrayElementSizeFeatures(std::uint16_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE1B0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xE2B0; ?_SafeArrayDestroy@@YAJPEAUtagSAFEARRAY@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__SafeArrayDestroy(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE2B0U)));
    return target(p0, p1);
}

// RVA 0xE9D0; ?Map32To64@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Map32To64(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE9D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xFA10; ?Read@ElemInfoTable@@QEAAJPEAVCTypeLib2@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_Read(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFA10U)));
    return target(self, p0, p1);
}

// RVA 0x10740; ?SetReadWriteFlags@HEAP@@QEAAXPEAVCTypeLib2@@@Z; PDB internal.
inline void HEAP_SetReadWriteFlags(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10740U)));
    target(self, p0);
}

// RVA 0x10780; ?ReadBytes@CTypeLib2@@QEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadBytes(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10780U)));
    return target(self, p0, p1);
}

// RVA 0x107F0; ?ReadHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_ReadHeap(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x107F0U)));
    return target(self, p0);
}

// RVA 0x10A10; ?CreateProxy@CPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_CreateProxy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10A10U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x10CC0; ?CreateStub@CPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_CreateStub(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10CC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x110F0; ?IsAutomationCLSID@@YAHAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsAutomationCLSID(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x110F0U)));
    return target(p0);
}

// RVA 0x11240; ?ReleaseFuncDesc@CTypeInfo2@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11240U)));
    target(self, p0);
}

// RVA 0x11290; ?GetFuncDescInternal@CTypeInfo2@@QEAAJIPEAPEAUtagFUNCDESC@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncDescInternal(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11290U)));
    return target(self, p0, p1, p2);
}

// RVA 0x11790; ?GetFuncDesc@CTypeInfo2@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11790U)));
    return target(self, p0, p1);
}

// RVA 0x1182C; ?ProxyStubCLSIDOfInterface@@YAJAEBU_GUID@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ProxyStubCLSIDOfInterface(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1182CU)));
    return target(p0, p1);
}

// RVA 0x11A80; ?Release@CProxyWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CProxyWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11A80U)));
    return target(self);
}

// RVA 0x11B20; ?Variant_ValidateBuffer@@YAXPEAKPEAEH@Z; PDB internal.
inline void global_Variant_ValidateBuffer(void* p0, void* p1, std::int32_t p2) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11B20U)));
    target(p0, p1, p2);
}

// RVA 0x12DCC; ?RequiredDcomProtocolVersion@@YAHPEAKKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RequiredDcomProtocolVersion(void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12DCCU)));
    return target(p0, p1, p2);
}

// RVA 0x13228; ?CreateFileLockBytesOnHFILE@@YAJHHKKPEAPEAXPEAPEAUILockBytes@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateFileLockBytesOnHFILE(std::int32_t p0, std::int32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13228U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x1336C; ?FindTypeLib@@YAJPEBGPEAULoadInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindTypeLib(const void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1336CU)));
    return target(p0, p1, p2);
}

// RVA 0x1346C; ?ErrOpen@@YAJPEBGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ErrOpen(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1346CU)));
    return target(p0, p1);
}

// RVA 0x134F4; ?VerifyIsExeOrTlb@@YAJPEAULoadInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VerifyIsExeOrTlb(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x134F4U)));
    return target(p0);
}

// RVA 0x13970; ?Destroy@CTypeInfo2@@QEAAXXZ; PDB internal.
inline void CTypeInfo2_Destroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13970U)));
    target(self);
}

// RVA 0x13FB8; ?GetOffsetOfResource@@YAJHPEADHPEAU_IMAGE_DOS_HEADER@@PEAJ2@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetOffsetOfResource(std::int32_t p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(std::int32_t, void*, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13FB8U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x14230; ?GetRsrcDirEntry@@YAJHKPEAGKPEAU_IMAGE_RESOURCE_DIRECTORY_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRsrcDirEntry(std::int32_t p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(std::int32_t, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14230U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x14540; ?Release@FileLockBytesMemory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytesMemory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14540U)));
    return target(self);
}

// RVA 0x145D0; ?Release@CTypeInfo2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeInfo2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x145D0U)));
    return target(self);
}

// RVA 0x146D4; ?TypeLibUnloaded@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@@Z; PDB internal.
inline void OLE_TYPEMGR_TypeLibUnloaded(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x146D4U)));
    target(self, p0);
}

// RVA 0x1477C; ?DeleteCTypeInfo2@CTypeLib2@@QEAAXPEAVCTypeInfo2@@@Z; PDB internal.
inline void CTypeLib2_DeleteCTypeInfo2(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1477CU)));
    target(self, p0);
}

// RVA 0x147B4; ?SzLibIdOfIID@@YAJAEBU_GUID@@PEAGJ11PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SzLibIdOfIID(const void* p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x147B4U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x14938; ?GetTypeInfoOfIIDFwd@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfIIDFwd(const void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14938U)));
    return target(p0, p1, p2);
}

// RVA 0x14EA8; ?MapIIDToFusionTypeInfo@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_MapIIDToFusionTypeInfo(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14EA8U)));
    return target(p0, p1);
}

// RVA 0x14F88; ?GetTypeInfoOfIID@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfIID(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14F88U)));
    return target(p0, p1);
}

// RVA 0x14FE0; ?Connect@CProxyWrapper@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxyWrapper_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14FE0U)));
    return target(self, p0);
}

// RVA 0x1522C; ?SuspendImpersonate@@YAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SuspendImpersonate(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1522CU)));
    return target(p0);
}

// RVA 0x15288; ?FIsLCID@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FIsLCID(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15288U)));
    return target(p0);
}

// RVA 0x154B0; ?Invoke@CUnivStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CUnivStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x154B0U)));
    return target(self, p0, p1);
}

// RVA 0x155CC; ?FExistsRegisteredTypelib@@YAHPEAUHKEY__@@PEBGPEAPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FExistsRegisteredTypelib(void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x155CCU)));
    return target(p0, p1, p2);
}

// RVA 0x1568C; ?GetBestLcidMatch@@YAJPEAUHKEY__@@KPEAKPEAPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetBestLcidMatch(void* p0, std::uint32_t p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1568CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x15758; ?GetTypeLibPathFromRegistry@@YAJPEBGGGKHKPEAG11@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeLibPathFromRegistry(const void* p0, std::uint16_t p1, std::uint16_t p2, std::uint32_t p3, std::int32_t p4, std::uint32_t p5, void* p6, void* p7, void* p8) {
    using Fn = std::int32_t (*)(const void*, std::uint16_t, std::uint16_t, std::uint32_t, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15758U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x1596C; ?OpenTypeLibKey@@YAJPEBGGGHPEAUTLIBKEY@@PEAG2@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenTypeLibKey(const void* p0, std::uint16_t p1, std::uint16_t p2, std::int32_t p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(const void*, std::uint16_t, std::uint16_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1596CU)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x15F74; ?ResumeImpersonate@@YAXPEAX@Z; PDB internal.
inline void global_ResumeImpersonate(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15F74U)));
    target(p0);
}

// RVA 0x16024; ?GetNamesInternal@CTypeInfo2@@QEAAJJPEAPEAGIPEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetNamesInternal(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16024U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x161D0; ?GetDocumentation@CTypeInfo2@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x161D0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x16428; ?IndexOfMemid@ElemInfoTable@@QEAAIJI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ElemInfoTable_IndexOfMemid(void* self, std::int32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16428U)));
    return target(self, p0, p1);
}

// RVA 0x1645C; ?BstrOfHname@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BstrOfHname(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1645CU)));
    return target(self, p0, p1);
}

// RVA 0x16498; ?BstrFromRgbData@@YAJPEAEKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_BstrFromRgbData(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16498U)));
    return target(p0, p1, p2);
}

// RVA 0x16534; ?GetBaseTypeInfo@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAPEAUITypeInfo@@PEAPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetBaseTypeInfo(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16534U)));
    return target(self, p0, p1, p2);
}

// RVA 0x16600; ?GetRefTypeInfo@CTypeInfo2@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16600U)));
    return target(self, p0, p1);
}

// RVA 0x16748; ?MakeDual@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_MakeDual(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16748U)));
    return target(self, p0);
}

// RVA 0x167D0; ?GetTypeInfoOfGuid@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x167D0U)));
    return target(self, p0, p1);
}

// RVA 0x168B8; ?LookupGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_LookupGuidEntry(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x168B8U)));
    return target(self, p0, p1);
}

// RVA 0x16950; ?GetTypeInfoOfInfoDef@CTypeLib2@@QEAAJKPEAPEAVCTypeInfo2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfInfoDef(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16950U)));
    return target(self, p0, p1);
}

// RVA 0x16A80; ?AllocCTypeInfo2@CTypeLib2@@QEAAJPEAPEAVCTypeInfo2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_AllocCTypeInfo2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16A80U)));
    return target(self, p0);
}

// RVA 0x16AD8; ?InternalAddRef@CTypeInfo2@@QEAAXXZ; PDB internal.
inline void CTypeInfo2_InternalAddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16AD8U)));
    target(self);
}

// RVA 0x16B08; ?GetTypeInfoOfInfoRef@CTypeLib2@@QEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfInfoRef(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16B08U)));
    return target(self, p0, p1);
}

// RVA 0x16EA0; ?AddRef@CTypeInfo2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeInfo2_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16EA0U)));
    return target(self);
}

// RVA 0x16EE4; ?LookupRefdTypeLib@OLE_TYPEMGR@@QEAAPEAUITypeLib@@PEAUREFLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline void* OLE_TYPEMGR_LookupRefdTypeLib(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16EE4U)));
    return target(self, p0);
}

// RVA 0x16FF0; ?GetNames@CTypeInfo2@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16FF0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x17060; ?QueryInterface@CTypeInfo2@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17060U)));
    return target(self, p0, p1);
}

// RVA 0x17148; ?GetIDsOfNamesHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@KPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNamesHnameBase(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17148U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x171F0; ?GetIDsOfNames@CTypeInfo2@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x171F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x17240; ?GetIDsOfNamesHname@CTypeInfo2@@QEAAJKPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNamesHname(void* self, std::uint32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17240U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x17708; ?IsDBCS@@YAHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsDBCS(std::uint32_t p0) {
    using Fn = std::int32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17708U)));
    return target(p0);
}

// RVA 0x177D0; ?Release@CTypeLib2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x177D0U)));
    return target(self);
}

// RVA 0x1786C; ?InterlockedDecRefCnt@@YAHPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InterlockedDecRefCnt(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1786CU)));
    return target(p0, p1);
}

// RVA 0x17C20; ?Decrement@?$RefCountMap@PEAG@@QEAAHPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_unsigned_short____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17C20U)));
    return target(self, p0);
}

// RVA 0x17D10; ?AllocChunk2@HEAP@@AEAAJPEAKKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_AllocChunk2(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17D10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x180C0; ?Decrement@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x180C0U)));
    return target(self, p0);
}

// RVA 0x18414; ?RegOpenOtherKeyEx@@YAJPEAUHKEY__@@PEBGKKPEAPEAU1@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RegOpenOtherKeyEx(void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18414U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x185AC; ?IsUIAccessToken@@YAJPEAXPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUIAccessToken(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x185ACU)));
    return target(p0, p1);
}

// RVA 0x186B0; ?Get@?$RefCountMap@PEAX@@QEAAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Get(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x186B0U)));
    return target(self, p0);
}

// RVA 0x186F0; ?Decrement@?$RefCountMap@PEAX@@QEAAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x186F0U)));
    return target(self, p0);
}

// RVA 0x187C0; ?Get@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Get(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x187C0U)));
    return target(self, p0);
}

// RVA 0x187F8; ?Unload@HEAP@@QEAAXXZ; PDB internal.
inline void HEAP_Unload(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x187F8U)));
    target(self);
}

// RVA 0x18860; ?QueryInterface@CPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18860U)));
    return target(self, p0, p1);
}

// RVA 0x188C4; ?InitDateInfo@@YAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InitDateInfo(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x188C4U)));
    return target(p0);
}

// RVA 0x18928; ?InitNumInfo@@YAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InitNumInfo(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18928U)));
    return target(p0);
}

// RVA 0x18988; ?InitProcessData@@YAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_InitProcessData() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18988U)));
    return target();
}

// RVA 0x18B60; ?OaGetEnv@@YAPEADPEBD@Z; PDB internal.
[[nodiscard]] inline void* global_OaGetEnv(const void* p0) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18B60U)));
    return target(p0);
}

// RVA 0x18BE4; ?ReleaseProcessData@@YAXXZ; PDB internal.
inline void global_ReleaseProcessData() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18BE4U)));
    target();
}

// RVA 0x18CA8; ?Release@CNumInfo@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CNumInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18CA8U)));
    return target(self);
}

// RVA 0x18D0C; ?ReleaseAppData@@YAXXZ; PDB internal.
inline void global_ReleaseAppData() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18D0CU)));
    target();
}

// RVA 0x18DAC; ?FlushMemCache@APP_DATA@@QEAAXXZ; PDB internal.
inline void APP_DATA_FlushMemCache(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18DACU)));
    target(self);
}

// RVA 0x18E44; ?Release@OLE_TYPEMGR@@QEAAXXZ; PDB internal.
inline void OLE_TYPEMGR_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18E44U)));
    target(self);
}

// RVA 0x18EA0; ?QueryInterface@CProxyWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxyWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18EA0U)));
    return target(self, p0, p1);
}

// RVA 0x18F48; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18F48U)));
    target(p0);
}

// RVA 0x19710; ?GetLibAttr@CTypeLib2@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19710U)));
    return target(self, p0);
}

// RVA 0x19CA0; ?Disconnect@CStubWrapper@@UEAAXXZ; PDB internal.
inline void CStubWrapper_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19CA0U)));
    target(self);
}

// RVA 0x19D00; ?Release@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19D00U)));
    return target(self);
}

// RVA 0x1A090; ?Disconnect@CProxyWrapper@@UEAAXXZ; PDB internal.
inline void CProxyWrapper_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A090U)));
    target(self);
}

// RVA 0x1A170; ?ReleaseTypeAttr@CTypeInfo2@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A170U)));
    target(self, p0);
}

// RVA 0x1A360; ?ReleaseTLibAttr@CTypeLib2@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void CTypeLib2_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A360U)));
    target(self, p0);
}

// RVA 0x1A3A0; ?QueryInterface@CStubRecordInfoCF@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A3A0U)));
    return target(self, p0, p1);
}

// RVA 0x1A460; ?GetRefTypeOfImplType@CTypeInfo2@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A460U)));
    return target(self, p0, p1);
}

// RVA 0x1A9AC; ?EmptyTheList@InfodefOffsetsPatched@@QEAAXXZ; PDB internal.
inline void InfodefOffsetsPatched_EmptyTheList(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A9ACU)));
    target(self);
}

// RVA 0x1AA2C; ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ; PDB internal.
[[nodiscard]] inline void* global_wil_details_GetNtDllModuleHandle() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AA2CU)));
    return target();
}

// RVA 0x1AA5C; ?InternalRelease@?$ComPtr@UICallLocalityInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_ICallLocalityInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AA5CU)));
    return target(self);
}

// RVA 0x1AA5C; ?InternalRelease@?$ComPtr@UIPackagedComProxyStubCatalogInternal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IPackagedComProxyStubCatalogInternal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AA5CU)));
    return target(self);
}

// RVA 0x1AA5C; ?InternalRelease@?$ComPtr@UITypeInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_ITypeInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AA5CU)));
    return target(self);
}

// RVA 0x1AA5C; ?InternalRelease@?$ComPtr@UITypeLibCatalogInternal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_ITypeLibCatalogInternal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AA5CU)));
    return target(self);
}

// RVA 0x1AB30; ?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AB30U)));
    return target(self, p0, p1);
}

// RVA 0x1B540; ?ReleaseVarDesc@CTypeInfo2@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B540U)));
    target(self, p0);
}

// RVA 0x1B730; ?AddRef@CDispWrapper@CDispStubWrapper@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CDispWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B730U)));
    return target(self);
}

// RVA 0x1B730; ?AddRef@CPSFactory@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CPSFactory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B730U)));
    return target(self);
}

// RVA 0x1B730; ?AddRef@CStubRecordInfo@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B730U)));
    return target(self);
}

// RVA 0x1B730; ?AddRef@CStubRecordInfoCF@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfoCF_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B730U)));
    return target(self);
}

// RVA 0x1B730; ?Release@CPSFactory@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CPSFactory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B730U)));
    return target(self);
}

// RVA 0x1B730; ?Release@CStubRecordInfo@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B730U)));
    return target(self);
}

// RVA 0x1B730; ?Release@CStubRecordInfoCF@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfoCF_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B730U)));
    return target(self);
}

// RVA 0x1B78C; ?ExtractValueProperty@@YAJPEAUIDispatch@@KPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ExtractValueProperty(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B78CU)));
    return target(p0, p1, p2);
}

// RVA 0x1BA20; ?AddRef@GenericTypeLibOLE@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self);
}

// RVA 0x1BA40; ?GetTypeInfoCount@GenericTypeLibOLE@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA40U)));
    return target(self);
}

// RVA 0x1BA50; ?SetGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA50U)));
    return target(self, p0);
}

// RVA 0x1BA70; ?SetHelpContext@GenericTypeLibOLE@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA70U)));
    return target(self, p0);
}

// RVA 0x1BA80; ?SetVersion@GenericTypeLibOLE@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA80U)));
    return target(self, p0, p1);
}

// RVA 0x1BAA0; ?DebugServerRelease@CStubDisp@@UEAAXPEAX@Z; PDB internal.
inline void CStubDisp_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA0U)));
    target(self, p0);
}

// RVA 0x1BAA0; ?DebugServerRelease@CStubEnumVARIANT@@UEAAXPEAX@Z; PDB internal.
inline void CStubEnumVARIANT_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA0U)));
    target(self, p0);
}

// RVA 0x1BAA0; ?DebugServerRelease@CStubSupportErrorInfo@@UEAAXPEAX@Z; PDB internal.
inline void CStubSupportErrorInfo_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA0U)));
    target(self, p0);
}

// RVA 0x1BAA0; ?DebugServerRelease@CStubTypeComp@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeComp_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA0U)));
    target(self, p0);
}

// RVA 0x1BAA0; ?DebugServerRelease@CStubTypeInfo@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeInfo_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA0U)));
    target(self, p0);
}

// RVA 0x1BAA0; ?DebugServerRelease@CStubTypeLib@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeLib_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA0U)));
    target(self, p0);
}

// RVA 0x1BAA0; ?DebugServerRelease@CStubUniv@@UEAAXPEAX@Z; PDB internal.
inline void CStubUniv_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA0U)));
    target(self, p0);
}

// RVA 0x1BAA0; ?PrepareForDestruction@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_PrepareForDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA0U)));
    target(self);
}

// RVA 0x1BAA0; ?PrepareForDestruction@STL_TYPEINFO@@UEAAXXZ; PDB internal.
inline void STL_TYPEINFO_PrepareForDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA0U)));
    target(self);
}

// RVA 0x1BAA0; ?ReleaseFuncDesc@STL_TYPEINFO@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA0U)));
    target(self, p0);
}

// RVA 0x1BAA0; ?ReleaseTypeAttr@STL_TYPEINFO@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA0U)));
    target(self, p0);
}

// RVA 0x1BAA0; ?ReleaseVarDesc@CDispTypeInfo@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA0U)));
    target(self, p0);
}

// RVA 0x1BAA0; ?ReleaseVarDesc@STL_TYPEINFO@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA0U)));
    target(self, p0);
}

// RVA 0x1BAD0; ?AddRef@CDispTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispTypeInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?AddRef@COleAutomationPSFactory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t COleAutomationPSFactory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?AddRef@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?AddRef@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?AddRef@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?AddRef@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?AddRef@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?AddRef@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?AddRef@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?AddRef@FileLockBytes@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytes_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?AddRef@FileLockBytesMemory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytesMemory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?AddRef@GEN_CONNECTIONPOINT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CONNECTIONPOINT_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?AddRef@GEN_CPCONTAINER@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CPCONTAINER_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?AddRef@GTLibStorage@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStorage_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?AddRef@GTLibStream@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStream_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAF0; ?Clone@GTLibStream@@UEAAJPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0);
}

// RVA 0x1BAF0; ?CopyTo@GTLibStorage@@UEAAJKPEBU_GUID@@PEAPEAGPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CopyTo(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1BAF0; ?CreateStorage@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CreateStorage(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x1BAF0; ?DestroyElement@GTLibStorage@@UEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_DestroyElement(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0);
}

// RVA 0x1BAF0; ?EnumElements@GTLibStorage@@UEAAJKPEAXKPEAPEAUIEnumSTATSTG@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_EnumElements(void* self, std::uint32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1BAF0; ?MoveElementTo@GTLibStorage@@UEAAJPEBGPEAUIStorage@@0K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_MoveElementTo(void* self, const void* p0, void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1BAF0; ?OpenStorage@GTLibStorage@@UEAAJPEBGPEAUIStorage@@KPEAPEAGKPEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenStorage(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BAF0; ?RenameElement@GTLibStorage@@UEAAJPEBG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_RenameElement(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAF0; ?Revert@GTLibStorage@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self);
}

// RVA 0x1BAF0; ?Revert@GTLibStream@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self);
}

// RVA 0x1BAF0; ?SetElementTimes@GTLibStorage@@UEAAJPEBGPEBU_FILETIME@@11@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetElementTimes(void* self, const void* p0, const void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1BAF0; ?SetStateBits@GTLibStorage@@UEAAJKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetStateBits(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAF0; ?Stat@FileLockBytes@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAF0; ?Stat@FileLockBytesMemory@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAF0; ?Stat@GTLibStream@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAF0U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?AddFuncDesc@STL_TYPEINFO@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?AddImplType@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?AddRefTypeInfo@STL_TYPEINFO@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?AddVarDesc@STL_TYPEINFO@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?AllDepReady@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AllDepReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self);
}

// RVA 0x1BB00; ?BeginDepIteration@GEN_DTINFO@@UEAAJPEAPEAUTINODE@@PEAPEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_BeginDepIteration(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?BindType@DEFN_TYPEBIND@@UEAAJKPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DEFN_TYPEBIND_BindType(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BB00; ?Commit@GTLibStream@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?CreateInstance@STL_TYPEINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BB00; ?DefineFuncAsDllEntry@STL_TYPEINFO@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BB00; ?DisconnectObject@CStubRecordInfo@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?Flush@FileLockBytes@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self);
}

// RVA 0x1BB00; ?Flush@FileLockBytesMemory@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self);
}

// RVA 0x1BB00; ?GetCbSizeVft@DEFN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DEFN_TYPEBIND_GetCbSizeVft(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self);
}

// RVA 0x1BB00; ?GetDocumentation@STL_TYPEINFO@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x1BB00; ?GetFuncDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?GetIDsOfNames@STL_TYPEINFO@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BB00; ?GetImplTypeFlags@STL_TYPEINFO@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?GetMops@STL_TYPEINFO@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?GetNames@STL_TYPEINFO@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1BB00; ?GetRefTypeInfo@STL_TYPEINFO@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?GetRefTypeOfImplType@STL_TYPEINFO@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?GetTypeAttr@STL_TYPEINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?GetTypeComp@STL_TYPEINFO@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?GetTypeFixups@GEN_DTINFO@@UEAAJPEAPEAVTYPEFIXUPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeFixups(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?GetVarDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?Invoke@STL_TYPEINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x1BB00; ?IsProtocol@GENPROJ_TYPEBIND@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_IsProtocol(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self);
}

// RVA 0x1BB00; ?LayOut@STL_TYPEINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self);
}

// RVA 0x1BB00; ?LockServer@CStubRecordInfoCF@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_LockServer(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?ReleaseMarshalData@CStubRecordInfo@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?SetAlignment@STL_TYPEINFO@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?SetDocString@STL_TYPEINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?SetFuncAndParamNames@STL_TYPEINFO@@UEAAJIPEAPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BB00; ?SetFuncDocString@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?SetFuncHelpContext@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?SetGuid@STL_TYPEINFO@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?SetHelpContext@STL_TYPEINFO@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?SetImplTypeFlags@STL_TYPEINFO@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?SetMops@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?SetSchema@STL_TYPEINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?SetTypeDescAlias@STL_TYPEINFO@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?SetTypeFlags@STL_TYPEINFO@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?SetTypeIdldesc@STL_TYPEINFO@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0);
}

// RVA 0x1BB00; ?SetVarDocString@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?SetVarHelpContext@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?SetVarName@STL_TYPEINFO@@UEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB00; ?SetVersion@STL_TYPEINFO@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self, p0, p1);
}

// RVA 0x1BB10; ?SetClass@GTLibStorage@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetClass(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB10U)));
    return target(self, p0);
}

// RVA 0x1BB30; ?Stat@GTLibStorage@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB30U)));
    return target(self, p0, p1);
}

// RVA 0x1BB70; ?AddRef@GENPROJ_TYPEBIND@@UEAAXXZ; PDB internal.
inline void GENPROJ_TYPEBIND_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB70U)));
    target(self);
}

// RVA 0x1BB80; ?GetAlignment@GENPROJ_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t GENPROJ_TYPEBIND_GetAlignment(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB80U)));
    return target(self);
}

// RVA 0x1BB80; ?GetCbSize@GENPROJ_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t GENPROJ_TYPEBIND_GetCbSize(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB80U)));
    return target(self);
}

// RVA 0x1BB90; ?GetTypeInfo@GENPROJ_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB90U)));
    return target(self, p0);
}

// RVA 0x1BBA0; ?Clone@CStreamOnBuffer@@UEAAJPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0);
}

// RVA 0x1BBA0; ?Commit@CStreamOnBuffer@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0);
}

// RVA 0x1BBA0; ?CreateInstance@CDispTypeInfo@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BBA0; ?DisconnectObject@CRecordInfo@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0);
}

// RVA 0x1BBA0; ?GetContainingTypeLib@CDispTypeInfo@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1);
}

// RVA 0x1BBA0; ?GetEmbeddedTypeInfo@GEN_DTINFO@@UEAAJPEAGPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetEmbeddedTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1);
}

// RVA 0x1BBA0; ?GetIDsOfNames@CPTITypeInfoImpl@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BBA0; ?GetImplTypeFlags@CDispTypeInfo@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1);
}

// RVA 0x1BBA0; ?GetMarshalSizeMax@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BBA0; ?GetMops@CDispTypeInfo@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1);
}

// RVA 0x1BBA0; ?GetTypeComp@CDispTypeInfo@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0);
}

// RVA 0x1BBA0; ?GetUnmarshalClass@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BBA0; ?Invoke@CPTITypeInfoImpl@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x1BBA0; ?MarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BBA0; ?ReadTextLine@DOCFILE_STREAM@@UEAAJPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_ReadTextLine(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1);
}

// RVA 0x1BBA0; ?ReleaseMarshalData@CRecordInfo@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0);
}

// RVA 0x1BBA0; ?Revert@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self);
}

// RVA 0x1BBA0; ?SetMops@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1);
}

// RVA 0x1BBA0; ?SetMops@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1);
}

// RVA 0x1BBA0; ?SetSchema@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0);
}

// RVA 0x1BBA0; ?SetSchema@GEN_DTINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0);
}

// RVA 0x1BBA0; ?SetTypeIdldesc@CTypeInfo2@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0);
}

// RVA 0x1BBA0; ?SetTypeIdldesc@GEN_DTINFO@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0);
}

// RVA 0x1BBA0; ?Stat@CStreamOnBuffer@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1);
}

// RVA 0x1BBA0; ?UnmarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BBB0; ?EndDepIteration@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_EndDepIteration(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBB0U)));
    target(self);
}

// RVA 0x1BBD0; ?GetCbSizeVft@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetCbSizeVft(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBD0U)));
    return target(self);
}

// RVA 0x1BBE0; ?InitializeIteration@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_InitializeIteration(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBE0U)));
    return target(self);
}

// RVA 0x1BC00; ?NotReady@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_NotReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC00U)));
    return target(self);
}

// RVA 0x1BC30; ?SetAlignment@GEN_DTINFO@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC30U)));
    return target(self, p0);
}

// RVA 0x1BC50; ?AddRef@CDefnTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDefnTypeComp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC50U)));
    return target(self);
}

// RVA 0x1BC50; ?AddRef@CPriv@CProxUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPriv_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC50U)));
    return target(self);
}

// RVA 0x1BC50; ?AddRef@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC50U)));
    return target(self);
}

// RVA 0x1BC70; ?GetAlignment@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetAlignment(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC70U)));
    return target(self);
}

// RVA 0x1BC80; ?GetCbSize@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetCbSize(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC80U)));
    return target(self);
}

// RVA 0x1BC90; ?GetOPvft@DYN_TYPEBIND@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_GetOPvft(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC90U)));
    return target(self);
}

// RVA 0x1BCC0; ?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DEFN_TYPEBIND_GetOPvft(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BCC0U)));
    return target(self);
}

// RVA 0x1BCF0; ?IsLaidOut@DYN_TYPEMEMBERS@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_IsLaidOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BCF0U)));
    return target(self);
}

// RVA 0x1BD10; ?AddRef@CTypeLib2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD10U)));
    return target(self);
}

// RVA 0x1BD30; ?GetTypeInfoCount@CTypeLib2@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD30U)));
    return target(self);
}

// RVA 0x1BD40; ?SetHelpContext@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD40U)));
    return target(self, p0);
}

// RVA 0x1BD50; ?SetHelpStringContext@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpStringContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD50U)));
    return target(self, p0);
}

// RVA 0x1BD60; ?GetVarDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD60U)));
    return target(self, p0, p1);
}

// RVA 0x1BD70; ?AddRef@CStdDispUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDispUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD70U)));
    return target(self);
}

// RVA 0x1BD90; ?GetMarshalSizeMax@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD90U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BDB0; ?GetUnmarshalClass@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDB0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BDD0; ?DebugServerQueryInterface@CStubUniv@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDD0U)));
    return target(self, p0);
}

// RVA 0x1BDE0; ?AddRef@CPDProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDE0U)));
    return target(self);
}

// RVA 0x1BE00; ?AddRef@CPDUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE00U)));
    return target(self);
}

// RVA 0x1BE20; ?AddRef@CPEVProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE20U)));
    return target(self);
}

// RVA 0x1BE20; ?AddRef@CPSupErrProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE20U)));
    return target(self);
}

// RVA 0x1BE20; ?AddRef@CPTIProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE20U)));
    return target(self);
}

// RVA 0x1BE40; ?AddRef@CPEVUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE40U)));
    return target(self);
}

// RVA 0x1BE40; ?AddRef@CPSupErrUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE40U)));
    return target(self);
}

// RVA 0x1BE40; ?AddRef@CPTIUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE40U)));
    return target(self);
}

// RVA 0x1BE60; ?AddRef@CPTCompProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE60U)));
    return target(self);
}

// RVA 0x1BE60; ?AddRef@CPTLibProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE60U)));
    return target(self);
}

// RVA 0x1BE80; ?AddRef@CPTCompUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE80U)));
    return target(self);
}

// RVA 0x1BE80; ?AddRef@CPTLibUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE80U)));
    return target(self);
}

// RVA 0x1BEA0; ?DebugServerQueryInterface@CStubDisp@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BEA0U)));
    return target(self, p0);
}

// RVA 0x1BEA0; ?DebugServerQueryInterface@CStubEnumVARIANT@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BEA0U)));
    return target(self, p0);
}

// RVA 0x1BEA0; ?DebugServerQueryInterface@CStubSupportErrorInfo@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BEA0U)));
    return target(self, p0);
}

// RVA 0x1BEA0; ?DebugServerQueryInterface@CStubTypeComp@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BEA0U)));
    return target(self, p0);
}

// RVA 0x1BEA0; ?DebugServerQueryInterface@CStubTypeInfo@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BEA0U)));
    return target(self, p0);
}

// RVA 0x1BEA0; ?DebugServerQueryInterface@CStubTypeLib@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BEA0U)));
    return target(self, p0);
}

// RVA 0x1BEB0; ?AddRef@CProxyWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CProxyWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BEB0U)));
    return target(self);
}

// RVA 0x1BEC0; ?AddRef@CStreamOnBuffer@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStreamOnBuffer_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BEC0U)));
    return target(self);
}

// RVA 0x1BEF8; ?ProcessElemMatch@ElemInfoTable@@QEAAJIIPEAPEAUtagFuncDescr@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_ProcessElemMatch(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BEF8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BF6C; ?Create@CDateInfo@@SAJKKPEAPEAV1@PEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDateInfo_Create(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BF6CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x1C164; ?Init@CDateInfo@@AEAAJKKPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDateInfo_Init(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C164U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1CEF0; ?SafeGetLocaleInfoPooled@@YAJPEAUtagDATEINFO@@KPEAPEAGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeGetLocaleInfoPooled(void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CEF0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x1CFA8; ?SafeGetLocaleInfo@@YAJKKPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeGetLocaleInfo(std::uint32_t p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CFA8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x1D8C0; ?GetDateWindow@@YAJKPEAUtagDATEINFO@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetDateWindow(std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D8C0U)));
    return target(p0, p1, p2);
}

// RVA 0x1D9CC; ?InitializeUserCalendars@@YAXXZ; PDB internal.
inline void global_InitializeUserCalendars() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D9CCU)));
    target();
}

// RVA 0x1DABC; ?VerifyPropFuncs@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUtagFuncDescr@@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_VerifyPropFuncs(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DABCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x1DD50; ?Release@CDateInfo@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDateInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DD50U)));
    return target(self);
}

// RVA 0x1E174; ?Layout@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUITypeInfo@@G@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_Layout(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E174U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1E3E4; ?IndexOfName@ElemInfoTable@@QEAAIKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ElemInfoTable_IndexOfName(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E3E4U)));
    return target(self, p0, p1);
}

// RVA 0x1E4F0; ?MarkAllForReLayout@CTypeLib2@@AEAAXXZ; PDB internal.
inline void CTypeLib2_MarkAllForReLayout(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E4F0U)));
    target(self);
}

// RVA 0x1E5B0; ?GetTypeInfo@CTypeLib2@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E5B0U)));
    return target(self, p0, p1);
}

// RVA 0x1E620; ?GetTypeInfoType@CTypeLib2@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E620U)));
    return target(self, p0, p1);
}

// RVA 0x1E670; ?InfoDefOfIndex@CTypeLib2@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_InfoDefOfIndex(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E670U)));
    return target(self, p0, p1);
}

// RVA 0x1EEF4; ??_V@YAXPEAX@Z; PDB internal.
inline void global_operator_delete_2(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EEF4U)));
    target(p0);
}

// RVA 0x20704; ?AlignAndZeroGap@@YAXAEAPEAEE@Z; PDB internal.
inline void global_AlignAndZeroGap(void* p0, std::uint8_t p1) {
    using Fn = void (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20704U)));
    target(p0, p1);
}

// RVA 0x20734; ?EvaluateCurrentState@@YAHPEBUreg_FeatureDescriptor@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EvaluateCurrentState(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20734U)));
    return target(p0);
}

// RVA 0x207DC; ?EvaluateFeature@@YAXPEBUreg_FeatureDescriptor@@@Z; PDB internal.
inline void global_EvaluateFeature(const void* p0) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207DCU)));
    target(p0);
}

// RVA 0x20854; ?QueryFeatureOverride@@YAHIHPEAW4reg_FeatureEnabledState@@PEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_QueryFeatureOverride(std::uint32_t p0, std::int32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20854U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x209E0; ?Safe_Length_Align@@YAXAEAKH@Z; PDB internal.
inline void global_Safe_Length_Align(void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x209E0U)));
    target(p0, p1);
}

// RVA 0x20B0C; ?ULongAdd_RpcRaiseIfFailed@@YAXKKPEAK@Z; PDB internal.
inline void global_ULongAdd_RpcRaiseIfFailed(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20B0CU)));
    target(p0, p1, p2);
}

// RVA 0x20B3C; ?ULongMult_RpcRaiseIfFailed@@YAXKKPEAK@Z; PDB internal.
inline void global_ULongMult_RpcRaiseIfFailed(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20B3CU)));
    target(p0, p1, p2);
}

// RVA 0x20CFC; ?DuplicateString@@YAPEAGPEAG@Z; PDB internal.
[[nodiscard]] inline void* global_DuplicateString(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20CFCU)));
    return target(p0);
}

// RVA 0x20D7C; ?IntAdd@@YAJHHPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IntAdd(std::int32_t p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20D7CU)));
    return target(p0, p1, p2);
}

// RVA 0x20DB0; ?ParseEraInformation@@YAPEAGPEAGG@Z; PDB internal.
[[nodiscard]] inline void* global_ParseEraInformation(void* p0, std::uint16_t p1) {
    using Fn = void* (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DB0U)));
    return target(p0, p1);
}

// RVA 0x21244; ?InvokeProxyPostCheck@@YAXPEAUtagDISPPARAMS@@PEAUtagVARIANT@@IPEAUtagEXCEPINFO@@@Z; PDB internal.
inline void global_InvokeProxyPostCheck(void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21244U)));
    target(p0, p1, p2, p3);
}

// RVA 0x2C05C; ?Add@GenericTypeLibOLE@@QEAAJPEAVGEN_DTINFO@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Add(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C05CU)));
    return target(self, p0, p1);
}

// RVA 0x2C15C; ?AddNameToCache@GenericTypeLibOLE@@QEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_AddNameToCache(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C15CU)));
    return target(self, p0, p1);
}

// RVA 0x2C1C0; ?AddTypeEntry@GenericTypeLibOLE@@IEAAJPEADPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_AddTypeEntry(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C1C0U)));
    return target(self, p0, p1);
}

// RVA 0x2C444; ?Create@GenericTypeLibOLE@@SAJPEAUIStorage@@PEAPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C444U)));
    return target(p0, p1);
}

// RVA 0x2C4DC; ?CreateHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_CreateHsz(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C4DCU)));
    return target(self, p0, p1);
}

// RVA 0x2C600; ?DeleteHsz@GenericTypeLibOLE@@IEAAXI@Z; PDB internal.
inline void GenericTypeLibOLE_DeleteHsz(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C600U)));
    target(self, p0);
}

// RVA 0x2C640; ?FindMembers@GenericTypeLibOLE@@QEAAJPEADKPEAPEAUITypeInfo@@PEAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_FindMembers(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C640U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2C9E0; ?FindName@GenericTypeLibOLE@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C9E0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2CB74; ?Free@BLK_DESC@@QEAAXXZ; PDB internal.
inline void BLK_DESC_Free(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CB74U)));
    target(self);
}

// RVA 0x2CBD0; ?GetBinddescOfSzName@GenericTypeLibOLE@@QEAAJPEADPEAUGENPROJ_BIND_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetBinddescOfSzName(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CBD0U)));
    return target(self, p0, p1);
}

// RVA 0x2CC8C; ?GetCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAUITypeInfo@@PEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetCompressedTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CC8CU)));
    return target(self, p0, p1);
}

// RVA 0x2CE90; ?GetDocumentation@GenericTypeLibOLE@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CE90U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2D1D8; ?GetDstrMgr@GenericTypeLibOLE@@QEAAJPEAPEAVDOCSTR_MGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetDstrMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D1D8U)));
    return target(self, p0);
}

// RVA 0x2D2A4; ?GetGdtiOfItyp@GenericTypeLibOLE@@QEAAJIPEAPEAVGEN_DTINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetGdtiOfItyp(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D2A4U)));
    return target(self, p0, p1);
}

// RVA 0x2D2E0; ?GetLibAttr@GenericTypeLibOLE@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D2E0U)));
    return target(self, p0);
}

// RVA 0x2D384; ?GetNamMgr@GenericTypeLibOLE@@QEAAJPEAPEAVNAMMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetNamMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D384U)));
    return target(self, p0);
}

// RVA 0x2D478; ?GetSampleHashVal@GenericTypeLibOLE@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_GetSampleHashVal(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D478U)));
    return target(self);
}

// RVA 0x2D4B8; ?GetStorage@GenericTypeLibOLE@@QEAAJKPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetStorage(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D4B8U)));
    return target(self, p0, p1);
}

// RVA 0x2D684; ?GetTypeBind@GenericTypeLibOLE@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeBind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D684U)));
    return target(self);
}

// RVA 0x2D780; ?GetTypeComp@GenericTypeLibOLE@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D780U)));
    return target(self, p0);
}

// RVA 0x2D810; ?GetTypeInfo@GenericTypeLibOLE@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D810U)));
    return target(self, p0, p1);
}

// RVA 0x2D960; ?GetTypeInfoOfGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D960U)));
    return target(self, p0, p1);
}

// RVA 0x2D9D0; ?GetTypeInfoType@GenericTypeLibOLE@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D9D0U)));
    return target(self, p0, p1);
}

// RVA 0x2DA10; ?Init@GenericTypeLibOLE@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DA10U)));
    return target(self);
}

// RVA 0x2DB28; ?InterlockedRestoreRefCnt@@YAHPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InterlockedRestoreRefCnt(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DB28U)));
    return target(p0, p1);
}

// RVA 0x2DB58; ?InvalidateNameCache@GenericTypeLibOLE@@QEAAXI@Z; PDB internal.
inline void GenericTypeLibOLE_InvalidateNameCache(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DB58U)));
    target(self, p0);
}

// RVA 0x2DB88; ?IsDualDispinterface@GEN_DTINFO@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IsDualDispinterface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DB88U)));
    return target(self);
}

// RVA 0x2DBB0; ?IsName@GenericTypeLibOLE@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DBB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2DCC4; ?IsNameInCache@GenericTypeLibOLE@@QEBAHIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsNameInCache(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DCC4U)));
    return target(self, p0, p1);
}

// RVA 0x2DD08; ?IsValidNameCache@GenericTypeLibOLE@@QEBAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsValidNameCache(const void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DD08U)));
    return target(self, p0);
}

// RVA 0x2DD38; ?LoadNameCache@GenericTypeLibOLE@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_LoadNameCache(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DD38U)));
    return target(self);
}

// RVA 0x2DE38; ?MakeLocalTypeId@GenericTypeLibOLE@@IEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_MakeLocalTypeId(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DE38U)));
    return target(self, p0);
}

// RVA 0x2E024; ?QHteRef@GenericTypeLibOLE@@IEAAPEAGG@Z; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QHteRef(void* self, std::uint16_t p0) {
    using Fn = void* (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E024U)));
    return target(self, p0);
}

// RVA 0x2E108; ?QszLibIdOrFile@GenericTypeLibOLE@@IEAAPEAGXZ; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QszLibIdOrFile(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E108U)));
    return target(self);
}

// RVA 0x2E130; ?QueryInterface@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E130U)));
    return target(self, p0, p1);
}

// RVA 0x2E208; ?Read@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E208U)));
    return target(self, p0);
}

// RVA 0x2E6AC; ?Read@GenericTypeLibOLE@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Read_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E6ACU)));
    return target(self);
}

// RVA 0x2E738; ?ReadNameCacheArray@GenericTypeLibOLE@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ReadNameCacheArray(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E738U)));
    return target(self);
}

// RVA 0x2E844; ?ReadString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ReadString(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E844U)));
    return target(self, p0, p1);
}

// RVA 0x2E998; ?RegDeleteEntireKey@@YAJPEAUHKEY__@@PEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RegDeleteEntireKey(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E998U)));
    return target(p0, p1);
}

// RVA 0x2EAD0; ?Release@GenericTypeLibOLE@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EAD0U)));
    return target(self);
}

// RVA 0x2EB80; ?ReleaseTLibAttr@GenericTypeLibOLE@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void GenericTypeLibOLE_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EB80U)));
    target(self, p0);
}

// RVA 0x2EB9C; ?ResetHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ResetHsz(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EB9CU)));
    return target(self, p0, p1);
}

// RVA 0x2EBF0; ?SaveAllChanges@GenericTypeLibOLE@@UEAAJPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveAllChanges(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EBF0U)));
    return target(self, p0);
}

// RVA 0x2EC00; ?SaveAllChanges@GenericTypeLibOLE@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveAllChanges_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EC00U)));
    return target(self);
}

// RVA 0x2EDE0; ?SaveOrCopyChanges@GenericTypeLibOLE@@QEAAJPEAUIStorage@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveOrCopyChanges(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EDE0U)));
    return target(self, p0, p1);
}

// RVA 0x2EF44; ?SetDirectory@GenericTypeLibOLE@@IEAAJPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetDirectory(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EF44U)));
    return target(self, p0, p1);
}

// RVA 0x2EFC0; ?SetDocString@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EFC0U)));
    return target(self, p0);
}

// RVA 0x2EFF0; ?SetHelpFileName@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetHelpFileName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EFF0U)));
    return target(self, p0);
}

// RVA 0x2F0E0; ?SetLcid@GenericTypeLibOLE@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLcid(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F0E0U)));
    return target(self, p0);
}

// RVA 0x2F170; ?SetLibFlags@GenericTypeLibOLE@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLibFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F170U)));
    return target(self, p0);
}

// RVA 0x2F198; ?SetLibId@GenericTypeLibOLE@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLibId(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F198U)));
    return target(self, p0);
}

// RVA 0x2F1C0; ?SetModified@GenericTypeLibOLE@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetModified(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F1C0U)));
    return target(self, p0);
}

// RVA 0x2F1E0; ?SetName@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F1E0U)));
    return target(self, p0);
}

// RVA 0x2F27C; ?SetTypeDocString@GenericTypeLibOLE@@QEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetTypeDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F27CU)));
    return target(self, p0, p1);
}

// RVA 0x2F2FC; ?TypeInfoFromCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAGPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_TypeInfoFromCompressedTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F2FCU)));
    return target(self, p0, p1);
}

// RVA 0x2F434; ?UnAddTypeEntry@GenericTypeLibOLE@@IEAAXI@Z; PDB internal.
inline void GenericTypeLibOLE_UnAddTypeEntry(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F434U)));
    target(self, p0);
}

// RVA 0x2F4BC; ?UpdateTypeId@GenericTypeLibOLE@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_UpdateTypeId(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F4BCU)));
    return target(self, p0);
}

// RVA 0x2F5B0; ?Write@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F5B0U)));
    return target(self, p0);
}

// RVA 0x2FBBC; ?WriteString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_WriteString(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FBBCU)));
    return target(self, p0, p1);
}

// RVA 0x2FD14; ?WriteTypeId@GenericTypeLibOLE@@QEAAJPEAVSTREAM@@PEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_WriteTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FD14U)));
    return target(self, p0, p1);
}

// RVA 0x30D50; ?ConvertPathToUNC@@YAJPEBGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertPathToUNC(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30D50U)));
    return target(p0, p1);
}

// RVA 0x31020; ?ErrOpenFile@@YAJPEBGPEAHPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ErrOpenFile(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31020U)));
    return target(p0, p1, p2);
}

// RVA 0x31138; ?FFileExists@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FFileExists(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31138U)));
    return target(p0);
}

// RVA 0x311C4; ?FastRegCreateKey@@YAJPEAUHKEY__@@PEBGPEAPEAU1@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegCreateKey(void* p0, const void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x311C4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x3123C; ?FastRegCreateSubKey@@YAJPEAUHKEY__@@PEAG1HK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegCreateSubKey(void* p0, void* p1, void* p2, std::int32_t p3, std::uint32_t p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3123CU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x312B0; ?FastRegSetValueEx@@YAJPEAUHKEY__@@PEBGK1K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegSetValueEx(void* p0, const void* p1, std::uint32_t p2, const void* p3, std::uint32_t p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x312B0U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x3137C; ?FindTypeLibUnqual@@YAJPEBGPEAULoadInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindTypeLibUnqual(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3137CU)));
    return target(p0, p1);
}

// RVA 0x31740; ?GetRsrcIdList@@YAJHKPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRsrcIdList(std::int32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::int32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31740U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x31850; ?GetTypeLibResIdList@@YAJPEBGPEAK1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeLibResIdList(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31850U)));
    return target(p0, p1, p2);
}

// RVA 0x31A18; ?HrCurPos@@YAJHPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HrCurPos(std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31A18U)));
    return target(p0, p1);
}

// RVA 0x31E4C; ?UninitLoadInfo@@YAXPEAULoadInfo@@@Z; PDB internal.
inline void global_UninitLoadInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31E4CU)));
    target(p0);
}

// RVA 0x32F28; ?ClearTypeDesc@@YAXPEAUtagTYPEDESC@@@Z; PDB internal.
inline void global_ClearTypeDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32F28U)));
    target(p0);
}

// RVA 0x32F68; ?CompareHimptypes@@YAJQEAVTYPE_DATA@@I0IPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CompareHimptypes(const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32F68U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x33004; ?FreeFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_FreeFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33004U)));
    target(p0);
}

// RVA 0x33070; ?FreeVarDesc@@YAXPEAUtagVARDESC@@@Z; PDB internal.
inline void global_FreeVarDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33070U)));
    target(p0);
}

// RVA 0x330F0; ?GetLibIdOfRegLib@@YAJPEBGGGK00PEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetLibIdOfRegLib(const void* p0, std::uint16_t p1, std::uint16_t p2, std::uint32_t p3, const void* p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(const void*, std::uint16_t, std::uint16_t, std::uint32_t, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x330F0U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x33300; ?GetRegLibOfLibId@@YAJPEAGPEAPEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRegLibOfLibId(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33300U)));
    return target(p0, p1);
}

// RVA 0x333C4; ?GetTimeStamp@@YAXPEAG@Z; PDB internal.
inline void global_GetTimeStamp(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x333C4U)));
    target(p0);
}

// RVA 0x3340C; ?GetTypeInfoOfTypeId@@YAJPEAGPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfTypeId(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3340CU)));
    return target(p0, p1);
}

// RVA 0x33524; ?IsUnqualifiable@@YAHPEAVGEN_DTINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUnqualifiable(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33524U)));
    return target(p0);
}

// RVA 0x33554; ?QuickSortIndex@@YAXPEAKPEAII@Z; PDB internal.
inline void global_QuickSortIndex(void* p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33554U)));
    target(p0, p1, p2);
}

// RVA 0x33678; ?SplitGuidLibId@@YAJPEAGPEAPEAG100PEAK11@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SplitGuidLibId(void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33678U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x3378C; ?SwapElementIndex@@YAXPEAKPEAIII@Z; PDB internal.
inline void global_SwapElementIndex(void* p0, void* p1, std::uint32_t p2, std::uint32_t p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3378CU)));
    target(p0, p1, p2, p3);
}

// RVA 0x33F00; ?Commit@GTLibStorage@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33F00U)));
    return target(self, p0);
}

// RVA 0x340D8; ?Create@GTLibStorage@@SAJPEAUILockBytes@@IPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Create(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x340D8U)));
    return target(p0, p1, p2);
}

// RVA 0x34208; ?Create@GTLibStream@@SAJPEAUILockBytes@@KPEAVGTLibStorage@@PEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Create(void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34208U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x342E0; ?CreateStream@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CreateStream(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x342E0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x343F4; ?LookupStream@GTLibStorage@@IEAAPEAUStreamInfo@@PEBD@Z; PDB internal.
[[nodiscard]] inline void* GTLibStorage_LookupStream(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x343F4U)));
    return target(self, p0);
}

// RVA 0x3447C; ?Open@GTLibStream@@SAJPEAUILockBytes@@KKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Open(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3447CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x34520; ?OpenForReadOnly@GTLibStorage@@SAJPEAUILockBytes@@PEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenForReadOnly(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34520U)));
    return target(p0, p1);
}

// RVA 0x347E0; ?OpenStream@GTLibStorage@@UEAAJPEBGPEAXKKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenStream(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x347E0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x348B0; ?QueryInterface@GTLibStorage@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x348B0U)));
    return target(self, p0, p1);
}

// RVA 0x34910; ?QueryInterface@GTLibStream@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34910U)));
    return target(self, p0, p1);
}

// RVA 0x34950; ?Read@GTLibStream@@UEAAJPEAXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Read(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34950U)));
    return target(self, p0, p1, p2);
}

// RVA 0x349B0; ?Release@GTLibStorage@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStorage_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x349B0U)));
    return target(self);
}

// RVA 0x34A10; ?Release@GTLibStream@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStream_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34A10U)));
    return target(self);
}

// RVA 0x34AAC; ?SortStreamInfo@GTLibStorage@@IEAAXPEAUStreamInfo@@I@Z; PDB internal.
inline void GTLibStorage_SortStreamInfo(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34AACU)));
    target(self, p0, p1);
}

// RVA 0x34C00; ?SwapStreamInfos@GTLibStorage@@IEAAXPEAUStreamInfo@@0@Z; PDB internal.
inline void GTLibStorage_SwapStreamInfos(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34C00U)));
    target(self, p0, p1);
}

// RVA 0x34C90; ?Write@GTLibStream@@UEAAJPEBXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Write(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34C90U)));
    return target(self, p0, p1, p2);
}

// RVA 0x34D20; ?Create@SHEAP_MGR@@SAJPEAPEAV1@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t SHEAP_MGR_Create(void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34D20U)));
    return target(p0, p1);
}

// RVA 0x34D5C; ?Init@BLK_DESC@@QEAAJPEAVSHEAP_MGR@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Init(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34D5CU)));
    return target(self, p0, p1);
}

// RVA 0x34DE0; ?Read@BLK_DESC@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34DE0U)));
    return target(self, p0);
}

// RVA 0x34E4C; ?Realloc@BLK_DESC@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Realloc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34E4CU)));
    return target(self, p0);
}

// RVA 0x34EB8; ?Write@BLK_DESC@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34EB8U)));
    return target(self, p0);
}

// RVA 0x35040; ?OpenFileLockBytes@@YAJHPEAGPEAPEAUILockBytes@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenFileLockBytes(std::int32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35040U)));
    return target(p0, p1, p2);
}

// RVA 0x35160; ?QueryInterface@FileLockBytes@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35160U)));
    return target(self, p0, p1);
}

// RVA 0x35160; ?QueryInterface@FileLockBytesMemory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35160U)));
    return target(self, p0, p1);
}

// RVA 0x35240; ?Release@FileLockBytes@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytes_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35240U)));
    return target(self);
}

// RVA 0x353F8; ?AddEntry@NAMMGR@@AEAAXI@Z; PDB internal.
inline void NAMMGR_AddEntry(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x353F8U)));
    target(self, p0);
}

// RVA 0x3549C; ?BstrOfHlnam@NAMMGR@@QEBAJIPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_BstrOfHlnam(const void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3549CU)));
    return target(self, p0, p1);
}

// RVA 0x354E8; ?BstrWOfHlnam@NAMMGR@@QEBAJIPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_BstrWOfHlnam(const void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x354E8U)));
    return target(self, p0, p1);
}

// RVA 0x3559C; ?FindTextNam@NAMMGR@@AEAAIPEBDIHPEAHH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_FindTextNam(void* self, const void* p0, std::uint32_t p1, std::int32_t p2, void* p3, std::int32_t p4) {
    using Fn = std::uint32_t (*)(void*, const void*, std::uint32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3559CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x35714; ?GenerateSortKey@NAMMGR@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_GenerateSortKey(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35714U)));
    return target(self);
}

// RVA 0x35794; ?GetHgnamOfStrLhash@NAMMGR@@QEAAJPEADKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_GetHgnamOfStrLhash(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35794U)));
    return target(self, p0, p1, p2);
}

// RVA 0x35844; ?HashOfHlnam@NAMMGR@@QEAAKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_HashOfHlnam(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35844U)));
    return target(self, p0);
}

// RVA 0x35878; ?HgnamOfHlnam@NAMMGR@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HgnamOfHlnam(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35878U)));
    return target(self, p0, p1);
}

// RVA 0x358AC; ?HgnamOfStr@NAMMGR@@QEAAJPEADPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HgnamOfStr(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x358ACU)));
    return target(self, p0, p1);
}

// RVA 0x35900; ?HlnamOfStr@NAMMGR@@QEAAJPEBDPEAIHPEAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HlnamOfStr(void* self, const void* p0, void* p1, std::int32_t p2, void* p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::int32_t, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35900U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x35A44; ?HlnamOfStrIfExist@NAMMGR@@QEAAIPEBD@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_HlnamOfStrIfExist(void* self, const void* p0) {
    using Fn = std::uint32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35A44U)));
    return target(self, p0);
}

// RVA 0x35A9C; ?HlnamOfStrW@NAMMGR@@QEAAJPEBGPEAIHPEAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HlnamOfStrW(void* self, const void* p0, void* p1, std::int32_t p2, void* p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::int32_t, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35A9CU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x35AFC; ?Init@NAMMGR@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35AFCU)));
    return target(self, p0, p1);
}

// RVA 0x35BA0; ?IsName@NAMMGR@@QEAAJPEADKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35BA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x35C48; ?Read@NAMMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35C48U)));
    return target(self, p0);
}

// RVA 0x35CA4; ?StrOfHlnam@NAMMGR@@QEBAJIPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_StrOfHlnam(const void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35CA4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x35CF4; ?StriEq@NAMMGR@@QEAAHPEBD0@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_StriEq(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35CF4U)));
    return target(self, p0, p1);
}

// RVA 0x35DD4; ?Write@NAMMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35DD4U)));
    return target(self, p0);
}

// RVA 0x35E34; ?AddChunkToFreeList@BLK_MGR@@AEAAXII@Z; PDB internal.
inline void BLK_MGR_AddChunkToFreeList(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35E34U)));
    target(self, p0, p1);
}

// RVA 0x35F54; ?AllocChunk2@BLK_MGR@@AEAAJPEAIII@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_AllocChunk2(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35F54U)));
    return target(self, p0, p1, p2);
}

// RVA 0x36020; ?CbSizeChunkTrue@BLK_MGR@@AEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t BLK_MGR_CbSizeChunkTrue(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36020U)));
    return target(self, p0);
}

// RVA 0x3604C; ?CreateStandalone@BLK_MGR@@SAJPEAPEAV1@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_CreateStandalone(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3604CU)));
    return target(p0, p1);
}

// RVA 0x360F0; ?Free@BLK_MGR@@QEAAXXZ; PDB internal.
inline void BLK_MGR_Free(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x360F0U)));
    target(self);
}

// RVA 0x36120; ?FreeChunk@BLK_MGR@@QEAAXII@Z; PDB internal.
inline void BLK_MGR_FreeChunk(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36120U)));
    target(self, p0, p1);
}

// RVA 0x36144; ?HfreechunkOfCbSize@BLK_MGR@@AEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t BLK_MGR_HfreechunkOfCbSize(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36144U)));
    return target(self, p0);
}

// RVA 0x361E8; ?Init@BLK_MGR@@QEAAJPEAVSHEAP_MGR@@HH@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Init(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x361E8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x36258; ?Read@BLK_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36258U)));
    return target(self, p0);
}

// RVA 0x362D8; ?Trim@BLK_MGR@@AEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Trim(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x362D8U)));
    return target(self, p0);
}

// RVA 0x363B4; ?Write@BLK_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x363B4U)));
    return target(self, p0);
}

// RVA 0x3651C; ?AddNameToTable@GENPROJ_TYPEBIND@@QEAAJPEADIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_AddNameToTable(void* self, void* p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3651CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x3711C; ?Init@GENPROJ_TYPEBIND@@QEAAJPEAVSHEAP_MGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_Init(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3711CU)));
    return target(self, p0);
}

// RVA 0x37170; ?QueryProtocol@GENPROJ_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* GENPROJ_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37170U)));
    return target(self, p0);
}

// RVA 0x371BC; ?Read@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x371BCU)));
    return target(self, p0);
}

// RVA 0x37220; ?Release@GENPROJ_TYPEBIND@@UEAAXXZ; PDB internal.
inline void GENPROJ_TYPEBIND_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37220U)));
    target(self);
}

// RVA 0x37234; ?RemoveNameFromTable@GENPROJ_TYPEBIND@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_RemoveNameFromTable(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37234U)));
    return target(self, p0);
}

// RVA 0x372C0; ?Write@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x372C0U)));
    return target(self, p0);
}

// RVA 0x3748C; ?AddNewWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_AddNewWord(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3748CU)));
    return target(self, p0, p1);
}

// RVA 0x3756C; ?AddWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_AddWord(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3756CU)));
    return target(self, p0, p1);
}

// RVA 0x37600; ?BuildCmptHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_BuildCmptHuffmanTree(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37600U)));
    return target(self, p0);
}

// RVA 0x376D0; ?BuildHuffmanTree@DOCSTR_MGR@@AEAAJPEAPEAUWORD_ENTRY@@PEAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_BuildHuffmanTree(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x376D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x378A8; ?CreateSubTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@0PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_CreateSubTree(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x378A8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3794C; ?GetDecodedDocStrOfHst@DOCSTR_MGR@@QEAAJPEAEPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetDecodedDocStrOfHst(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3794CU)));
    return target(self, p0, p1);
}

// RVA 0x37B04; ?GetEncodedDocStrOfHst@DOCSTR_MGR@@QEAAJIPEAPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetEncodedDocStrOfHst(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37B04U)));
    return target(self, p0, p1, p2);
}

// RVA 0x37BDC; ?GetHstOfHelpString@DOCSTR_MGR@@QEAAJPEBDPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetHstOfHelpString(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37BDCU)));
    return target(self, p0, p1);
}

// RVA 0x37E30; ?GetWord@DOCSTR_MGR@@AEAAJPEAXPEAEPEAIPEADH@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetWord(void* self, void* p0, void* p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37E30U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x37EC0; ?Init@DOCSTR_MGR@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37EC0U)));
    return target(self);
}

// RVA 0x37F60; ?ParseString@DOCSTR_MGR@@AEAAJPEBDPEAPEAPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_ParseString(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37F60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x380BC; ?ProcessDocStrings@DOCSTR_MGR@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_ProcessDocStrings(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x380BCU)));
    return target(self);
}

// RVA 0x3832C; ?Read@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3832CU)));
    return target(self, p0);
}

// RVA 0x3848C; ?ReleaseHuffmanTree@DOCSTR_MGR@@AEAAXPEAUHUFFMAN_TREE_MEM@@@Z; PDB internal.
inline void DOCSTR_MGR_ReleaseHuffmanTree(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3848CU)));
    target(self, p0);
}

// RVA 0x385DC; ?TraverseHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@PEAEI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_TraverseHuffmanTree(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x385DCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x3869C; ?Write@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3869CU)));
    return target(self, p0);
}

// RVA 0x38770; ?GetPathOfLoadedTypelib@OLE_TYPEMGR@@QEAAPEBGPEAUITypeLib@@H@Z; PDB internal.
[[nodiscard]] inline const void* OLE_TYPEMGR_GetPathOfLoadedTypelib(void* self, void* p0, std::int32_t p1) {
    using Fn = const void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38770U)));
    return target(self, p0, p1);
}

// RVA 0x38810; ?RefLibAttrOfLoadedTypeLib@OLE_TYPEMGR@@QEAAPEAUREFLIBATTR@@PEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline void* OLE_TYPEMGR_RefLibAttrOfLoadedTypeLib(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38810U)));
    return target(self, p0);
}

// RVA 0x38850; ?SetGuidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@AEBU_GUID@@@Z; PDB internal.
inline void OLE_TYPEMGR_SetGuidOfLoadedTypelib(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38850U)));
    target(self, p0, p1);
}

// RVA 0x388B0; ?SetLcidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@K@Z; PDB internal.
inline void OLE_TYPEMGR_SetLcidOfLoadedTypelib(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x388B0U)));
    target(self, p0, p1);
}

// RVA 0x3890C; ?FlushBuffer@DOCFILE_STREAM@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_FlushBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3890CU)));
    return target(self);
}

// RVA 0x38990; ?GetPos@DOCFILE_STREAM@@UEAAJPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_GetPos(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38990U)));
    return target(self, p0);
}

// RVA 0x38BC0; ?Read@DOCFILE_STREAM@@UEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Read(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38BC0U)));
    return target(self, p0, p1);
}

// RVA 0x38CB0; ?Release@DOCFILE_STREAM@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Release(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38CB0U)));
    return target(self);
}

// RVA 0x38D90; ?SetPos@DOCFILE_STREAM@@UEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_SetPos(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38D90U)));
    return target(self, p0);
}

// RVA 0x38E10; ?Write@DOCFILE_STREAM@@UEAAJPEBXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Write(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38E10U)));
    return target(self, p0, p1);
}

// RVA 0x390A0; ?AddFuncDesc@GEN_DTINFO@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x390A0U)));
    return target(self, p0, p1);
}

// RVA 0x39160; ?AddImplType@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39160U)));
    return target(self, p0, p1);
}

// RVA 0x39310; ?AddRefTypeInfo@GEN_DTINFO@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39310U)));
    return target(self, p0, p1);
}

// RVA 0x39550; ?AddVarDesc@GEN_DTINFO@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39550U)));
    return target(self, p0, p1);
}

// RVA 0x39760; ?AllocDllentrydefnByName@ENTRYMGR@@QEAAJIPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_AllocDllentrydefnByName(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39760U)));
    return target(self, p0, p1, p2);
}

// RVA 0x39990; ?CreateInstance@GEN_DTINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39990U)));
    return target(self, p0, p1, p2);
}

// RVA 0x39AB0; ?DefineFuncAsDllEntry@GEN_DTINFO@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39AB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x39C14; ?EnsureInDeclaredState@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsureInDeclaredState(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39C14U)));
    return target(self);
}

// RVA 0x39C90; ?EnsureInSemiDeclaredState@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsureInSemiDeclaredState(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39C90U)));
    return target(self);
}

// RVA 0x39CF0; ?EnsurePartsRead@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsurePartsRead(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39CF0U)));
    return target(self);
}

// RVA 0x39D70; ?EnsurePartsRead@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_EnsurePartsRead(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39D70U)));
    return target(self);
}

// RVA 0x39D80; ?GetDefnTypeBind@GEN_DTINFO@@UEAAJPEAPEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDefnTypeBind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39D80U)));
    return target(self, p0);
}

// RVA 0x3A070; ?GetDocumentation@GEN_DTINFO@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A070U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x3A230; ?GetDtmbrs@DYN_TYPEROOT@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetDtmbrs(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A230U)));
    return target(self, p0);
}

// RVA 0x3A380; ?GetDynTypeMembers@GEN_DTINFO@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDynTypeMembers(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A380U)));
    return target(self, p0);
}

// RVA 0x3A3B8; ?GetEntMgr@DYN_TYPEROOT@@QEAAJPEAPEAVENTRYMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetEntMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A3B8U)));
    return target(self, p0);
}

// RVA 0x3A5D0; ?GetFuncDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A5D0U)));
    return target(self, p0, p1);
}

// RVA 0x3A7B0; ?GetImpMgr@DYN_TYPEROOT@@QEAAJPEAPEAVIMPMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetImpMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A7B0U)));
    return target(self, p0);
}

// RVA 0x3A970; ?GetImplTypeFlags@GEN_DTINFO@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A970U)));
    return target(self, p0, p1);
}

// RVA 0x3AA20; ?GetMops@CPTITypeInfoImpl@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AA20U)));
    return target(self, p0, p1);
}

// RVA 0x3AA20; ?GetMops@CTypeInfo2@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AA20U)));
    return target(self, p0, p1);
}

// RVA 0x3AA20; ?GetMops@GEN_DTINFO@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AA20U)));
    return target(self, p0, p1);
}

// RVA 0x3AA40; ?GetNames@GEN_DTINFO@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AA40U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3AC90; ?GetNextDepTypeInfo@GEN_DTINFO@@UEAAJPEAPEAVDYNTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetNextDepTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AC90U)));
    return target(self, p0);
}

// RVA 0x3AD20; ?GetRefTypeInfo@GEN_DTINFO@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AD20U)));
    return target(self, p0, p1);
}

// RVA 0x3AFA0; ?GetRefTypeOfImplType@GEN_DTINFO@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AFA0U)));
    return target(self, p0, p1);
}

// RVA 0x3B0A0; ?GetTypeAttr@GEN_DTINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B0A0U)));
    return target(self, p0);
}

// RVA 0x3B3D0; ?GetTypeComp@GEN_DTINFO@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B3D0U)));
    return target(self, p0);
}

// RVA 0x3B46C; ?GetTypeInfoOfImplType@@YAJPEAVGEN_DTINFO@@IPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfImplType(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B46CU)));
    return target(p0, p1, p2);
}

// RVA 0x3B5C0; ?GetVarDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B5C0U)));
    return target(self, p0, p1);
}

// RVA 0x3B654; ?Hdllentrydefn@FUNC_DEFN@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FUNC_DEFN_Hdllentrydefn(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B654U)));
    return target(self);
}

// RVA 0x3B78C; ?InterfaceFuncdescToDispatch@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_InterfaceFuncdescToDispatch(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B78CU)));
    target(p0);
}

// RVA 0x3B84C; ?IsFunkyDispinterface@@YAJPEAVGEN_DTINFO@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsFunkyDispinterface(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B84CU)));
    return target(p0, p1);
}

// RVA 0x3B8A4; ?IsIdMungable@DYN_TYPEROOT@@QEAAHKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_IsIdMungable(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B8A4U)));
    return target(self, p0, p1);
}

// RVA 0x3B9B4; ?IsInterfaceSupported@@YAJPEAUITypeInfo@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsInterfaceSupported(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B9B4U)));
    return target(p0, p1);
}

// RVA 0x3BA70; ?IsReady@GEN_DTINFO@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IsReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BA70U)));
    return target(self);
}

// RVA 0x3BA90; ?IterationNotInProgress@GEN_DTINFO@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IterationNotInProgress(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BA90U)));
    return target(self);
}

// RVA 0x3BAA0; ?LayOut@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BAA0U)));
    return target(self);
}

// RVA 0x3BD08; ?MakeDual@GEN_DTINFO@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_MakeDual(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BD08U)));
    return target(self);
}

// RVA 0x3BEB8; ?MakeHimptypeLevels@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_MakeHimptypeLevels(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BEB8U)));
    return target(self);
}

// RVA 0x3BFE4; ?PdfntbindSemiDeclared@DYN_TYPEROOT@@QEAAJPEAPEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_PdfntbindSemiDeclared(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BFE4U)));
    return target(self, p0);
}

// RVA 0x3C038; ?QtdefnResultOfHfdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z; PDB internal.
[[nodiscard]] inline void* TYPE_DATA_QtdefnResultOfHfdefn(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void* (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C038U)));
    return target(self, p0, p1);
}

// RVA 0x3C070; ?QueryInterface@GEN_DTINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C070U)));
    return target(self, p0, p1);
}

// RVA 0x3C0F0; ?Read@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_Read(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C0F0U)));
    return target(self);
}

// RVA 0x3C200; ?Read@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Read(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C200U)));
    return target(self);
}

// RVA 0x3C210; ?ReadFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_ReadFixed(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C210U)));
    return target(self, p0);
}

// RVA 0x3C2E0; ?ReleaseFuncDesc@GEN_DTINFO@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C2E0U)));
    target(self, p0);
}

// RVA 0x3C2F0; ?ReleasePublicResources@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_ReleasePublicResources(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C2F0U)));
    target(self);
}

// RVA 0x3C330; ?ReleaseTypeAttr@GEN_DTINFO@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C330U)));
    target(self, p0);
}

// RVA 0x3C380; ?ReleaseVarDesc@GEN_DTINFO@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C380U)));
    target(self, p0);
}

// RVA 0x3C390; ?RemoveInternalRefs@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_RemoveInternalRefs(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C390U)));
    target(self);
}

// RVA 0x3C3C0; ?SetDocString@GEN_DTINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C3C0U)));
    return target(self, p0);
}

// RVA 0x3C400; ?SetFuncAndParamNames@GEN_DTINFO@@UEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C400U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3C4A0; ?SetFuncDocString@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C4A0U)));
    return target(self, p0, p1);
}

// RVA 0x3C550; ?SetFuncHelpContext@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C550U)));
    return target(self, p0, p1);
}

// RVA 0x3C5C0; ?SetGuid@GEN_DTINFO@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C5C0U)));
    return target(self, p0);
}

// RVA 0x3C600; ?SetHelpContext@GEN_DTINFO@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C600U)));
    return target(self, p0);
}

// RVA 0x3C640; ?SetImplTypeFlags@GEN_DTINFO@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C640U)));
    return target(self, p0, p1);
}

// RVA 0x3C6C0; ?SetTypeDescAlias@GEN_DTINFO@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C6C0U)));
    return target(self, p0);
}

// RVA 0x3C740; ?SetTypeFlags@GEN_DTINFO@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C740U)));
    return target(self, p0);
}

// RVA 0x3C930; ?SetVarDocString@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C930U)));
    return target(self, p0, p1);
}

// RVA 0x3C9C0; ?SetVarHelpContext@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C9C0U)));
    return target(self, p0, p1);
}

// RVA 0x3CA30; ?SetVarName@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CA30U)));
    return target(self, p0, p1);
}

// RVA 0x3CAC0; ?SetVersion@GEN_DTINFO@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CAC0U)));
    return target(self, p0, p1);
}

// RVA 0x3CB20; ?Write@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_Write(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CB20U)));
    return target(self);
}

// RVA 0x3CBE0; ?Write@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Write(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CBE0U)));
    return target(self);
}

// RVA 0x3CBF0; ?WriteFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteFixed(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CBF0U)));
    return target(self, p0);
}

// RVA 0x3CCE0; ?WriteParts@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteParts(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CCE0U)));
    return target(self, p0);
}

// RVA 0x3CDF0; ?WriteToStream@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteToStream(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CDF0U)));
    return target(self, p0);
}

// RVA 0x3CEC0; ?WriteToStream@GEN_DTINFO@@UEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_WriteToStream(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CEC0U)));
    return target(self, p0);
}

// RVA 0x3CED0; ?ConvertBstrAlloc@@YAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrAlloc(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CED0U)));
    return target(p0, p1);
}

// RVA 0x3CF00; ?ConvertBstrToA@@YAJPEAGPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToA(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CF00U)));
    return target(p0, p1);
}

// RVA 0x3CFA8; ?ConvertBstrToAInPlace@@YAJPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToAInPlace(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CFA8U)));
    return target(p0);
}

// RVA 0x3CFF4; ?ConvertBstrToWInPlace@@YAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToWInPlace(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CFF4U)));
    return target(p0);
}

// RVA 0x3D084; ?ConvertStringAlloc@@YAJKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringAlloc(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D084U)));
    return target(p0, p1);
}

// RVA 0x3D0DC; ?ConvertStringFree@@YAXPEAD@Z; PDB internal.
inline void global_ConvertStringFree(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D0DCU)));
    target(p0);
}

// RVA 0x3D11C; ?ConvertStringToA@@YAJPEBGPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringToA(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D11CU)));
    return target(p0, p1);
}

// RVA 0x3D1D8; ?ConvertStringToW@@YAJPEBDPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringToW(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D1D8U)));
    return target(p0, p1);
}

// RVA 0x3D300; ?AddRef@STL_TYPEINFO@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t STL_TYPEINFO_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D300U)));
    return target(self);
}

// RVA 0x3D340; ?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D340U)));
    return target(self, p0, p1);
}

// RVA 0x3D380; ?QueryInterface@STL_TYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D380U)));
    return target(self, p0, p1);
}

// RVA 0x3D420; ?RelInternalRef@STL_TYPEINFO@@QEAAXXZ; PDB internal.
inline void STL_TYPEINFO_RelInternalRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D420U)));
    target(self);
}

// RVA 0x3D4B0; ?Release@STL_TYPEINFO@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t STL_TYPEINFO_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D4B0U)));
    return target(self);
}

// RVA 0x3D554; ?ReleasePartner@STL_TYPEINFO@@QEAAXXZ; PDB internal.
inline void STL_TYPEINFO_ReleasePartner(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D554U)));
    target(self);
}

// RVA 0x3D57C; ?SetContainingTypeLib@STL_TYPEINFO@@IEAAXPEAVGenericTypeLibOLE@@@Z; PDB internal.
inline void STL_TYPEINFO_SetContainingTypeLib(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D57CU)));
    target(self, p0);
}

// RVA 0x3D5E0; ?SetModified@STL_TYPEINFO@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetModified(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D5E0U)));
    return target(self, p0);
}

// RVA 0x3D690; ?Bind@CDefnTypeComp@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D690U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x3D9E0; ?BindType@CDefnTypeComp@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D9E0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3DBD8; ?Create@CDefnTypeComp@@SAJPEAPEAV1@PEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DBD8U)));
    return target(p0, p1);
}

// RVA 0x3DC50; ?QueryInterface@CDefnTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DC50U)));
    return target(self, p0, p1);
}

// RVA 0x3DD90; ?Release@CDefnTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDefnTypeComp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DD90U)));
    return target(self);
}

// RVA 0x3DDE0; ?AddNameToTable@GENPROJ_BINDNAME_TABLE@@QEAAJIIHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_AddNameToTable(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DDE0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3DEA0; ?AddQgpbinddesc@GENPROJ_BINDNAME_TABLE@@IEAAXPEAUGENPROJ_BIND_DESC@@@Z; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_AddQgpbinddesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DEA0U)));
    target(self, p0);
}

// RVA 0x3DF4C; ?AllocCaches@GENPROJ_BINDNAME_TABLE@@IEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_AllocCaches(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DF4CU)));
    return target(self, p0, p1);
}

// RVA 0x3DFF4; ?FreeCaches@GENPROJ_BINDNAME_TABLE@@IEAAXXZ; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_FreeCaches(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DFF4U)));
    target(self);
}

// RVA 0x3E040; ?GetBucketOfHlnam@GENPROJ_BINDNAME_TABLE@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BINDNAME_TABLE_GetBucketOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E040U)));
    return target(self, p0);
}

// RVA 0x3E078; ?Hlnam@GENPROJ_BIND_DESC@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BIND_DESC_Hlnam(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E078U)));
    return target(self);
}

// RVA 0x3E09C; ?IndexOfHlnam@GENPROJ_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BINDNAME_TABLE_IndexOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E09CU)));
    return target(self, p0);
}

// RVA 0x3E11C; ?Init@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSHEAP_MGR@@PEAVNAMMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E11CU)));
    return target(self, p0, p1);
}

// RVA 0x3E17C; ?Read@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E17CU)));
    return target(self, p0);
}

// RVA 0x3E258; ?ReleaseResources@GENPROJ_BINDNAME_TABLE@@QEAAXXZ; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_ReleaseResources(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E258U)));
    target(self);
}

// RVA 0x3E2E0; ?RemoveNameFromTableOfIbucket@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_RemoveNameFromTableOfIbucket(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E2E0U)));
    return target(self, p0);
}

// RVA 0x3E3A0; ?SetTableSize@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_SetTableSize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E3A0U)));
    return target(self, p0);
}

// RVA 0x3E528; ?Write@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E528U)));
    return target(self, p0);
}

// RVA 0x3E690; ?AddRef@DYN_TYPEBIND@@UEAAXXZ; PDB internal.
inline void DYN_TYPEBIND_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E690U)));
    target(self);
}

// RVA 0x3EDA4; ?GetImplTypeFlags@VAR_DEFN@@QEBAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t VAR_DEFN_GetImplTypeFlags(const void* self) {
    using Fn = std::uint16_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EDA4U)));
    return target(self);
}

// RVA 0x3EDD0; ?GetTypeInfo@DYN_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EDD0U)));
    return target(self, p0);
}

// RVA 0x3EDFC; ?HdefnOfIndex@DYN_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_HdefnOfIndex(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EDFCU)));
    return target(self, p0);
}

// RVA 0x3EE28; ?IndexFirstOfHlnam@DYN_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_IndexFirstOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EE28U)));
    return target(self, p0);
}

// RVA 0x3EE5C; ?IndexNextOfHlnam@DYN_BINDNAME_TABLE@@QEBAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_IndexNextOfHlnam(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EE5CU)));
    return target(self, p0, p1);
}

// RVA 0x3EE90; ?QueryProtocol@DYN_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* DYN_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EE90U)));
    return target(self, p0);
}

// RVA 0x3EEDC; ?Read@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EEDCU)));
    return target(self, p0);
}

// RVA 0x3F020; ?Release@DYN_TYPEBIND@@UEAAXXZ; PDB internal.
inline void DYN_TYPEBIND_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F020U)));
    target(self);
}

// RVA 0x3F034; ?Write@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F034U)));
    return target(self, p0);
}

// RVA 0x3F188; ?ReadSz@STREAM@@QEAAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_ReadSz(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F188U)));
    return target(self, p0);
}

// RVA 0x3F228; ?AddFuncDesc@TYPE_DATA@@QEAAJIPEAUtagFUNCDESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddFuncDesc(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F228U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F830; ?AddImplType@TYPE_DATA@@QEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F830U)));
    return target(self, p0, p1);
}

// RVA 0x3F91C; ?AddVarDesc@TYPE_DATA@@QEAAJIPEAUtagVARDESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddVarDesc(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F91CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x3FC58; ?AllocConstValOfVariant@TYPE_DATA@@AEAAJPEAUtagVARIANT@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocConstValOfVariant(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FC58U)));
    return target(self, p0, p1);
}

// RVA 0x3FF0C; ?AllocTypeDefnOfTypeDesc@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@IPEAGHPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocTypeDefnOfTypeDesc(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FF0CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4036C; ?AllocTypeDescOfTypeDefn@TYPE_DATA@@QEAAJIHPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocTypeDescOfTypeDefn(void* self, std::uint32_t p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4036CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4061C; ?CArgsOpt@FUNC_TYPE_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_TYPE_DEFN_CArgsOpt(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4061CU)));
    return target(self);
}

// RVA 0x40644; ?EquivTypeDefnsIgnoreByRef@@YAJPEAVTYPE_DATA@@HG0HGGPEAHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EquivTypeDefnsIgnoreByRef(void* p0, std::int32_t p1, std::uint16_t p2, void* p3, std::int32_t p4, std::uint16_t p5, std::uint16_t p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t, void*, std::int32_t, std::uint16_t, std::uint16_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40644U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x40804; ?GetDocumentation@TYPE_DATA@@QEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40804U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x409A4; ?GetDynTypeBindOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAVDYN_TYPEBIND@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetDynTypeBindOfHvdefn(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x409A4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x40A64; ?GetEncodedHelpContext@TYPE_DATA@@QEAAJKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetEncodedHelpContext(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40A64U)));
    return target(self, p0, p1);
}

// RVA 0x40B04; ?GetFuncDefnForDoc@TYPE_DATA@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_GetFuncDefnForDoc(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40B04U)));
    return target(self, p0);
}

// RVA 0x40BE4; ?GetFuncDesc@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40BE4U)));
    return target(self, p0, p1);
}

// RVA 0x40C48; ?GetFuncDescOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetFuncDescOfHfdefn(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40C48U)));
    return target(self, p0, p1);
}

// RVA 0x40F28; ?GetNames@TYPE_DATA@@QEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40F28U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x41128; ?GetRefTypeOfImplType@TYPE_DATA@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41128U)));
    return target(self, p0, p1);
}

// RVA 0x411B4; ?GetTypeInfoOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUITypeInfo@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetTypeInfoOfHvdefn(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x411B4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x412E0; ?GetVarDesc@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x412E0U)));
    return target(self, p0, p1);
}

// RVA 0x41348; ?GetVarDescOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetVarDescOfHvdefn(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41348U)));
    return target(self, p0, p1);
}

// RVA 0x41748; ?HchunkConstMbrVal@MBR_VAR_DEFN@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t MBR_VAR_DEFN_HchunkConstMbrVal(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41748U)));
    return target(self);
}

// RVA 0x4177C; ?HchunkOfString@TYPE_DATA@@AEAAJPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_HchunkOfString(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4177CU)));
    return target(self, p0, p1);
}

// RVA 0x417D8; ?HfdefnNextOfHlnam@TYPE_DATA@@QEAAIIIPEAW4tagINVOKEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HfdefnNextOfHlnam(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x417D8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41818; ?HfdefnOfIndex@TYPE_DATA@@QEAAJIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_HfdefnOfIndex(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41818U)));
    return target(self, p0, p1);
}

// RVA 0x4184C; ?HmvdefnOfIndex@TYPE_DATA@@AEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HmvdefnOfIndex(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4184CU)));
    return target(self, p0);
}

// RVA 0x4186C; ?HvdefnOfHlnam@TYPE_DATA@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HvdefnOfHlnam(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4186CU)));
    return target(self, p0);
}

// RVA 0x418A0; ?IsSub@FUNC_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_DEFN_IsSub(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x418A0U)));
    return target(self);
}

// RVA 0x418D8; ?PbConstVal@@YAPEAEPEAVTYPE_DATA@@PEAVVAR_DEFN@@@Z; PDB internal.
[[nodiscard]] inline void* global_PbConstVal(void* p0, void* p1) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x418D8U)));
    return target(p0, p1);
}

// RVA 0x41924; ?QtdefnOfHvdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z; PDB internal.
[[nodiscard]] inline void* TYPE_DATA_QtdefnOfHvdefn(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void* (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41924U)));
    return target(self, p0, p1);
}

// RVA 0x4195C; ?SetFuncAndParamNamesOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetFuncAndParamNamesOfHfdefn(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4195CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x41B08; ?SetFuncDocString@TYPE_DATA@@QEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41B08U)));
    return target(self, p0, p1);
}

// RVA 0x41B70; ?SetFuncHelpContext@TYPE_DATA@@QEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41B70U)));
    return target(self, p0, p1);
}

// RVA 0x41BD8; ?SetTypeDefnAlias@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetTypeDefnAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41BD8U)));
    return target(self, p0);
}

// RVA 0x41C30; ?SetVarDocString@TYPE_DATA@@QEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41C30U)));
    return target(self, p0, p1);
}

// RVA 0x41C9C; ?SetVarHelpContext@TYPE_DATA@@QEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41C9CU)));
    return target(self, p0, p1);
}

// RVA 0x41D04; ?SetVarName@TYPE_DATA@@QEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41D04U)));
    return target(self, p0, p1);
}

// RVA 0x41DB8; ?StringOfHchunk@TYPE_DATA@@QEAAJIPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_StringOfHchunk(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41DB8U)));
    return target(self, p0, p1);
}

// RVA 0x41E30; ?UHelpContextOfEncoding@TYPE_DATA@@QEAAKG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_UHelpContextOfEncoding(void* self, std::uint16_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41E30U)));
    return target(self, p0);
}

// RVA 0x41E6C; ?UpdateADocString@TYPE_DATA@@QEAAJPEAVDOCSTR_MGR@@IPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_UpdateADocString(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41E6CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x41F00; ?UpdateDocStrings@TYPE_DATA@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_UpdateDocStrings(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F00U)));
    return target(self);
}

// RVA 0x42358; ?CheckRemainingDep@IMPMGR@@QEAAJPEAW4DEPEND_KIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_CheckRemainingDep(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42358U)));
    return target(self, p0);
}

// RVA 0x425D0; ?GetHimptypeIfExists@IMPMGR@@QEAAIPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t IMPMGR_GetHimptypeIfExists(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x425D0U)));
    return target(self, p0);
}

// RVA 0x42660; ?HimptypeAlloc@IMPMGR@@AEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_HimptypeAlloc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42660U)));
    return target(self, p0);
}

// RVA 0x4278C; ?HimptypeNext@IMPMGR@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t IMPMGR_HimptypeNext(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4278CU)));
    return target(self, p0);
}

// RVA 0x427AC; ?Init@IMPMGR@@QEAAJPEAVSHEAP_MGR@@PEAVBLK_DESC@@1PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Init(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x427ACU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4283C; ?NewEntry@IMPMGR@@AEAAJPEAPEAVUB_IMPTYPE@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_NewEntry(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4283CU)));
    return target(self, p0, p1);
}

// RVA 0x428A0; ?Read@IMPMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x428A0U)));
    return target(self, p0);
}

// RVA 0x429F4; ?RegisterDeclRefDep@IMPMGR@@QEAAJPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_RegisterDeclRefDep(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x429F4U)));
    return target(self, p0);
}

// RVA 0x42A64; ?ReleasePtinfo@IMPMGR@@AEAAXI@Z; PDB internal.
inline void IMPMGR_ReleasePtinfo(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42A64U)));
    target(self, p0);
}

// RVA 0x42AF0; ?RemoveInternalRefs@IMPMGR@@QEAAXXZ; PDB internal.
inline void IMPMGR_RemoveInternalRefs(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42AF0U)));
    target(self);
}

// RVA 0x42B4C; ?SetPtinfo@IMPMGR@@AEAAJIPEAUITypeInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_SetPtinfo(void* self, std::uint32_t p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42B4CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x42C50; ?Write@IMPMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42C50U)));
    return target(self, p0);
}

// RVA 0x42D74; ?WriteLayoutEntries@IMPMGR@@QEAAJPEAVSTREAM@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_WriteLayoutEntries(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42D74U)));
    return target(self, p0, p1);
}

// RVA 0x42E10; ?QueryProtocol@DEFN_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* DEFN_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42E10U)));
    return target(self, p0);
}

// RVA 0x43000; ?AddRef@DYN_TYPEMEMBERS@@UEAAXXZ; PDB internal.
inline void DYN_TYPEMEMBERS_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43000U)));
    target(self);
}

// RVA 0x43078; ?AllocHmembers@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_AllocHmembers(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43078U)));
    return target(self);
}

// RVA 0x433A0; ?BuildBindNameTable@DYN_TYPEMEMBERS@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_BuildBindNameTable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x433A0U)));
    return target(self);
}

// RVA 0x43494; ?BuildNameCache@DYN_TYPEMEMBERS@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_BuildNameCache(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43494U)));
    return target(self, p0);
}

// RVA 0x4370C; ?GenerateOverrides@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_GenerateOverrides(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4370CU)));
    return target(self);
}

// RVA 0x437D0; ?GetSize@DYN_TYPEMEMBERS@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_TYPEMEMBERS_GetSize(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x437D0U)));
    return target(self);
}

// RVA 0x43BF4; ?GetSizeAlignmentOfHtdefnUdt@DYN_TYPEMEMBERS@@QEAAJIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_GetSizeAlignmentOfHtdefnUdt(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43BF4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43CC4; ?Init@DYN_TYPEMEMBERS@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43CC4U)));
    return target(self, p0, p1);
}

// RVA 0x43DC0; ?IsHresultSub@FUNC_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_DEFN_IsHresultSub(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43DC0U)));
    return target(self);
}

// RVA 0x43E00; ?Layout@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Layout(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43E00U)));
    return target(self);
}

// RVA 0x440B8; ?LayoutMembers@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_LayoutMembers(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x440B8U)));
    return target(self);
}

// RVA 0x443B0; ?MakeLaidOut@DYN_TYPEMEMBERS@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_MakeLaidOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x443B0U)));
    return target(self);
}

// RVA 0x44404; ?PnodeOfHlnam@PROPERTY_NODE@@QEAAPEAU1@I@Z; PDB internal.
[[nodiscard]] inline void* PROPERTY_NODE_PnodeOfHlnam(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44404U)));
    return target(self, p0);
}

// RVA 0x44420; ?Read@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44420U)));
    return target(self, p0);
}

// RVA 0x444A0; ?Release@DYN_TYPEMEMBERS@@UEAAXXZ; PDB internal.
inline void DYN_TYPEMEMBERS_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x444A0U)));
    target(self);
}

// RVA 0x444B8; ?UpdateBinderOptimization@DYN_TYPEMEMBERS@@IEAAJIIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_UpdateBinderOptimization(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x444B8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x44664; ?UpdateNameCacheOfBaseClass@DYN_TYPEMEMBERS@@IEAAJPEAUITypeInfo@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_UpdateNameCacheOfBaseClass(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44664U)));
    return target(self, p0, p1);
}

// RVA 0x44A78; ?VerifyProperties@@YAJPEAVDYN_TYPEROOT@@PEAUPROPERTY_NODE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VerifyProperties(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44A78U)));
    return target(p0, p1);
}

// RVA 0x45068; ?Write@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45068U)));
    return target(self, p0);
}

// RVA 0x450E8; ?AllocArrayDescriptor@TYPE_DATA@@AEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocArrayDescriptor(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x450E8U)));
    return target(self, p0, p1);
}

// RVA 0x45174; ?AllocFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocFuncDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45174U)));
    return target(self, p0, p1);
}

// RVA 0x45214; ?AllocMbrVarDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocMbrVarDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45214U)));
    return target(self, p0, p1);
}

// RVA 0x452AC; ?AllocTypeDefn@TYPE_DATA@@AEAAJIQEAW4TYPEDESCKIND@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocTypeDefn(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x452ACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x45328; ?AllocVardefnPredeclared@TYPE_DATA@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocVardefnPredeclared(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45328U)));
    return target(self);
}

// RVA 0x454F8; ?AllocVirtualFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocVirtualFuncDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x454F8U)));
    return target(self, p0, p1);
}

// RVA 0x45598; ?AppendMbrVarDefn@TYPE_DATA@@AEAAXI@Z; PDB internal.
inline void TYPE_DATA_AppendMbrVarDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45598U)));
    target(self, p0);
}

// RVA 0x45614; ?DefnSize@TYPE_DEFN@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DEFN_DefnSize(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45614U)));
    return target(self);
}

// RVA 0x45670; ?FreeArrayDescriptor@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeArrayDescriptor(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45670U)));
    target(self, p0);
}

// RVA 0x456AC; ?FreeFuncDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeFuncDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x456ACU)));
    target(self, p0);
}

// RVA 0x45830; ?FreeMbrVarDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeMbrVarDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45830U)));
    target(self, p0);
}

// RVA 0x4591C; ?FreeTypeDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeTypeDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4591CU)));
    target(self, p0);
}

// RVA 0x45964; ?FreeTypeDefnResources@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeTypeDefnResources(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45964U)));
    target(self, p0);
}

// RVA 0x459F4; ?HdefnOfHmember@TYPE_DATA@@QEAAIKPEAI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HdefnOfHmember(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x459F4U)));
    return target(self, p0, p1);
}

// RVA 0x45A64; ?HfdefnOfHmember@TYPE_DATA@@QEBAIKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HfdefnOfHmember(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45A64U)));
    return target(self, p0, p1);
}

// RVA 0x45AC4; ?Init@TYPE_DATA@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45AC4U)));
    return target(self, p0, p1);
}

// RVA 0x45B58; ?Read@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45B58U)));
    return target(self, p0);
}

// RVA 0x45D48; ?ReleaseDllentrydefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_ReleaseDllentrydefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45D48U)));
    target(self, p0);
}

// RVA 0x45DE0; ?SizeofConstVal@TYPE_DATA@@QEAAIPEAVVAR_DEFN@@I@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_SizeofConstVal(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45DE0U)));
    return target(self, p0, p1);
}

// RVA 0x45E48; ?Write@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45E48U)));
    return target(self, p0);
}

// RVA 0x460AC; ?AllocDllentrydefn@ENTRYMGR@@AEAAJPEAIIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_AllocDllentrydefn(void* self, void* p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x460ACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x46134; ?DllEntryNameOfHchunk@ENTRYMGR@@QEAAJIPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_DllEntryNameOfHchunk(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46134U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4617C; ?GetAddressOfDllentry@ENTRYMGR@@QEAAJIPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_GetAddressOfDllentry(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4617CU)));
    return target(self, p0, p1);
}

// RVA 0x46374; ?Read@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46374U)));
    return target(self, p0);
}

// RVA 0x4642C; ?Write@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4642CU)));
    return target(self, p0);
}

// RVA 0x464D0; ?GetIDsOfNames@GEN_DTINFO@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x464D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x469A0; ?GetInvokeArgs@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetInvokeArgs(void* self, std::uint32_t p0, void* p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint16_t, void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x469A0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x47030; ?Invoke@GEN_DTINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47030U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x479BC; ?VariantVtOfHtdefn@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@HPEAGPEAU_GUID@@PEAPEAUIRecordInfo@@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_VariantVtOfHtdefn(void* self, std::uint32_t p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x479BCU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x47A74; ?AddHdefn@DYN_BINDNAME_TABLE@@QEAAXI@Z; PDB internal.
inline void DYN_BINDNAME_TABLE_AddHdefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47A74U)));
    target(self, p0);
}

// RVA 0x47ADC; ?FindIndexOfHlnam@DYN_BINDNAME_TABLE@@IEBAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_FindIndexOfHlnam(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47ADCU)));
    return target(self, p0, p1);
}

// RVA 0x47B44; ?GetBucketOfHlnam@DYN_BINDNAME_TABLE@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_GetBucketOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47B44U)));
    return target(self, p0);
}

// RVA 0x47B7C; ?Read@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47B7CU)));
    return target(self, p0);
}

// RVA 0x47BEC; ?ReleaseTable@DYN_BINDNAME_TABLE@@QEAAXXZ; PDB internal.
inline void DYN_BINDNAME_TABLE_ReleaseTable(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47BECU)));
    target(self);
}

// RVA 0x47C24; ?SetTableSize@DYN_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_SetTableSize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47C24U)));
    return target(self, p0);
}

// RVA 0x47CB8; ?TraverseDefnList@DYN_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_TraverseDefnList(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47CB8U)));
    return target(self, p0);
}

// RVA 0x47E4C; ?Write@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47E4CU)));
    return target(self, p0);
}

// RVA 0x4828C; ?ConstDataFromVariant@CTypeLib2@@QEAAJPEAUtagVARIANT@@PEATHCONST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ConstDataFromVariant(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4828CU)));
    return target(self, p0, p1);
}

// RVA 0x485D0; ?GetItemCustomData@CTypeLib2@@QEAAJKPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetItemCustomData(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x485D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x489E8; ?ReadTypeDescrs@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadTypeDescrs(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x489E8U)));
    return target(self);
}

// RVA 0x48A20; ?SetItemCustomData@CTypeLib2@@QEAAJAEBU_GUID@@PEAUtagVARIANT@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetItemCustomData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48A20U)));
    return target(self, p0, p1, p2);
}

// RVA 0x48B38; ?TypeDescrFromTYPEDESC@CTypeInfo2@@QEAAJPEAUtagTYPEDESC@@PEATHTYPE@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_TypeDescrFromTYPEDESC(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48B38U)));
    return target(self, p0, p1, p2);
}

// RVA 0x491AC; ?MakeWriteable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_MakeWriteable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x491ACU)));
    return target(self);
}

// RVA 0x493CC; ?ReadGuids@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadGuids(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x493CCU)));
    return target(self);
}

// RVA 0x49400; ?ReadInfoRefs@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadInfoRefs(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49400U)));
    return target(self);
}

// RVA 0x49434; ?Unload@ElemInfoTable@@QEAAXXZ; PDB internal.
inline void ElemInfoTable_Unload(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49434U)));
    target(self);
}

// RVA 0x49494; ?WriteBytes@CTypeLib2@@QEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteBytes(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49494U)));
    return target(self, p0, p1);
}

// RVA 0x494F8; ?WriteLibHeader@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteLibHeader(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x494F8U)));
    return target(self);
}

// RVA 0x49994; ?WriteSeek@CTypeLib2@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteSeek(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49994U)));
    return target(self, p0);
}

// RVA 0x499F0; ?ReleaseOutParamResources@@YAJPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ReleaseOutParamResources(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x499F0U)));
    return target(p0);
}

// RVA 0x49ABC; ?AddChunkToFreeList@HEAP@@AEAAXKK@Z; PDB internal.
inline void HEAP_AddChunkToFreeList(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49ABCU)));
    target(self, p0, p1);
}

// RVA 0x49C08; ?Map64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Map64To32(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49C08U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4A3B4; ?Realloc@HEAP@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Realloc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A3B4U)));
    return target(self, p0);
}

// RVA 0x4A3F8; ?Trim@HEAP@@AEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Trim(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A3F8U)));
    return target(self, p0);
}

// RVA 0x4A4B4; ?Trim@HEAP@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Trim_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A4B4U)));
    return target(self);
}

// RVA 0x4A4E8; ?UnMap64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_UnMap64To32(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A4E8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4AA64; ?WriteHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_WriteHeader(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AA64U)));
    return target(self, p0);
}

// RVA 0x4AA90; ?WriteHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_WriteHeap(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AA90U)));
    return target(self, p0);
}

// RVA 0x4AAE0; ?AddFuncDesc@CTypeInfo2@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AAE0U)));
    return target(self, p0, p1);
}

// RVA 0x4B0A0; ?AddImplType@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B0A0U)));
    return target(self, p0, p1);
}

// RVA 0x4B380; ?AddRefTypeInfo@CTypeInfo2@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B380U)));
    return target(self, p0, p1);
}

// RVA 0x4B4A0; ?AddVarDesc@CTypeInfo2@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B4A0U)));
    return target(self, p0, p1);
}

// RVA 0x4B7F8; ?AddressOfModuleFunc@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAUtagFuncDescr@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddressOfModuleFunc(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B7F8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4BB00; ?AllocVardescPredeclared@CTypeInfo2@@QEAAJPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AllocVardescPredeclared(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BB00U)));
    return target(self, p0);
}

// RVA 0x4BB90; ?Bind@CTypeInfo2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BB90U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4BC20; ?BindHname@CTypeInfo2@@QEAAJPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindHname(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, std::uint16_t p3, std::int32_t p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, std::uint16_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BC20U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x4BF88; ?BindHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@HPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindHnameBase(void* self, void* p0, std::int32_t p1, void* p2, std::uint32_t p3, std::uint32_t p4, std::uint16_t p5, std::int32_t p6, void* p7, void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::uint32_t, std::uint32_t, std::uint16_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BF88U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// RVA 0x4C140; ?BindType@CTypeInfo2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C140U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4C170; ?CreateInstance@CTypeInfo2@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C170U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C2A0; ?DefineFuncAsDllEntry@CTypeInfo2@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C4A0; ?DeleteFuncDesc@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteFuncDesc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C4A0U)));
    return target(self, p0);
}

// RVA 0x4C5C0; ?DeleteImplType@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteImplType(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C5C0U)));
    return target(self, p0);
}

// RVA 0x4C6B0; ?DeleteVarDesc@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteVarDesc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C6B0U)));
    return target(self, p0);
}

// RVA 0x4C740; ?DeleteVarDescByMemId@CTypeInfo2@@UEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteVarDescByMemId(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C740U)));
    return target(self, p0);
}

// RVA 0x4C78C; ?EnsureInfoBasesReadable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_EnsureInfoBasesReadable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C78CU)));
    return target(self);
}

// RVA 0x4C7A8; ?EnsureStringsReadable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_EnsureStringsReadable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C7A8U)));
    return target(self);
}

// RVA 0x4C7D0; ?GetAllCustData@CTypeInfo2@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C7D0U)));
    return target(self, p0);
}

// RVA 0x4C820; ?GetAllFuncCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllFuncCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C820U)));
    return target(self, p0, p1);
}

// RVA 0x4C860; ?GetAllImplTypeCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllImplTypeCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C860U)));
    return target(self, p0, p1);
}

// RVA 0x4C8A0; ?GetAllParamCustData@CTypeInfo2@@UEAAJIIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C8A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C900; ?GetAllVarCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllVarCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C900U)));
    return target(self, p0, p1);
}

// RVA 0x4C940; ?GetContainingTypeLib@CTypeInfo2@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C940U)));
    return target(self, p0, p1);
}

// RVA 0x4C990; ?GetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C990U)));
    return target(self, p0, p1);
}

// RVA 0x4CBC0; ?GetDocumentation2@CTypeInfo2@@UEAAJJKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CBC0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4CE30; ?GetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CE30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4CE70; ?GetFuncCustDataInternal@CTypeInfo2@@QEAAJIKIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncCustDataInternal(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CE70U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4D090; ?GetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D090U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4D0C0; ?GetImplTypeCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeCustDataInternal(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D0C0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4D180; ?GetImplTypeFlags@CTypeInfo2@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D180U)));
    return target(self, p0, p1);
}

// RVA 0x4D240; ?GetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D240U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4D2A0; ?GetTypeComp@CTypeInfo2@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D2A0U)));
    return target(self, p0);
}

// RVA 0x4D2E0; ?GetTypeFlags@CTypeInfo2@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeFlags(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D2E0U)));
    return target(self, p0);
}

// RVA 0x4D310; ?GetTypeKind@CTypeInfo2@@UEAAJPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeKind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D310U)));
    return target(self, p0);
}

// RVA 0x4D330; ?GetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D330U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4D360; ?GetVarCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarCustDataInternal(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D360U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4D420; ?GetVarIndexOfMemId@CTypeInfo2@@UEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarIndexOfMemId(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D420U)));
    return target(self, p0, p1);
}

// RVA 0x4D4A0; ?Invalidate@CTypeInfo2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Invalidate(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D4A0U)));
    return target(self);
}

// RVA 0x4D4E8; ?IsNameHname@CTypeInfo2@@QEAAJPEAGKKHPEAPEAUNameEntry@@PEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_IsNameHname(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, std::int32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D4E8U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4D6D0; ?LayOut@CTypeInfo2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D6D0U)));
    return target(self);
}

// RVA 0x4D6EC; ?LookupFuncDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_LookupFuncDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D6ECU)));
    return target(self, p0, p1);
}

// RVA 0x4D720; ?SetAlignment@CTypeInfo2@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D720U)));
    return target(self, p0);
}

// RVA 0x4D7F0; ?SetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D7F0U)));
    return target(self, p0, p1);
}

// RVA 0x4D890; ?SetDocString@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D890U)));
    return target(self, p0);
}

// RVA 0x4D920; ?SetFuncAndParamNames@CTypeInfo2@@UEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D920U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4DB60; ?SetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DB60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4DC90; ?SetFuncDocString@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DC90U)));
    return target(self, p0, p1);
}

// RVA 0x4DDB0; ?SetFuncHelpContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DDB0U)));
    return target(self, p0, p1);
}

// RVA 0x4DEC0; ?SetFuncHelpStringContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncHelpStringContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DEC0U)));
    return target(self, p0, p1);
}

// RVA 0x4DFD0; ?SetGuid@CTypeInfo2@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DFD0U)));
    return target(self, p0);
}

// RVA 0x4E0E0; ?SetHelpContext@CTypeInfo2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E0E0U)));
    return target(self, p0);
}

// RVA 0x4E160; ?SetHelpStringContext@CTypeInfo2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetHelpStringContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E160U)));
    return target(self, p0);
}

// RVA 0x4E1E0; ?SetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E1E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E2D0; ?SetImplTypeFlags@CTypeInfo2@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E2D0U)));
    return target(self, p0, p1);
}

// RVA 0x4E3A0; ?SetName@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E3A0U)));
    return target(self, p0);
}

// RVA 0x4E4C0; ?SetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E4C0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4E600; ?SetTypeDescAlias@CTypeInfo2@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E600U)));
    return target(self, p0);
}

// RVA 0x4E6D0; ?SetTypeFlags@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E6D0U)));
    return target(self, p0);
}

// RVA 0x4E84C; ?SetTypeInfoName@CTypeInfo2@@QEAAXPEAVInfoDef@@KPEAUNameEntry@@@Z; PDB internal.
inline void CTypeInfo2_SetTypeInfoName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E84CU)));
    target(self, p0, p1, p2);
}

// RVA 0x4E8A0; ?SetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E8A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E980; ?SetVarDocString@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E980U)));
    return target(self, p0, p1);
}

// RVA 0x4EA70; ?SetVarHelpContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EA70U)));
    return target(self, p0, p1);
}

// RVA 0x4EB40; ?SetVarHelpStringContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarHelpStringContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EB40U)));
    return target(self, p0, p1);
}

// RVA 0x4EC10; ?SetVarName@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EC10U)));
    return target(self, p0, p1);
}

// RVA 0x4ED30; ?SetVersion@CTypeInfo2@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4ED30U)));
    return target(self, p0, p1);
}

// RVA 0x4EDF0; ?UpdateInfoDefOfName@CTypeInfo2@@QEAAXK@Z; PDB internal.
inline void CTypeInfo2_UpdateInfoDefOfName(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EDF0U)));
    target(self, p0);
}

// RVA 0x4EEA0; ?Bind@CTypeLib2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EEA0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4F3B0; ?BindType@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F3B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4F6F0; ?DeleteTypeInfo@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_DeleteTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F6F0U)));
    return target(self, p0);
}

// RVA 0x4F8AC; ?FindAllNamesSlowly@CTypeLib2@@QEAAJPEAGKKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_FindAllNamesSlowly(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F8ACU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4FAA0; ?FindName@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FAA0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4FCF0; ?GetAllCustData@CTypeLib2@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FCF0U)));
    return target(self, p0);
}

// RVA 0x4FD30; ?GetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD30U)));
    return target(self, p0, p1);
}

// RVA 0x4FD70; ?GetDocumentation2@CTypeLib2@@UEAAJHKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD70U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4FE20; ?GetDocumentation2Helper@CTypeLib2@@QEAAJKKKKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation2Helper(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FE20U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x501D0; ?GetDocumentation@CTypeLib2@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x501D0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x503C8; ?GetHelpFile@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetHelpFile(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x503C8U)));
    return target(self, p0, p1);
}

// RVA 0x50540; ?GetLibStatistics@CTypeLib2@@UEAAJPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetLibStatistics(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50540U)));
    return target(self, p0, p1);
}

// RVA 0x50570; ?GetTypeComp@CTypeLib2@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50570U)));
    return target(self, p0);
}

// RVA 0x505B0; ?IsName@CTypeLib2@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x505B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x50780; ?QueryInterface@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50780U)));
    return target(self, p0, p1);
}

// RVA 0x508B8; ?ReleaseDesc@@YAXPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
inline void global_ReleaseDesc(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x508B8U)));
    target(p0, p1, p2);
}

// RVA 0x50900; ?SaveAllChanges@CTypeLib2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SaveAllChanges(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50900U)));
    return target(self);
}

// RVA 0x50E54; ?SetAFileName@CTypeLib2@@QEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetAFileName(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50E54U)));
    return target(self, p0, p1);
}

// RVA 0x50F20; ?SetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50F20U)));
    return target(self, p0, p1);
}

// RVA 0x50F40; ?SetDocString@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50F40U)));
    return target(self, p0);
}

// RVA 0x50F70; ?SetGuid@CTypeLib2@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50F70U)));
    return target(self, p0);
}

// RVA 0x50FC0; ?SetHelpFileName@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpFileName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50FC0U)));
    return target(self, p0);
}

// RVA 0x50FE0; ?SetHelpStringDll@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpStringDll(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50FE0U)));
    return target(self, p0);
}

// RVA 0x51000; ?SetLcid@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetLcid(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51000U)));
    return target(self, p0);
}

// RVA 0x51080; ?SetLibFlags@CTypeLib2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetLibFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51080U)));
    return target(self, p0);
}

// RVA 0x510A0; ?SetName@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x510A0U)));
    return target(self, p0);
}

// RVA 0x510E0; ?SetVersion@CTypeLib2@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x510E0U)));
    return target(self, p0, p1);
}

// RVA 0x51160; ?UpdateNameBindingInfo@CTypeLib2@@QEAAXKPEAUNameEntry@@@Z; PDB internal.
inline void CTypeLib2_UpdateNameBindingInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51160U)));
    target(self, p0, p1);
}

// RVA 0x51214; ?AllocGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_AllocGuidEntry(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51214U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51348; ?BstrOfHstring@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BstrOfHstring(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51348U)));
    return target(self, p0, p1);
}

// RVA 0x513B0; ?CreateInfoRef@CTypeLib2@@QEAAJPEAUITypeLib@@PEAUITypeInfo@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_CreateInfoRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x513B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x517F8; ?DeleteMemberName@CTypeLib2@@QEAAXK@Z; PDB internal.
inline void CTypeLib2_DeleteMemberName(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x517F8U)));
    target(self, p0);
}

// RVA 0x51828; ?GetPtlibStdole2@CTypeLib2@@QEAAJPEAPEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetPtlibStdole2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51828U)));
    return target(self, p0);
}

// RVA 0x518AC; ?HnameOfBucket@CTypeLib2@@AEBAKPEADII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_HnameOfBucket(const void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(const void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x518ACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x51954; ?HnameOfStrAIfExists@CTypeLib2@@QEBAKPEADPEAI1@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_HnameOfStrAIfExists(const void* self, void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51954U)));
    return target(self, p0, p1, p2);
}

// RVA 0x519F0; ?HnameOfStrAIfExistsWithHashVal@CTypeLib2@@QEAAKPEADKPEAI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_HnameOfStrAIfExistsWithHashVal(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x519F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51A90; ?HnameOfStrW@CTypeLib2@@QEAAJPEAGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HnameOfStrW(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51A90U)));
    return target(self, p0, p1);
}

// RVA 0x51C08; ?HnameOfStrWIfExists@CTypeLib2@@QEAAJPEAGKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HnameOfStrWIfExists(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51C08U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51CA0; ?HstringOfStr@CTypeLib2@@QEAAJPEAGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HstringOfStr(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51CA0U)));
    return target(self, p0, p1);
}

// RVA 0x51E18; ?InitGuidTable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_InitGuidTable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51E18U)));
    return target(self);
}

// RVA 0x51E9C; ?InitNameTable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_InitNameTable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51E9CU)));
    return target(self);
}

// RVA 0x51F90; ?ReadNames@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadNames(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51F90U)));
    return target(self);
}

// RVA 0x51FC8; ?AddElemDescr@ElemInfoTable@@QEAAJIGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddElemDescr(void* self, std::uint32_t p0, std::uint16_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51FC8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x520E0; ?AddFuncDescr@ElemInfoTable@@QEAAJIGHPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddFuncDescr(void* self, std::uint32_t p0, std::uint16_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x520E0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52244; ?AddVarDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52244U)));
    return target(self, p0, p1);
}

// RVA 0x522C4; ?AdjustElemDescrs@ElemInfoTable@@QEAAXKIH@Z; PDB internal.
inline void ElemInfoTable_AdjustElemDescrs(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x522C4U)));
    target(self, p0, p1, p2);
}

// RVA 0x5256C; ?DeleteAllNames@ElemInfoTable@@QEAAXPEAVCTypeLib2@@@Z; PDB internal.
inline void ElemInfoTable_DeleteAllNames(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5256CU)));
    target(self, p0);
}

// RVA 0x525F4; ?DeleteElemDescr@ElemInfoTable@@QEAAXPEAVCTypeLib2@@I@Z; PDB internal.
inline void ElemInfoTable_DeleteElemDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x525F4U)));
    target(self, p0, p1);
}

// RVA 0x52694; ?DeleteFuncDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_DeleteFuncDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52694U)));
    return target(self, p0, p1);
}

// RVA 0x52720; ?DeleteVarDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_DeleteVarDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52720U)));
    return target(self, p0, p1);
}

// RVA 0x52760; ?ExpandFuncDescr@ElemInfoTable@@QEAAJKPEAPEAUtagFuncDescr@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_ExpandFuncDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52760U)));
    return target(self, p0, p1);
}

// RVA 0x5290C; ?ExpandVarDescr@ElemInfoTable@@QEAAJKPEAPEAUtagVarDescr@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_ExpandVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5290CU)));
    return target(self, p0, p1);
}

// RVA 0x529E8; ?GetFuncIndexOfElemInvkind@ElemInfoTable@@QEAAJIIHPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetFuncIndexOfElemInvkind(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x529E8U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52AD4; ?GetFuncIndexOfMemidInvkind@ElemInfoTable@@QEAAJJIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetFuncIndexOfMemidInvkind(void* self, std::int32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52AD4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x52B2C; ?GetVarIndexOfMemid@ElemInfoTable@@QEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetVarIndexOfMemid(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52B2CU)));
    return target(self, p0, p1);
}

// RVA 0x52B70; ?Write@ElemInfoTable32Bit@@QEAAJPEAVCTypeLib2@@PEAVElemInfoTable@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable32Bit_Write(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52B70U)));
    return target(self, p0, p1);
}

// RVA 0x53B40; ?GetBstr@@YAJAEAPEAG0PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetBstr(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53B40U)));
    return target(p0, p1, p2);
}

// RVA 0x57610; ?Div128By96@@YAKPEAK0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_Div128By96(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57610U)));
    return target(p0, p1);
}

// RVA 0x577F0; ?FullDiv64By32@@YAKPEA_KK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_FullDiv64By32(void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x577F0U)));
    return target(p0, p1);
}

// RVA 0x57870; ?ScaleResult@@YAHPEAKHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScaleResult(void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57870U)));
    return target(p0, p1, p2);
}

// RVA 0x57A84; ?SearchScale@@YAHKKH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SearchScale(std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57A84U)));
    return target(p0, p1, p2);
}

// RVA 0x58BAC; ?BRECORD_GetCbRec@@YAXPEAKPEAE0@Z; PDB internal.
inline void global_BRECORD_GetCbRec(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58BACU)));
    target(p0, p1, p2);
}

// RVA 0x5B170; ?wil_details_NtQueryWnfStateData@@YAJPEBU__WIL__WNF_STATE_NAME@@PEBU__WIL__WNF_TYPE_ID@@PEBXPEAKPEAX3@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_NtQueryWnfStateData(const void* p0, const void* p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(const void*, const void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B170U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x5B1F0; ?wil_details_NtUpdateWnfStateData@@YAJPEBU__WIL__WNF_STATE_NAME@@PEBXKPEBU__WIL__WNF_TYPE_ID@@1KK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_NtUpdateWnfStateData(const void* p0, const void* p1, std::uint32_t p2, const void* p3, const void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(const void*, const void*, std::uint32_t, const void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1F0U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x5B328; ?wil_details_StagingConfig_FireNotification@@YAJPEAUwil_details_StagingConfig@@IGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_StagingConfig_FireNotification(void* p0, std::uint32_t p1, std::uint16_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B328U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5B4D4; ?wil_details_StagingConfig_Free@@YAXPEAUwil_details_StagingConfig@@@Z; PDB internal.
inline void global_wil_details_StagingConfig_Free(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B4D4U)));
    target(p0);
}

// RVA 0x5CE38; ?nls_number_to_bstr@@YAJKKPEAGPEAPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_nls_number_to_bstr(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CE38U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x5EEEC; ?AllocInvokeArgs@CDispTypeInfo@@AEAAJIPEAPEAUtagINVOKEARGS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_AllocInvokeArgs(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EEECU)));
    return target(self, p0, p1);
}

// RVA 0x5F080; ?GetDocumentation@CDispTypeInfo@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F080U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5F0F0; ?GetFuncDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F0F0U)));
    return target(self, p0, p1);
}

// RVA 0x5F290; ?GetIDsOfNames@CDispTypeInfo@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F290U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5F3D4; ?GetInvokeArgs@CDispTypeInfo@@AEAAJPEAUtagMETHODDATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagINVOKEARGS@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetInvokeArgs(void* self, void* p0, std::uint16_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F3D4U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5F610; ?GetNames@CDispTypeInfo@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F610U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5F710; ?GetRefTypeInfo@CDispTypeInfo@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F710U)));
    return target(self, p0, p1);
}

// RVA 0x5F760; ?GetRefTypeOfImplType@CDispTypeInfo@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F760U)));
    return target(self, p0, p1);
}

// RVA 0x5F780; ?GetTypeAttr@CDispTypeInfo@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F780U)));
    return target(self, p0);
}

// RVA 0x5F850; ?Invoke@CDispTypeInfo@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F850U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x5FAC0; ?PmdataOfDispid@CDispTypeInfo@@AEAAJJGPEAPEAUtagMETHODDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_PmdataOfDispid(void* self, std::int32_t p0, std::uint16_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FAC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5FB00; ?QueryInterface@CDispTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FB00U)));
    return target(self, p0, p1);
}

// RVA 0x5FB60; ?Release@CDispTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispTypeInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FB60U)));
    return target(self);
}

// RVA 0x5FB90; ?ReleaseFuncDesc@CDispTypeInfo@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FB90U)));
    target(self, p0);
}

// RVA 0x5FBC0; ?ReleaseInvokeArgs@CDispTypeInfo@@AEAAXPEAUtagINVOKEARGS@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseInvokeArgs(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBC0U)));
    target(self, p0);
}

// RVA 0x5FC50; ?ReleaseTypeAttr@CDispTypeInfo@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FC50U)));
    target(self, p0);
}

// RVA 0x5FC64; ?StrICmp@CDispTypeInfo@@QEAAHPEAGH0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_StrICmp(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FC64U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5FD40; ?AddRef@CStdDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDisp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FD40U)));
    return target(self);
}

// RVA 0x5FD58; ?Create@CStdDisp@@SAJPEAUIUnknown@@PEAXPEAUITypeInfo@@PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_Create(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FD58U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5FE30; ?GetIDsOfNames@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetIDsOfNames(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FE30U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5FE90; ?GetTypeInfo@CStdDisp@@UEAAJIKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetTypeInfo(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FE90U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5FED0; ?GetTypeInfoCount@CStdDisp@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FED0U)));
    return target(self, p0);
}

// RVA 0x5FEF0; ?Invoke@CStdDisp@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_Invoke(void* self, std::int32_t p0, const void* p1, std::uint32_t p2, std::uint16_t p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, const void*, std::uint32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FEF0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x5FF70; ?QueryInterface@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FF70U)));
    return target(self, p0, p1);
}

// RVA 0x5FF90; ?QueryInterface@CStdDispUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDispUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FF90U)));
    return target(self, p0, p1);
}

// RVA 0x60010; ?Release@CStdDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDisp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60010U)));
    return target(self);
}

// RVA 0x60030; ?Release@CStdDispUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDispUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60030U)));
    return target(self);
}

// RVA 0x60160; ?Create@COleAutomationPSFactory@@SAPEAUIPSFactoryBuffer@@XZ; PDB internal.
[[nodiscard]] inline void* COleAutomationPSFactory_Create() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60160U)));
    return target();
}

// RVA 0x601A0; ?CreateProxy@COleAutomationPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_CreateProxy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x601A0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x60440; ?CreateStub@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_CreateStub(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60440U)));
    return target(self, p0, p1, p2);
}

// RVA 0x60690; ?QueryInterface@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60690U)));
    return target(self, p0, p1);
}

// RVA 0x606F0; ?Release@COleAutomationPSFactory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t COleAutomationPSFactory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x606F0U)));
    return target(self);
}

// RVA 0x61780; ?ActualSize@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ActualSize(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61780U)));
    return target(self, p0, p1, p2);
}

// RVA 0x61920; ?AddRef@CRecordInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CRecordInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61920U)));
    return target(self);
}

// RVA 0x61EB0; ?CanPack@?$LinearCookieSegManager@$0BN@@@AEAAHAEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__CanPack(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61EB0U)));
    return target(self, p0, p1);
}

// RVA 0x61F08; ?CopyTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAVCRecordInfo@@1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CopyTypeDesc(void* p0, void* p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61F08U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x62170; ?CreateInstance@CStubRecordInfoCF@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62170U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6219C; ?DispUDT@@YAHPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DispUDT(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6219CU)));
    return target(p0);
}

// RVA 0x62370; ?FieldClear@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_FieldClear(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62370U)));
    return target(self, p0, p1, p2);
}

// RVA 0x62570; ?FieldCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_FieldCopy(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62570U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x62820; ?Free@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Free(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62820U)));
    return target(self, p0);
}

// RVA 0x628C0; ?GetField@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetField(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x628C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x62960; ?GetFieldNames@CRecordInfo@@UEAAJPEAKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetFieldNames(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62960U)));
    return target(self, p0, p1);
}

// RVA 0x62A70; ?GetFieldNoCopy@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetFieldNoCopy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62A70U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x62B20; ?GetGuid@CRecordInfo@@UEAAJPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetGuid(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62B20U)));
    return target(self, p0);
}

// RVA 0x62B60; ?GetHRefOfRecordInfo@CRecordInfo@@UEAAJPEAUIRecordInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetHRefOfRecordInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62B60U)));
    return target(self, p0, p1);
}

// RVA 0x62BD0; ?GetName@CRecordInfo@@UEAAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62BD0U)));
    return target(self, p0);
}

// RVA 0x62C20; ?GetRefRecordInfo@CRecordInfo@@UEAAJKPEAPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetRefRecordInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62C20U)));
    return target(self, p0, p1);
}

// RVA 0x62C94; ?GetRpcTypeMarshal@@YAJPEAUITypeInfo@@PEAPEAUITypeMarshal@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRpcTypeMarshal(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62C94U)));
    return target(p0, p1);
}

// RVA 0x62D20; ?GetSize@CRecordInfo@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetSize(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62D20U)));
    return target(self, p0);
}

// RVA 0x62D40; ?GetTypeInfo@CRecordInfo@@UEAAJPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62D40U)));
    return target(self, p0);
}

// RVA 0x62D80; ?GrowByChunk@?$LinearCookieSegManager@$0BN@@@AEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__GrowByChunk(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62D80U)));
    return target(self);
}

// RVA 0x62E50; ?GrowByOne@?$LinearCookieSegManager@$0BN@@@AEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__GrowByOne(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62E50U)));
    return target(self);
}

// RVA 0x62EC0; ?IndexOfField@CRecordInfo@@UEAAJPEBGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IndexOfField(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62EC0U)));
    return target(self, p0, p1);
}

// RVA 0x631B8; ?IsEnum@@YAHPEAUITypeInfo@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsEnum(void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x631B8U)));
    return target(p0, p1);
}

// RVA 0x63250; ?IsMatchingType@CRecordInfo@@UEAAHPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IsMatchingType(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63250U)));
    return target(self, p0);
}

// RVA 0x632B4; ?IsTrusted@CRecordInfo@@SAHPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IsTrusted(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x632B4U)));
    return target(p0);
}

// RVA 0x63338; ?Lookup@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* HashTable_Lookup(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63338U)));
    return target(self, p0);
}

// RVA 0x63420; ?MakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MakeVar(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63420U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x63AA0; ?MakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAPEAUtagSAFEARRAY@@PEAXKPEAUtagVARIANT@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MakeVarNoCopy(void* self, void* p0, void* p1, void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63AA0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x63ED0; ?Marshal@CRecordInfo@@UEAAJPEAXK0KPEAEPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Marshal(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63ED0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x63FA0; ?MarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63FA0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x640C0; ?PutField@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_PutField(void* self, std::uint32_t p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640C0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x64170; ?PutFieldNoCopy@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_PutFieldNoCopy(void* self, std::uint32_t p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64170U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x64220; ?QueryInterface@CRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64220U)));
    return target(self, p0, p1);
}

// RVA 0x64300; ?QueryInterface@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64300U)));
    return target(self, p0, p1);
}

// RVA 0x64350; ?RecordClear@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordClear(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64350U)));
    return target(self, p0);
}

// RVA 0x643E0; ?RecordCopy@CRecordInfo@@UEAAJPEAX0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordCopy(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643E0U)));
    return target(self, p0, p1);
}

// RVA 0x64510; ?RecordCreate@CRecordInfo@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CRecordInfo_RecordCreate(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64510U)));
    return target(self);
}

// RVA 0x64550; ?RecordCreateCopy@CRecordInfo@@UEAAJPEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordCreateCopy(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64550U)));
    return target(self, p0, p1);
}

// RVA 0x64690; ?RecordDestroy@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordDestroy(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64690U)));
    return target(self, p0);
}

// RVA 0x646D0; ?RecordInit@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordInit(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x646D0U)));
    return target(self, p0);
}

// RVA 0x64700; ?Release@CRecordInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CRecordInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64700U)));
    return target(self);
}

// RVA 0x648C0; ?ReleaseTdesc@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ReleaseTdesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x648C0U)));
    return target(self, p0);
}

// RVA 0x64960; ?Remove@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* HashTable_Remove(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64960U)));
    return target(self, p0);
}

// RVA 0x64A18; ?RemoveInd@@YAXPEAUtagVARIANT@@@Z; PDB internal.
inline void global_RemoveInd(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64A18U)));
    target(p0);
}

// RVA 0x64B20; ?Size@CRecordInfo@@UEAAJPEAXK0PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Size(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B20U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x64BE0; ?TakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVar(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64BE0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x65270; ?TakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarNoCopy(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65270U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x656B0; ?TakeVarNoCopyRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarNoCopyRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x656B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x65710; ?TakeVarRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65710U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x65970; ?Unmarshal@CRecordInfo@@UEAAJPEAXKKPEAEPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Unmarshal(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65970U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x65A40; ?UnmarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65A40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x65C24; ?VtTdescToVar@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VtTdescToVar(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65C24U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x68840; ?GetUserInfo@@YAXPEAPEAD@Z; PDB internal.
inline void global_GetUserInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68840U)));
    target(p0);
}

// RVA 0x68970; ?IntOfString@@YAJKPEAGPEAH1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IntOfString(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68970U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x694DC; ?IsIntOverflow@@YAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsIntOverflow(std::int32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x694DCU)));
    return target(p0, p1);
}

// RVA 0x69504; ?IsPrefix@@YAIPEBGI0PEBUtagDATEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_IsPrefix(const void* p0, std::uint32_t p1, const void* p2, const void* p3) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69504U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x69868; ?IsSameUser@@YAHPEAD0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsSameUser(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69868U)));
    return target(p0, p1);
}

// RVA 0x69C88; ?ResizeExtraPool@@YAJPEAUtagDATEINFO@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ResizeExtraPool(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69C88U)));
    return target(p0, p1);
}

// RVA 0x6B90C; ?FormatVarToNum@@YAJPEAUtagVARIANT@@0K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FormatVarToNum(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B90CU)));
    return target(p0, p1, p2);
}

// RVA 0x6BAF8; ?GetMediumDateFormat@@YAXAEAPEAEK@Z; PDB internal.
inline void global_GetMediumDateFormat(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BAF8U)));
    target(p0, p1);
}

// RVA 0x6BBE4; ?GetNlsFormat@@YAXKAEAPEAEK@Z; PDB internal.
inline void global_GetNlsFormat(std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BBE4U)));
    target(p0, p1, p2);
}

// RVA 0x6BDA4; ?ParseFormatString@@YAJPEAGHPEAEHHHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseFormatString(void* p0, std::int32_t p1, void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::int32_t, std::int32_t, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BDA4U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x6CB48; ?TokenizeNumericFormat@@YAJPEAEHHHHHHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TokenizeNumericFormat(void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, std::int32_t p5, std::int32_t p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CB48U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x6F738; ?IsValidDate@@YAJN@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidDate(double p0) {
    using Fn = std::int32_t (*)(double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F738U)));
    return target(p0);
}

// RVA 0x6F88C; ?CacheFuncDescs@CProxUniv@@QEAAJPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_CacheFuncDescs(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F88CU)));
    return target(self, p0);
}

// RVA 0x6FA10; ?CanWeRemoteIt@@YAJPEAUITypeInfo@@PEAPEAU1@PEAGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CanWeRemoteIt(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FA10U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x6FBB0; ?Connect@CPriv@CProxUniv@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FBB0U)));
    return target(self, p0);
}

// RVA 0x6FC10; ?Connect@CStubUniv@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FC10U)));
    return target(self, p0);
}

// RVA 0x6FC70; ?CountRefs@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FC70U)));
    return target(self);
}

// RVA 0x6FC8C; ?Create@CProxUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FC8CU)));
    return target(p0, p1, p2);
}

// RVA 0x6FE44; ?Create@CStubUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FE44U)));
    return target(p0, p1, p2);
}

// RVA 0x6FF20; ?Disconnect@CPriv@CProxUniv@@UEAAXXZ; PDB internal.
inline void CPriv_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FF20U)));
    target(self);
}

// RVA 0x6FF60; ?Disconnect@CStubUniv@@UEAAXXZ; PDB internal.
inline void CStubUniv_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FF60U)));
    target(self);
}

// RVA 0x6FFAC; ?DispatchMethod@CStubUniv@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_DispatchMethod(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FFACU)));
    return target(self, p0);
}

// RVA 0x7041C; ?GetVtableSize@CVtableSizeCache@@SAJAEBU_GUID@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CVtableSizeCache_GetVtableSize(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7041CU)));
    return target(p0, p1);
}

// RVA 0x705D0; ?Invoke@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x705D0U)));
    return target(self, p0, p1);
}

// RVA 0x70730; ?IsIIDSupported@CStubUniv@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubUniv_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70730U)));
    return target(self, p0);
}

// RVA 0x7075C; ?Lookup@CVtableSizeCache@@CAPEAUVtableSize@1@AEBU_GUID@@PEAH@Z; PDB internal.
[[nodiscard]] inline void* CVtableSizeCache_Lookup(const void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7075CU)));
    return target(p0, p1);
}

// RVA 0x707E8; ?PSInit@CProxUniv@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_PSInit(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x707E8U)));
    return target(self);
}

// RVA 0x70960; ?PSInit@CStubUniv@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_PSInit(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70960U)));
    return target(self);
}

// RVA 0x70A70; ?QueryInterface@CPriv@CProxUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70A70U)));
    return target(self, p0, p1);
}

// RVA 0x70B30; ?QueryInterface@CStubUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70B30U)));
    return target(self, p0, p1);
}

// RVA 0x70BC0; ?Release@CPriv@CProxUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPriv_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70BC0U)));
    return target(self);
}

// RVA 0x70BF0; ?Release@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70BF0U)));
    return target(self);
}

// RVA 0x70C50; ?ReleaseMarshalBuffer@CPriv@CProxUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70C50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70C60; ?ReleaseMarshalBuffer@CProxUniv@@QEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70C60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70DB0; ?ReleaseMarshalBuffer@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70DB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7100C; ?TryInvokeCall@@YAJPEAVCProxUniv@@PEAUIStream@@J@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TryInvokeCall(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7100CU)));
    return target(p0, p1, p2);
}

// RVA 0x71060; ?VarVtOfIface@@YAJPEAUITypeInfo@@PEAUtagTYPEATTR@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfIface(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71060U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x710A0; ?VarVtOfTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfTypeDesc(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x710A0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x71268; ?VarVtOfUDT@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfUDT(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71268U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x71960; ?BRECORD_ValidateBuffer@@YAXPEAKPEAEIH@Z; PDB internal.
inline void global_BRECORD_ValidateBuffer(void* p0, void* p1, std::uint32_t p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71960U)));
    target(p0, p1, p2, p3);
}

// RVA 0x71B60; ?SafeArray_RetrieveRecordSize@@YAIPEAKAEAVSafeBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_SafeArray_RetrieveRecordSize(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71B60U)));
    return target(p0, p1, p2);
}

// RVA 0x71D30; ?AddRef@CPDDispImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDDispImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71D30U)));
    return target(self);
}

// RVA 0x71D50; ?Connect@CPDProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71D50U)));
    return target(self, p0);
}

// RVA 0x71DA4; ?Create@CProxDisp@@SAPEAUIUnknown@@PEAU2@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CProxDisp_Create(void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71DA4U)));
    return target(p0, p1);
}

// RVA 0x71E30; ?Disconnect@CPDProxImpl@@UEAAXXZ; PDB internal.
inline void CPDProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71E30U)));
    target(self);
}

// RVA 0x71E70; ?GetIDsOfNames@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetIDsOfNames(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71E70U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x71EB0; ?GetTypeInfo@CPDDispImpl@@UEAAJIKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetTypeInfo(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71EB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71EE0; ?GetTypeInfoCount@CPDDispImpl@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71EE0U)));
    return target(self, p0);
}

// RVA 0x71F00; ?Invoke@CPDDispImpl@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_Invoke(void* self, std::int32_t p0, const void* p1, std::uint32_t p2, std::uint16_t p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, const void*, std::uint32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71F00U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x72A70; ?QueryInterface@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72A70U)));
    return target(self, p0, p1);
}

// RVA 0x72A90; ?QueryInterface@CPDProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72A90U)));
    return target(self, p0, p1);
}

// RVA 0x72AA0; ?QueryInterface@CPDUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72AA0U)));
    return target(self, p0, p1);
}

// RVA 0x72B70; ?Release@CPDDispImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDDispImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72B70U)));
    return target(self);
}

// RVA 0x72B90; ?Release@CPDProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72B90U)));
    return target(self);
}

// RVA 0x72BA0; ?Release@CPDUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72BA0U)));
    return target(self);
}

// RVA 0x72BE0; ?SysKind@CPDDispImpl@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72BE0U)));
    return target(self);
}

// RVA 0x72D00; ?AddRef@CPEVEnumVARIANTImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVEnumVARIANTImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72D00U)));
    return target(self);
}

// RVA 0x72D00; ?AddRef@CPSupErrSupImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrSupImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72D00U)));
    return target(self);
}

// RVA 0x72D00; ?AddRef@CPTITypeInfoImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTITypeInfoImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72D00U)));
    return target(self);
}

// RVA 0x72D20; ?Clone@CPEVEnumVARIANTImpl@@UEAAJPEAPEAUIEnumVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72D20U)));
    return target(self, p0);
}

// RVA 0x72E20; ?Connect@CPEVProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72E20U)));
    return target(self, p0);
}

// RVA 0x72E20; ?Connect@CPSupErrProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72E20U)));
    return target(self, p0);
}

// RVA 0x72E20; ?Connect@CPTIProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72E20U)));
    return target(self, p0);
}

// RVA 0x72E68; ?Create@CProxEnumVARIANT@@SAPEAUIUnknown@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* CProxEnumVARIANT_Create(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72E68U)));
    return target(p0);
}

// RVA 0x72EE0; ?Disconnect@CPEVProxImpl@@UEAAXXZ; PDB internal.
inline void CPEVProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72EE0U)));
    target(self);
}

// RVA 0x72EE0; ?Disconnect@CPSupErrProxImpl@@UEAAXXZ; PDB internal.
inline void CPSupErrProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72EE0U)));
    target(self);
}

// RVA 0x72EE0; ?Disconnect@CPTIProxImpl@@UEAAXXZ; PDB internal.
inline void CPTIProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72EE0U)));
    target(self);
}

// RVA 0x72F20; ?Next@CPEVEnumVARIANTImpl@@UEAAJKPEAUtagVARIANT@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Next(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72F20U)));
    return target(self, p0, p1, p2);
}

// RVA 0x73130; ?QueryInterface@CPEVEnumVARIANTImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73130U)));
    return target(self, p0, p1);
}

// RVA 0x73130; ?QueryInterface@CPSupErrSupImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrSupImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73130U)));
    return target(self, p0, p1);
}

// RVA 0x73130; ?QueryInterface@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73130U)));
    return target(self, p0, p1);
}

// RVA 0x73150; ?QueryInterface@CPEVProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73150U)));
    return target(self, p0, p1);
}

// RVA 0x73160; ?QueryInterface@CPEVUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73160U)));
    return target(self, p0, p1);
}

// RVA 0x73210; ?Release@CPEVEnumVARIANTImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVEnumVARIANTImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73210U)));
    return target(self);
}

// RVA 0x73210; ?Release@CPSupErrSupImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrSupImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73210U)));
    return target(self);
}

// RVA 0x73210; ?Release@CPTITypeInfoImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTITypeInfoImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73210U)));
    return target(self);
}

// RVA 0x73230; ?Release@CPEVProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73230U)));
    return target(self);
}

// RVA 0x73240; ?Release@CPEVUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73240U)));
    return target(self);
}

// RVA 0x732B0; ?Reset@CPEVEnumVARIANTImpl@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Reset(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x732B0U)));
    return target(self);
}

// RVA 0x73380; ?Skip@CPEVEnumVARIANTImpl@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Skip(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73380U)));
    return target(self, p0);
}

// RVA 0x73474; ?Create@CProxTypeInfo@@SAPEAUIUnknown@@PEAU2@H@Z; PDB internal.
[[nodiscard]] inline void* CProxTypeInfo_Create(void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73474U)));
    return target(p0, p1);
}

// RVA 0x73500; ?CreateInstance@CPTITypeInfoImpl@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73500U)));
    return target(self, p0, p1, p2);
}

// RVA 0x73648; ?DoReleaseDanglingParamDesc@@YAXPEAUtagPARAMDESC@@@Z; PDB internal.
inline void global_DoReleaseDanglingParamDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73648U)));
    target(p0);
}

// RVA 0x73680; ?DoReleaseDanglingTypeDesc@@YAXPEAUtagTYPEDESC@@@Z; PDB internal.
inline void global_DoReleaseDanglingTypeDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73680U)));
    target(p0);
}

// RVA 0x73718; ?DoReleaseFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_DoReleaseFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73718U)));
    target(p0);
}

// RVA 0x737AC; ?DoReleaseTypeAttr@@YAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void global_DoReleaseTypeAttr(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x737ACU)));
    target(p0);
}

// RVA 0x737E4; ?DoReleaseVarDesc@@YAXPEAUtagVARDESC@@@Z; PDB internal.
inline void global_DoReleaseVarDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x737E4U)));
    target(p0);
}

// RVA 0x73B00; ?GetAllCustData@CPTITypeInfoImpl@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73B00U)));
    return target(self, p0);
}

// RVA 0x73B50; ?GetAllFuncCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllFuncCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73B50U)));
    return target(self, p0, p1);
}

// RVA 0x73BA0; ?GetAllImplTypeCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllImplTypeCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BA0U)));
    return target(self, p0, p1);
}

// RVA 0x73BF0; ?GetAllParamCustData@CPTITypeInfoImpl@@UEAAJIIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73BF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x73C50; ?GetAllVarCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllVarCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73C50U)));
    return target(self, p0, p1);
}

// RVA 0x73CA0; ?GetContainingTypeLib@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73CA0U)));
    return target(self, p0, p1);
}

// RVA 0x73E20; ?GetCustData@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73E20U)));
    return target(self, p0, p1);
}

// RVA 0x73E6C; ?GetCustDataProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@KPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetCustDataProxy(void* p0, void* p1, const void* p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73E6CU)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x74380; ?GetDocumentation2@CPTITypeInfoImpl@@UEAAJJKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74380U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x743C0; ?GetDocumentation@CPTITypeInfoImpl@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x743C0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x74400; ?GetDocumentationX@CPTITypeInfoImpl@@EEAAJJPEAPEAG0PEAK0KK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentationX(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74400U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x74780; ?GetFuncCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74780U)));
    return target(self, p0, p1, p2);
}

// RVA 0x747E0; ?GetFuncDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x747E0U)));
    return target(self, p0, p1);
}

// RVA 0x74B30; ?GetImplTypeCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74B30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x74B90; ?GetImplTypeFlags@CPTITypeInfoImpl@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74B90U)));
    return target(self, p0, p1);
}

// RVA 0x74D00; ?GetNames@CPTITypeInfoImpl@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74D00U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x74F90; ?GetParamCustData@CPTITypeInfoImpl@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74F90U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x75000; ?GetRefTypeInfo@CPTITypeInfoImpl@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75000U)));
    return target(self, p0, p1);
}

// RVA 0x75140; ?GetRefTypeOfImplType@CPTITypeInfoImpl@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75140U)));
    return target(self, p0, p1);
}

// RVA 0x752B0; ?GetTypeAttr@CPTITypeInfoImpl@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x752B0U)));
    return target(self, p0);
}

// RVA 0x75460; ?GetTypeComp@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75460U)));
    return target(self, p0);
}

// RVA 0x75570; ?GetTypeFlags@CPTITypeInfoImpl@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeFlags(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75570U)));
    return target(self, p0);
}

// RVA 0x756C0; ?GetTypeKind@CPTITypeInfoImpl@@UEAAJPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeKind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x756C0U)));
    return target(self, p0);
}

// RVA 0x75810; ?GetVarCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75810U)));
    return target(self, p0, p1, p2);
}

// RVA 0x75870; ?GetVarDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75870U)));
    return target(self, p0, p1);
}

// RVA 0x75A30; ?GetVarIndexOfMemId@CPTITypeInfoImpl@@UEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarIndexOfMemId(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75A30U)));
    return target(self, p0, p1);
}

// RVA 0x75BA4; ?GetVariantProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@K1PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetVariantProxy(void* p0, void* p1, const void* p2, void* p3, std::uint32_t p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75BA4U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x75FF0; ?QueryInterface@CPTIProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75FF0U)));
    return target(self, p0, p1);
}

// RVA 0x76000; ?QueryInterface@CPTIUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76000U)));
    return target(self, p0, p1);
}

// RVA 0x760E0; ?Release@CPTIProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x760E0U)));
    return target(self);
}

// RVA 0x760F0; ?Release@CPTIUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x760F0U)));
    return target(self);
}

// RVA 0x76160; ?ReleaseFuncDesc@CPTITypeInfoImpl@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76160U)));
    target(self, p0);
}

// RVA 0x76170; ?ReleaseTypeAttr@CPTITypeInfoImpl@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76170U)));
    target(self, p0);
}

// RVA 0x76180; ?ReleaseVarDesc@CPTITypeInfoImpl@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76180U)));
    target(self, p0);
}

// RVA 0x76930; ?AddRef@CPTCompTypeCompImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompTypeCompImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76930U)));
    return target(self);
}

// RVA 0x76930; ?AddRef@CPTLibTypeLibImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76930U)));
    return target(self);
}

// RVA 0x76950; ?Connect@CPTLibProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76950U)));
    return target(self, p0);
}

// RVA 0x769A4; ?Create@CProxTypeLib@@SAPEAUIUnknown@@PEAU2@H@Z; PDB internal.
[[nodiscard]] inline void* CProxTypeLib_Create(void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x769A4U)));
    return target(p0, p1);
}

// RVA 0x76A30; ?Disconnect@CPTCompProxImpl@@UEAAXXZ; PDB internal.
inline void CPTCompProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76A30U)));
    target(self);
}

// RVA 0x76A30; ?Disconnect@CPTLibProxImpl@@UEAAXXZ; PDB internal.
inline void CPTLibProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76A30U)));
    target(self);
}

// RVA 0x76A68; ?DoGetTypeInfoCount@CPTLibTypeLibImpl@@QEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_DoGetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76A68U)));
    return target(self, p0);
}

// RVA 0x76B80; ?FindName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76B80U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x76ED0; ?GetAllCustData@CPTLibTypeLibImpl@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76ED0U)));
    return target(self, p0);
}

// RVA 0x76F20; ?GetCustData@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76F20U)));
    return target(self, p0, p1);
}

// RVA 0x76F70; ?GetDocumentation2@CPTLibTypeLibImpl@@UEAAJHKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76F70U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x76FB0; ?GetDocumentation@CPTLibTypeLibImpl@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76FB0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x76FF0; ?GetDocumentationX@CPTLibTypeLibImpl@@EEAAJHPEAPEAG0PEAK0KK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentationX(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76FF0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x773A0; ?GetLibAttr@CPTLibTypeLibImpl@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x773A0U)));
    return target(self, p0);
}

// RVA 0x774F0; ?GetLibStatistics@CPTLibTypeLibImpl@@UEAAJPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetLibStatistics(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x774F0U)));
    return target(self, p0, p1);
}

// RVA 0x77690; ?GetTypeComp@CPTLibTypeLibImpl@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77690U)));
    return target(self, p0);
}

// RVA 0x777A0; ?GetTypeInfo@CPTLibTypeLibImpl@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x777A0U)));
    return target(self, p0, p1);
}

// RVA 0x778E0; ?GetTypeInfoCount@CPTLibTypeLibImpl@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x778E0U)));
    return target(self);
}

// RVA 0x77910; ?GetTypeInfoOfGuid@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77910U)));
    return target(self, p0, p1);
}

// RVA 0x77A50; ?GetTypeInfoType@CPTLibTypeLibImpl@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77A50U)));
    return target(self, p0, p1);
}

// RVA 0x77BC0; ?IsName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77BC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x77DE0; ?QueryInterface@CPTLibProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77DE0U)));
    return target(self, p0, p1);
}

// RVA 0x77DF0; ?QueryInterface@CPTCompTypeCompImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77DF0U)));
    return target(self, p0, p1);
}

// RVA 0x77DF0; ?QueryInterface@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77DF0U)));
    return target(self, p0, p1);
}

// RVA 0x77E10; ?QueryInterface@CPTLibUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77E10U)));
    return target(self, p0, p1);
}

// RVA 0x77EF0; ?ReadLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ReadLibAttr(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77EF0U)));
    return target(p0, p1);
}

// RVA 0x78070; ?Release@CPTLibProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78070U)));
    return target(self);
}

// RVA 0x78080; ?Release@CPTCompTypeCompImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompTypeCompImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78080U)));
    return target(self);
}

// RVA 0x78080; ?Release@CPTLibTypeLibImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78080U)));
    return target(self);
}

// RVA 0x780A0; ?Release@CPTLibUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x780A0U)));
    return target(self);
}

// RVA 0x78110; ?ReleaseTLibAttr@CPTLibTypeLibImpl@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void CPTLibTypeLibImpl_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78110U)));
    target(self, p0);
}

// RVA 0x78134; ?SysKind@CPTLibTypeLibImpl@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78134U)));
    return target(self);
}

// RVA 0x7827C; ?WriteLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_WriteLibAttr(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7827CU)));
    return target(p0, p1);
}

// RVA 0x78370; ?Bind@CPTCompTypeCompImpl@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78370U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x78650; ?BindType@CPTCompTypeCompImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78650U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x78830; ?Connect@CPTCompProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78830U)));
    return target(self, p0);
}

// RVA 0x78884; ?Create@CProxTypeComp@@SAPEAUIUnknown@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* CProxTypeComp_Create(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78884U)));
    return target(p0);
}

// RVA 0x78900; ?QueryInterface@CPTCompProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78900U)));
    return target(self, p0, p1);
}

// RVA 0x78910; ?QueryInterface@CPTCompUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78910U)));
    return target(self, p0, p1);
}

// RVA 0x789B0; ?Release@CPTCompProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x789B0U)));
    return target(self);
}

// RVA 0x789C0; ?Release@CPTCompUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x789C0U)));
    return target(self);
}

// RVA 0x78A2C; ?SysKind@CPTCompTypeCompImpl@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A2CU)));
    return target(self);
}

// RVA 0x78B74; ?Create@CProxSupportErrorInfo@@SAPEAUIUnknown@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* CProxSupportErrorInfo_Create(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78B74U)));
    return target(p0);
}

// RVA 0x78BE0; ?InterfaceSupportsErrorInfo@CPSupErrSupImpl@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrSupImpl_InterfaceSupportsErrorInfo(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78BE0U)));
    return target(self, p0);
}

// RVA 0x78D10; ?QueryInterface@CPSupErrProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78D10U)));
    return target(self, p0, p1);
}

// RVA 0x78D20; ?QueryInterface@CPSupErrUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78D20U)));
    return target(self, p0, p1);
}

// RVA 0x78DD0; ?Release@CPSupErrProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78DD0U)));
    return target(self);
}

// RVA 0x78DE0; ?Release@CPSupErrUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78DE0U)));
    return target(self);
}

// RVA 0x78E50; ?Connect@CStubDisp@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78E50U)));
    return target(self, p0);
}

// RVA 0x78EB0; ?CountRefs@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78EB0U)));
    return target(self);
}

// RVA 0x78EB0; ?CountRefs@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78EB0U)));
    return target(self);
}

// RVA 0x78EB0; ?CountRefs@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78EB0U)));
    return target(self);
}

// RVA 0x78EB0; ?CountRefs@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78EB0U)));
    return target(self);
}

// RVA 0x78EB0; ?CountRefs@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78EB0U)));
    return target(self);
}

// RVA 0x78EB0; ?CountRefs@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78EB0U)));
    return target(self);
}

// RVA 0x78ECC; ?Create@CStubDisp@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78ECCU)));
    return target(p0, p1, p2);
}

// RVA 0x78F60; ?Disconnect@CStubDisp@@UEAAXXZ; PDB internal.
inline void CStubDisp_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78F60U)));
    target(self);
}

// RVA 0x78F60; ?Disconnect@CStubEnumVARIANT@@UEAAXXZ; PDB internal.
inline void CStubEnumVARIANT_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78F60U)));
    target(self);
}

// RVA 0x78F60; ?Disconnect@CStubSupportErrorInfo@@UEAAXXZ; PDB internal.
inline void CStubSupportErrorInfo_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78F60U)));
    target(self);
}

// RVA 0x78F60; ?Disconnect@CStubTypeComp@@UEAAXXZ; PDB internal.
inline void CStubTypeComp_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78F60U)));
    target(self);
}

// RVA 0x78F60; ?Disconnect@CStubTypeInfo@@UEAAXXZ; PDB internal.
inline void CStubTypeInfo_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78F60U)));
    target(self);
}

// RVA 0x78F60; ?Disconnect@CStubTypeLib@@UEAAXXZ; PDB internal.
inline void CStubTypeLib_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78F60U)));
    target(self);
}

// RVA 0x79000; ?Invoke@CStubDisp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79000U)));
    return target(self, p0, p1);
}

// RVA 0x79100; ?IsIIDSupported@CStubDisp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubDisp_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79100U)));
    return target(self, p0);
}

// RVA 0x79130; ?QueryInterface@CStubDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79130U)));
    return target(self, p0, p1);
}

// RVA 0x79130; ?QueryInterface@CStubEnumVARIANT@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79130U)));
    return target(self, p0, p1);
}

// RVA 0x79130; ?QueryInterface@CStubSupportErrorInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79130U)));
    return target(self, p0, p1);
}

// RVA 0x79130; ?QueryInterface@CStubTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79130U)));
    return target(self, p0, p1);
}

// RVA 0x79130; ?QueryInterface@CStubTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79130U)));
    return target(self, p0, p1);
}

// RVA 0x79130; ?QueryInterface@CStubTypeLib@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79130U)));
    return target(self, p0, p1);
}

// RVA 0x79190; ?Release@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79190U)));
    return target(self);
}

// RVA 0x791DC; ?StubGetIDsOfNames@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetIDsOfNames(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x791DCU)));
    return target(p0, p1);
}

// RVA 0x79680; ?StubGetTypeInfo@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetTypeInfo(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79680U)));
    return target(p0, p1);
}

// RVA 0x7979C; ?StubGetTypeInfoCount@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetTypeInfoCount(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7979CU)));
    return target(p0, p1);
}

// RVA 0x7981C; ?StubInvoke@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubInvoke(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7981CU)));
    return target(p0, p1);
}

// RVA 0x79D70; ?Connect@CStubEnumVARIANT@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79D70U)));
    return target(self, p0);
}

// RVA 0x79DC8; ?Create@CStubEnumVARIANT@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79DC8U)));
    return target(p0, p1);
}

// RVA 0x7A1A0; ?Invoke@CStubEnumVARIANT@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A1A0U)));
    return target(self, p0, p1);
}

// RVA 0x7A2B0; ?IsIIDSupported@CStubEnumVARIANT@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubEnumVARIANT_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A2B0U)));
    return target(self, p0);
}

// RVA 0x7A2E0; ?Release@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A2E0U)));
    return target(self);
}

// RVA 0x7A330; ?Connect@CStubTypeInfo@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A330U)));
    return target(self, p0);
}

// RVA 0x7A398; ?Create@CStubTypeInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Create(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A398U)));
    return target(p0, p1, p2);
}

// RVA 0x7A428; ?CreateInstance@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_CreateInstance(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A428U)));
    return target(self);
}

// RVA 0x7A530; ?GetContainingTypeLib@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetContainingTypeLib(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A530U)));
    return target(self);
}

// RVA 0x7A5F4; ?GetCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A5F4U)));
    return target(self);
}

// RVA 0x7A70C; ?GetCustDataStub@CStubTypeInfo@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetCustDataStub(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A70CU)));
    return target(self, p0);
}

// RVA 0x7A9B0; ?GetDllEntry@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetDllEntry(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A9B0U)));
    return target(self);
}

// RVA 0x7AB94; ?GetDocumentation@CStubTypeInfo@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetDocumentation(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AB94U)));
    return target(self, p0);
}

// RVA 0x7AE50; ?GetFuncCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AE50U)));
    return target(self);
}

// RVA 0x7AFA8; ?GetFuncDesc@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncDesc(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AFA8U)));
    return target(self);
}

// RVA 0x7B0E8; ?GetFuncIndexOfMemId@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncIndexOfMemId(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B0E8U)));
    return target(self);
}

// RVA 0x7B1EC; ?GetImplTypeCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetImplTypeCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B1ECU)));
    return target(self);
}

// RVA 0x7B344; ?GetImplTypeFlags@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetImplTypeFlags(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B344U)));
    return target(self);
}

// RVA 0x7B408; ?GetNames@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetNames(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B408U)));
    return target(self);
}

// RVA 0x7B628; ?GetParamCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetParamCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B628U)));
    return target(self);
}

// RVA 0x7B7C8; ?GetRefTypeInfo@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetRefTypeInfo(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B7C8U)));
    return target(self);
}

// RVA 0x7B8A4; ?GetRefTypeOfImplType@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetRefTypeOfImplType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B8A4U)));
    return target(self);
}

// RVA 0x7B960; ?GetTypeAttr@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeAttr(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B960U)));
    return target(self);
}

// RVA 0x7BA64; ?GetTypeComp@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeComp(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BA64U)));
    return target(self);
}

// RVA 0x7BAFC; ?GetTypeFlags@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeFlags(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BAFCU)));
    return target(self);
}

// RVA 0x7BB74; ?GetTypeKind@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BB74U)));
    return target(self);
}

// RVA 0x7BBF4; ?GetVarCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BBF4U)));
    return target(self);
}

// RVA 0x7BD4C; ?GetVarDesc@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarDesc(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BD4CU)));
    return target(self);
}

// RVA 0x7BE8C; ?GetVarIndexOfMemId@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarIndexOfMemId(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BE8CU)));
    return target(self);
}

// RVA 0x7BF60; ?Invoke@CStubTypeInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BF60U)));
    return target(self, p0, p1);
}

// RVA 0x7C1C0; ?IsIIDSupported@CStubTypeInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeInfo_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C1C0U)));
    return target(self, p0);
}

// RVA 0x7C220; ?Release@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C220U)));
    return target(self);
}

// RVA 0x7C270; ?Connect@CStubTypeLib@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C270U)));
    return target(self, p0);
}

// RVA 0x7C2D8; ?Create@CStubTypeLib@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Create(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C2D8U)));
    return target(p0, p1, p2);
}

// RVA 0x7C36C; ?FindName@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_FindName(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C36CU)));
    return target(self);
}

// RVA 0x7C604; ?GetAllCustData@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetAllCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C604U)));
    return target(self);
}

// RVA 0x7C708; ?GetCustData@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C708U)));
    return target(self);
}

// RVA 0x7C824; ?GetDocumentation@CStubTypeLib@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetDocumentation(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C824U)));
    return target(self, p0);
}

// RVA 0x7CB28; ?GetLibAttr@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetLibAttr(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CB28U)));
    return target(self);
}

// RVA 0x7CBC0; ?GetLibStatistics@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetLibStatistics(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CBC0U)));
    return target(self);
}

// RVA 0x7CC70; ?GetTypeComp@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeComp(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CC70U)));
    return target(self);
}

// RVA 0x7CD0C; ?GetTypeInfo@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfo(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CD0CU)));
    return target(self);
}

// RVA 0x7CDDC; ?GetTypeInfoCount@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfoCount(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CDDCU)));
    return target(self);
}

// RVA 0x7CE2C; ?GetTypeInfoOfGuid@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfoOfGuid(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CE2CU)));
    return target(self);
}

// RVA 0x7CF28; ?GetTypeInfoType@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfoType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CF28U)));
    return target(self);
}

// RVA 0x7CFF0; ?Invoke@CStubTypeLib@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CFF0U)));
    return target(self, p0, p1);
}

// RVA 0x7D180; ?IsIIDSupported@CStubTypeLib@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeLib_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D180U)));
    return target(self, p0);
}

// RVA 0x7D1D4; ?IsName@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_IsName(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D1D4U)));
    return target(self);
}

// RVA 0x7D2F0; ?Release@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D2F0U)));
    return target(self);
}

// RVA 0x7D33C; ?SysKind@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D33CU)));
    return target(self);
}

// RVA 0x7D33C; ?SysKind@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D33CU)));
    return target(self);
}

// RVA 0x7D3D4; ?Bind@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Bind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D3D4U)));
    return target(self);
}

// RVA 0x7D620; ?BindType@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_BindType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D620U)));
    return target(self);
}

// RVA 0x7D740; ?Connect@CStubTypeComp@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D740U)));
    return target(self, p0);
}

// RVA 0x7D798; ?Create@CStubTypeComp@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D798U)));
    return target(p0, p1);
}

// RVA 0x7D820; ?Invoke@CStubTypeComp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D820U)));
    return target(self, p0, p1);
}

// RVA 0x7D8F0; ?IsIIDSupported@CStubTypeComp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeComp_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D8F0U)));
    return target(self, p0);
}

// RVA 0x7D920; ?Release@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D920U)));
    return target(self);
}

// RVA 0x7D970; ?Connect@CStubSupportErrorInfo@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D970U)));
    return target(self, p0);
}

// RVA 0x7D9C8; ?Create@CStubSupportErrorInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D9C8U)));
    return target(p0, p1);
}

// RVA 0x7DB40; ?Invoke@CStubSupportErrorInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DB40U)));
    return target(self, p0, p1);
}

// RVA 0x7DBF0; ?IsIIDSupported@CStubSupportErrorInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubSupportErrorInfo_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DBF0U)));
    return target(self, p0);
}

// RVA 0x7DC20; ?Release@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DC20U)));
    return target(self);
}

// RVA 0x7E2B0; ?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E2B0U)));
    return target(self, p0);
}

// RVA 0x7E320; ?CountRefs@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E320U)));
    return target(self);
}

// RVA 0x7E380; ?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E380U)));
    return target(self, p0);
}

// RVA 0x7E3B0; ?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z; PDB internal.
inline void CStubWrapper_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E3B0U)));
    target(self, p0);
}

// RVA 0x7E3E0; ?Invoke@CDispStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E3E0U)));
    return target(self, p0, p1);
}

// RVA 0x7E5B0; ?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubWrapper_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E5B0U)));
    return target(self, p0);
}

// RVA 0x7E5F0; ?QueryInterface@CDispWrapper@CDispStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E5F0U)));
    return target(self, p0, p1);
}

// RVA 0x7E640; ?Release@CDispWrapper@CDispStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E640U)));
    return target(self);
}

// RVA 0x8AB78; ?DispUnmarshalInterfaceAndRelease@@YAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DispUnmarshalInterfaceAndRelease(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8AB78U)));
    return target(p0);
}

// RVA 0x8D020; ?Win16ScodeFromWin32Scode@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_Win16ScodeFromWin32Scode(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D020U)));
    return target(p0);
}

// RVA 0x8D0B8; ?Win32ScodeFromWin16Scode@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_Win32ScodeFromWin16Scode(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D0B8U)));
    return target(p0);
}

// RVA 0x8D340; ?Call@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Call(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D340U)));
    return target(self);
}

// RVA 0x8D3F0; ?QueryInterface@CStreamOnBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D3F0U)));
    return target(self, p0, p1);
}

// RVA 0x8D450; ?Read@CStreamOnBuffer@@UEAAJPEAXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Read(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D450U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8D4D0; ?Release@CStreamOnBuffer@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStreamOnBuffer_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D4D0U)));
    return target(self);
}

// RVA 0x8D520; ?ResetBuffer@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_ResetBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D520U)));
    return target(self);
}

// RVA 0x8D5A0; ?ResizeBuffer@CStreamOnBuffer@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_ResizeBuffer(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D5A0U)));
    return target(self, p0);
}

// RVA 0x8D630; ?RewindBuffer@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_RewindBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D630U)));
    return target(self);
}

// RVA 0x8D6D0; ?Write@CStreamOnBuffer@@UEAAJPEBXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Write(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D6D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8D78C; ?GetPrimaryInterface@@YAJPEAUITypeInfo@@PEAPEAU1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetPrimaryInterface(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D78CU)));
    return target(p0, p1);
}

// RVA 0x8E248; ?AtlThrowImpl@ATL@@YAXJ@Z; PDB internal.
inline void ATL_AtlThrowImpl(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E248U)));
    target(self, p0);
}

// RVA 0x8E270; ?Increment@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAJPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Increment(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E270U)));
    return target(self, p0);
}

// RVA 0x8E3DC; ?Increment@?$RefCountMap@PEAX@@QEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Increment(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E3DCU)));
    return target(self, p0);
}

// RVA 0x8EC38; ?GetTokenElevationType@@YAJPEAXPEAW4_TOKEN_ELEVATION_TYPE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTokenElevationType(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EC38U)));
    return target(p0, p1);
}

// RVA 0x8EC8C; ?IsUserHiveOK@@YAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUserHiveOK(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EC8CU)));
    return target(p0);
}

// RVA 0x8ED14; ?IsUserHiveOK@@YAJPEAXPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUserHiveOK_2(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8ED14U)));
    return target(p0, p1);
}

// RVA 0x8EDCC; ?OpenLongFileA@@YAHPEBDPEAU_OFLONGSTRUCTA@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenLongFileA(const void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EDCCU)));
    return target(p0, p1, p2);
}

// RVA 0x8EFEC; ?OpenLongFileW@@YAHPEBGPEAU_OFLONGSTRUCTW@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenLongFileW(const void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EFECU)));
    return target(p0, p1, p2);
}

// RVA 0x8F130; ?Advise@GEN_CONNECTIONPOINT@@UEAAJPEAUIUnknown@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_Advise(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F130U)));
    return target(self, p0, p1);
}

// RVA 0x8F214; ?Create@GDTINFO_CP@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* GDTINFO_CP_Create() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F214U)));
    return target();
}

// RVA 0x8F260; ?EnumConnectionPoints@GEN_CPCONTAINER@@UEAAJPEAPEAUIEnumConnectionPoints@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_EnumConnectionPoints(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F260U)));
    return target(self, p0);
}

// RVA 0x8F260; ?EnumConnections@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIEnumConnections@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_EnumConnections(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F260U)));
    return target(self, p0);
}

// RVA 0x8F280; ?FindConnectionPoint@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAUIConnectionPoint@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_FindConnectionPoint(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F280U)));
    return target(self, p0, p1);
}

// RVA 0x8F2F0; ?GetConnectionInterface@GEN_CONNECTIONPOINT@@UEAAJPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_GetConnectionInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F2F0U)));
    return target(self, p0);
}

// RVA 0x8F310; ?GetConnectionPointContainer@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIConnectionPointContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_GetConnectionPointContainer(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F310U)));
    return target(self, p0);
}

// RVA 0x8F344; ?Init@GEN_CONNECTIONPOINT@@QEAAJPEAVGEN_CPCONTAINER@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_Init(void* self, void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F344U)));
    return target(self, p0, p1);
}

// RVA 0x8F430; ?QueryInterface@GEN_CONNECTIONPOINT@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F430U)));
    return target(self, p0, p1);
}

// RVA 0x8F4C0; ?QueryInterface@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F4C0U)));
    return target(self, p0, p1);
}

// RVA 0x8F540; ?Release@GEN_CONNECTIONPOINT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CONNECTIONPOINT_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F540U)));
    return target(self);
}

// RVA 0x8F620; ?Release@GEN_CPCONTAINER@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CPCONTAINER_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F620U)));
    return target(self);
}

// RVA 0x8F648; ?RemoveConnectionPoint@GEN_CPCONTAINER@@QEAAJPEAVGEN_CONNECTIONPOINT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_RemoveConnectionPoint(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F648U)));
    return target(self, p0);
}

// RVA 0x8F700; ?Unadvise@GEN_CONNECTIONPOINT@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_Unadvise(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F700U)));
    return target(self, p0);
}

// RVA 0x90150; ?InvokeProxyPreCheck@@YAJPEAKPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAIPEAPEAIPEAPEAU2@5@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InvokeProxyPreCheck(void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x90150U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x902C0; ?InvokeStubPostCheck@@YAJJPEAUtagDISPPARAMS@@PEAUtagEXCEPINFO@@PEAGIPEAIPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InvokeStubPostCheck(std::int32_t p0, void* p1, void* p2, void* p3, std::uint32_t p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(std::int32_t, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x902C0U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x903AC; ?InvokeStubPreCheck@@YAJPEAUtagDISPPARAMS@@PEAPEAGKPEAPEAUtagVARIANT@@PEAPEAUtagEXCEPINFO@@PEAPEAIIPEAIPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InvokeStubPreCheck(void* p0, void* p1, std::uint32_t p2, void* p3, void* p4, void* p5, std::uint32_t p6, void* p7, void* p8) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x903ACU)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x904EC; ?SecureFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_SecureFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x904ECU)));
    target(p0);
}

} // namespace windissect_calls
