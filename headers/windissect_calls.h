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
if (live_timestamp != 3705244040U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "d56311bc5d2ceada55d6b474633d9b447ff703fef9fcec791cead4b36b1772b7"; }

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

// RVA 0x4D30; ?Invoke@CStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D30U)));
    return target(self, p0, p1);
}

// RVA 0x5340; ?GetNumInfo@@YAJKKPEAPEAUtagNUMINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetNumInfo(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5340U)));
    return target(p0, p1, p2);
}

// RVA 0x555C; ?fnDblPower10@@YANH@Z; PDB internal.
[[nodiscard]] inline double global_fnDblPower10(std::int32_t p0) {
    using Fn = double (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x555CU)));
    return target(p0);
}

// RVA 0x5D0C; ?SafeArray_ValidateBuffer@@YAXPEAKPEAEPEBUtagSAFEARRAY@@H@Z; PDB internal.
inline void global_SafeArray_ValidateBuffer(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D0CU)));
    target(p0, p1, p2, p3);
}

// RVA 0x60C0; ??$Read@I@SafeBuffer@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SafeBuffer_Read_unsigned_int(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60C0U)));
    return target(self);
}

// RVA 0x60F0; ?Mul@SafeBuffer@@QEAAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t SafeBuffer_Mul(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60F0U)));
    return target(self, p0, p1);
}

// RVA 0x6164; ??$Read@G@SafeBuffer@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t SafeBuffer_Read_unsigned_short(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6164U)));
    return target(self);
}

// RVA 0x6194; ?SafeArray_ValidateVt@@YAXAEAVSafeBuffer@@GG@Z; PDB internal.
inline void global_SafeArray_ValidateVt(void* p0, std::uint16_t p1, std::uint16_t p2) {
    using Fn = void (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6194U)));
    target(p0, p1, p2);
}

// RVA 0x620C; ?ShieldActivated@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_ShieldActivated() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x620CU)));
    return target();
}

// RVA 0x6C88; ?DpMul@@YAXAEAUDBLPREC@@0@Z; PDB internal.
inline void global_DpMul(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C88U)));
    target(p0, p1);
}

// RVA 0x6F78; ?Init@CNumInfo@@AEAAJKKPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CNumInfo_Init(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F78U)));
    return target(self, p0, p1, p2);
}

// RVA 0x746C; ?GETOADIGIT@@YAHKG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GETOADIGIT(std::uint32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x746CU)));
    return target(p0, p1);
}

// RVA 0x7638; ?LookupVarDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_LookupVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7638U)));
    return target(self, p0, p1);
}

// RVA 0x7670; ?GetVarDesc@CTypeInfo2@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7670U)));
    return target(self, p0, p1);
}

// RVA 0x7854; ?Create@CNumInfo@@SAJKKPEAPEAV1@PEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CNumInfo_Create(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7854U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x79F0; ?ISOADIGIT@@YAHKG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ISOADIGIT(std::uint32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79F0U)));
    return target(p0, p1);
}

// RVA 0x7BE0; ?GetTypeAttr@CTypeInfo2@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BE0U)));
    return target(self, p0);
}

// RVA 0x7DC0; ?MulPower10@@YAJPEANNH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_MulPower10(void* p0, double p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DC0U)));
    return target(p0, p1, p2);
}

// RVA 0x9BA0; ?Invoke@CTypeInfo2@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9BA0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0xA9F0; ?GetInvokeArgs@CTypeInfo2@@QEAAJPEAUtagFuncDescr@@PEAVInfoDef@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetInvokeArgs(void* self, void* p0, void* p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t, void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA9F0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0xB310; ?_SafeArrayReleaseData@@YAXPEAX_NK@Z; PDB internal.
inline void global__SafeArrayReleaseData(void* p0, bool p1, std::uint32_t p2) {
    using Fn = void (*)(void*, bool, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB310U)));
    target(p0, p1, p2);
}

// RVA 0xB620; ?_SafeArrayDestroyData@@YAJPEAUtagSAFEARRAY@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__SafeArrayDestroyData(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB620U)));
    return target(p0, p1);
}

// RVA 0xB890; ?_SafeArrayReleaseDescriptor@@YAXPEAUtagSAFEARRAY@@_NK@Z; PDB internal.
inline void global__SafeArrayReleaseDescriptor(void* p0, bool p1, std::uint32_t p2) {
    using Fn = void (*)(void*, bool, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB890U)));
    target(p0, p1, p2);
}

// RVA 0xB910; ?ReleaseResources@@YAXPEAUtagSAFEARRAY@@PEAXKGK@Z; PDB internal.
inline void global_ReleaseResources(void* p0, void* p1, std::uint32_t p2, std::uint16_t p3, std::uint32_t p4) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint16_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xB910U)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0xDB30; ?AllocCachedMem@APP_DATA@@QEAAPEAXK@Z; PDB internal.
[[nodiscard]] inline void* APP_DATA_AllocCachedMem(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDB30U)));
    return target(self, p0);
}

// RVA 0xDD50; ?_SafeArrayFreeData@@YAXPEAX@Z; PDB internal.
inline void global__SafeArrayFreeData(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDD50U)));
    target(p0);
}

// RVA 0xDDA0; ?GetMalloc@@YAJPEAPEAUIMalloc@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetMalloc(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDDA0U)));
    return target(p0);
}

// RVA 0xDE00; ?GetAppData@@YAJPEAPEAUAPP_DATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAppData(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDE00U)));
    return target(p0);
}

// RVA 0xDE80; ?SysFreeStringImpl@@YAXPEAG@Z; PDB internal.
inline void global_SysFreeStringImpl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDE80U)));
    target(p0);
}

// RVA 0xDFB0; ?FreeCachedMem@APP_DATA@@QEAAXPEAXK@Z; PDB internal.
inline void APP_DATA_FreeCachedMem(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDFB0U)));
    target(self, p0, p1);
}

// RVA 0xE0D0; ?ULongAdd@@YAJKKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ULongAdd(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE0D0U)));
    return target(p0, p1, p2);
}

// RVA 0xE0F0; ?IsLegalVartype@@YAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsLegalVartype(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE0F0U)));
    return target(p0);
}

// RVA 0xE140; ?SafeArraySize3@@YAKGKPEAUtagSAFEARRAYBOUND@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_SafeArraySize3(std::uint16_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(std::uint16_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE140U)));
    return target(p0, p1, p2);
}

// RVA 0xE1A0; ?SafeArrayElementSizeFeatures@@YAJGPEAG0PEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeArrayElementSizeFeatures(std::uint16_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE1A0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xE2A0; ?_SafeArrayDestroy@@YAJPEAUtagSAFEARRAY@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__SafeArrayDestroy(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE2A0U)));
    return target(p0, p1);
}

// RVA 0xE9C0; ?Map32To64@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Map32To64(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xE9C0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0xFA00; ?Read@ElemInfoTable@@QEAAJPEAVCTypeLib2@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_Read(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xFA00U)));
    return target(self, p0, p1);
}

// RVA 0x10730; ?SetReadWriteFlags@HEAP@@QEAAXPEAVCTypeLib2@@@Z; PDB internal.
inline void HEAP_SetReadWriteFlags(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10730U)));
    target(self, p0);
}

// RVA 0x10770; ?ReadBytes@CTypeLib2@@QEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadBytes(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10770U)));
    return target(self, p0, p1);
}

// RVA 0x107E0; ?ReadHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_ReadHeap(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x107E0U)));
    return target(self, p0);
}

// RVA 0x10A00; ?CreateProxy@CPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_CreateProxy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10A00U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x10CB0; ?CreateStub@CPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_CreateStub(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10CB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x110E0; ?IsAutomationCLSID@@YAHAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsAutomationCLSID(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x110E0U)));
    return target(p0);
}

// RVA 0x11230; ?ReleaseFuncDesc@CTypeInfo2@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11230U)));
    target(self, p0);
}

// RVA 0x11280; ?GetFuncDescInternal@CTypeInfo2@@QEAAJIPEAPEAUtagFUNCDESC@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncDescInternal(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11280U)));
    return target(self, p0, p1, p2);
}

// RVA 0x11780; ?GetFuncDesc@CTypeInfo2@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11780U)));
    return target(self, p0, p1);
}

// RVA 0x1181C; ?ProxyStubCLSIDOfInterface@@YAJAEBU_GUID@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ProxyStubCLSIDOfInterface(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1181CU)));
    return target(p0, p1);
}

// RVA 0x11A70; ?Release@CProxyWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CProxyWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11A70U)));
    return target(self);
}

// RVA 0x11B10; ?Variant_ValidateBuffer@@YAXPEAKPEAEH@Z; PDB internal.
inline void global_Variant_ValidateBuffer(void* p0, void* p1, std::int32_t p2) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11B10U)));
    target(p0, p1, p2);
}

// RVA 0x12DAC; ?RequiredDcomProtocolVersion@@YAHPEAKKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RequiredDcomProtocolVersion(void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12DACU)));
    return target(p0, p1, p2);
}

// RVA 0x13208; ?CreateFileLockBytesOnHFILE@@YAJHHKKPEAPEAXPEAPEAUILockBytes@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateFileLockBytesOnHFILE(std::int32_t p0, std::int32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13208U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x1334C; ?FindTypeLib@@YAJPEBGPEAULoadInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindTypeLib(const void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1334CU)));
    return target(p0, p1, p2);
}

// RVA 0x1344C; ?ErrOpen@@YAJPEBGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ErrOpen(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1344CU)));
    return target(p0, p1);
}

// RVA 0x134D4; ?VerifyIsExeOrTlb@@YAJPEAULoadInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VerifyIsExeOrTlb(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x134D4U)));
    return target(p0);
}

// RVA 0x13950; ?Destroy@CTypeInfo2@@QEAAXXZ; PDB internal.
inline void CTypeInfo2_Destroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13950U)));
    target(self);
}

// RVA 0x13F98; ?GetOffsetOfResource@@YAJHPEADHPEAU_IMAGE_DOS_HEADER@@PEAJ2@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetOffsetOfResource(std::int32_t p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(std::int32_t, void*, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13F98U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x14210; ?GetRsrcDirEntry@@YAJHKPEAGKPEAU_IMAGE_RESOURCE_DIRECTORY_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRsrcDirEntry(std::int32_t p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(std::int32_t, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14210U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x14520; ?Release@FileLockBytesMemory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytesMemory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14520U)));
    return target(self);
}

// RVA 0x145B0; ?Release@CTypeInfo2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeInfo2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x145B0U)));
    return target(self);
}

// RVA 0x146B4; ?TypeLibUnloaded@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@@Z; PDB internal.
inline void OLE_TYPEMGR_TypeLibUnloaded(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x146B4U)));
    target(self, p0);
}

// RVA 0x1475C; ?DeleteCTypeInfo2@CTypeLib2@@QEAAXPEAVCTypeInfo2@@@Z; PDB internal.
inline void CTypeLib2_DeleteCTypeInfo2(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1475CU)));
    target(self, p0);
}

// RVA 0x14794; ?SzLibIdOfIID@@YAJAEBU_GUID@@PEAGJ11PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SzLibIdOfIID(const void* p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14794U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x14918; ?GetTypeInfoOfIIDFwd@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfIIDFwd(const void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14918U)));
    return target(p0, p1, p2);
}

// RVA 0x14E88; ?MapIIDToFusionTypeInfo@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_MapIIDToFusionTypeInfo(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14E88U)));
    return target(p0, p1);
}

// RVA 0x14F68; ?GetTypeInfoOfIID@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfIID(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14F68U)));
    return target(p0, p1);
}

// RVA 0x14FC0; ?Connect@CProxyWrapper@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxyWrapper_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14FC0U)));
    return target(self, p0);
}

// RVA 0x1520C; ?SuspendImpersonate@@YAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SuspendImpersonate(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1520CU)));
    return target(p0);
}

// RVA 0x15268; ?FIsLCID@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FIsLCID(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15268U)));
    return target(p0);
}

// RVA 0x15490; ?Invoke@CUnivStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CUnivStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15490U)));
    return target(self, p0, p1);
}

// RVA 0x155AC; ?FExistsRegisteredTypelib@@YAHPEAUHKEY__@@PEBGPEAPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FExistsRegisteredTypelib(void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x155ACU)));
    return target(p0, p1, p2);
}

// RVA 0x1566C; ?GetBestLcidMatch@@YAJPEAUHKEY__@@KPEAKPEAPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetBestLcidMatch(void* p0, std::uint32_t p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1566CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x15738; ?GetTypeLibPathFromRegistry@@YAJPEBGGGKHKPEAG11@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeLibPathFromRegistry(const void* p0, std::uint16_t p1, std::uint16_t p2, std::uint32_t p3, std::int32_t p4, std::uint32_t p5, void* p6, void* p7, void* p8) {
    using Fn = std::int32_t (*)(const void*, std::uint16_t, std::uint16_t, std::uint32_t, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15738U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x1594C; ?OpenTypeLibKey@@YAJPEBGGGHPEAUTLIBKEY@@PEAG2@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenTypeLibKey(const void* p0, std::uint16_t p1, std::uint16_t p2, std::int32_t p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(const void*, std::uint16_t, std::uint16_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1594CU)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x15F54; ?ResumeImpersonate@@YAXPEAX@Z; PDB internal.
inline void global_ResumeImpersonate(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15F54U)));
    target(p0);
}

// RVA 0x16004; ?GetNamesInternal@CTypeInfo2@@QEAAJJPEAPEAGIPEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetNamesInternal(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16004U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x161B0; ?GetDocumentation@CTypeInfo2@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x161B0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x16408; ?IndexOfMemid@ElemInfoTable@@QEAAIJI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ElemInfoTable_IndexOfMemid(void* self, std::int32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16408U)));
    return target(self, p0, p1);
}

// RVA 0x1643C; ?BstrOfHname@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BstrOfHname(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1643CU)));
    return target(self, p0, p1);
}

// RVA 0x16478; ?BstrFromRgbData@@YAJPEAEKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_BstrFromRgbData(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16478U)));
    return target(p0, p1, p2);
}

// RVA 0x16514; ?GetBaseTypeInfo@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAPEAUITypeInfo@@PEAPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetBaseTypeInfo(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16514U)));
    return target(self, p0, p1, p2);
}

// RVA 0x165E0; ?GetRefTypeInfo@CTypeInfo2@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x165E0U)));
    return target(self, p0, p1);
}

// RVA 0x16728; ?MakeDual@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_MakeDual(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16728U)));
    return target(self, p0);
}

// RVA 0x167B0; ?GetTypeInfoOfGuid@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x167B0U)));
    return target(self, p0, p1);
}

// RVA 0x16898; ?LookupGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_LookupGuidEntry(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16898U)));
    return target(self, p0, p1);
}

// RVA 0x16930; ?GetTypeInfoOfInfoDef@CTypeLib2@@QEAAJKPEAPEAVCTypeInfo2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfInfoDef(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16930U)));
    return target(self, p0, p1);
}

// RVA 0x16A60; ?AllocCTypeInfo2@CTypeLib2@@QEAAJPEAPEAVCTypeInfo2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_AllocCTypeInfo2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16A60U)));
    return target(self, p0);
}

// RVA 0x16AB8; ?InternalAddRef@CTypeInfo2@@QEAAXXZ; PDB internal.
inline void CTypeInfo2_InternalAddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16AB8U)));
    target(self);
}

// RVA 0x16AE8; ?GetTypeInfoOfInfoRef@CTypeLib2@@QEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfInfoRef(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16AE8U)));
    return target(self, p0, p1);
}

// RVA 0x16E80; ?AddRef@CTypeInfo2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeInfo2_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16E80U)));
    return target(self);
}

// RVA 0x16EC4; ?LookupRefdTypeLib@OLE_TYPEMGR@@QEAAPEAUITypeLib@@PEAUREFLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline void* OLE_TYPEMGR_LookupRefdTypeLib(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16EC4U)));
    return target(self, p0);
}

// RVA 0x16FD0; ?GetNames@CTypeInfo2@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16FD0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x17040; ?QueryInterface@CTypeInfo2@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17040U)));
    return target(self, p0, p1);
}

// RVA 0x17128; ?GetIDsOfNamesHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@KPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNamesHnameBase(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17128U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x171D0; ?GetIDsOfNames@CTypeInfo2@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x171D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x17220; ?GetIDsOfNamesHname@CTypeInfo2@@QEAAJKPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNamesHname(void* self, std::uint32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17220U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x176E8; ?IsDBCS@@YAHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsDBCS(std::uint32_t p0) {
    using Fn = std::int32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x176E8U)));
    return target(p0);
}

// RVA 0x177B0; ?Release@CTypeLib2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x177B0U)));
    return target(self);
}

// RVA 0x1784C; ?InterlockedDecRefCnt@@YAHPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InterlockedDecRefCnt(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1784CU)));
    return target(p0, p1);
}

// RVA 0x17C00; ?Decrement@?$RefCountMap@PEAG@@QEAAHPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_unsigned_short____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17C00U)));
    return target(self, p0);
}

// RVA 0x17CF0; ?AllocChunk2@HEAP@@AEAAJPEAKKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_AllocChunk2(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17CF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x180A0; ?Decrement@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x180A0U)));
    return target(self, p0);
}

// RVA 0x183F4; ?RegOpenOtherKeyEx@@YAJPEAUHKEY__@@PEBGKKPEAPEAU1@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RegOpenOtherKeyEx(void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x183F4U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x1858C; ?IsUIAccessToken@@YAJPEAXPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUIAccessToken(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1858CU)));
    return target(p0, p1);
}

// RVA 0x18690; ?Get@?$RefCountMap@PEAX@@QEAAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Get(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18690U)));
    return target(self, p0);
}

// RVA 0x186D0; ?Decrement@?$RefCountMap@PEAX@@QEAAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x186D0U)));
    return target(self, p0);
}

// RVA 0x187A0; ?Get@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Get(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x187A0U)));
    return target(self, p0);
}

// RVA 0x187D8; ?Unload@HEAP@@QEAAXXZ; PDB internal.
inline void HEAP_Unload(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x187D8U)));
    target(self);
}

// RVA 0x18840; ?QueryInterface@CPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18840U)));
    return target(self, p0, p1);
}

// RVA 0x188A4; ?InitDateInfo@@YAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InitDateInfo(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x188A4U)));
    return target(p0);
}

// RVA 0x18908; ?InitNumInfo@@YAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InitNumInfo(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18908U)));
    return target(p0);
}

// RVA 0x18968; ?InitProcessData@@YAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_InitProcessData() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18968U)));
    return target();
}

// RVA 0x18B40; ?OaGetEnv@@YAPEADPEBD@Z; PDB internal.
[[nodiscard]] inline void* global_OaGetEnv(const void* p0) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18B40U)));
    return target(p0);
}

// RVA 0x18BC4; ?ReleaseProcessData@@YAXXZ; PDB internal.
inline void global_ReleaseProcessData() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18BC4U)));
    target();
}

// RVA 0x18C88; ?Release@CNumInfo@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CNumInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18C88U)));
    return target(self);
}

// RVA 0x18CEC; ?ReleaseAppData@@YAXXZ; PDB internal.
inline void global_ReleaseAppData() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18CECU)));
    target();
}

// RVA 0x18D8C; ?FlushMemCache@APP_DATA@@QEAAXXZ; PDB internal.
inline void APP_DATA_FlushMemCache(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18D8CU)));
    target(self);
}

// RVA 0x18E24; ?Release@OLE_TYPEMGR@@QEAAXXZ; PDB internal.
inline void OLE_TYPEMGR_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18E24U)));
    target(self);
}

// RVA 0x18E80; ?QueryInterface@CProxyWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxyWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18E80U)));
    return target(self, p0, p1);
}

// RVA 0x18F28; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18F28U)));
    target(p0);
}

// RVA 0x196F0; ?GetLibAttr@CTypeLib2@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x196F0U)));
    return target(self, p0);
}

// RVA 0x19C80; ?Disconnect@CStubWrapper@@UEAAXXZ; PDB internal.
inline void CStubWrapper_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19C80U)));
    target(self);
}

// RVA 0x19CE0; ?Release@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19CE0U)));
    return target(self);
}

// RVA 0x19FC0; ?Disconnect@CProxyWrapper@@UEAAXXZ; PDB internal.
inline void CProxyWrapper_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19FC0U)));
    target(self);
}

// RVA 0x1A0A0; ?ReleaseTypeAttr@CTypeInfo2@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A0A0U)));
    target(self, p0);
}

// RVA 0x1A290; ?ReleaseTLibAttr@CTypeLib2@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void CTypeLib2_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A290U)));
    target(self, p0);
}

// RVA 0x1A2D0; ?QueryInterface@CStubRecordInfoCF@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A2D0U)));
    return target(self, p0, p1);
}

// RVA 0x1A390; ?GetRefTypeOfImplType@CTypeInfo2@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A390U)));
    return target(self, p0, p1);
}

// RVA 0x1A8DC; ?EmptyTheList@InfodefOffsetsPatched@@QEAAXXZ; PDB internal.
inline void InfodefOffsetsPatched_EmptyTheList(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A8DCU)));
    target(self);
}

// RVA 0x1A95C; ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ; PDB internal.
[[nodiscard]] inline void* global_wil_details_GetNtDllModuleHandle() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A95CU)));
    return target();
}

// RVA 0x1A98C; ?InternalRelease@?$ComPtr@UICallLocalityInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_ICallLocalityInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A98CU)));
    return target(self);
}

// RVA 0x1A98C; ?InternalRelease@?$ComPtr@UIPackagedComProxyStubCatalogInternal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IPackagedComProxyStubCatalogInternal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A98CU)));
    return target(self);
}

// RVA 0x1A98C; ?InternalRelease@?$ComPtr@UITypeInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_ITypeInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A98CU)));
    return target(self);
}

// RVA 0x1A98C; ?InternalRelease@?$ComPtr@UITypeLibCatalogInternal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_ITypeLibCatalogInternal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A98CU)));
    return target(self);
}

// RVA 0x1AA60; ?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AA60U)));
    return target(self, p0, p1);
}

// RVA 0x1B470; ?ReleaseVarDesc@CTypeInfo2@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B470U)));
    target(self, p0);
}

// RVA 0x1B660; ?AddRef@CDispWrapper@CDispStubWrapper@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CDispWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B660U)));
    return target(self);
}

// RVA 0x1B660; ?AddRef@CPSFactory@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CPSFactory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B660U)));
    return target(self);
}

// RVA 0x1B660; ?AddRef@CStubRecordInfo@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B660U)));
    return target(self);
}

// RVA 0x1B660; ?AddRef@CStubRecordInfoCF@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfoCF_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B660U)));
    return target(self);
}

// RVA 0x1B660; ?Release@CPSFactory@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CPSFactory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B660U)));
    return target(self);
}

// RVA 0x1B660; ?Release@CStubRecordInfo@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B660U)));
    return target(self);
}

// RVA 0x1B660; ?Release@CStubRecordInfoCF@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfoCF_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B660U)));
    return target(self);
}

// RVA 0x1B6BC; ?ExtractValueProperty@@YAJPEAUIDispatch@@KPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ExtractValueProperty(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B6BCU)));
    return target(p0, p1, p2);
}

// RVA 0x1B950; ?AddRef@GenericTypeLibOLE@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B950U)));
    return target(self);
}

// RVA 0x1B970; ?GetTypeInfoCount@GenericTypeLibOLE@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B970U)));
    return target(self);
}

// RVA 0x1B980; ?SetGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B980U)));
    return target(self, p0);
}

// RVA 0x1B9A0; ?SetHelpContext@GenericTypeLibOLE@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9A0U)));
    return target(self, p0);
}

// RVA 0x1B9B0; ?SetVersion@GenericTypeLibOLE@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9B0U)));
    return target(self, p0, p1);
}

// RVA 0x1B9D0; ?DebugServerRelease@CStubDisp@@UEAAXPEAX@Z; PDB internal.
inline void CStubDisp_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D0U)));
    target(self, p0);
}

// RVA 0x1B9D0; ?DebugServerRelease@CStubEnumVARIANT@@UEAAXPEAX@Z; PDB internal.
inline void CStubEnumVARIANT_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D0U)));
    target(self, p0);
}

// RVA 0x1B9D0; ?DebugServerRelease@CStubSupportErrorInfo@@UEAAXPEAX@Z; PDB internal.
inline void CStubSupportErrorInfo_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D0U)));
    target(self, p0);
}

// RVA 0x1B9D0; ?DebugServerRelease@CStubTypeComp@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeComp_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D0U)));
    target(self, p0);
}

// RVA 0x1B9D0; ?DebugServerRelease@CStubTypeInfo@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeInfo_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D0U)));
    target(self, p0);
}

// RVA 0x1B9D0; ?DebugServerRelease@CStubTypeLib@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeLib_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D0U)));
    target(self, p0);
}

// RVA 0x1B9D0; ?DebugServerRelease@CStubUniv@@UEAAXPEAX@Z; PDB internal.
inline void CStubUniv_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D0U)));
    target(self, p0);
}

// RVA 0x1B9D0; ?PrepareForDestruction@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_PrepareForDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D0U)));
    target(self);
}

// RVA 0x1B9D0; ?PrepareForDestruction@STL_TYPEINFO@@UEAAXXZ; PDB internal.
inline void STL_TYPEINFO_PrepareForDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D0U)));
    target(self);
}

// RVA 0x1B9D0; ?ReleaseFuncDesc@STL_TYPEINFO@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D0U)));
    target(self, p0);
}

// RVA 0x1B9D0; ?ReleaseTypeAttr@STL_TYPEINFO@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D0U)));
    target(self, p0);
}

// RVA 0x1B9D0; ?ReleaseVarDesc@CDispTypeInfo@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D0U)));
    target(self, p0);
}

// RVA 0x1B9D0; ?ReleaseVarDesc@STL_TYPEINFO@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B9D0U)));
    target(self, p0);
}

// RVA 0x1BA00; ?AddRef@CDispTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispTypeInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA00; ?AddRef@COleAutomationPSFactory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t COleAutomationPSFactory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA00; ?AddRef@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA00; ?AddRef@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA00; ?AddRef@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA00; ?AddRef@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA00; ?AddRef@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA00; ?AddRef@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA00; ?AddRef@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA00; ?AddRef@FileLockBytes@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytes_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA00; ?AddRef@FileLockBytesMemory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytesMemory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA00; ?AddRef@GEN_CONNECTIONPOINT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CONNECTIONPOINT_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA00; ?AddRef@GEN_CPCONTAINER@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CPCONTAINER_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA00; ?AddRef@GTLibStorage@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStorage_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA00; ?AddRef@GTLibStream@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStream_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA00U)));
    return target(self);
}

// RVA 0x1BA20; ?Clone@GTLibStream@@UEAAJPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self, p0);
}

// RVA 0x1BA20; ?CopyTo@GTLibStorage@@UEAAJKPEBU_GUID@@PEAPEAGPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CopyTo(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1BA20; ?CreateStorage@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CreateStorage(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x1BA20; ?DestroyElement@GTLibStorage@@UEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_DestroyElement(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self, p0);
}

// RVA 0x1BA20; ?EnumElements@GTLibStorage@@UEAAJKPEAXKPEAPEAUIEnumSTATSTG@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_EnumElements(void* self, std::uint32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1BA20; ?MoveElementTo@GTLibStorage@@UEAAJPEBGPEAUIStorage@@0K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_MoveElementTo(void* self, const void* p0, void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1BA20; ?OpenStorage@GTLibStorage@@UEAAJPEBGPEAUIStorage@@KPEAPEAGKPEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenStorage(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BA20; ?RenameElement@GTLibStorage@@UEAAJPEBG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_RenameElement(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self, p0, p1);
}

// RVA 0x1BA20; ?Revert@GTLibStorage@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self);
}

// RVA 0x1BA20; ?Revert@GTLibStream@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self);
}

// RVA 0x1BA20; ?SetElementTimes@GTLibStorage@@UEAAJPEBGPEBU_FILETIME@@11@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetElementTimes(void* self, const void* p0, const void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1BA20; ?SetStateBits@GTLibStorage@@UEAAJKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetStateBits(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self, p0, p1);
}

// RVA 0x1BA20; ?Stat@FileLockBytes@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self, p0, p1);
}

// RVA 0x1BA20; ?Stat@FileLockBytesMemory@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self, p0, p1);
}

// RVA 0x1BA20; ?Stat@GTLibStream@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA20U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?AddFuncDesc@STL_TYPEINFO@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?AddImplType@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?AddRefTypeInfo@STL_TYPEINFO@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?AddVarDesc@STL_TYPEINFO@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?AllDepReady@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AllDepReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self);
}

// RVA 0x1BA30; ?BeginDepIteration@GEN_DTINFO@@UEAAJPEAPEAUTINODE@@PEAPEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_BeginDepIteration(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?BindType@DEFN_TYPEBIND@@UEAAJKPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DEFN_TYPEBIND_BindType(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BA30; ?Commit@GTLibStream@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?CreateInstance@STL_TYPEINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BA30; ?DefineFuncAsDllEntry@STL_TYPEINFO@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BA30; ?DisconnectObject@CStubRecordInfo@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?Flush@FileLockBytes@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self);
}

// RVA 0x1BA30; ?Flush@FileLockBytesMemory@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self);
}

// RVA 0x1BA30; ?GetCbSizeVft@DEFN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DEFN_TYPEBIND_GetCbSizeVft(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self);
}

// RVA 0x1BA30; ?GetDocumentation@STL_TYPEINFO@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x1BA30; ?GetFuncDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?GetIDsOfNames@STL_TYPEINFO@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BA30; ?GetImplTypeFlags@STL_TYPEINFO@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?GetMops@STL_TYPEINFO@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?GetNames@STL_TYPEINFO@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1BA30; ?GetRefTypeInfo@STL_TYPEINFO@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?GetRefTypeOfImplType@STL_TYPEINFO@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?GetTypeAttr@STL_TYPEINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?GetTypeComp@STL_TYPEINFO@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?GetTypeFixups@GEN_DTINFO@@UEAAJPEAPEAVTYPEFIXUPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeFixups(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?GetVarDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?Invoke@STL_TYPEINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x1BA30; ?IsProtocol@GENPROJ_TYPEBIND@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_IsProtocol(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self);
}

// RVA 0x1BA30; ?LayOut@STL_TYPEINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self);
}

// RVA 0x1BA30; ?LockServer@CStubRecordInfoCF@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_LockServer(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?ReleaseMarshalData@CStubRecordInfo@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?SetAlignment@STL_TYPEINFO@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?SetDocString@STL_TYPEINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?SetFuncAndParamNames@STL_TYPEINFO@@UEAAJIPEAPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BA30; ?SetFuncDocString@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?SetFuncHelpContext@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?SetGuid@STL_TYPEINFO@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?SetHelpContext@STL_TYPEINFO@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?SetImplTypeFlags@STL_TYPEINFO@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?SetMops@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?SetSchema@STL_TYPEINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?SetTypeDescAlias@STL_TYPEINFO@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?SetTypeFlags@STL_TYPEINFO@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?SetTypeIdldesc@STL_TYPEINFO@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0);
}

// RVA 0x1BA30; ?SetVarDocString@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?SetVarHelpContext@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?SetVarName@STL_TYPEINFO@@UEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA30; ?SetVersion@STL_TYPEINFO@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA30U)));
    return target(self, p0, p1);
}

// RVA 0x1BA40; ?SetClass@GTLibStorage@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetClass(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA40U)));
    return target(self, p0);
}

// RVA 0x1BA60; ?Stat@GTLibStorage@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BA60U)));
    return target(self, p0, p1);
}

// RVA 0x1BAA0; ?AddRef@GENPROJ_TYPEBIND@@UEAAXXZ; PDB internal.
inline void GENPROJ_TYPEBIND_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAA0U)));
    target(self);
}

// RVA 0x1BAB0; ?GetAlignment@GENPROJ_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t GENPROJ_TYPEBIND_GetAlignment(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAB0U)));
    return target(self);
}

// RVA 0x1BAB0; ?GetCbSize@GENPROJ_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t GENPROJ_TYPEBIND_GetCbSize(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAB0U)));
    return target(self);
}

// RVA 0x1BAC0; ?GetTypeInfo@GENPROJ_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAC0U)));
    return target(self, p0);
}

// RVA 0x1BAD0; ?Clone@CStreamOnBuffer@@UEAAJPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0);
}

// RVA 0x1BAD0; ?Commit@CStreamOnBuffer@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0);
}

// RVA 0x1BAD0; ?CreateInstance@CDispTypeInfo@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BAD0; ?DisconnectObject@CRecordInfo@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0);
}

// RVA 0x1BAD0; ?GetContainingTypeLib@CDispTypeInfo@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAD0; ?GetEmbeddedTypeInfo@GEN_DTINFO@@UEAAJPEAGPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetEmbeddedTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAD0; ?GetIDsOfNames@CPTITypeInfoImpl@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BAD0; ?GetImplTypeFlags@CDispTypeInfo@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAD0; ?GetMarshalSizeMax@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BAD0; ?GetMops@CDispTypeInfo@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAD0; ?GetTypeComp@CDispTypeInfo@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0);
}

// RVA 0x1BAD0; ?GetUnmarshalClass@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BAD0; ?Invoke@CPTITypeInfoImpl@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x1BAD0; ?MarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BAD0; ?ReadTextLine@DOCFILE_STREAM@@UEAAJPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_ReadTextLine(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAD0; ?ReleaseMarshalData@CRecordInfo@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0);
}

// RVA 0x1BAD0; ?Revert@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self);
}

// RVA 0x1BAD0; ?SetMops@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAD0; ?SetMops@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAD0; ?SetSchema@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0);
}

// RVA 0x1BAD0; ?SetSchema@GEN_DTINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0);
}

// RVA 0x1BAD0; ?SetTypeIdldesc@CTypeInfo2@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0);
}

// RVA 0x1BAD0; ?SetTypeIdldesc@GEN_DTINFO@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0);
}

// RVA 0x1BAD0; ?Stat@CStreamOnBuffer@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1);
}

// RVA 0x1BAD0; ?UnmarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BAE0; ?EndDepIteration@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_EndDepIteration(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BAE0U)));
    target(self);
}

// RVA 0x1BB00; ?GetCbSizeVft@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetCbSizeVft(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB00U)));
    return target(self);
}

// RVA 0x1BB10; ?InitializeIteration@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_InitializeIteration(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB10U)));
    return target(self);
}

// RVA 0x1BB30; ?NotReady@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_NotReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB30U)));
    return target(self);
}

// RVA 0x1BB60; ?SetAlignment@GEN_DTINFO@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB60U)));
    return target(self, p0);
}

// RVA 0x1BB80; ?AddRef@CDefnTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDefnTypeComp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB80U)));
    return target(self);
}

// RVA 0x1BB80; ?AddRef@CPriv@CProxUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPriv_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB80U)));
    return target(self);
}

// RVA 0x1BB80; ?AddRef@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BB80U)));
    return target(self);
}

// RVA 0x1BBA0; ?GetAlignment@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetAlignment(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBA0U)));
    return target(self);
}

// RVA 0x1BBB0; ?GetCbSize@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetCbSize(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBB0U)));
    return target(self);
}

// RVA 0x1BBC0; ?GetOPvft@DYN_TYPEBIND@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_GetOPvft(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBC0U)));
    return target(self);
}

// RVA 0x1BBF0; ?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DEFN_TYPEBIND_GetOPvft(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BBF0U)));
    return target(self);
}

// RVA 0x1BC20; ?IsLaidOut@DYN_TYPEMEMBERS@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_IsLaidOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC20U)));
    return target(self);
}

// RVA 0x1BC40; ?AddRef@CTypeLib2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC40U)));
    return target(self);
}

// RVA 0x1BC60; ?GetTypeInfoCount@CTypeLib2@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC60U)));
    return target(self);
}

// RVA 0x1BC70; ?SetHelpContext@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC70U)));
    return target(self, p0);
}

// RVA 0x1BC80; ?SetHelpStringContext@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpStringContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC80U)));
    return target(self, p0);
}

// RVA 0x1BC90; ?GetVarDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BC90U)));
    return target(self, p0, p1);
}

// RVA 0x1BCA0; ?AddRef@CStdDispUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDispUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BCA0U)));
    return target(self);
}

// RVA 0x1BCC0; ?GetMarshalSizeMax@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BCC0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BCE0; ?GetUnmarshalClass@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BCE0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x1BD00; ?DebugServerQueryInterface@CStubUniv@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD00U)));
    return target(self, p0);
}

// RVA 0x1BD10; ?AddRef@CPDProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD10U)));
    return target(self);
}

// RVA 0x1BD30; ?AddRef@CPDUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD30U)));
    return target(self);
}

// RVA 0x1BD50; ?AddRef@CPEVProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD50U)));
    return target(self);
}

// RVA 0x1BD50; ?AddRef@CPSupErrProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD50U)));
    return target(self);
}

// RVA 0x1BD50; ?AddRef@CPTIProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD50U)));
    return target(self);
}

// RVA 0x1BD70; ?AddRef@CPEVUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD70U)));
    return target(self);
}

// RVA 0x1BD70; ?AddRef@CPSupErrUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD70U)));
    return target(self);
}

// RVA 0x1BD70; ?AddRef@CPTIUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD70U)));
    return target(self);
}

// RVA 0x1BD90; ?AddRef@CPTCompProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD90U)));
    return target(self);
}

// RVA 0x1BD90; ?AddRef@CPTLibProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD90U)));
    return target(self);
}

// RVA 0x1BDB0; ?AddRef@CPTCompUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDB0U)));
    return target(self);
}

// RVA 0x1BDB0; ?AddRef@CPTLibUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDB0U)));
    return target(self);
}

// RVA 0x1BDD0; ?DebugServerQueryInterface@CStubDisp@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDD0U)));
    return target(self, p0);
}

// RVA 0x1BDD0; ?DebugServerQueryInterface@CStubEnumVARIANT@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDD0U)));
    return target(self, p0);
}

// RVA 0x1BDD0; ?DebugServerQueryInterface@CStubSupportErrorInfo@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDD0U)));
    return target(self, p0);
}

// RVA 0x1BDD0; ?DebugServerQueryInterface@CStubTypeComp@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDD0U)));
    return target(self, p0);
}

// RVA 0x1BDD0; ?DebugServerQueryInterface@CStubTypeInfo@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDD0U)));
    return target(self, p0);
}

// RVA 0x1BDD0; ?DebugServerQueryInterface@CStubTypeLib@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDD0U)));
    return target(self, p0);
}

// RVA 0x1BDE0; ?AddRef@CProxyWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CProxyWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDE0U)));
    return target(self);
}

// RVA 0x1BDF0; ?AddRef@CStreamOnBuffer@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStreamOnBuffer_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDF0U)));
    return target(self);
}

// RVA 0x1BE28; ?ProcessElemMatch@ElemInfoTable@@QEAAJIIPEAPEAUtagFuncDescr@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_ProcessElemMatch(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE28U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1BE9C; ?Create@CDateInfo@@SAJKKPEAPEAV1@PEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDateInfo_Create(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BE9CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x1C094; ?Init@CDateInfo@@AEAAJKKPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDateInfo_Init(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C094U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1CE20; ?SafeGetLocaleInfoPooled@@YAJPEAUtagDATEINFO@@KPEAPEAGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeGetLocaleInfoPooled(void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CE20U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x1CED8; ?SafeGetLocaleInfo@@YAJKKPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeGetLocaleInfo(std::uint32_t p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CED8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x1D7F0; ?GetDateWindow@@YAJKPEAUtagDATEINFO@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetDateWindow(std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D7F0U)));
    return target(p0, p1, p2);
}

// RVA 0x1D8FC; ?InitializeUserCalendars@@YAXXZ; PDB internal.
inline void global_InitializeUserCalendars() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D8FCU)));
    target();
}

// RVA 0x1D9EC; ?VerifyPropFuncs@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUtagFuncDescr@@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_VerifyPropFuncs(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D9ECU)));
    return target(self, p0, p1, p2);
}

// RVA 0x1DC80; ?Release@CDateInfo@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDateInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DC80U)));
    return target(self);
}

// RVA 0x1E0A4; ?Layout@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUITypeInfo@@G@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_Layout(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E0A4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1E314; ?IndexOfName@ElemInfoTable@@QEAAIKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ElemInfoTable_IndexOfName(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E314U)));
    return target(self, p0, p1);
}

// RVA 0x1E420; ?MarkAllForReLayout@CTypeLib2@@AEAAXXZ; PDB internal.
inline void CTypeLib2_MarkAllForReLayout(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E420U)));
    target(self);
}

// RVA 0x1E4E0; ?GetTypeInfo@CTypeLib2@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E4E0U)));
    return target(self, p0, p1);
}

// RVA 0x1E550; ?GetTypeInfoType@CTypeLib2@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E550U)));
    return target(self, p0, p1);
}

// RVA 0x1E5A0; ?InfoDefOfIndex@CTypeLib2@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_InfoDefOfIndex(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E5A0U)));
    return target(self, p0, p1);
}

// RVA 0x1EE24; ??_V@YAXPEAX@Z; PDB internal.
inline void global_operator_delete_2(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EE24U)));
    target(p0);
}

// RVA 0x20368; ?AlignAndZeroGap@@YAXAEAPEAEE@Z; PDB internal.
inline void global_AlignAndZeroGap(void* p0, std::uint8_t p1) {
    using Fn = void (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20368U)));
    target(p0, p1);
}

// RVA 0x20398; ?Safe_Length_Align@@YAXAEAKH@Z; PDB internal.
inline void global_Safe_Length_Align(void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20398U)));
    target(p0, p1);
}

// RVA 0x203C8; ?ULongAdd_RpcRaiseIfFailed@@YAXKKPEAK@Z; PDB internal.
inline void global_ULongAdd_RpcRaiseIfFailed(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x203C8U)));
    target(p0, p1, p2);
}

// RVA 0x203F8; ?ULongMult_RpcRaiseIfFailed@@YAXKKPEAK@Z; PDB internal.
inline void global_ULongMult_RpcRaiseIfFailed(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x203F8U)));
    target(p0, p1, p2);
}

// RVA 0x20430; ?DuplicateString@@YAPEAGPEAG@Z; PDB internal.
[[nodiscard]] inline void* global_DuplicateString(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20430U)));
    return target(p0);
}

// RVA 0x204B0; ?IntAdd@@YAJHHPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IntAdd(std::int32_t p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x204B0U)));
    return target(p0, p1, p2);
}

// RVA 0x204E4; ?ParseEraInformation@@YAPEAGPEAGG@Z; PDB internal.
[[nodiscard]] inline void* global_ParseEraInformation(void* p0, std::uint16_t p1) {
    using Fn = void* (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x204E4U)));
    return target(p0, p1);
}

// RVA 0x206B4; ?EvaluateCurrentState@@YAHPEBUreg_FeatureDescriptor@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EvaluateCurrentState(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x206B4U)));
    return target(p0);
}

// RVA 0x2075C; ?EvaluateFeature@@YAXPEBUreg_FeatureDescriptor@@@Z; PDB internal.
inline void global_EvaluateFeature(const void* p0) {
    using Fn = void (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2075CU)));
    target(p0);
}

// RVA 0x207D4; ?QueryFeatureOverride@@YAHIHPEAW4reg_FeatureEnabledState@@PEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_QueryFeatureOverride(std::uint32_t p0, std::int32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x207D4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x20D28; ?InvokeProxyPostCheck@@YAXPEAUtagDISPPARAMS@@PEAUtagVARIANT@@IPEAUtagEXCEPINFO@@@Z; PDB internal.
inline void global_InvokeProxyPostCheck(void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20D28U)));
    target(p0, p1, p2, p3);
}

// RVA 0x2BBCC; ?Add@GenericTypeLibOLE@@QEAAJPEAVGEN_DTINFO@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Add(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BBCCU)));
    return target(self, p0, p1);
}

// RVA 0x2BCCC; ?AddNameToCache@GenericTypeLibOLE@@QEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_AddNameToCache(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BCCCU)));
    return target(self, p0, p1);
}

// RVA 0x2BD30; ?AddTypeEntry@GenericTypeLibOLE@@IEAAJPEADPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_AddTypeEntry(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BD30U)));
    return target(self, p0, p1);
}

// RVA 0x2BFB4; ?Create@GenericTypeLibOLE@@SAJPEAUIStorage@@PEAPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BFB4U)));
    return target(p0, p1);
}

// RVA 0x2C04C; ?CreateHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_CreateHsz(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C04CU)));
    return target(self, p0, p1);
}

// RVA 0x2C170; ?DeleteHsz@GenericTypeLibOLE@@IEAAXI@Z; PDB internal.
inline void GenericTypeLibOLE_DeleteHsz(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C170U)));
    target(self, p0);
}

// RVA 0x2C1B0; ?FindMembers@GenericTypeLibOLE@@QEAAJPEADKPEAPEAUITypeInfo@@PEAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_FindMembers(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C1B0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2C550; ?FindName@GenericTypeLibOLE@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C550U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2C6E4; ?Free@BLK_DESC@@QEAAXXZ; PDB internal.
inline void BLK_DESC_Free(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C6E4U)));
    target(self);
}

// RVA 0x2C740; ?GetBinddescOfSzName@GenericTypeLibOLE@@QEAAJPEADPEAUGENPROJ_BIND_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetBinddescOfSzName(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C740U)));
    return target(self, p0, p1);
}

// RVA 0x2C7FC; ?GetCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAUITypeInfo@@PEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetCompressedTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C7FCU)));
    return target(self, p0, p1);
}

// RVA 0x2CA00; ?GetDocumentation@GenericTypeLibOLE@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CA00U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2CD48; ?GetDstrMgr@GenericTypeLibOLE@@QEAAJPEAPEAVDOCSTR_MGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetDstrMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CD48U)));
    return target(self, p0);
}

// RVA 0x2CE14; ?GetGdtiOfItyp@GenericTypeLibOLE@@QEAAJIPEAPEAVGEN_DTINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetGdtiOfItyp(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CE14U)));
    return target(self, p0, p1);
}

// RVA 0x2CE50; ?GetLibAttr@GenericTypeLibOLE@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CE50U)));
    return target(self, p0);
}

// RVA 0x2CEF4; ?GetNamMgr@GenericTypeLibOLE@@QEAAJPEAPEAVNAMMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetNamMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CEF4U)));
    return target(self, p0);
}

// RVA 0x2CFE8; ?GetSampleHashVal@GenericTypeLibOLE@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_GetSampleHashVal(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CFE8U)));
    return target(self);
}

// RVA 0x2D028; ?GetStorage@GenericTypeLibOLE@@QEAAJKPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetStorage(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D028U)));
    return target(self, p0, p1);
}

// RVA 0x2D1F4; ?GetTypeBind@GenericTypeLibOLE@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeBind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D1F4U)));
    return target(self);
}

// RVA 0x2D2F0; ?GetTypeComp@GenericTypeLibOLE@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D2F0U)));
    return target(self, p0);
}

// RVA 0x2D380; ?GetTypeInfo@GenericTypeLibOLE@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D380U)));
    return target(self, p0, p1);
}

// RVA 0x2D4D0; ?GetTypeInfoOfGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D4D0U)));
    return target(self, p0, p1);
}

// RVA 0x2D540; ?GetTypeInfoType@GenericTypeLibOLE@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D540U)));
    return target(self, p0, p1);
}

// RVA 0x2D580; ?Init@GenericTypeLibOLE@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D580U)));
    return target(self);
}

// RVA 0x2D698; ?InterlockedRestoreRefCnt@@YAHPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InterlockedRestoreRefCnt(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D698U)));
    return target(p0, p1);
}

// RVA 0x2D6C8; ?InvalidateNameCache@GenericTypeLibOLE@@QEAAXI@Z; PDB internal.
inline void GenericTypeLibOLE_InvalidateNameCache(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D6C8U)));
    target(self, p0);
}

// RVA 0x2D6F8; ?IsDualDispinterface@GEN_DTINFO@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IsDualDispinterface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D6F8U)));
    return target(self);
}

// RVA 0x2D720; ?IsName@GenericTypeLibOLE@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D720U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2D834; ?IsNameInCache@GenericTypeLibOLE@@QEBAHIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsNameInCache(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D834U)));
    return target(self, p0, p1);
}

// RVA 0x2D878; ?IsValidNameCache@GenericTypeLibOLE@@QEBAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsValidNameCache(const void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D878U)));
    return target(self, p0);
}

// RVA 0x2D8A8; ?LoadNameCache@GenericTypeLibOLE@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_LoadNameCache(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D8A8U)));
    return target(self);
}

// RVA 0x2D9A8; ?MakeLocalTypeId@GenericTypeLibOLE@@IEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_MakeLocalTypeId(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D9A8U)));
    return target(self, p0);
}

// RVA 0x2DB94; ?QHteRef@GenericTypeLibOLE@@IEAAPEAGG@Z; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QHteRef(void* self, std::uint16_t p0) {
    using Fn = void* (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DB94U)));
    return target(self, p0);
}

// RVA 0x2DC78; ?QszLibIdOrFile@GenericTypeLibOLE@@IEAAPEAGXZ; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QszLibIdOrFile(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DC78U)));
    return target(self);
}

// RVA 0x2DCA0; ?QueryInterface@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DCA0U)));
    return target(self, p0, p1);
}

// RVA 0x2DD78; ?Read@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DD78U)));
    return target(self, p0);
}

// RVA 0x2E21C; ?Read@GenericTypeLibOLE@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Read_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E21CU)));
    return target(self);
}

// RVA 0x2E2A8; ?ReadNameCacheArray@GenericTypeLibOLE@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ReadNameCacheArray(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E2A8U)));
    return target(self);
}

// RVA 0x2E3B4; ?ReadString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ReadString(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E3B4U)));
    return target(self, p0, p1);
}

// RVA 0x2E508; ?RegDeleteEntireKey@@YAJPEAUHKEY__@@PEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RegDeleteEntireKey(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E508U)));
    return target(p0, p1);
}

// RVA 0x2E640; ?Release@GenericTypeLibOLE@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E640U)));
    return target(self);
}

// RVA 0x2E6F0; ?ReleaseTLibAttr@GenericTypeLibOLE@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void GenericTypeLibOLE_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E6F0U)));
    target(self, p0);
}

// RVA 0x2E70C; ?ResetHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ResetHsz(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E70CU)));
    return target(self, p0, p1);
}

// RVA 0x2E760; ?SaveAllChanges@GenericTypeLibOLE@@UEAAJPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveAllChanges(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E760U)));
    return target(self, p0);
}

// RVA 0x2E770; ?SaveAllChanges@GenericTypeLibOLE@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveAllChanges_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E770U)));
    return target(self);
}

// RVA 0x2E950; ?SaveOrCopyChanges@GenericTypeLibOLE@@QEAAJPEAUIStorage@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveOrCopyChanges(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E950U)));
    return target(self, p0, p1);
}

// RVA 0x2EAB4; ?SetDirectory@GenericTypeLibOLE@@IEAAJPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetDirectory(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EAB4U)));
    return target(self, p0, p1);
}

// RVA 0x2EB30; ?SetDocString@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EB30U)));
    return target(self, p0);
}

// RVA 0x2EB60; ?SetHelpFileName@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetHelpFileName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EB60U)));
    return target(self, p0);
}

// RVA 0x2EC50; ?SetLcid@GenericTypeLibOLE@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLcid(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EC50U)));
    return target(self, p0);
}

// RVA 0x2ECE0; ?SetLibFlags@GenericTypeLibOLE@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLibFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2ECE0U)));
    return target(self, p0);
}

// RVA 0x2ED08; ?SetLibId@GenericTypeLibOLE@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLibId(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2ED08U)));
    return target(self, p0);
}

// RVA 0x2ED30; ?SetModified@GenericTypeLibOLE@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetModified(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2ED30U)));
    return target(self, p0);
}

// RVA 0x2ED50; ?SetName@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2ED50U)));
    return target(self, p0);
}

// RVA 0x2EDEC; ?SetTypeDocString@GenericTypeLibOLE@@QEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetTypeDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EDECU)));
    return target(self, p0, p1);
}

// RVA 0x2EE6C; ?TypeInfoFromCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAGPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_TypeInfoFromCompressedTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EE6CU)));
    return target(self, p0, p1);
}

// RVA 0x2EFA4; ?UnAddTypeEntry@GenericTypeLibOLE@@IEAAXI@Z; PDB internal.
inline void GenericTypeLibOLE_UnAddTypeEntry(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EFA4U)));
    target(self, p0);
}

// RVA 0x2F02C; ?UpdateTypeId@GenericTypeLibOLE@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_UpdateTypeId(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F02CU)));
    return target(self, p0);
}

// RVA 0x2F120; ?Write@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F120U)));
    return target(self, p0);
}

// RVA 0x2F72C; ?WriteString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_WriteString(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F72CU)));
    return target(self, p0, p1);
}

// RVA 0x2F884; ?WriteTypeId@GenericTypeLibOLE@@QEAAJPEAVSTREAM@@PEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_WriteTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F884U)));
    return target(self, p0, p1);
}

// RVA 0x308C0; ?ConvertPathToUNC@@YAJPEBGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertPathToUNC(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x308C0U)));
    return target(p0, p1);
}

// RVA 0x30B90; ?ErrOpenFile@@YAJPEBGPEAHPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ErrOpenFile(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30B90U)));
    return target(p0, p1, p2);
}

// RVA 0x30CA8; ?FFileExists@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FFileExists(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30CA8U)));
    return target(p0);
}

// RVA 0x30D34; ?FastRegCreateKey@@YAJPEAUHKEY__@@PEBGPEAPEAU1@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegCreateKey(void* p0, const void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30D34U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x30DAC; ?FastRegCreateSubKey@@YAJPEAUHKEY__@@PEAG1HK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegCreateSubKey(void* p0, void* p1, void* p2, std::int32_t p3, std::uint32_t p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30DACU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x30E20; ?FastRegSetValueEx@@YAJPEAUHKEY__@@PEBGK1K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegSetValueEx(void* p0, const void* p1, std::uint32_t p2, const void* p3, std::uint32_t p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30E20U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x30EEC; ?FindTypeLibUnqual@@YAJPEBGPEAULoadInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindTypeLibUnqual(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30EECU)));
    return target(p0, p1);
}

// RVA 0x312B0; ?GetRsrcIdList@@YAJHKPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRsrcIdList(std::int32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::int32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x312B0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x313C0; ?GetTypeLibResIdList@@YAJPEBGPEAK1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeLibResIdList(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x313C0U)));
    return target(p0, p1, p2);
}

// RVA 0x31588; ?HrCurPos@@YAJHPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HrCurPos(std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31588U)));
    return target(p0, p1);
}

// RVA 0x319BC; ?UninitLoadInfo@@YAXPEAULoadInfo@@@Z; PDB internal.
inline void global_UninitLoadInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x319BCU)));
    target(p0);
}

// RVA 0x32A98; ?ClearTypeDesc@@YAXPEAUtagTYPEDESC@@@Z; PDB internal.
inline void global_ClearTypeDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32A98U)));
    target(p0);
}

// RVA 0x32AD8; ?CompareHimptypes@@YAJQEAVTYPE_DATA@@I0IPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CompareHimptypes(const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32AD8U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x32B74; ?FreeFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_FreeFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32B74U)));
    target(p0);
}

// RVA 0x32BE0; ?FreeVarDesc@@YAXPEAUtagVARDESC@@@Z; PDB internal.
inline void global_FreeVarDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32BE0U)));
    target(p0);
}

// RVA 0x32C60; ?GetLibIdOfRegLib@@YAJPEBGGGK00PEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetLibIdOfRegLib(const void* p0, std::uint16_t p1, std::uint16_t p2, std::uint32_t p3, const void* p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(const void*, std::uint16_t, std::uint16_t, std::uint32_t, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32C60U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x32E70; ?GetRegLibOfLibId@@YAJPEAGPEAPEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRegLibOfLibId(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32E70U)));
    return target(p0, p1);
}

// RVA 0x32F34; ?GetTimeStamp@@YAXPEAG@Z; PDB internal.
inline void global_GetTimeStamp(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32F34U)));
    target(p0);
}

// RVA 0x32F7C; ?GetTypeInfoOfTypeId@@YAJPEAGPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfTypeId(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32F7CU)));
    return target(p0, p1);
}

// RVA 0x33094; ?IsUnqualifiable@@YAHPEAVGEN_DTINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUnqualifiable(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33094U)));
    return target(p0);
}

// RVA 0x330C4; ?QuickSortIndex@@YAXPEAKPEAII@Z; PDB internal.
inline void global_QuickSortIndex(void* p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x330C4U)));
    target(p0, p1, p2);
}

// RVA 0x331E8; ?SplitGuidLibId@@YAJPEAGPEAPEAG100PEAK11@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SplitGuidLibId(void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x331E8U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x332FC; ?SwapElementIndex@@YAXPEAKPEAIII@Z; PDB internal.
inline void global_SwapElementIndex(void* p0, void* p1, std::uint32_t p2, std::uint32_t p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x332FCU)));
    target(p0, p1, p2, p3);
}

// RVA 0x33A70; ?Commit@GTLibStorage@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33A70U)));
    return target(self, p0);
}

// RVA 0x33C48; ?Create@GTLibStorage@@SAJPEAUILockBytes@@IPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Create(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33C48U)));
    return target(p0, p1, p2);
}

// RVA 0x33D78; ?Create@GTLibStream@@SAJPEAUILockBytes@@KPEAVGTLibStorage@@PEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Create(void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33D78U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x33E50; ?CreateStream@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CreateStream(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33E50U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x33F64; ?LookupStream@GTLibStorage@@IEAAPEAUStreamInfo@@PEBD@Z; PDB internal.
[[nodiscard]] inline void* GTLibStorage_LookupStream(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33F64U)));
    return target(self, p0);
}

// RVA 0x33FEC; ?Open@GTLibStream@@SAJPEAUILockBytes@@KKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Open(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33FECU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x34090; ?OpenForReadOnly@GTLibStorage@@SAJPEAUILockBytes@@PEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenForReadOnly(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34090U)));
    return target(p0, p1);
}

// RVA 0x34350; ?OpenStream@GTLibStorage@@UEAAJPEBGPEAXKKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenStream(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34350U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x34420; ?QueryInterface@GTLibStorage@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34420U)));
    return target(self, p0, p1);
}

// RVA 0x34480; ?QueryInterface@GTLibStream@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34480U)));
    return target(self, p0, p1);
}

// RVA 0x344C0; ?Read@GTLibStream@@UEAAJPEAXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Read(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x344C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x34520; ?Release@GTLibStorage@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStorage_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34520U)));
    return target(self);
}

// RVA 0x34580; ?Release@GTLibStream@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStream_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34580U)));
    return target(self);
}

// RVA 0x3461C; ?SortStreamInfo@GTLibStorage@@IEAAXPEAUStreamInfo@@I@Z; PDB internal.
inline void GTLibStorage_SortStreamInfo(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3461CU)));
    target(self, p0, p1);
}

// RVA 0x34770; ?SwapStreamInfos@GTLibStorage@@IEAAXPEAUStreamInfo@@0@Z; PDB internal.
inline void GTLibStorage_SwapStreamInfos(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34770U)));
    target(self, p0, p1);
}

// RVA 0x34800; ?Write@GTLibStream@@UEAAJPEBXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Write(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34800U)));
    return target(self, p0, p1, p2);
}

// RVA 0x34890; ?Create@SHEAP_MGR@@SAJPEAPEAV1@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t SHEAP_MGR_Create(void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34890U)));
    return target(p0, p1);
}

// RVA 0x348CC; ?Init@BLK_DESC@@QEAAJPEAVSHEAP_MGR@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Init(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x348CCU)));
    return target(self, p0, p1);
}

// RVA 0x34950; ?Read@BLK_DESC@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34950U)));
    return target(self, p0);
}

// RVA 0x349BC; ?Realloc@BLK_DESC@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Realloc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x349BCU)));
    return target(self, p0);
}

// RVA 0x34A28; ?Write@BLK_DESC@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34A28U)));
    return target(self, p0);
}

// RVA 0x34BB0; ?OpenFileLockBytes@@YAJHPEAGPEAPEAUILockBytes@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenFileLockBytes(std::int32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34BB0U)));
    return target(p0, p1, p2);
}

// RVA 0x34CD0; ?QueryInterface@FileLockBytes@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34CD0U)));
    return target(self, p0, p1);
}

// RVA 0x34CD0; ?QueryInterface@FileLockBytesMemory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34CD0U)));
    return target(self, p0, p1);
}

// RVA 0x34DB0; ?Release@FileLockBytes@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytes_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34DB0U)));
    return target(self);
}

// RVA 0x34F68; ?AddEntry@NAMMGR@@AEAAXI@Z; PDB internal.
inline void NAMMGR_AddEntry(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34F68U)));
    target(self, p0);
}

// RVA 0x3500C; ?BstrOfHlnam@NAMMGR@@QEBAJIPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_BstrOfHlnam(const void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3500CU)));
    return target(self, p0, p1);
}

// RVA 0x35058; ?BstrWOfHlnam@NAMMGR@@QEBAJIPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_BstrWOfHlnam(const void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35058U)));
    return target(self, p0, p1);
}

// RVA 0x3510C; ?FindTextNam@NAMMGR@@AEAAIPEBDIHPEAHH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_FindTextNam(void* self, const void* p0, std::uint32_t p1, std::int32_t p2, void* p3, std::int32_t p4) {
    using Fn = std::uint32_t (*)(void*, const void*, std::uint32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3510CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x35284; ?GenerateSortKey@NAMMGR@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_GenerateSortKey(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35284U)));
    return target(self);
}

// RVA 0x35304; ?GetHgnamOfStrLhash@NAMMGR@@QEAAJPEADKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_GetHgnamOfStrLhash(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35304U)));
    return target(self, p0, p1, p2);
}

// RVA 0x353B4; ?HashOfHlnam@NAMMGR@@QEAAKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_HashOfHlnam(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x353B4U)));
    return target(self, p0);
}

// RVA 0x353E8; ?HgnamOfHlnam@NAMMGR@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HgnamOfHlnam(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x353E8U)));
    return target(self, p0, p1);
}

// RVA 0x3541C; ?HgnamOfStr@NAMMGR@@QEAAJPEADPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HgnamOfStr(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3541CU)));
    return target(self, p0, p1);
}

// RVA 0x35470; ?HlnamOfStr@NAMMGR@@QEAAJPEBDPEAIHPEAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HlnamOfStr(void* self, const void* p0, void* p1, std::int32_t p2, void* p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::int32_t, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35470U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x355B4; ?HlnamOfStrIfExist@NAMMGR@@QEAAIPEBD@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_HlnamOfStrIfExist(void* self, const void* p0) {
    using Fn = std::uint32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x355B4U)));
    return target(self, p0);
}

// RVA 0x3560C; ?HlnamOfStrW@NAMMGR@@QEAAJPEBGPEAIHPEAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HlnamOfStrW(void* self, const void* p0, void* p1, std::int32_t p2, void* p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::int32_t, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3560CU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x3566C; ?Init@NAMMGR@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3566CU)));
    return target(self, p0, p1);
}

// RVA 0x35710; ?IsName@NAMMGR@@QEAAJPEADKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35710U)));
    return target(self, p0, p1, p2);
}

// RVA 0x357B8; ?Read@NAMMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x357B8U)));
    return target(self, p0);
}

// RVA 0x35814; ?StrOfHlnam@NAMMGR@@QEBAJIPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_StrOfHlnam(const void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35814U)));
    return target(self, p0, p1, p2);
}

// RVA 0x35864; ?StriEq@NAMMGR@@QEAAHPEBD0@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_StriEq(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35864U)));
    return target(self, p0, p1);
}

// RVA 0x35944; ?Write@NAMMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35944U)));
    return target(self, p0);
}

// RVA 0x359A4; ?AddChunkToFreeList@BLK_MGR@@AEAAXII@Z; PDB internal.
inline void BLK_MGR_AddChunkToFreeList(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x359A4U)));
    target(self, p0, p1);
}

// RVA 0x35AC4; ?AllocChunk2@BLK_MGR@@AEAAJPEAIII@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_AllocChunk2(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35AC4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x35B90; ?CbSizeChunkTrue@BLK_MGR@@AEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t BLK_MGR_CbSizeChunkTrue(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35B90U)));
    return target(self, p0);
}

// RVA 0x35BBC; ?CreateStandalone@BLK_MGR@@SAJPEAPEAV1@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_CreateStandalone(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35BBCU)));
    return target(p0, p1);
}

// RVA 0x35C60; ?Free@BLK_MGR@@QEAAXXZ; PDB internal.
inline void BLK_MGR_Free(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35C60U)));
    target(self);
}

// RVA 0x35C90; ?FreeChunk@BLK_MGR@@QEAAXII@Z; PDB internal.
inline void BLK_MGR_FreeChunk(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35C90U)));
    target(self, p0, p1);
}

// RVA 0x35CB4; ?HfreechunkOfCbSize@BLK_MGR@@AEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t BLK_MGR_HfreechunkOfCbSize(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35CB4U)));
    return target(self, p0);
}

// RVA 0x35D58; ?Init@BLK_MGR@@QEAAJPEAVSHEAP_MGR@@HH@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Init(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35D58U)));
    return target(self, p0, p1, p2);
}

// RVA 0x35DC8; ?Read@BLK_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35DC8U)));
    return target(self, p0);
}

// RVA 0x35E48; ?Trim@BLK_MGR@@AEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Trim(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35E48U)));
    return target(self, p0);
}

// RVA 0x35F24; ?Write@BLK_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35F24U)));
    return target(self, p0);
}

// RVA 0x3608C; ?AddNameToTable@GENPROJ_TYPEBIND@@QEAAJPEADIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_AddNameToTable(void* self, void* p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3608CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x36C8C; ?Init@GENPROJ_TYPEBIND@@QEAAJPEAVSHEAP_MGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_Init(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36C8CU)));
    return target(self, p0);
}

// RVA 0x36CE0; ?QueryProtocol@GENPROJ_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* GENPROJ_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36CE0U)));
    return target(self, p0);
}

// RVA 0x36D2C; ?Read@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36D2CU)));
    return target(self, p0);
}

// RVA 0x36D90; ?Release@GENPROJ_TYPEBIND@@UEAAXXZ; PDB internal.
inline void GENPROJ_TYPEBIND_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36D90U)));
    target(self);
}

// RVA 0x36DA4; ?RemoveNameFromTable@GENPROJ_TYPEBIND@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_RemoveNameFromTable(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36DA4U)));
    return target(self, p0);
}

// RVA 0x36E30; ?Write@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36E30U)));
    return target(self, p0);
}

// RVA 0x36FFC; ?AddNewWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_AddNewWord(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36FFCU)));
    return target(self, p0, p1);
}

// RVA 0x370DC; ?AddWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_AddWord(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x370DCU)));
    return target(self, p0, p1);
}

// RVA 0x37170; ?BuildCmptHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_BuildCmptHuffmanTree(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37170U)));
    return target(self, p0);
}

// RVA 0x37240; ?BuildHuffmanTree@DOCSTR_MGR@@AEAAJPEAPEAUWORD_ENTRY@@PEAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_BuildHuffmanTree(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37240U)));
    return target(self, p0, p1, p2);
}

// RVA 0x37418; ?CreateSubTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@0PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_CreateSubTree(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37418U)));
    return target(self, p0, p1, p2);
}

// RVA 0x374BC; ?GetDecodedDocStrOfHst@DOCSTR_MGR@@QEAAJPEAEPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetDecodedDocStrOfHst(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x374BCU)));
    return target(self, p0, p1);
}

// RVA 0x37674; ?GetEncodedDocStrOfHst@DOCSTR_MGR@@QEAAJIPEAPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetEncodedDocStrOfHst(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37674U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3774C; ?GetHstOfHelpString@DOCSTR_MGR@@QEAAJPEBDPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetHstOfHelpString(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3774CU)));
    return target(self, p0, p1);
}

// RVA 0x379A0; ?GetWord@DOCSTR_MGR@@AEAAJPEAXPEAEPEAIPEADH@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetWord(void* self, void* p0, void* p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x379A0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x37A30; ?Init@DOCSTR_MGR@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37A30U)));
    return target(self);
}

// RVA 0x37AD0; ?ParseString@DOCSTR_MGR@@AEAAJPEBDPEAPEAPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_ParseString(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37AD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x37C2C; ?ProcessDocStrings@DOCSTR_MGR@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_ProcessDocStrings(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37C2CU)));
    return target(self);
}

// RVA 0x37E9C; ?Read@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37E9CU)));
    return target(self, p0);
}

// RVA 0x37FFC; ?ReleaseHuffmanTree@DOCSTR_MGR@@AEAAXPEAUHUFFMAN_TREE_MEM@@@Z; PDB internal.
inline void DOCSTR_MGR_ReleaseHuffmanTree(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37FFCU)));
    target(self, p0);
}

// RVA 0x3814C; ?TraverseHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@PEAEI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_TraverseHuffmanTree(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3814CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x3820C; ?Write@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3820CU)));
    return target(self, p0);
}

// RVA 0x382E0; ?GetPathOfLoadedTypelib@OLE_TYPEMGR@@QEAAPEBGPEAUITypeLib@@H@Z; PDB internal.
[[nodiscard]] inline const void* OLE_TYPEMGR_GetPathOfLoadedTypelib(void* self, void* p0, std::int32_t p1) {
    using Fn = const void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x382E0U)));
    return target(self, p0, p1);
}

// RVA 0x38380; ?RefLibAttrOfLoadedTypeLib@OLE_TYPEMGR@@QEAAPEAUREFLIBATTR@@PEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline void* OLE_TYPEMGR_RefLibAttrOfLoadedTypeLib(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38380U)));
    return target(self, p0);
}

// RVA 0x383C0; ?SetGuidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@AEBU_GUID@@@Z; PDB internal.
inline void OLE_TYPEMGR_SetGuidOfLoadedTypelib(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x383C0U)));
    target(self, p0, p1);
}

// RVA 0x38420; ?SetLcidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@K@Z; PDB internal.
inline void OLE_TYPEMGR_SetLcidOfLoadedTypelib(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38420U)));
    target(self, p0, p1);
}

// RVA 0x3847C; ?FlushBuffer@DOCFILE_STREAM@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_FlushBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3847CU)));
    return target(self);
}

// RVA 0x38500; ?GetPos@DOCFILE_STREAM@@UEAAJPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_GetPos(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38500U)));
    return target(self, p0);
}

// RVA 0x38730; ?Read@DOCFILE_STREAM@@UEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Read(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38730U)));
    return target(self, p0, p1);
}

// RVA 0x38820; ?Release@DOCFILE_STREAM@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Release(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38820U)));
    return target(self);
}

// RVA 0x38900; ?SetPos@DOCFILE_STREAM@@UEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_SetPos(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38900U)));
    return target(self, p0);
}

// RVA 0x38980; ?Write@DOCFILE_STREAM@@UEAAJPEBXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Write(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38980U)));
    return target(self, p0, p1);
}

// RVA 0x38C10; ?AddFuncDesc@GEN_DTINFO@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38C10U)));
    return target(self, p0, p1);
}

// RVA 0x38CD0; ?AddImplType@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38CD0U)));
    return target(self, p0, p1);
}

// RVA 0x38E80; ?AddRefTypeInfo@GEN_DTINFO@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38E80U)));
    return target(self, p0, p1);
}

// RVA 0x390C0; ?AddVarDesc@GEN_DTINFO@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x390C0U)));
    return target(self, p0, p1);
}

// RVA 0x392D0; ?AllocDllentrydefnByName@ENTRYMGR@@QEAAJIPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_AllocDllentrydefnByName(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x392D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x39500; ?CreateInstance@GEN_DTINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39500U)));
    return target(self, p0, p1, p2);
}

// RVA 0x39620; ?DefineFuncAsDllEntry@GEN_DTINFO@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39620U)));
    return target(self, p0, p1, p2);
}

// RVA 0x39784; ?EnsureInDeclaredState@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsureInDeclaredState(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39784U)));
    return target(self);
}

// RVA 0x39800; ?EnsureInSemiDeclaredState@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsureInSemiDeclaredState(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39800U)));
    return target(self);
}

// RVA 0x39860; ?EnsurePartsRead@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsurePartsRead(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39860U)));
    return target(self);
}

// RVA 0x398E0; ?EnsurePartsRead@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_EnsurePartsRead(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x398E0U)));
    return target(self);
}

// RVA 0x398F0; ?GetDefnTypeBind@GEN_DTINFO@@UEAAJPEAPEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDefnTypeBind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x398F0U)));
    return target(self, p0);
}

// RVA 0x39BE0; ?GetDocumentation@GEN_DTINFO@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39BE0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x39DA0; ?GetDtmbrs@DYN_TYPEROOT@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetDtmbrs(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39DA0U)));
    return target(self, p0);
}

// RVA 0x39EF0; ?GetDynTypeMembers@GEN_DTINFO@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDynTypeMembers(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39EF0U)));
    return target(self, p0);
}

// RVA 0x39F28; ?GetEntMgr@DYN_TYPEROOT@@QEAAJPEAPEAVENTRYMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetEntMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39F28U)));
    return target(self, p0);
}

// RVA 0x3A140; ?GetFuncDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A140U)));
    return target(self, p0, p1);
}

// RVA 0x3A320; ?GetImpMgr@DYN_TYPEROOT@@QEAAJPEAPEAVIMPMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetImpMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A320U)));
    return target(self, p0);
}

// RVA 0x3A4E0; ?GetImplTypeFlags@GEN_DTINFO@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A4E0U)));
    return target(self, p0, p1);
}

// RVA 0x3A590; ?GetMops@CPTITypeInfoImpl@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A590U)));
    return target(self, p0, p1);
}

// RVA 0x3A590; ?GetMops@CTypeInfo2@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A590U)));
    return target(self, p0, p1);
}

// RVA 0x3A590; ?GetMops@GEN_DTINFO@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A590U)));
    return target(self, p0, p1);
}

// RVA 0x3A5B0; ?GetNames@GEN_DTINFO@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A5B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3A800; ?GetNextDepTypeInfo@GEN_DTINFO@@UEAAJPEAPEAVDYNTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetNextDepTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A800U)));
    return target(self, p0);
}

// RVA 0x3A890; ?GetRefTypeInfo@GEN_DTINFO@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A890U)));
    return target(self, p0, p1);
}

// RVA 0x3AB10; ?GetRefTypeOfImplType@GEN_DTINFO@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AB10U)));
    return target(self, p0, p1);
}

// RVA 0x3AC10; ?GetTypeAttr@GEN_DTINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AC10U)));
    return target(self, p0);
}

// RVA 0x3AF40; ?GetTypeComp@GEN_DTINFO@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AF40U)));
    return target(self, p0);
}

// RVA 0x3AFDC; ?GetTypeInfoOfImplType@@YAJPEAVGEN_DTINFO@@IPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfImplType(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AFDCU)));
    return target(p0, p1, p2);
}

// RVA 0x3B130; ?GetVarDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B130U)));
    return target(self, p0, p1);
}

// RVA 0x3B1C4; ?Hdllentrydefn@FUNC_DEFN@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FUNC_DEFN_Hdllentrydefn(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B1C4U)));
    return target(self);
}

// RVA 0x3B2FC; ?InterfaceFuncdescToDispatch@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_InterfaceFuncdescToDispatch(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B2FCU)));
    target(p0);
}

// RVA 0x3B3BC; ?IsFunkyDispinterface@@YAJPEAVGEN_DTINFO@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsFunkyDispinterface(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B3BCU)));
    return target(p0, p1);
}

// RVA 0x3B414; ?IsIdMungable@DYN_TYPEROOT@@QEAAHKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_IsIdMungable(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B414U)));
    return target(self, p0, p1);
}

// RVA 0x3B524; ?IsInterfaceSupported@@YAJPEAUITypeInfo@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsInterfaceSupported(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B524U)));
    return target(p0, p1);
}

// RVA 0x3B5E0; ?IsReady@GEN_DTINFO@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IsReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B5E0U)));
    return target(self);
}

// RVA 0x3B600; ?IterationNotInProgress@GEN_DTINFO@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IterationNotInProgress(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B600U)));
    return target(self);
}

// RVA 0x3B610; ?LayOut@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B610U)));
    return target(self);
}

// RVA 0x3B878; ?MakeDual@GEN_DTINFO@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_MakeDual(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3B878U)));
    return target(self);
}

// RVA 0x3BA28; ?MakeHimptypeLevels@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_MakeHimptypeLevels(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BA28U)));
    return target(self);
}

// RVA 0x3BB54; ?PdfntbindSemiDeclared@DYN_TYPEROOT@@QEAAJPEAPEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_PdfntbindSemiDeclared(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BB54U)));
    return target(self, p0);
}

// RVA 0x3BBA8; ?QtdefnResultOfHfdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z; PDB internal.
[[nodiscard]] inline void* TYPE_DATA_QtdefnResultOfHfdefn(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void* (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BBA8U)));
    return target(self, p0, p1);
}

// RVA 0x3BBE0; ?QueryInterface@GEN_DTINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BBE0U)));
    return target(self, p0, p1);
}

// RVA 0x3BC60; ?Read@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_Read(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BC60U)));
    return target(self);
}

// RVA 0x3BD70; ?Read@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Read(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BD70U)));
    return target(self);
}

// RVA 0x3BD80; ?ReadFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_ReadFixed(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BD80U)));
    return target(self, p0);
}

// RVA 0x3BE50; ?ReleaseFuncDesc@GEN_DTINFO@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BE50U)));
    target(self, p0);
}

// RVA 0x3BE60; ?ReleasePublicResources@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_ReleasePublicResources(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BE60U)));
    target(self);
}

// RVA 0x3BEA0; ?ReleaseTypeAttr@GEN_DTINFO@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BEA0U)));
    target(self, p0);
}

// RVA 0x3BEF0; ?ReleaseVarDesc@GEN_DTINFO@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BEF0U)));
    target(self, p0);
}

// RVA 0x3BF00; ?RemoveInternalRefs@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_RemoveInternalRefs(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BF00U)));
    target(self);
}

// RVA 0x3BF30; ?SetDocString@GEN_DTINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BF30U)));
    return target(self, p0);
}

// RVA 0x3BF70; ?SetFuncAndParamNames@GEN_DTINFO@@UEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3BF70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3C010; ?SetFuncDocString@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C010U)));
    return target(self, p0, p1);
}

// RVA 0x3C0C0; ?SetFuncHelpContext@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C0C0U)));
    return target(self, p0, p1);
}

// RVA 0x3C130; ?SetGuid@GEN_DTINFO@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C130U)));
    return target(self, p0);
}

// RVA 0x3C170; ?SetHelpContext@GEN_DTINFO@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C170U)));
    return target(self, p0);
}

// RVA 0x3C1B0; ?SetImplTypeFlags@GEN_DTINFO@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C1B0U)));
    return target(self, p0, p1);
}

// RVA 0x3C230; ?SetTypeDescAlias@GEN_DTINFO@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C230U)));
    return target(self, p0);
}

// RVA 0x3C2B0; ?SetTypeFlags@GEN_DTINFO@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C2B0U)));
    return target(self, p0);
}

// RVA 0x3C4A0; ?SetVarDocString@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C4A0U)));
    return target(self, p0, p1);
}

// RVA 0x3C530; ?SetVarHelpContext@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C530U)));
    return target(self, p0, p1);
}

// RVA 0x3C5A0; ?SetVarName@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C5A0U)));
    return target(self, p0, p1);
}

// RVA 0x3C630; ?SetVersion@GEN_DTINFO@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C630U)));
    return target(self, p0, p1);
}

// RVA 0x3C690; ?Write@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_Write(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C690U)));
    return target(self);
}

// RVA 0x3C750; ?Write@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Write(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C750U)));
    return target(self);
}

// RVA 0x3C760; ?WriteFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteFixed(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C760U)));
    return target(self, p0);
}

// RVA 0x3C850; ?WriteParts@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteParts(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C850U)));
    return target(self, p0);
}

// RVA 0x3C960; ?WriteToStream@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteToStream(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C960U)));
    return target(self, p0);
}

// RVA 0x3CA30; ?WriteToStream@GEN_DTINFO@@UEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_WriteToStream(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CA30U)));
    return target(self, p0);
}

// RVA 0x3CA40; ?ConvertBstrAlloc@@YAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrAlloc(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CA40U)));
    return target(p0, p1);
}

// RVA 0x3CA70; ?ConvertBstrToA@@YAJPEAGPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToA(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CA70U)));
    return target(p0, p1);
}

// RVA 0x3CB18; ?ConvertBstrToAInPlace@@YAJPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToAInPlace(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CB18U)));
    return target(p0);
}

// RVA 0x3CB64; ?ConvertBstrToWInPlace@@YAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToWInPlace(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CB64U)));
    return target(p0);
}

// RVA 0x3CBF4; ?ConvertStringAlloc@@YAJKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringAlloc(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CBF4U)));
    return target(p0, p1);
}

// RVA 0x3CC4C; ?ConvertStringFree@@YAXPEAD@Z; PDB internal.
inline void global_ConvertStringFree(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CC4CU)));
    target(p0);
}

// RVA 0x3CC8C; ?ConvertStringToA@@YAJPEBGPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringToA(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CC8CU)));
    return target(p0, p1);
}

// RVA 0x3CD48; ?ConvertStringToW@@YAJPEBDPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringToW(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CD48U)));
    return target(p0, p1);
}

// RVA 0x3CE70; ?AddRef@STL_TYPEINFO@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t STL_TYPEINFO_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CE70U)));
    return target(self);
}

// RVA 0x3CEB0; ?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CEB0U)));
    return target(self, p0, p1);
}

// RVA 0x3CEF0; ?QueryInterface@STL_TYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CEF0U)));
    return target(self, p0, p1);
}

// RVA 0x3CF90; ?RelInternalRef@STL_TYPEINFO@@QEAAXXZ; PDB internal.
inline void STL_TYPEINFO_RelInternalRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3CF90U)));
    target(self);
}

// RVA 0x3D020; ?Release@STL_TYPEINFO@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t STL_TYPEINFO_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D020U)));
    return target(self);
}

// RVA 0x3D0C4; ?ReleasePartner@STL_TYPEINFO@@QEAAXXZ; PDB internal.
inline void STL_TYPEINFO_ReleasePartner(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D0C4U)));
    target(self);
}

// RVA 0x3D0EC; ?SetContainingTypeLib@STL_TYPEINFO@@IEAAXPEAVGenericTypeLibOLE@@@Z; PDB internal.
inline void STL_TYPEINFO_SetContainingTypeLib(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D0ECU)));
    target(self, p0);
}

// RVA 0x3D150; ?SetModified@STL_TYPEINFO@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetModified(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D150U)));
    return target(self, p0);
}

// RVA 0x3D200; ?Bind@CDefnTypeComp@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D200U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x3D550; ?BindType@CDefnTypeComp@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D550U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3D748; ?Create@CDefnTypeComp@@SAJPEAPEAV1@PEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D748U)));
    return target(p0, p1);
}

// RVA 0x3D7C0; ?QueryInterface@CDefnTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D7C0U)));
    return target(self, p0, p1);
}

// RVA 0x3D900; ?Release@CDefnTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDefnTypeComp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D900U)));
    return target(self);
}

// RVA 0x3D950; ?AddNameToTable@GENPROJ_BINDNAME_TABLE@@QEAAJIIHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_AddNameToTable(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D950U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x3DA10; ?AddQgpbinddesc@GENPROJ_BINDNAME_TABLE@@IEAAXPEAUGENPROJ_BIND_DESC@@@Z; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_AddQgpbinddesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DA10U)));
    target(self, p0);
}

// RVA 0x3DABC; ?AllocCaches@GENPROJ_BINDNAME_TABLE@@IEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_AllocCaches(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DABCU)));
    return target(self, p0, p1);
}

// RVA 0x3DB64; ?FreeCaches@GENPROJ_BINDNAME_TABLE@@IEAAXXZ; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_FreeCaches(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DB64U)));
    target(self);
}

// RVA 0x3DBB0; ?GetBucketOfHlnam@GENPROJ_BINDNAME_TABLE@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BINDNAME_TABLE_GetBucketOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DBB0U)));
    return target(self, p0);
}

// RVA 0x3DBE8; ?Hlnam@GENPROJ_BIND_DESC@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BIND_DESC_Hlnam(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DBE8U)));
    return target(self);
}

// RVA 0x3DC0C; ?IndexOfHlnam@GENPROJ_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BINDNAME_TABLE_IndexOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DC0CU)));
    return target(self, p0);
}

// RVA 0x3DC8C; ?Init@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSHEAP_MGR@@PEAVNAMMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DC8CU)));
    return target(self, p0, p1);
}

// RVA 0x3DCEC; ?Read@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DCECU)));
    return target(self, p0);
}

// RVA 0x3DDC8; ?ReleaseResources@GENPROJ_BINDNAME_TABLE@@QEAAXXZ; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_ReleaseResources(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DDC8U)));
    target(self);
}

// RVA 0x3DE50; ?RemoveNameFromTableOfIbucket@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_RemoveNameFromTableOfIbucket(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DE50U)));
    return target(self, p0);
}

// RVA 0x3DF10; ?SetTableSize@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_SetTableSize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DF10U)));
    return target(self, p0);
}

// RVA 0x3E098; ?Write@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E098U)));
    return target(self, p0);
}

// RVA 0x3E200; ?AddRef@DYN_TYPEBIND@@UEAAXXZ; PDB internal.
inline void DYN_TYPEBIND_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E200U)));
    target(self);
}

// RVA 0x3E914; ?GetImplTypeFlags@VAR_DEFN@@QEBAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t VAR_DEFN_GetImplTypeFlags(const void* self) {
    using Fn = std::uint16_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E914U)));
    return target(self);
}

// RVA 0x3E940; ?GetTypeInfo@DYN_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E940U)));
    return target(self, p0);
}

// RVA 0x3E96C; ?HdefnOfIndex@DYN_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_HdefnOfIndex(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E96CU)));
    return target(self, p0);
}

// RVA 0x3E998; ?IndexFirstOfHlnam@DYN_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_IndexFirstOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E998U)));
    return target(self, p0);
}

// RVA 0x3E9CC; ?IndexNextOfHlnam@DYN_BINDNAME_TABLE@@QEBAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_IndexNextOfHlnam(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E9CCU)));
    return target(self, p0, p1);
}

// RVA 0x3EA00; ?QueryProtocol@DYN_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* DYN_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EA00U)));
    return target(self, p0);
}

// RVA 0x3EA4C; ?Read@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EA4CU)));
    return target(self, p0);
}

// RVA 0x3EB90; ?Release@DYN_TYPEBIND@@UEAAXXZ; PDB internal.
inline void DYN_TYPEBIND_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EB90U)));
    target(self);
}

// RVA 0x3EBA4; ?Write@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EBA4U)));
    return target(self, p0);
}

// RVA 0x3ECF8; ?ReadSz@STREAM@@QEAAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_ReadSz(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3ECF8U)));
    return target(self, p0);
}

// RVA 0x3ED98; ?AddFuncDesc@TYPE_DATA@@QEAAJIPEAUtagFUNCDESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddFuncDesc(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3ED98U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F3A0; ?AddImplType@TYPE_DATA@@QEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F3A0U)));
    return target(self, p0, p1);
}

// RVA 0x3F48C; ?AddVarDesc@TYPE_DATA@@QEAAJIPEAUtagVARDESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddVarDesc(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F48CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x3F7C8; ?AllocConstValOfVariant@TYPE_DATA@@AEAAJPEAUtagVARIANT@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocConstValOfVariant(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F7C8U)));
    return target(self, p0, p1);
}

// RVA 0x3FA7C; ?AllocTypeDefnOfTypeDesc@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@IPEAGHPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocTypeDefnOfTypeDesc(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FA7CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x3FEDC; ?AllocTypeDescOfTypeDefn@TYPE_DATA@@QEAAJIHPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocTypeDescOfTypeDefn(void* self, std::uint32_t p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FEDCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x4018C; ?CArgsOpt@FUNC_TYPE_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_TYPE_DEFN_CArgsOpt(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4018CU)));
    return target(self);
}

// RVA 0x401B4; ?EquivTypeDefnsIgnoreByRef@@YAJPEAVTYPE_DATA@@HG0HGGPEAHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EquivTypeDefnsIgnoreByRef(void* p0, std::int32_t p1, std::uint16_t p2, void* p3, std::int32_t p4, std::uint16_t p5, std::uint16_t p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t, void*, std::int32_t, std::uint16_t, std::uint16_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x401B4U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x40374; ?GetDocumentation@TYPE_DATA@@QEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40374U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x40514; ?GetDynTypeBindOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAVDYN_TYPEBIND@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetDynTypeBindOfHvdefn(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40514U)));
    return target(self, p0, p1, p2);
}

// RVA 0x405D4; ?GetEncodedHelpContext@TYPE_DATA@@QEAAJKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetEncodedHelpContext(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x405D4U)));
    return target(self, p0, p1);
}

// RVA 0x40674; ?GetFuncDefnForDoc@TYPE_DATA@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_GetFuncDefnForDoc(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40674U)));
    return target(self, p0);
}

// RVA 0x40754; ?GetFuncDesc@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40754U)));
    return target(self, p0, p1);
}

// RVA 0x407B8; ?GetFuncDescOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetFuncDescOfHfdefn(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x407B8U)));
    return target(self, p0, p1);
}

// RVA 0x40A98; ?GetNames@TYPE_DATA@@QEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40A98U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x40C98; ?GetRefTypeOfImplType@TYPE_DATA@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40C98U)));
    return target(self, p0, p1);
}

// RVA 0x40D24; ?GetTypeInfoOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUITypeInfo@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetTypeInfoOfHvdefn(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40D24U)));
    return target(self, p0, p1, p2);
}

// RVA 0x40E50; ?GetVarDesc@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40E50U)));
    return target(self, p0, p1);
}

// RVA 0x40EB8; ?GetVarDescOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetVarDescOfHvdefn(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40EB8U)));
    return target(self, p0, p1);
}

// RVA 0x412B8; ?HchunkConstMbrVal@MBR_VAR_DEFN@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t MBR_VAR_DEFN_HchunkConstMbrVal(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x412B8U)));
    return target(self);
}

// RVA 0x412EC; ?HchunkOfString@TYPE_DATA@@AEAAJPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_HchunkOfString(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x412ECU)));
    return target(self, p0, p1);
}

// RVA 0x41348; ?HfdefnNextOfHlnam@TYPE_DATA@@QEAAIIIPEAW4tagINVOKEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HfdefnNextOfHlnam(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41348U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41388; ?HfdefnOfIndex@TYPE_DATA@@QEAAJIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_HfdefnOfIndex(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41388U)));
    return target(self, p0, p1);
}

// RVA 0x413BC; ?HmvdefnOfIndex@TYPE_DATA@@AEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HmvdefnOfIndex(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x413BCU)));
    return target(self, p0);
}

// RVA 0x413DC; ?HvdefnOfHlnam@TYPE_DATA@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HvdefnOfHlnam(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x413DCU)));
    return target(self, p0);
}

// RVA 0x41410; ?IsSub@FUNC_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_DEFN_IsSub(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41410U)));
    return target(self);
}

// RVA 0x41448; ?PbConstVal@@YAPEAEPEAVTYPE_DATA@@PEAVVAR_DEFN@@@Z; PDB internal.
[[nodiscard]] inline void* global_PbConstVal(void* p0, void* p1) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41448U)));
    return target(p0, p1);
}

// RVA 0x41494; ?QtdefnOfHvdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z; PDB internal.
[[nodiscard]] inline void* TYPE_DATA_QtdefnOfHvdefn(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void* (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41494U)));
    return target(self, p0, p1);
}

// RVA 0x414CC; ?SetFuncAndParamNamesOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetFuncAndParamNamesOfHfdefn(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x414CCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x41678; ?SetFuncDocString@TYPE_DATA@@QEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41678U)));
    return target(self, p0, p1);
}

// RVA 0x416E0; ?SetFuncHelpContext@TYPE_DATA@@QEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x416E0U)));
    return target(self, p0, p1);
}

// RVA 0x41748; ?SetTypeDefnAlias@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetTypeDefnAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41748U)));
    return target(self, p0);
}

// RVA 0x417A0; ?SetVarDocString@TYPE_DATA@@QEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x417A0U)));
    return target(self, p0, p1);
}

// RVA 0x4180C; ?SetVarHelpContext@TYPE_DATA@@QEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4180CU)));
    return target(self, p0, p1);
}

// RVA 0x41874; ?SetVarName@TYPE_DATA@@QEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41874U)));
    return target(self, p0, p1);
}

// RVA 0x41928; ?StringOfHchunk@TYPE_DATA@@QEAAJIPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_StringOfHchunk(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41928U)));
    return target(self, p0, p1);
}

// RVA 0x419A0; ?UHelpContextOfEncoding@TYPE_DATA@@QEAAKG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_UHelpContextOfEncoding(void* self, std::uint16_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x419A0U)));
    return target(self, p0);
}

// RVA 0x419DC; ?UpdateADocString@TYPE_DATA@@QEAAJPEAVDOCSTR_MGR@@IPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_UpdateADocString(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x419DCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x41A70; ?UpdateDocStrings@TYPE_DATA@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_UpdateDocStrings(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41A70U)));
    return target(self);
}

// RVA 0x41EC8; ?CheckRemainingDep@IMPMGR@@QEAAJPEAW4DEPEND_KIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_CheckRemainingDep(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41EC8U)));
    return target(self, p0);
}

// RVA 0x42140; ?GetHimptypeIfExists@IMPMGR@@QEAAIPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t IMPMGR_GetHimptypeIfExists(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42140U)));
    return target(self, p0);
}

// RVA 0x421D0; ?HimptypeAlloc@IMPMGR@@AEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_HimptypeAlloc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x421D0U)));
    return target(self, p0);
}

// RVA 0x422FC; ?HimptypeNext@IMPMGR@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t IMPMGR_HimptypeNext(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x422FCU)));
    return target(self, p0);
}

// RVA 0x4231C; ?Init@IMPMGR@@QEAAJPEAVSHEAP_MGR@@PEAVBLK_DESC@@1PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Init(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4231CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x423AC; ?NewEntry@IMPMGR@@AEAAJPEAPEAVUB_IMPTYPE@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_NewEntry(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x423ACU)));
    return target(self, p0, p1);
}

// RVA 0x42410; ?Read@IMPMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42410U)));
    return target(self, p0);
}

// RVA 0x42564; ?RegisterDeclRefDep@IMPMGR@@QEAAJPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_RegisterDeclRefDep(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42564U)));
    return target(self, p0);
}

// RVA 0x425D4; ?ReleasePtinfo@IMPMGR@@AEAAXI@Z; PDB internal.
inline void IMPMGR_ReleasePtinfo(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x425D4U)));
    target(self, p0);
}

// RVA 0x42660; ?RemoveInternalRefs@IMPMGR@@QEAAXXZ; PDB internal.
inline void IMPMGR_RemoveInternalRefs(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42660U)));
    target(self);
}

// RVA 0x426BC; ?SetPtinfo@IMPMGR@@AEAAJIPEAUITypeInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_SetPtinfo(void* self, std::uint32_t p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x426BCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x427C0; ?Write@IMPMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x427C0U)));
    return target(self, p0);
}

// RVA 0x428E4; ?WriteLayoutEntries@IMPMGR@@QEAAJPEAVSTREAM@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_WriteLayoutEntries(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x428E4U)));
    return target(self, p0, p1);
}

// RVA 0x42980; ?QueryProtocol@DEFN_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* DEFN_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42980U)));
    return target(self, p0);
}

// RVA 0x42B70; ?AddRef@DYN_TYPEMEMBERS@@UEAAXXZ; PDB internal.
inline void DYN_TYPEMEMBERS_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42B70U)));
    target(self);
}

// RVA 0x42BE8; ?AllocHmembers@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_AllocHmembers(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42BE8U)));
    return target(self);
}

// RVA 0x42F10; ?BuildBindNameTable@DYN_TYPEMEMBERS@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_BuildBindNameTable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42F10U)));
    return target(self);
}

// RVA 0x43004; ?BuildNameCache@DYN_TYPEMEMBERS@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_BuildNameCache(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43004U)));
    return target(self, p0);
}

// RVA 0x4327C; ?GenerateOverrides@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_GenerateOverrides(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4327CU)));
    return target(self);
}

// RVA 0x43340; ?GetSize@DYN_TYPEMEMBERS@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_TYPEMEMBERS_GetSize(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43340U)));
    return target(self);
}

// RVA 0x43764; ?GetSizeAlignmentOfHtdefnUdt@DYN_TYPEMEMBERS@@QEAAJIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_GetSizeAlignmentOfHtdefnUdt(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43764U)));
    return target(self, p0, p1, p2);
}

// RVA 0x43834; ?Init@DYN_TYPEMEMBERS@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43834U)));
    return target(self, p0, p1);
}

// RVA 0x43930; ?IsHresultSub@FUNC_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_DEFN_IsHresultSub(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43930U)));
    return target(self);
}

// RVA 0x43970; ?Layout@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Layout(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43970U)));
    return target(self);
}

// RVA 0x43C28; ?LayoutMembers@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_LayoutMembers(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43C28U)));
    return target(self);
}

// RVA 0x43F20; ?MakeLaidOut@DYN_TYPEMEMBERS@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_MakeLaidOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43F20U)));
    return target(self);
}

// RVA 0x43F74; ?PnodeOfHlnam@PROPERTY_NODE@@QEAAPEAU1@I@Z; PDB internal.
[[nodiscard]] inline void* PROPERTY_NODE_PnodeOfHlnam(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43F74U)));
    return target(self, p0);
}

// RVA 0x43F90; ?Read@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43F90U)));
    return target(self, p0);
}

// RVA 0x44010; ?Release@DYN_TYPEMEMBERS@@UEAAXXZ; PDB internal.
inline void DYN_TYPEMEMBERS_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44010U)));
    target(self);
}

// RVA 0x44028; ?UpdateBinderOptimization@DYN_TYPEMEMBERS@@IEAAJIIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_UpdateBinderOptimization(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44028U)));
    return target(self, p0, p1, p2);
}

// RVA 0x441D4; ?UpdateNameCacheOfBaseClass@DYN_TYPEMEMBERS@@IEAAJPEAUITypeInfo@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_UpdateNameCacheOfBaseClass(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x441D4U)));
    return target(self, p0, p1);
}

// RVA 0x445E8; ?VerifyProperties@@YAJPEAVDYN_TYPEROOT@@PEAUPROPERTY_NODE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VerifyProperties(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x445E8U)));
    return target(p0, p1);
}

// RVA 0x44BD8; ?Write@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44BD8U)));
    return target(self, p0);
}

// RVA 0x44C58; ?AllocArrayDescriptor@TYPE_DATA@@AEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocArrayDescriptor(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44C58U)));
    return target(self, p0, p1);
}

// RVA 0x44CE4; ?AllocFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocFuncDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44CE4U)));
    return target(self, p0, p1);
}

// RVA 0x44D84; ?AllocMbrVarDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocMbrVarDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44D84U)));
    return target(self, p0, p1);
}

// RVA 0x44E1C; ?AllocTypeDefn@TYPE_DATA@@AEAAJIQEAW4TYPEDESCKIND@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocTypeDefn(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44E1CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x44E98; ?AllocVardefnPredeclared@TYPE_DATA@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocVardefnPredeclared(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44E98U)));
    return target(self);
}

// RVA 0x45068; ?AllocVirtualFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocVirtualFuncDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45068U)));
    return target(self, p0, p1);
}

// RVA 0x45108; ?AppendMbrVarDefn@TYPE_DATA@@AEAAXI@Z; PDB internal.
inline void TYPE_DATA_AppendMbrVarDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45108U)));
    target(self, p0);
}

// RVA 0x45184; ?DefnSize@TYPE_DEFN@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DEFN_DefnSize(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45184U)));
    return target(self);
}

// RVA 0x451E0; ?FreeArrayDescriptor@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeArrayDescriptor(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x451E0U)));
    target(self, p0);
}

// RVA 0x4521C; ?FreeFuncDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeFuncDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4521CU)));
    target(self, p0);
}

// RVA 0x453A0; ?FreeMbrVarDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeMbrVarDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x453A0U)));
    target(self, p0);
}

// RVA 0x4548C; ?FreeTypeDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeTypeDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4548CU)));
    target(self, p0);
}

// RVA 0x454D4; ?FreeTypeDefnResources@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeTypeDefnResources(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x454D4U)));
    target(self, p0);
}

// RVA 0x45564; ?HdefnOfHmember@TYPE_DATA@@QEAAIKPEAI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HdefnOfHmember(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45564U)));
    return target(self, p0, p1);
}

// RVA 0x455D4; ?HfdefnOfHmember@TYPE_DATA@@QEBAIKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HfdefnOfHmember(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x455D4U)));
    return target(self, p0, p1);
}

// RVA 0x45634; ?Init@TYPE_DATA@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45634U)));
    return target(self, p0, p1);
}

// RVA 0x456C8; ?Read@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x456C8U)));
    return target(self, p0);
}

// RVA 0x458B8; ?ReleaseDllentrydefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_ReleaseDllentrydefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x458B8U)));
    target(self, p0);
}

// RVA 0x45950; ?SizeofConstVal@TYPE_DATA@@QEAAIPEAVVAR_DEFN@@I@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_SizeofConstVal(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45950U)));
    return target(self, p0, p1);
}

// RVA 0x459B8; ?Write@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x459B8U)));
    return target(self, p0);
}

// RVA 0x45C1C; ?AllocDllentrydefn@ENTRYMGR@@AEAAJPEAIIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_AllocDllentrydefn(void* self, void* p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45C1CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x45CA4; ?DllEntryNameOfHchunk@ENTRYMGR@@QEAAJIPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_DllEntryNameOfHchunk(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45CA4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x45CEC; ?GetAddressOfDllentry@ENTRYMGR@@QEAAJIPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_GetAddressOfDllentry(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45CECU)));
    return target(self, p0, p1);
}

// RVA 0x45EE4; ?Read@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45EE4U)));
    return target(self, p0);
}

// RVA 0x45F9C; ?Write@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45F9CU)));
    return target(self, p0);
}

// RVA 0x46040; ?GetIDsOfNames@GEN_DTINFO@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46040U)));
    return target(self, p0, p1, p2);
}

// RVA 0x46510; ?GetInvokeArgs@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetInvokeArgs(void* self, std::uint32_t p0, void* p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint16_t, void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46510U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x46BA0; ?Invoke@GEN_DTINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46BA0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x4752C; ?VariantVtOfHtdefn@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@HPEAGPEAU_GUID@@PEAPEAUIRecordInfo@@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_VariantVtOfHtdefn(void* self, std::uint32_t p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4752CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x475E4; ?AddHdefn@DYN_BINDNAME_TABLE@@QEAAXI@Z; PDB internal.
inline void DYN_BINDNAME_TABLE_AddHdefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x475E4U)));
    target(self, p0);
}

// RVA 0x4764C; ?FindIndexOfHlnam@DYN_BINDNAME_TABLE@@IEBAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_FindIndexOfHlnam(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4764CU)));
    return target(self, p0, p1);
}

// RVA 0x476B4; ?GetBucketOfHlnam@DYN_BINDNAME_TABLE@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_GetBucketOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x476B4U)));
    return target(self, p0);
}

// RVA 0x476EC; ?Read@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x476ECU)));
    return target(self, p0);
}

// RVA 0x4775C; ?ReleaseTable@DYN_BINDNAME_TABLE@@QEAAXXZ; PDB internal.
inline void DYN_BINDNAME_TABLE_ReleaseTable(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4775CU)));
    target(self);
}

// RVA 0x47794; ?SetTableSize@DYN_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_SetTableSize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47794U)));
    return target(self, p0);
}

// RVA 0x47828; ?TraverseDefnList@DYN_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_TraverseDefnList(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47828U)));
    return target(self, p0);
}

// RVA 0x479BC; ?Write@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x479BCU)));
    return target(self, p0);
}

// RVA 0x47DFC; ?ConstDataFromVariant@CTypeLib2@@QEAAJPEAUtagVARIANT@@PEATHCONST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ConstDataFromVariant(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47DFCU)));
    return target(self, p0, p1);
}

// RVA 0x48140; ?GetItemCustomData@CTypeLib2@@QEAAJKPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetItemCustomData(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48140U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x48558; ?ReadTypeDescrs@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadTypeDescrs(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48558U)));
    return target(self);
}

// RVA 0x48590; ?SetItemCustomData@CTypeLib2@@QEAAJAEBU_GUID@@PEAUtagVARIANT@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetItemCustomData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48590U)));
    return target(self, p0, p1, p2);
}

// RVA 0x486A8; ?TypeDescrFromTYPEDESC@CTypeInfo2@@QEAAJPEAUtagTYPEDESC@@PEATHTYPE@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_TypeDescrFromTYPEDESC(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x486A8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x48D1C; ?MakeWriteable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_MakeWriteable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48D1CU)));
    return target(self);
}

// RVA 0x48F3C; ?ReadGuids@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadGuids(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48F3CU)));
    return target(self);
}

// RVA 0x48F70; ?ReadInfoRefs@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadInfoRefs(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48F70U)));
    return target(self);
}

// RVA 0x48FA4; ?Unload@ElemInfoTable@@QEAAXXZ; PDB internal.
inline void ElemInfoTable_Unload(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48FA4U)));
    target(self);
}

// RVA 0x49004; ?WriteBytes@CTypeLib2@@QEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteBytes(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49004U)));
    return target(self, p0, p1);
}

// RVA 0x49068; ?WriteLibHeader@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteLibHeader(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49068U)));
    return target(self);
}

// RVA 0x49504; ?WriteSeek@CTypeLib2@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteSeek(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49504U)));
    return target(self, p0);
}

// RVA 0x49560; ?ReleaseOutParamResources@@YAJPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ReleaseOutParamResources(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49560U)));
    return target(p0);
}

// RVA 0x4962C; ?AddChunkToFreeList@HEAP@@AEAAXKK@Z; PDB internal.
inline void HEAP_AddChunkToFreeList(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4962CU)));
    target(self, p0, p1);
}

// RVA 0x49778; ?Map64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Map64To32(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49778U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x49F24; ?Realloc@HEAP@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Realloc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49F24U)));
    return target(self, p0);
}

// RVA 0x49F68; ?Trim@HEAP@@AEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Trim(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49F68U)));
    return target(self, p0);
}

// RVA 0x4A024; ?Trim@HEAP@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Trim_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A024U)));
    return target(self);
}

// RVA 0x4A058; ?UnMap64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_UnMap64To32(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A058U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4A5D4; ?WriteHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_WriteHeader(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A5D4U)));
    return target(self, p0);
}

// RVA 0x4A600; ?WriteHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_WriteHeap(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A600U)));
    return target(self, p0);
}

// RVA 0x4A650; ?AddFuncDesc@CTypeInfo2@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4A650U)));
    return target(self, p0, p1);
}

// RVA 0x4AC10; ?AddImplType@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AC10U)));
    return target(self, p0, p1);
}

// RVA 0x4AEF0; ?AddRefTypeInfo@CTypeInfo2@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4AEF0U)));
    return target(self, p0, p1);
}

// RVA 0x4B010; ?AddVarDesc@CTypeInfo2@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B010U)));
    return target(self, p0, p1);
}

// RVA 0x4B368; ?AddressOfModuleFunc@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAUtagFuncDescr@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddressOfModuleFunc(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B368U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4B670; ?AllocVardescPredeclared@CTypeInfo2@@QEAAJPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AllocVardescPredeclared(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B670U)));
    return target(self, p0);
}

// RVA 0x4B700; ?Bind@CTypeInfo2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B700U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4B790; ?BindHname@CTypeInfo2@@QEAAJPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindHname(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, std::uint16_t p3, std::int32_t p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, std::uint16_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B790U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x4BAF8; ?BindHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@HPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindHnameBase(void* self, void* p0, std::int32_t p1, void* p2, std::uint32_t p3, std::uint32_t p4, std::uint16_t p5, std::int32_t p6, void* p7, void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::uint32_t, std::uint32_t, std::uint16_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BAF8U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// RVA 0x4BCB0; ?BindType@CTypeInfo2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BCB0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4BCE0; ?CreateInstance@CTypeInfo2@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BCE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4BE10; ?DefineFuncAsDllEntry@CTypeInfo2@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BE10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C010; ?DeleteFuncDesc@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteFuncDesc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C010U)));
    return target(self, p0);
}

// RVA 0x4C130; ?DeleteImplType@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteImplType(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C130U)));
    return target(self, p0);
}

// RVA 0x4C220; ?DeleteVarDesc@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteVarDesc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C220U)));
    return target(self, p0);
}

// RVA 0x4C2B0; ?DeleteVarDescByMemId@CTypeInfo2@@UEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteVarDescByMemId(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2B0U)));
    return target(self, p0);
}

// RVA 0x4C2FC; ?EnsureInfoBasesReadable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_EnsureInfoBasesReadable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2FCU)));
    return target(self);
}

// RVA 0x4C318; ?EnsureStringsReadable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_EnsureStringsReadable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C318U)));
    return target(self);
}

// RVA 0x4C340; ?GetAllCustData@CTypeInfo2@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C340U)));
    return target(self, p0);
}

// RVA 0x4C390; ?GetAllFuncCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllFuncCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C390U)));
    return target(self, p0, p1);
}

// RVA 0x4C3D0; ?GetAllImplTypeCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllImplTypeCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C3D0U)));
    return target(self, p0, p1);
}

// RVA 0x4C410; ?GetAllParamCustData@CTypeInfo2@@UEAAJIIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C410U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C470; ?GetAllVarCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllVarCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C470U)));
    return target(self, p0, p1);
}

// RVA 0x4C4B0; ?GetContainingTypeLib@CTypeInfo2@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C4B0U)));
    return target(self, p0, p1);
}

// RVA 0x4C500; ?GetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C500U)));
    return target(self, p0, p1);
}

// RVA 0x4C730; ?GetDocumentation2@CTypeInfo2@@UEAAJJKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C730U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4C9A0; ?GetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C9A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4C9E0; ?GetFuncCustDataInternal@CTypeInfo2@@QEAAJIKIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncCustDataInternal(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C9E0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4CC00; ?GetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CC00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4CC30; ?GetImplTypeCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeCustDataInternal(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CC30U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4CCF0; ?GetImplTypeFlags@CTypeInfo2@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CCF0U)));
    return target(self, p0, p1);
}

// RVA 0x4CDB0; ?GetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CDB0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4CE10; ?GetTypeComp@CTypeInfo2@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CE10U)));
    return target(self, p0);
}

// RVA 0x4CE50; ?GetTypeFlags@CTypeInfo2@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeFlags(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CE50U)));
    return target(self, p0);
}

// RVA 0x4CE80; ?GetTypeKind@CTypeInfo2@@UEAAJPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeKind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CE80U)));
    return target(self, p0);
}

// RVA 0x4CEA0; ?GetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CEA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4CED0; ?GetVarCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarCustDataInternal(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CED0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4CF90; ?GetVarIndexOfMemId@CTypeInfo2@@UEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarIndexOfMemId(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CF90U)));
    return target(self, p0, p1);
}

// RVA 0x4D010; ?Invalidate@CTypeInfo2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Invalidate(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D010U)));
    return target(self);
}

// RVA 0x4D058; ?IsNameHname@CTypeInfo2@@QEAAJPEAGKKHPEAPEAUNameEntry@@PEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_IsNameHname(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, std::int32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D058U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4D240; ?LayOut@CTypeInfo2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D240U)));
    return target(self);
}

// RVA 0x4D25C; ?LookupFuncDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_LookupFuncDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D25CU)));
    return target(self, p0, p1);
}

// RVA 0x4D290; ?SetAlignment@CTypeInfo2@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D290U)));
    return target(self, p0);
}

// RVA 0x4D360; ?SetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D360U)));
    return target(self, p0, p1);
}

// RVA 0x4D400; ?SetDocString@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D400U)));
    return target(self, p0);
}

// RVA 0x4D490; ?SetFuncAndParamNames@CTypeInfo2@@UEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D490U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4D6D0; ?SetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D6D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4D800; ?SetFuncDocString@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D800U)));
    return target(self, p0, p1);
}

// RVA 0x4D920; ?SetFuncHelpContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D920U)));
    return target(self, p0, p1);
}

// RVA 0x4DA30; ?SetFuncHelpStringContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncHelpStringContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DA30U)));
    return target(self, p0, p1);
}

// RVA 0x4DB40; ?SetGuid@CTypeInfo2@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DB40U)));
    return target(self, p0);
}

// RVA 0x4DC50; ?SetHelpContext@CTypeInfo2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DC50U)));
    return target(self, p0);
}

// RVA 0x4DCD0; ?SetHelpStringContext@CTypeInfo2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetHelpStringContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DCD0U)));
    return target(self, p0);
}

// RVA 0x4DD50; ?SetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DD50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4DE40; ?SetImplTypeFlags@CTypeInfo2@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DE40U)));
    return target(self, p0, p1);
}

// RVA 0x4DF10; ?SetName@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DF10U)));
    return target(self, p0);
}

// RVA 0x4E030; ?SetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E030U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4E170; ?SetTypeDescAlias@CTypeInfo2@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E170U)));
    return target(self, p0);
}

// RVA 0x4E240; ?SetTypeFlags@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E240U)));
    return target(self, p0);
}

// RVA 0x4E3BC; ?SetTypeInfoName@CTypeInfo2@@QEAAXPEAVInfoDef@@KPEAUNameEntry@@@Z; PDB internal.
inline void CTypeInfo2_SetTypeInfoName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E3BCU)));
    target(self, p0, p1, p2);
}

// RVA 0x4E410; ?SetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E410U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4E4F0; ?SetVarDocString@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E4F0U)));
    return target(self, p0, p1);
}

// RVA 0x4E5E0; ?SetVarHelpContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E5E0U)));
    return target(self, p0, p1);
}

// RVA 0x4E6B0; ?SetVarHelpStringContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarHelpStringContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E6B0U)));
    return target(self, p0, p1);
}

// RVA 0x4E780; ?SetVarName@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E780U)));
    return target(self, p0, p1);
}

// RVA 0x4E8A0; ?SetVersion@CTypeInfo2@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E8A0U)));
    return target(self, p0, p1);
}

// RVA 0x4E960; ?UpdateInfoDefOfName@CTypeInfo2@@QEAAXK@Z; PDB internal.
inline void CTypeInfo2_UpdateInfoDefOfName(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E960U)));
    target(self, p0);
}

// RVA 0x4EA10; ?Bind@CTypeLib2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EA10U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4EF20; ?BindType@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4EF20U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4F260; ?DeleteTypeInfo@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_DeleteTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F260U)));
    return target(self, p0);
}

// RVA 0x4F41C; ?FindAllNamesSlowly@CTypeLib2@@QEAAJPEAGKKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_FindAllNamesSlowly(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F41CU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x4F610; ?FindName@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F610U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4F860; ?GetAllCustData@CTypeLib2@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F860U)));
    return target(self, p0);
}

// RVA 0x4F8A0; ?GetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F8A0U)));
    return target(self, p0, p1);
}

// RVA 0x4F8E0; ?GetDocumentation2@CTypeLib2@@UEAAJHKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F8E0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4F990; ?GetDocumentation2Helper@CTypeLib2@@QEAAJKKKKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation2Helper(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4F990U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x4FD40; ?GetDocumentation@CTypeLib2@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD40U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x4FF38; ?GetHelpFile@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetHelpFile(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FF38U)));
    return target(self, p0, p1);
}

// RVA 0x500B0; ?GetLibStatistics@CTypeLib2@@UEAAJPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetLibStatistics(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x500B0U)));
    return target(self, p0, p1);
}

// RVA 0x500E0; ?GetTypeComp@CTypeLib2@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x500E0U)));
    return target(self, p0);
}

// RVA 0x50120; ?IsName@CTypeLib2@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50120U)));
    return target(self, p0, p1, p2);
}

// RVA 0x502F0; ?QueryInterface@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x502F0U)));
    return target(self, p0, p1);
}

// RVA 0x50428; ?ReleaseDesc@@YAXPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
inline void global_ReleaseDesc(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50428U)));
    target(p0, p1, p2);
}

// RVA 0x50470; ?SaveAllChanges@CTypeLib2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SaveAllChanges(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50470U)));
    return target(self);
}

// RVA 0x509C4; ?SetAFileName@CTypeLib2@@QEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetAFileName(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x509C4U)));
    return target(self, p0, p1);
}

// RVA 0x50A90; ?SetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50A90U)));
    return target(self, p0, p1);
}

// RVA 0x50AB0; ?SetDocString@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50AB0U)));
    return target(self, p0);
}

// RVA 0x50AE0; ?SetGuid@CTypeLib2@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50AE0U)));
    return target(self, p0);
}

// RVA 0x50B30; ?SetHelpFileName@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpFileName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50B30U)));
    return target(self, p0);
}

// RVA 0x50B50; ?SetHelpStringDll@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpStringDll(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50B50U)));
    return target(self, p0);
}

// RVA 0x50B70; ?SetLcid@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetLcid(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50B70U)));
    return target(self, p0);
}

// RVA 0x50BF0; ?SetLibFlags@CTypeLib2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetLibFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50BF0U)));
    return target(self, p0);
}

// RVA 0x50C10; ?SetName@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50C10U)));
    return target(self, p0);
}

// RVA 0x50C50; ?SetVersion@CTypeLib2@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50C50U)));
    return target(self, p0, p1);
}

// RVA 0x50CD0; ?UpdateNameBindingInfo@CTypeLib2@@QEAAXKPEAUNameEntry@@@Z; PDB internal.
inline void CTypeLib2_UpdateNameBindingInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50CD0U)));
    target(self, p0, p1);
}

// RVA 0x50D84; ?AllocGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_AllocGuidEntry(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50D84U)));
    return target(self, p0, p1, p2);
}

// RVA 0x50EB8; ?BstrOfHstring@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BstrOfHstring(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50EB8U)));
    return target(self, p0, p1);
}

// RVA 0x50F20; ?CreateInfoRef@CTypeLib2@@QEAAJPEAUITypeLib@@PEAUITypeInfo@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_CreateInfoRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50F20U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x51368; ?DeleteMemberName@CTypeLib2@@QEAAXK@Z; PDB internal.
inline void CTypeLib2_DeleteMemberName(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51368U)));
    target(self, p0);
}

// RVA 0x51398; ?GetPtlibStdole2@CTypeLib2@@QEAAJPEAPEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetPtlibStdole2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51398U)));
    return target(self, p0);
}

// RVA 0x5141C; ?HnameOfBucket@CTypeLib2@@AEBAKPEADII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_HnameOfBucket(const void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(const void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5141CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x514C4; ?HnameOfStrAIfExists@CTypeLib2@@QEBAKPEADPEAI1@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_HnameOfStrAIfExists(const void* self, void* p0, void* p1, void* p2) {
    using Fn = std::uint32_t (*)(const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x514C4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51560; ?HnameOfStrAIfExistsWithHashVal@CTypeLib2@@QEAAKPEADKPEAI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_HnameOfStrAIfExistsWithHashVal(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51560U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51600; ?HnameOfStrW@CTypeLib2@@QEAAJPEAGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HnameOfStrW(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51600U)));
    return target(self, p0, p1);
}

// RVA 0x51778; ?HnameOfStrWIfExists@CTypeLib2@@QEAAJPEAGKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HnameOfStrWIfExists(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51778U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51810; ?HstringOfStr@CTypeLib2@@QEAAJPEAGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HstringOfStr(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51810U)));
    return target(self, p0, p1);
}

// RVA 0x51988; ?InitGuidTable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_InitGuidTable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51988U)));
    return target(self);
}

// RVA 0x51A0C; ?InitNameTable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_InitNameTable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51A0CU)));
    return target(self);
}

// RVA 0x51B00; ?ReadNames@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadNames(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51B00U)));
    return target(self);
}

// RVA 0x51B38; ?AddElemDescr@ElemInfoTable@@QEAAJIGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddElemDescr(void* self, std::uint32_t p0, std::uint16_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51B38U)));
    return target(self, p0, p1, p2);
}

// RVA 0x51C50; ?AddFuncDescr@ElemInfoTable@@QEAAJIGHPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddFuncDescr(void* self, std::uint32_t p0, std::uint16_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51C50U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x51DB4; ?AddVarDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51DB4U)));
    return target(self, p0, p1);
}

// RVA 0x51E34; ?AdjustElemDescrs@ElemInfoTable@@QEAAXKIH@Z; PDB internal.
inline void ElemInfoTable_AdjustElemDescrs(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51E34U)));
    target(self, p0, p1, p2);
}

// RVA 0x520DC; ?DeleteAllNames@ElemInfoTable@@QEAAXPEAVCTypeLib2@@@Z; PDB internal.
inline void ElemInfoTable_DeleteAllNames(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x520DCU)));
    target(self, p0);
}

// RVA 0x52164; ?DeleteElemDescr@ElemInfoTable@@QEAAXPEAVCTypeLib2@@I@Z; PDB internal.
inline void ElemInfoTable_DeleteElemDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52164U)));
    target(self, p0, p1);
}

// RVA 0x52204; ?DeleteFuncDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_DeleteFuncDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52204U)));
    return target(self, p0, p1);
}

// RVA 0x52290; ?DeleteVarDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_DeleteVarDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52290U)));
    return target(self, p0, p1);
}

// RVA 0x522D0; ?ExpandFuncDescr@ElemInfoTable@@QEAAJKPEAPEAUtagFuncDescr@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_ExpandFuncDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x522D0U)));
    return target(self, p0, p1);
}

// RVA 0x5247C; ?ExpandVarDescr@ElemInfoTable@@QEAAJKPEAPEAUtagVarDescr@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_ExpandVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5247CU)));
    return target(self, p0, p1);
}

// RVA 0x52558; ?GetFuncIndexOfElemInvkind@ElemInfoTable@@QEAAJIIHPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetFuncIndexOfElemInvkind(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52558U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x52644; ?GetFuncIndexOfMemidInvkind@ElemInfoTable@@QEAAJJIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetFuncIndexOfMemidInvkind(void* self, std::int32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52644U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5269C; ?GetVarIndexOfMemid@ElemInfoTable@@QEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetVarIndexOfMemid(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5269CU)));
    return target(self, p0, p1);
}

// RVA 0x526E0; ?Write@ElemInfoTable32Bit@@QEAAJPEAVCTypeLib2@@PEAVElemInfoTable@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable32Bit_Write(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x526E0U)));
    return target(self, p0, p1);
}

// RVA 0x536B0; ?GetBstr@@YAJAEAPEAG0PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetBstr(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x536B0U)));
    return target(p0, p1, p2);
}

// RVA 0x57180; ?Div128By96@@YAKPEAK0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_Div128By96(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57180U)));
    return target(p0, p1);
}

// RVA 0x57360; ?FullDiv64By32@@YAKPEA_KK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_FullDiv64By32(void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57360U)));
    return target(p0, p1);
}

// RVA 0x573E0; ?ScaleResult@@YAHPEAKHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScaleResult(void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x573E0U)));
    return target(p0, p1, p2);
}

// RVA 0x575F4; ?SearchScale@@YAHKKH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SearchScale(std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x575F4U)));
    return target(p0, p1, p2);
}

// RVA 0x58090; ?BRECORD_GetCbRec@@YAXPEAKPEAE0@Z; PDB internal.
inline void global_BRECORD_GetCbRec(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x58090U)));
    target(p0, p1, p2);
}

// RVA 0x595E8; ?nls_number_to_bstr@@YAJKKPEAGPEAPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_nls_number_to_bstr(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x595E8U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x5B69C; ?AllocInvokeArgs@CDispTypeInfo@@AEAAJIPEAPEAUtagINVOKEARGS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_AllocInvokeArgs(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B69CU)));
    return target(self, p0, p1);
}

// RVA 0x5B830; ?GetDocumentation@CDispTypeInfo@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B830U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5B8A0; ?GetFuncDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B8A0U)));
    return target(self, p0, p1);
}

// RVA 0x5BA40; ?GetIDsOfNames@CDispTypeInfo@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BA40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5BB84; ?GetInvokeArgs@CDispTypeInfo@@AEAAJPEAUtagMETHODDATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagINVOKEARGS@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetInvokeArgs(void* self, void* p0, std::uint16_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BB84U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5BDC0; ?GetNames@CDispTypeInfo@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BDC0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5BEC0; ?GetRefTypeInfo@CDispTypeInfo@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BEC0U)));
    return target(self, p0, p1);
}

// RVA 0x5BF10; ?GetRefTypeOfImplType@CDispTypeInfo@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BF10U)));
    return target(self, p0, p1);
}

// RVA 0x5BF30; ?GetTypeAttr@CDispTypeInfo@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BF30U)));
    return target(self, p0);
}

// RVA 0x5C000; ?Invoke@CDispTypeInfo@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C000U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x5C270; ?PmdataOfDispid@CDispTypeInfo@@AEAAJJGPEAPEAUtagMETHODDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_PmdataOfDispid(void* self, std::int32_t p0, std::uint16_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C270U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5C2B0; ?QueryInterface@CDispTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C2B0U)));
    return target(self, p0, p1);
}

// RVA 0x5C310; ?Release@CDispTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispTypeInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C310U)));
    return target(self);
}

// RVA 0x5C340; ?ReleaseFuncDesc@CDispTypeInfo@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C340U)));
    target(self, p0);
}

// RVA 0x5C370; ?ReleaseInvokeArgs@CDispTypeInfo@@AEAAXPEAUtagINVOKEARGS@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseInvokeArgs(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C370U)));
    target(self, p0);
}

// RVA 0x5C400; ?ReleaseTypeAttr@CDispTypeInfo@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C400U)));
    target(self, p0);
}

// RVA 0x5C414; ?StrICmp@CDispTypeInfo@@QEAAHPEAGH0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_StrICmp(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C414U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5C4F0; ?AddRef@CStdDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDisp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C4F0U)));
    return target(self);
}

// RVA 0x5C508; ?Create@CStdDisp@@SAJPEAUIUnknown@@PEAXPEAUITypeInfo@@PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_Create(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C508U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5C5E0; ?GetIDsOfNames@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetIDsOfNames(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C5E0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5C640; ?GetTypeInfo@CStdDisp@@UEAAJIKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetTypeInfo(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C640U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5C680; ?GetTypeInfoCount@CStdDisp@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C680U)));
    return target(self, p0);
}

// RVA 0x5C6A0; ?Invoke@CStdDisp@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_Invoke(void* self, std::int32_t p0, const void* p1, std::uint32_t p2, std::uint16_t p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, const void*, std::uint32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C6A0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x5C720; ?QueryInterface@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C720U)));
    return target(self, p0, p1);
}

// RVA 0x5C740; ?QueryInterface@CStdDispUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDispUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C740U)));
    return target(self, p0, p1);
}

// RVA 0x5C7C0; ?Release@CStdDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDisp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C7C0U)));
    return target(self);
}

// RVA 0x5C7E0; ?Release@CStdDispUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDispUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C7E0U)));
    return target(self);
}

// RVA 0x5C910; ?Create@COleAutomationPSFactory@@SAPEAUIPSFactoryBuffer@@XZ; PDB internal.
[[nodiscard]] inline void* COleAutomationPSFactory_Create() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C910U)));
    return target();
}

// RVA 0x5C950; ?CreateProxy@COleAutomationPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_CreateProxy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C950U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5CBF0; ?CreateStub@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_CreateStub(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CBF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5CE40; ?QueryInterface@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CE40U)));
    return target(self, p0, p1);
}

// RVA 0x5CEA0; ?Release@COleAutomationPSFactory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t COleAutomationPSFactory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CEA0U)));
    return target(self);
}

// RVA 0x5DF30; ?ActualSize@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ActualSize(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5DF30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5E0D0; ?AddRef@CRecordInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CRecordInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E0D0U)));
    return target(self);
}

// RVA 0x5E660; ?CanPack@?$LinearCookieSegManager@$0BN@@@AEAAHAEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__CanPack(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E660U)));
    return target(self, p0, p1);
}

// RVA 0x5E6B8; ?CopyTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAVCRecordInfo@@1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CopyTypeDesc(void* p0, void* p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E6B8U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x5E920; ?CreateInstance@CStubRecordInfoCF@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E920U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5E94C; ?DispUDT@@YAHPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DispUDT(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E94CU)));
    return target(p0);
}

// RVA 0x5EB20; ?FieldClear@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_FieldClear(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EB20U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5ED20; ?FieldCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_FieldCopy(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ED20U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5EFD0; ?Free@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Free(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EFD0U)));
    return target(self, p0);
}

// RVA 0x5F070; ?GetField@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetField(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F070U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5F110; ?GetFieldNames@CRecordInfo@@UEAAJPEAKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetFieldNames(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F110U)));
    return target(self, p0, p1);
}

// RVA 0x5F220; ?GetFieldNoCopy@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetFieldNoCopy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F220U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5F2D0; ?GetGuid@CRecordInfo@@UEAAJPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetGuid(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F2D0U)));
    return target(self, p0);
}

// RVA 0x5F310; ?GetHRefOfRecordInfo@CRecordInfo@@UEAAJPEAUIRecordInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetHRefOfRecordInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F310U)));
    return target(self, p0, p1);
}

// RVA 0x5F380; ?GetName@CRecordInfo@@UEAAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F380U)));
    return target(self, p0);
}

// RVA 0x5F3D0; ?GetRefRecordInfo@CRecordInfo@@UEAAJKPEAPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetRefRecordInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5F444; ?GetRpcTypeMarshal@@YAJPEAUITypeInfo@@PEAPEAUITypeMarshal@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRpcTypeMarshal(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F444U)));
    return target(p0, p1);
}

// RVA 0x5F4D0; ?GetSize@CRecordInfo@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetSize(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F4D0U)));
    return target(self, p0);
}

// RVA 0x5F4F0; ?GetTypeInfo@CRecordInfo@@UEAAJPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F4F0U)));
    return target(self, p0);
}

// RVA 0x5F530; ?GrowByChunk@?$LinearCookieSegManager@$0BN@@@AEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__GrowByChunk(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F530U)));
    return target(self);
}

// RVA 0x5F600; ?GrowByOne@?$LinearCookieSegManager@$0BN@@@AEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__GrowByOne(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F600U)));
    return target(self);
}

// RVA 0x5F670; ?IndexOfField@CRecordInfo@@UEAAJPEBGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IndexOfField(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F670U)));
    return target(self, p0, p1);
}

// RVA 0x5F968; ?IsEnum@@YAHPEAUITypeInfo@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsEnum(void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F968U)));
    return target(p0, p1);
}

// RVA 0x5FA00; ?IsMatchingType@CRecordInfo@@UEAAHPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IsMatchingType(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA00U)));
    return target(self, p0);
}

// RVA 0x5FA64; ?IsTrusted@CRecordInfo@@SAHPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IsTrusted(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA64U)));
    return target(p0);
}

// RVA 0x5FAE8; ?Lookup@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* HashTable_Lookup(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FAE8U)));
    return target(self, p0);
}

// RVA 0x5FBD0; ?MakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MakeVar(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBD0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x60250; ?MakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAPEAUtagSAFEARRAY@@PEAXKPEAUtagVARIANT@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MakeVarNoCopy(void* self, void* p0, void* p1, void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60250U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x60680; ?Marshal@CRecordInfo@@UEAAJPEAXK0KPEAEPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Marshal(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60680U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x60750; ?MarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60750U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x60870; ?PutField@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_PutField(void* self, std::uint32_t p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60870U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x60920; ?PutFieldNoCopy@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_PutFieldNoCopy(void* self, std::uint32_t p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60920U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x609D0; ?QueryInterface@CRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x609D0U)));
    return target(self, p0, p1);
}

// RVA 0x60AB0; ?QueryInterface@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60AB0U)));
    return target(self, p0, p1);
}

// RVA 0x60B00; ?RecordClear@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordClear(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60B00U)));
    return target(self, p0);
}

// RVA 0x60B90; ?RecordCopy@CRecordInfo@@UEAAJPEAX0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordCopy(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60B90U)));
    return target(self, p0, p1);
}

// RVA 0x60CC0; ?RecordCreate@CRecordInfo@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CRecordInfo_RecordCreate(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60CC0U)));
    return target(self);
}

// RVA 0x60D00; ?RecordCreateCopy@CRecordInfo@@UEAAJPEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordCreateCopy(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60D00U)));
    return target(self, p0, p1);
}

// RVA 0x60E40; ?RecordDestroy@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordDestroy(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60E40U)));
    return target(self, p0);
}

// RVA 0x60E80; ?RecordInit@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordInit(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60E80U)));
    return target(self, p0);
}

// RVA 0x60EB0; ?Release@CRecordInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CRecordInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60EB0U)));
    return target(self);
}

// RVA 0x61070; ?ReleaseTdesc@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ReleaseTdesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61070U)));
    return target(self, p0);
}

// RVA 0x61110; ?Remove@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* HashTable_Remove(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61110U)));
    return target(self, p0);
}

// RVA 0x611C8; ?RemoveInd@@YAXPEAUtagVARIANT@@@Z; PDB internal.
inline void global_RemoveInd(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x611C8U)));
    target(p0);
}

// RVA 0x612D0; ?Size@CRecordInfo@@UEAAJPEAXK0PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Size(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x612D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x61390; ?TakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVar(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61390U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x61A20; ?TakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarNoCopy(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61A20U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x61E60; ?TakeVarNoCopyRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarNoCopyRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61E60U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x61EC0; ?TakeVarRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61EC0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x62120; ?Unmarshal@CRecordInfo@@UEAAJPEAXKKPEAEPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Unmarshal(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62120U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x621F0; ?UnmarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x621F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x623D4; ?VtTdescToVar@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VtTdescToVar(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x623D4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x64FF0; ?GetUserInfo@@YAXPEAPEAD@Z; PDB internal.
inline void global_GetUserInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64FF0U)));
    target(p0);
}

// RVA 0x65120; ?IntOfString@@YAJKPEAGPEAH1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IntOfString(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65120U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x65C8C; ?IsIntOverflow@@YAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsIntOverflow(std::int32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65C8CU)));
    return target(p0, p1);
}

// RVA 0x65CB4; ?IsPrefix@@YAIPEBGI0PEBUtagDATEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_IsPrefix(const void* p0, std::uint32_t p1, const void* p2, const void* p3) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65CB4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x66018; ?IsSameUser@@YAHPEAD0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsSameUser(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66018U)));
    return target(p0, p1);
}

// RVA 0x66438; ?ResizeExtraPool@@YAJPEAUtagDATEINFO@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ResizeExtraPool(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66438U)));
    return target(p0, p1);
}

// RVA 0x680BC; ?FormatVarToNum@@YAJPEAUtagVARIANT@@0K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FormatVarToNum(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x680BCU)));
    return target(p0, p1, p2);
}

// RVA 0x682A8; ?GetMediumDateFormat@@YAXAEAPEAEK@Z; PDB internal.
inline void global_GetMediumDateFormat(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x682A8U)));
    target(p0, p1);
}

// RVA 0x68394; ?GetNlsFormat@@YAXKAEAPEAEK@Z; PDB internal.
inline void global_GetNlsFormat(std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68394U)));
    target(p0, p1, p2);
}

// RVA 0x68554; ?ParseFormatString@@YAJPEAGHPEAEHHHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseFormatString(void* p0, std::int32_t p1, void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::int32_t, std::int32_t, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68554U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x692F8; ?TokenizeNumericFormat@@YAJPEAEHHHHHHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TokenizeNumericFormat(void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, std::int32_t p5, std::int32_t p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x692F8U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x6BEE8; ?IsValidDate@@YAJN@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidDate(double p0) {
    using Fn = std::int32_t (*)(double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BEE8U)));
    return target(p0);
}

// RVA 0x6C03C; ?CacheFuncDescs@CProxUniv@@QEAAJPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_CacheFuncDescs(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C03CU)));
    return target(self, p0);
}

// RVA 0x6C1C0; ?CanWeRemoteIt@@YAJPEAUITypeInfo@@PEAPEAU1@PEAGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CanWeRemoteIt(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C1C0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x6C360; ?Connect@CPriv@CProxUniv@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C360U)));
    return target(self, p0);
}

// RVA 0x6C3C0; ?Connect@CStubUniv@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C3C0U)));
    return target(self, p0);
}

// RVA 0x6C420; ?CountRefs@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C420U)));
    return target(self);
}

// RVA 0x6C43C; ?Create@CProxUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C43CU)));
    return target(p0, p1, p2);
}

// RVA 0x6C5F4; ?Create@CStubUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C5F4U)));
    return target(p0, p1, p2);
}

// RVA 0x6C6D0; ?Disconnect@CPriv@CProxUniv@@UEAAXXZ; PDB internal.
inline void CPriv_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C6D0U)));
    target(self);
}

// RVA 0x6C710; ?Disconnect@CStubUniv@@UEAAXXZ; PDB internal.
inline void CStubUniv_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C710U)));
    target(self);
}

// RVA 0x6C75C; ?DispatchMethod@CStubUniv@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_DispatchMethod(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C75CU)));
    return target(self, p0);
}

// RVA 0x6CBCC; ?GetVtableSize@CVtableSizeCache@@SAJAEBU_GUID@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CVtableSizeCache_GetVtableSize(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CBCCU)));
    return target(p0, p1);
}

// RVA 0x6CD80; ?Invoke@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CD80U)));
    return target(self, p0, p1);
}

// RVA 0x6CEE0; ?IsIIDSupported@CStubUniv@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubUniv_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CEE0U)));
    return target(self, p0);
}

// RVA 0x6CF0C; ?Lookup@CVtableSizeCache@@CAPEAUVtableSize@1@AEBU_GUID@@PEAH@Z; PDB internal.
[[nodiscard]] inline void* CVtableSizeCache_Lookup(const void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CF0CU)));
    return target(p0, p1);
}

// RVA 0x6CF98; ?PSInit@CProxUniv@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_PSInit(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CF98U)));
    return target(self);
}

// RVA 0x6D110; ?PSInit@CStubUniv@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_PSInit(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D110U)));
    return target(self);
}

// RVA 0x6D220; ?QueryInterface@CPriv@CProxUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D220U)));
    return target(self, p0, p1);
}

// RVA 0x6D2E0; ?QueryInterface@CStubUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D2E0U)));
    return target(self, p0, p1);
}

// RVA 0x6D370; ?Release@CPriv@CProxUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPriv_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D370U)));
    return target(self);
}

// RVA 0x6D3A0; ?Release@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D3A0U)));
    return target(self);
}

// RVA 0x6D400; ?ReleaseMarshalBuffer@CPriv@CProxUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D400U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6D410; ?ReleaseMarshalBuffer@CProxUniv@@QEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D410U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6D560; ?ReleaseMarshalBuffer@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D560U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6D7BC; ?TryInvokeCall@@YAJPEAVCProxUniv@@PEAUIStream@@J@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TryInvokeCall(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D7BCU)));
    return target(p0, p1, p2);
}

// RVA 0x6D810; ?VarVtOfIface@@YAJPEAUITypeInfo@@PEAUtagTYPEATTR@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfIface(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D810U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x6D850; ?VarVtOfTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfTypeDesc(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D850U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x6DA18; ?VarVtOfUDT@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfUDT(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DA18U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x70C50; ?wil_details_NtQueryWnfStateData@@YAJPEBU__WIL__WNF_STATE_NAME@@PEBU__WIL__WNF_TYPE_ID@@PEBXPEAKPEAX3@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_NtQueryWnfStateData(const void* p0, const void* p1, const void* p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(const void*, const void*, const void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70C50U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x70CD0; ?wil_details_NtUpdateWnfStateData@@YAJPEBU__WIL__WNF_STATE_NAME@@PEBXKPEBU__WIL__WNF_TYPE_ID@@1KK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_NtUpdateWnfStateData(const void* p0, const void* p1, std::uint32_t p2, const void* p3, const void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(const void*, const void*, std::uint32_t, const void*, const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70CD0U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x70E08; ?wil_details_StagingConfig_FireNotification@@YAJPEAUwil_details_StagingConfig@@IGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_wil_details_StagingConfig_FireNotification(void* p0, std::uint32_t p1, std::uint16_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70E08U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x70FB4; ?wil_details_StagingConfig_Free@@YAXPEAUwil_details_StagingConfig@@@Z; PDB internal.
inline void global_wil_details_StagingConfig_Free(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70FB4U)));
    target(p0);
}

// RVA 0x714CC; ?BRECORD_ValidateBuffer@@YAXPEAKPEAEIH@Z; PDB internal.
inline void global_BRECORD_ValidateBuffer(void* p0, void* p1, std::uint32_t p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x714CCU)));
    target(p0, p1, p2, p3);
}

// RVA 0x716CC; ?SafeArray_RetrieveRecordSize@@YAIPEAKAEAVSafeBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_SafeArray_RetrieveRecordSize(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x716CCU)));
    return target(p0, p1, p2);
}

// RVA 0x718A0; ?AddRef@CPDDispImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDDispImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x718A0U)));
    return target(self);
}

// RVA 0x718C0; ?Connect@CPDProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x718C0U)));
    return target(self, p0);
}

// RVA 0x71914; ?Create@CProxDisp@@SAPEAUIUnknown@@PEAU2@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CProxDisp_Create(void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71914U)));
    return target(p0, p1);
}

// RVA 0x719A0; ?Disconnect@CPDProxImpl@@UEAAXXZ; PDB internal.
inline void CPDProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x719A0U)));
    target(self);
}

// RVA 0x719E0; ?GetIDsOfNames@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetIDsOfNames(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x719E0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x71A20; ?GetTypeInfo@CPDDispImpl@@UEAAJIKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetTypeInfo(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71A20U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71A50; ?GetTypeInfoCount@CPDDispImpl@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71A50U)));
    return target(self, p0);
}

// RVA 0x71A70; ?Invoke@CPDDispImpl@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_Invoke(void* self, std::int32_t p0, const void* p1, std::uint32_t p2, std::uint16_t p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, const void*, std::uint32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71A70U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x725E0; ?QueryInterface@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x725E0U)));
    return target(self, p0, p1);
}

// RVA 0x72600; ?QueryInterface@CPDProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72600U)));
    return target(self, p0, p1);
}

// RVA 0x72610; ?QueryInterface@CPDUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72610U)));
    return target(self, p0, p1);
}

// RVA 0x726E0; ?Release@CPDDispImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDDispImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x726E0U)));
    return target(self);
}

// RVA 0x72700; ?Release@CPDProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72700U)));
    return target(self);
}

// RVA 0x72710; ?Release@CPDUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72710U)));
    return target(self);
}

// RVA 0x72750; ?SysKind@CPDDispImpl@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72750U)));
    return target(self);
}

// RVA 0x72870; ?AddRef@CPEVEnumVARIANTImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVEnumVARIANTImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72870U)));
    return target(self);
}

// RVA 0x72870; ?AddRef@CPSupErrSupImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrSupImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72870U)));
    return target(self);
}

// RVA 0x72870; ?AddRef@CPTITypeInfoImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTITypeInfoImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72870U)));
    return target(self);
}

// RVA 0x72890; ?Clone@CPEVEnumVARIANTImpl@@UEAAJPEAPEAUIEnumVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72890U)));
    return target(self, p0);
}

// RVA 0x72990; ?Connect@CPEVProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72990U)));
    return target(self, p0);
}

// RVA 0x72990; ?Connect@CPSupErrProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72990U)));
    return target(self, p0);
}

// RVA 0x72990; ?Connect@CPTIProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72990U)));
    return target(self, p0);
}

// RVA 0x729D8; ?Create@CProxEnumVARIANT@@SAPEAUIUnknown@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* CProxEnumVARIANT_Create(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x729D8U)));
    return target(p0);
}

// RVA 0x72A50; ?Disconnect@CPEVProxImpl@@UEAAXXZ; PDB internal.
inline void CPEVProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72A50U)));
    target(self);
}

// RVA 0x72A50; ?Disconnect@CPSupErrProxImpl@@UEAAXXZ; PDB internal.
inline void CPSupErrProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72A50U)));
    target(self);
}

// RVA 0x72A50; ?Disconnect@CPTIProxImpl@@UEAAXXZ; PDB internal.
inline void CPTIProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72A50U)));
    target(self);
}

// RVA 0x72A90; ?Next@CPEVEnumVARIANTImpl@@UEAAJKPEAUtagVARIANT@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Next(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72A90U)));
    return target(self, p0, p1, p2);
}

// RVA 0x72CA0; ?QueryInterface@CPEVEnumVARIANTImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72CA0U)));
    return target(self, p0, p1);
}

// RVA 0x72CA0; ?QueryInterface@CPSupErrSupImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrSupImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72CA0U)));
    return target(self, p0, p1);
}

// RVA 0x72CA0; ?QueryInterface@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72CA0U)));
    return target(self, p0, p1);
}

// RVA 0x72CC0; ?QueryInterface@CPEVProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72CC0U)));
    return target(self, p0, p1);
}

// RVA 0x72CD0; ?QueryInterface@CPEVUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72CD0U)));
    return target(self, p0, p1);
}

// RVA 0x72D80; ?Release@CPEVEnumVARIANTImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVEnumVARIANTImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72D80U)));
    return target(self);
}

// RVA 0x72D80; ?Release@CPSupErrSupImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrSupImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72D80U)));
    return target(self);
}

// RVA 0x72D80; ?Release@CPTITypeInfoImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTITypeInfoImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72D80U)));
    return target(self);
}

// RVA 0x72DA0; ?Release@CPEVProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72DA0U)));
    return target(self);
}

// RVA 0x72DB0; ?Release@CPEVUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72DB0U)));
    return target(self);
}

// RVA 0x72E20; ?Reset@CPEVEnumVARIANTImpl@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Reset(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72E20U)));
    return target(self);
}

// RVA 0x72EF0; ?Skip@CPEVEnumVARIANTImpl@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Skip(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72EF0U)));
    return target(self, p0);
}

// RVA 0x72FE4; ?Create@CProxTypeInfo@@SAPEAUIUnknown@@PEAU2@H@Z; PDB internal.
[[nodiscard]] inline void* CProxTypeInfo_Create(void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72FE4U)));
    return target(p0, p1);
}

// RVA 0x73070; ?CreateInstance@CPTITypeInfoImpl@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73070U)));
    return target(self, p0, p1, p2);
}

// RVA 0x731B8; ?DoReleaseDanglingParamDesc@@YAXPEAUtagPARAMDESC@@@Z; PDB internal.
inline void global_DoReleaseDanglingParamDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x731B8U)));
    target(p0);
}

// RVA 0x731F0; ?DoReleaseDanglingTypeDesc@@YAXPEAUtagTYPEDESC@@@Z; PDB internal.
inline void global_DoReleaseDanglingTypeDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x731F0U)));
    target(p0);
}

// RVA 0x73288; ?DoReleaseFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_DoReleaseFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73288U)));
    target(p0);
}

// RVA 0x7331C; ?DoReleaseTypeAttr@@YAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void global_DoReleaseTypeAttr(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7331CU)));
    target(p0);
}

// RVA 0x73354; ?DoReleaseVarDesc@@YAXPEAUtagVARDESC@@@Z; PDB internal.
inline void global_DoReleaseVarDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73354U)));
    target(p0);
}

// RVA 0x73670; ?GetAllCustData@CPTITypeInfoImpl@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73670U)));
    return target(self, p0);
}

// RVA 0x736C0; ?GetAllFuncCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllFuncCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x736C0U)));
    return target(self, p0, p1);
}

// RVA 0x73710; ?GetAllImplTypeCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllImplTypeCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73710U)));
    return target(self, p0, p1);
}

// RVA 0x73760; ?GetAllParamCustData@CPTITypeInfoImpl@@UEAAJIIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73760U)));
    return target(self, p0, p1, p2);
}

// RVA 0x737C0; ?GetAllVarCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllVarCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x737C0U)));
    return target(self, p0, p1);
}

// RVA 0x73810; ?GetContainingTypeLib@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73810U)));
    return target(self, p0, p1);
}

// RVA 0x73990; ?GetCustData@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73990U)));
    return target(self, p0, p1);
}

// RVA 0x739DC; ?GetCustDataProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@KPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetCustDataProxy(void* p0, void* p1, const void* p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x739DCU)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x73EF0; ?GetDocumentation2@CPTITypeInfoImpl@@UEAAJJKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73EF0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x73F30; ?GetDocumentation@CPTITypeInfoImpl@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73F30U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x73F70; ?GetDocumentationX@CPTITypeInfoImpl@@EEAAJJPEAPEAG0PEAK0KK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentationX(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73F70U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x742F0; ?GetFuncCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x742F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x74350; ?GetFuncDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74350U)));
    return target(self, p0, p1);
}

// RVA 0x746A0; ?GetImplTypeCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x746A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x74700; ?GetImplTypeFlags@CPTITypeInfoImpl@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74700U)));
    return target(self, p0, p1);
}

// RVA 0x74870; ?GetNames@CPTITypeInfoImpl@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74870U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x74B00; ?GetParamCustData@CPTITypeInfoImpl@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74B00U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x74B70; ?GetRefTypeInfo@CPTITypeInfoImpl@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74B70U)));
    return target(self, p0, p1);
}

// RVA 0x74CB0; ?GetRefTypeOfImplType@CPTITypeInfoImpl@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74CB0U)));
    return target(self, p0, p1);
}

// RVA 0x74E20; ?GetTypeAttr@CPTITypeInfoImpl@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74E20U)));
    return target(self, p0);
}

// RVA 0x74FD0; ?GetTypeComp@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74FD0U)));
    return target(self, p0);
}

// RVA 0x750E0; ?GetTypeFlags@CPTITypeInfoImpl@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeFlags(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x750E0U)));
    return target(self, p0);
}

// RVA 0x75230; ?GetTypeKind@CPTITypeInfoImpl@@UEAAJPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeKind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75230U)));
    return target(self, p0);
}

// RVA 0x75380; ?GetVarCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75380U)));
    return target(self, p0, p1, p2);
}

// RVA 0x753E0; ?GetVarDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x753E0U)));
    return target(self, p0, p1);
}

// RVA 0x755A0; ?GetVarIndexOfMemId@CPTITypeInfoImpl@@UEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarIndexOfMemId(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x755A0U)));
    return target(self, p0, p1);
}

// RVA 0x75714; ?GetVariantProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@K1PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetVariantProxy(void* p0, void* p1, const void* p2, void* p3, std::uint32_t p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75714U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x75B60; ?QueryInterface@CPTIProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75B60U)));
    return target(self, p0, p1);
}

// RVA 0x75B70; ?QueryInterface@CPTIUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75B70U)));
    return target(self, p0, p1);
}

// RVA 0x75C50; ?Release@CPTIProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75C50U)));
    return target(self);
}

// RVA 0x75C60; ?Release@CPTIUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75C60U)));
    return target(self);
}

// RVA 0x75CD0; ?ReleaseFuncDesc@CPTITypeInfoImpl@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75CD0U)));
    target(self, p0);
}

// RVA 0x75CE0; ?ReleaseTypeAttr@CPTITypeInfoImpl@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75CE0U)));
    target(self, p0);
}

// RVA 0x75CF0; ?ReleaseVarDesc@CPTITypeInfoImpl@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75CF0U)));
    target(self, p0);
}

// RVA 0x764A0; ?AddRef@CPTCompTypeCompImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompTypeCompImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x764A0U)));
    return target(self);
}

// RVA 0x764A0; ?AddRef@CPTLibTypeLibImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x764A0U)));
    return target(self);
}

// RVA 0x764C0; ?Connect@CPTLibProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x764C0U)));
    return target(self, p0);
}

// RVA 0x76514; ?Create@CProxTypeLib@@SAPEAUIUnknown@@PEAU2@H@Z; PDB internal.
[[nodiscard]] inline void* CProxTypeLib_Create(void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76514U)));
    return target(p0, p1);
}

// RVA 0x765A0; ?Disconnect@CPTCompProxImpl@@UEAAXXZ; PDB internal.
inline void CPTCompProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x765A0U)));
    target(self);
}

// RVA 0x765A0; ?Disconnect@CPTLibProxImpl@@UEAAXXZ; PDB internal.
inline void CPTLibProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x765A0U)));
    target(self);
}

// RVA 0x765D8; ?DoGetTypeInfoCount@CPTLibTypeLibImpl@@QEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_DoGetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x765D8U)));
    return target(self, p0);
}

// RVA 0x766F0; ?FindName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x766F0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x76A40; ?GetAllCustData@CPTLibTypeLibImpl@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76A40U)));
    return target(self, p0);
}

// RVA 0x76A90; ?GetCustData@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76A90U)));
    return target(self, p0, p1);
}

// RVA 0x76AE0; ?GetDocumentation2@CPTLibTypeLibImpl@@UEAAJHKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76AE0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x76B20; ?GetDocumentation@CPTLibTypeLibImpl@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76B20U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x76B60; ?GetDocumentationX@CPTLibTypeLibImpl@@EEAAJHPEAPEAG0PEAK0KK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentationX(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76B60U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x76F10; ?GetLibAttr@CPTLibTypeLibImpl@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76F10U)));
    return target(self, p0);
}

// RVA 0x77060; ?GetLibStatistics@CPTLibTypeLibImpl@@UEAAJPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetLibStatistics(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77060U)));
    return target(self, p0, p1);
}

// RVA 0x77200; ?GetTypeComp@CPTLibTypeLibImpl@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77200U)));
    return target(self, p0);
}

// RVA 0x77310; ?GetTypeInfo@CPTLibTypeLibImpl@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77310U)));
    return target(self, p0, p1);
}

// RVA 0x77450; ?GetTypeInfoCount@CPTLibTypeLibImpl@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77450U)));
    return target(self);
}

// RVA 0x77480; ?GetTypeInfoOfGuid@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77480U)));
    return target(self, p0, p1);
}

// RVA 0x775C0; ?GetTypeInfoType@CPTLibTypeLibImpl@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x775C0U)));
    return target(self, p0, p1);
}

// RVA 0x77730; ?IsName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77730U)));
    return target(self, p0, p1, p2);
}

// RVA 0x77950; ?QueryInterface@CPTLibProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77950U)));
    return target(self, p0, p1);
}

// RVA 0x77960; ?QueryInterface@CPTCompTypeCompImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77960U)));
    return target(self, p0, p1);
}

// RVA 0x77960; ?QueryInterface@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77960U)));
    return target(self, p0, p1);
}

// RVA 0x77980; ?QueryInterface@CPTLibUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77980U)));
    return target(self, p0, p1);
}

// RVA 0x77A60; ?ReadLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ReadLibAttr(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77A60U)));
    return target(p0, p1);
}

// RVA 0x77BE0; ?Release@CPTLibProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77BE0U)));
    return target(self);
}

// RVA 0x77BF0; ?Release@CPTCompTypeCompImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompTypeCompImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77BF0U)));
    return target(self);
}

// RVA 0x77BF0; ?Release@CPTLibTypeLibImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77BF0U)));
    return target(self);
}

// RVA 0x77C10; ?Release@CPTLibUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77C10U)));
    return target(self);
}

// RVA 0x77C80; ?ReleaseTLibAttr@CPTLibTypeLibImpl@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void CPTLibTypeLibImpl_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77C80U)));
    target(self, p0);
}

// RVA 0x77CA4; ?SysKind@CPTLibTypeLibImpl@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77CA4U)));
    return target(self);
}

// RVA 0x77DEC; ?WriteLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_WriteLibAttr(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77DECU)));
    return target(p0, p1);
}

// RVA 0x77EE0; ?Bind@CPTCompTypeCompImpl@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77EE0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x781C0; ?BindType@CPTCompTypeCompImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x781C0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x783A0; ?Connect@CPTCompProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x783A0U)));
    return target(self, p0);
}

// RVA 0x783F4; ?Create@CProxTypeComp@@SAPEAUIUnknown@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* CProxTypeComp_Create(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x783F4U)));
    return target(p0);
}

// RVA 0x78470; ?QueryInterface@CPTCompProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78470U)));
    return target(self, p0, p1);
}

// RVA 0x78480; ?QueryInterface@CPTCompUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78480U)));
    return target(self, p0, p1);
}

// RVA 0x78520; ?Release@CPTCompProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78520U)));
    return target(self);
}

// RVA 0x78530; ?Release@CPTCompUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78530U)));
    return target(self);
}

// RVA 0x7859C; ?SysKind@CPTCompTypeCompImpl@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7859CU)));
    return target(self);
}

// RVA 0x786E4; ?Create@CProxSupportErrorInfo@@SAPEAUIUnknown@@PEAU2@@Z; PDB internal.
[[nodiscard]] inline void* CProxSupportErrorInfo_Create(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x786E4U)));
    return target(p0);
}

// RVA 0x78750; ?InterfaceSupportsErrorInfo@CPSupErrSupImpl@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrSupImpl_InterfaceSupportsErrorInfo(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78750U)));
    return target(self, p0);
}

// RVA 0x78880; ?QueryInterface@CPSupErrProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78880U)));
    return target(self, p0, p1);
}

// RVA 0x78890; ?QueryInterface@CPSupErrUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78890U)));
    return target(self, p0, p1);
}

// RVA 0x78940; ?Release@CPSupErrProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78940U)));
    return target(self);
}

// RVA 0x78950; ?Release@CPSupErrUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78950U)));
    return target(self);
}

// RVA 0x789C0; ?Connect@CStubDisp@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x789C0U)));
    return target(self, p0);
}

// RVA 0x78A20; ?CountRefs@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A20U)));
    return target(self);
}

// RVA 0x78A20; ?CountRefs@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A20U)));
    return target(self);
}

// RVA 0x78A20; ?CountRefs@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A20U)));
    return target(self);
}

// RVA 0x78A20; ?CountRefs@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A20U)));
    return target(self);
}

// RVA 0x78A20; ?CountRefs@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A20U)));
    return target(self);
}

// RVA 0x78A20; ?CountRefs@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A20U)));
    return target(self);
}

// RVA 0x78A3C; ?Create@CStubDisp@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A3CU)));
    return target(p0, p1, p2);
}

// RVA 0x78AD0; ?Disconnect@CStubDisp@@UEAAXXZ; PDB internal.
inline void CStubDisp_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78AD0U)));
    target(self);
}

// RVA 0x78AD0; ?Disconnect@CStubEnumVARIANT@@UEAAXXZ; PDB internal.
inline void CStubEnumVARIANT_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78AD0U)));
    target(self);
}

// RVA 0x78AD0; ?Disconnect@CStubSupportErrorInfo@@UEAAXXZ; PDB internal.
inline void CStubSupportErrorInfo_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78AD0U)));
    target(self);
}

// RVA 0x78AD0; ?Disconnect@CStubTypeComp@@UEAAXXZ; PDB internal.
inline void CStubTypeComp_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78AD0U)));
    target(self);
}

// RVA 0x78AD0; ?Disconnect@CStubTypeInfo@@UEAAXXZ; PDB internal.
inline void CStubTypeInfo_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78AD0U)));
    target(self);
}

// RVA 0x78AD0; ?Disconnect@CStubTypeLib@@UEAAXXZ; PDB internal.
inline void CStubTypeLib_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78AD0U)));
    target(self);
}

// RVA 0x78B70; ?Invoke@CStubDisp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78B70U)));
    return target(self, p0, p1);
}

// RVA 0x78C70; ?IsIIDSupported@CStubDisp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubDisp_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78C70U)));
    return target(self, p0);
}

// RVA 0x78CA0; ?QueryInterface@CStubDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78CA0U)));
    return target(self, p0, p1);
}

// RVA 0x78CA0; ?QueryInterface@CStubEnumVARIANT@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78CA0U)));
    return target(self, p0, p1);
}

// RVA 0x78CA0; ?QueryInterface@CStubSupportErrorInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78CA0U)));
    return target(self, p0, p1);
}

// RVA 0x78CA0; ?QueryInterface@CStubTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78CA0U)));
    return target(self, p0, p1);
}

// RVA 0x78CA0; ?QueryInterface@CStubTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78CA0U)));
    return target(self, p0, p1);
}

// RVA 0x78CA0; ?QueryInterface@CStubTypeLib@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78CA0U)));
    return target(self, p0, p1);
}

// RVA 0x78D00; ?Release@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78D00U)));
    return target(self);
}

// RVA 0x78D4C; ?StubGetIDsOfNames@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetIDsOfNames(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78D4CU)));
    return target(p0, p1);
}

// RVA 0x791F0; ?StubGetTypeInfo@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetTypeInfo(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x791F0U)));
    return target(p0, p1);
}

// RVA 0x7930C; ?StubGetTypeInfoCount@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetTypeInfoCount(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7930CU)));
    return target(p0, p1);
}

// RVA 0x7938C; ?StubInvoke@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubInvoke(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7938CU)));
    return target(p0, p1);
}

// RVA 0x798E0; ?Connect@CStubEnumVARIANT@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x798E0U)));
    return target(self, p0);
}

// RVA 0x79938; ?Create@CStubEnumVARIANT@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79938U)));
    return target(p0, p1);
}

// RVA 0x79D10; ?Invoke@CStubEnumVARIANT@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79D10U)));
    return target(self, p0, p1);
}

// RVA 0x79E20; ?IsIIDSupported@CStubEnumVARIANT@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubEnumVARIANT_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E20U)));
    return target(self, p0);
}

// RVA 0x79E50; ?Release@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79E50U)));
    return target(self);
}

// RVA 0x79EA0; ?Connect@CStubTypeInfo@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79EA0U)));
    return target(self, p0);
}

// RVA 0x79F08; ?Create@CStubTypeInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Create(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79F08U)));
    return target(p0, p1, p2);
}

// RVA 0x79F98; ?CreateInstance@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_CreateInstance(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79F98U)));
    return target(self);
}

// RVA 0x7A0A0; ?GetContainingTypeLib@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetContainingTypeLib(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A0A0U)));
    return target(self);
}

// RVA 0x7A164; ?GetCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A164U)));
    return target(self);
}

// RVA 0x7A27C; ?GetCustDataStub@CStubTypeInfo@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetCustDataStub(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A27CU)));
    return target(self, p0);
}

// RVA 0x7A520; ?GetDllEntry@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetDllEntry(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A520U)));
    return target(self);
}

// RVA 0x7A704; ?GetDocumentation@CStubTypeInfo@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetDocumentation(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A704U)));
    return target(self, p0);
}

// RVA 0x7A9C0; ?GetFuncCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A9C0U)));
    return target(self);
}

// RVA 0x7AB18; ?GetFuncDesc@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncDesc(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AB18U)));
    return target(self);
}

// RVA 0x7AC58; ?GetFuncIndexOfMemId@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncIndexOfMemId(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AC58U)));
    return target(self);
}

// RVA 0x7AD5C; ?GetImplTypeCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetImplTypeCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AD5CU)));
    return target(self);
}

// RVA 0x7AEB4; ?GetImplTypeFlags@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetImplTypeFlags(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AEB4U)));
    return target(self);
}

// RVA 0x7AF78; ?GetNames@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetNames(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AF78U)));
    return target(self);
}

// RVA 0x7B198; ?GetParamCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetParamCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B198U)));
    return target(self);
}

// RVA 0x7B338; ?GetRefTypeInfo@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetRefTypeInfo(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B338U)));
    return target(self);
}

// RVA 0x7B414; ?GetRefTypeOfImplType@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetRefTypeOfImplType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B414U)));
    return target(self);
}

// RVA 0x7B4D0; ?GetTypeAttr@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeAttr(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B4D0U)));
    return target(self);
}

// RVA 0x7B5D4; ?GetTypeComp@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeComp(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B5D4U)));
    return target(self);
}

// RVA 0x7B66C; ?GetTypeFlags@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeFlags(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B66CU)));
    return target(self);
}

// RVA 0x7B6E4; ?GetTypeKind@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B6E4U)));
    return target(self);
}

// RVA 0x7B764; ?GetVarCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B764U)));
    return target(self);
}

// RVA 0x7B8BC; ?GetVarDesc@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarDesc(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B8BCU)));
    return target(self);
}

// RVA 0x7B9FC; ?GetVarIndexOfMemId@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarIndexOfMemId(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B9FCU)));
    return target(self);
}

// RVA 0x7BAD0; ?Invoke@CStubTypeInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BAD0U)));
    return target(self, p0, p1);
}

// RVA 0x7BD30; ?IsIIDSupported@CStubTypeInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeInfo_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BD30U)));
    return target(self, p0);
}

// RVA 0x7BD90; ?Release@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BD90U)));
    return target(self);
}

// RVA 0x7BDE0; ?Connect@CStubTypeLib@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BDE0U)));
    return target(self, p0);
}

// RVA 0x7BE48; ?Create@CStubTypeLib@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Create(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BE48U)));
    return target(p0, p1, p2);
}

// RVA 0x7BEDC; ?FindName@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_FindName(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BEDCU)));
    return target(self);
}

// RVA 0x7C174; ?GetAllCustData@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetAllCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C174U)));
    return target(self);
}

// RVA 0x7C278; ?GetCustData@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C278U)));
    return target(self);
}

// RVA 0x7C394; ?GetDocumentation@CStubTypeLib@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetDocumentation(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C394U)));
    return target(self, p0);
}

// RVA 0x7C698; ?GetLibAttr@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetLibAttr(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C698U)));
    return target(self);
}

// RVA 0x7C730; ?GetLibStatistics@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetLibStatistics(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C730U)));
    return target(self);
}

// RVA 0x7C7E0; ?GetTypeComp@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeComp(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C7E0U)));
    return target(self);
}

// RVA 0x7C87C; ?GetTypeInfo@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfo(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C87CU)));
    return target(self);
}

// RVA 0x7C94C; ?GetTypeInfoCount@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfoCount(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C94CU)));
    return target(self);
}

// RVA 0x7C99C; ?GetTypeInfoOfGuid@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfoOfGuid(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C99CU)));
    return target(self);
}

// RVA 0x7CA98; ?GetTypeInfoType@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfoType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CA98U)));
    return target(self);
}

// RVA 0x7CB60; ?Invoke@CStubTypeLib@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CB60U)));
    return target(self, p0, p1);
}

// RVA 0x7CCF0; ?IsIIDSupported@CStubTypeLib@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeLib_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CCF0U)));
    return target(self, p0);
}

// RVA 0x7CD44; ?IsName@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_IsName(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CD44U)));
    return target(self);
}

// RVA 0x7CE60; ?Release@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CE60U)));
    return target(self);
}

// RVA 0x7CEAC; ?SysKind@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CEACU)));
    return target(self);
}

// RVA 0x7CEAC; ?SysKind@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CEACU)));
    return target(self);
}

// RVA 0x7CF44; ?Bind@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Bind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CF44U)));
    return target(self);
}

// RVA 0x7D190; ?BindType@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_BindType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D190U)));
    return target(self);
}

// RVA 0x7D2B0; ?Connect@CStubTypeComp@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D2B0U)));
    return target(self, p0);
}

// RVA 0x7D308; ?Create@CStubTypeComp@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D308U)));
    return target(p0, p1);
}

// RVA 0x7D390; ?Invoke@CStubTypeComp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D390U)));
    return target(self, p0, p1);
}

// RVA 0x7D460; ?IsIIDSupported@CStubTypeComp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeComp_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D460U)));
    return target(self, p0);
}

// RVA 0x7D490; ?Release@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D490U)));
    return target(self);
}

// RVA 0x7D4E0; ?Connect@CStubSupportErrorInfo@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D4E0U)));
    return target(self, p0);
}

// RVA 0x7D538; ?Create@CStubSupportErrorInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D538U)));
    return target(p0, p1);
}

// RVA 0x7D6B0; ?Invoke@CStubSupportErrorInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D6B0U)));
    return target(self, p0, p1);
}

// RVA 0x7D760; ?IsIIDSupported@CStubSupportErrorInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubSupportErrorInfo_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D760U)));
    return target(self, p0);
}

// RVA 0x7D790; ?Release@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D790U)));
    return target(self);
}

// RVA 0x7DE20; ?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DE20U)));
    return target(self, p0);
}

// RVA 0x7DE90; ?CountRefs@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DE90U)));
    return target(self);
}

// RVA 0x7DEF0; ?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DEF0U)));
    return target(self, p0);
}

// RVA 0x7DF20; ?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z; PDB internal.
inline void CStubWrapper_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DF20U)));
    target(self, p0);
}

// RVA 0x7DF50; ?Invoke@CDispStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DF50U)));
    return target(self, p0, p1);
}

// RVA 0x7E120; ?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubWrapper_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E120U)));
    return target(self, p0);
}

// RVA 0x7E160; ?QueryInterface@CDispWrapper@CDispStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E160U)));
    return target(self, p0, p1);
}

// RVA 0x7E1B0; ?Release@CDispWrapper@CDispStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E1B0U)));
    return target(self);
}

// RVA 0x8A6E8; ?DispUnmarshalInterfaceAndRelease@@YAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DispUnmarshalInterfaceAndRelease(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A6E8U)));
    return target(p0);
}

// RVA 0x8CB90; ?Win16ScodeFromWin32Scode@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_Win16ScodeFromWin32Scode(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CB90U)));
    return target(p0);
}

// RVA 0x8CC28; ?Win32ScodeFromWin16Scode@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_Win32ScodeFromWin16Scode(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CC28U)));
    return target(p0);
}

// RVA 0x8CEB0; ?Call@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Call(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CEB0U)));
    return target(self);
}

// RVA 0x8CF60; ?QueryInterface@CStreamOnBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CF60U)));
    return target(self, p0, p1);
}

// RVA 0x8CFC0; ?Read@CStreamOnBuffer@@UEAAJPEAXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Read(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8CFC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8D040; ?Release@CStreamOnBuffer@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStreamOnBuffer_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D040U)));
    return target(self);
}

// RVA 0x8D090; ?ResetBuffer@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_ResetBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D090U)));
    return target(self);
}

// RVA 0x8D110; ?ResizeBuffer@CStreamOnBuffer@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_ResizeBuffer(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D110U)));
    return target(self, p0);
}

// RVA 0x8D1A0; ?RewindBuffer@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_RewindBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D1A0U)));
    return target(self);
}

// RVA 0x8D240; ?Write@CStreamOnBuffer@@UEAAJPEBXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Write(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D240U)));
    return target(self, p0, p1, p2);
}

// RVA 0x8D2FC; ?GetPrimaryInterface@@YAJPEAUITypeInfo@@PEAPEAU1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetPrimaryInterface(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8D2FCU)));
    return target(p0, p1);
}

// RVA 0x8DDB8; ?AtlThrowImpl@ATL@@YAXJ@Z; PDB internal.
inline void ATL_AtlThrowImpl(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DDB8U)));
    target(self, p0);
}

// RVA 0x8DDE0; ?Increment@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAJPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Increment(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DDE0U)));
    return target(self, p0);
}

// RVA 0x8DF4C; ?Increment@?$RefCountMap@PEAX@@QEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Increment(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8DF4CU)));
    return target(self, p0);
}

// RVA 0x8E7A8; ?GetTokenElevationType@@YAJPEAXPEAW4_TOKEN_ELEVATION_TYPE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTokenElevationType(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E7A8U)));
    return target(p0, p1);
}

// RVA 0x8E7FC; ?IsUserHiveOK@@YAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUserHiveOK(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E7FCU)));
    return target(p0);
}

// RVA 0x8E884; ?IsUserHiveOK@@YAJPEAXPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUserHiveOK_2(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E884U)));
    return target(p0, p1);
}

// RVA 0x8E93C; ?OpenLongFileA@@YAHPEBDPEAU_OFLONGSTRUCTA@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenLongFileA(const void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8E93CU)));
    return target(p0, p1, p2);
}

// RVA 0x8EB5C; ?OpenLongFileW@@YAHPEBGPEAU_OFLONGSTRUCTW@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenLongFileW(const void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EB5CU)));
    return target(p0, p1, p2);
}

// RVA 0x8ECA0; ?Advise@GEN_CONNECTIONPOINT@@UEAAJPEAUIUnknown@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_Advise(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8ECA0U)));
    return target(self, p0, p1);
}

// RVA 0x8ED84; ?Create@GDTINFO_CP@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* GDTINFO_CP_Create() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8ED84U)));
    return target();
}

// RVA 0x8EDD0; ?EnumConnectionPoints@GEN_CPCONTAINER@@UEAAJPEAPEAUIEnumConnectionPoints@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_EnumConnectionPoints(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EDD0U)));
    return target(self, p0);
}

// RVA 0x8EDD0; ?EnumConnections@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIEnumConnections@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_EnumConnections(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EDD0U)));
    return target(self, p0);
}

// RVA 0x8EDF0; ?FindConnectionPoint@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAUIConnectionPoint@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_FindConnectionPoint(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EDF0U)));
    return target(self, p0, p1);
}

// RVA 0x8EE60; ?GetConnectionInterface@GEN_CONNECTIONPOINT@@UEAAJPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_GetConnectionInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EE60U)));
    return target(self, p0);
}

// RVA 0x8EE80; ?GetConnectionPointContainer@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIConnectionPointContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_GetConnectionPointContainer(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EE80U)));
    return target(self, p0);
}

// RVA 0x8EEB4; ?Init@GEN_CONNECTIONPOINT@@QEAAJPEAVGEN_CPCONTAINER@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_Init(void* self, void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EEB4U)));
    return target(self, p0, p1);
}

// RVA 0x8EFA0; ?QueryInterface@GEN_CONNECTIONPOINT@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8EFA0U)));
    return target(self, p0, p1);
}

// RVA 0x8F030; ?QueryInterface@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F030U)));
    return target(self, p0, p1);
}

// RVA 0x8F0B0; ?Release@GEN_CONNECTIONPOINT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CONNECTIONPOINT_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F0B0U)));
    return target(self);
}

// RVA 0x8F190; ?Release@GEN_CPCONTAINER@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CPCONTAINER_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F190U)));
    return target(self);
}

// RVA 0x8F1B8; ?RemoveConnectionPoint@GEN_CPCONTAINER@@QEAAJPEAVGEN_CONNECTIONPOINT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_RemoveConnectionPoint(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F1B8U)));
    return target(self, p0);
}

// RVA 0x8F270; ?Unadvise@GEN_CONNECTIONPOINT@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_Unadvise(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8F270U)));
    return target(self, p0);
}

// RVA 0x8FCC0; ?InvokeProxyPreCheck@@YAJPEAKPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAIPEAPEAIPEAPEAU2@5@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InvokeProxyPreCheck(void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FCC0U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x8FE30; ?InvokeStubPostCheck@@YAJJPEAUtagDISPPARAMS@@PEAUtagEXCEPINFO@@PEAGIPEAIPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InvokeStubPostCheck(std::int32_t p0, void* p1, void* p2, void* p3, std::uint32_t p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(std::int32_t, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FE30U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x8FF1C; ?InvokeStubPreCheck@@YAJPEAUtagDISPPARAMS@@PEAPEAGKPEAPEAUtagVARIANT@@PEAPEAUtagEXCEPINFO@@PEAPEAIIPEAIPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InvokeStubPreCheck(void* p0, void* p1, std::uint32_t p2, void* p3, void* p4, void* p5, std::uint32_t p6, void* p7, void* p8) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8FF1CU)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x9005C; ?SecureFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_SecureFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9005CU)));
    target(p0);
}

} // namespace windissect_calls
