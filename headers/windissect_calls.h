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
if (live_timestamp != 3873222307U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "f30f836d9c748b3d8002cd9174a561dd86348485153f6552ed548bc07b2ca6b2"; }

// RVA 0x2158; ?TokenizeNumericFormat@@YAJPEAEHHHHHHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TokenizeNumericFormat(void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, std::int32_t p5, std::int32_t p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2158U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x36E0; ?ExtractValueProperty@@YAJPEAUIDispatch@@KPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ExtractValueProperty(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36E0U)));
    return target(p0, p1, p2);
}

// RVA 0x5C6C; ?FormatVarToNum@@YAJPEAUtagVARIANT@@0K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FormatVarToNum(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C6CU)));
    return target(p0, p1, p2);
}

// RVA 0x74DC; ?Realloc@HEAP@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Realloc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74DCU)));
    return target(self, p0);
}

// RVA 0x8160; ?GetAppData@@YAJPEAPEAUAPP_DATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAppData(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8160U)));
    return target(p0);
}

// RVA 0x82D0; ?Create@OLE_TYPEMGR@@SAJPEAPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t OLE_TYPEMGR_Create(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82D0U)));
    return target(p0);
}

// RVA 0x8358; ?Create@CDateInfo@@SAJKKPEAPEAV1@PEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDateInfo_Create(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8358U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x8AEC; ?IsPrefix@@YAIPEBGI0PEBUtagDATEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_IsPrefix(const void* p0, std::uint32_t p1, const void* p2, const void* p3) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8AECU)));
    return target(p0, p1, p2, p3);
}

// RVA 0xA834; ?GETOADIGIT@@YAHKG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GETOADIGIT(std::uint32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA834U)));
    return target(p0, p1);
}

// RVA 0xA930; ?ISOADIGIT@@YAHKG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ISOADIGIT(std::uint32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA930U)));
    return target(p0, p1);
}

// RVA 0xBB50; ?GetMalloc@@YAJPEAPEAUIMalloc@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetMalloc(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB50U)));
    return target(p0);
}

// RVA 0xBBC0; ?GetNumInfo@@YAJKKPEAPEAUtagNUMINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetNumInfo(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBBC0U)));
    return target(p0, p1, p2);
}

// RVA 0xBD70; ?Create@CNumInfo@@SAJKKPEAPEAV1@PEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CNumInfo_Create(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBD70U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xD1DC; ?MulPower10@@YAJPEANNH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_MulPower10(void* p0, double p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD1DCU)));
    return target(p0, p1, p2);
}

// RVA 0xD44C; ?Release@CNumInfo@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CNumInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD44CU)));
    return target(self);
}

// RVA 0xDCEC; ?fnDblPower10@@YANH@Z; PDB internal.
[[nodiscard]] inline double global_fnDblPower10(std::int32_t p0) {
    using Fn = double (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDCECU)));
    return target(p0);
}

// RVA 0xDD20; ?IsLegalVartype@@YAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsLegalVartype(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDD20U)));
    return target(p0);
}

// RVA 0x10DF0; ?AllocCachedMem@APP_DATA@@QEAAPEAXK@Z; PDB internal.
[[nodiscard]] inline void* APP_DATA_AllocCachedMem(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10DF0U)));
    return target(self, p0);
}

// RVA 0x10F70; ?Get@?$RefCountMap@PEAG@@QEAAHPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_unsigned_short____Get(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10F70U)));
    return target(self, p0);
}

// RVA 0x11210; ?GetTypeAttr@CTypeInfo2@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11210U)));
    return target(self, p0);
}

// RVA 0x11474; ?EnsureLayedOut@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_EnsureLayedOut(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11474U)));
    return target(self, p0);
}

// RVA 0x114D0; ?Invoke@CTypeInfo2@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x114D0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x12654; ?ShieldActivated@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_ShieldActivated() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12654U)));
    return target();
}

// RVA 0x12674; ?Mul@SafeBuffer@@QEAAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t SafeBuffer_Mul(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12674U)));
    return target(self, p0, p1);
}

// RVA 0x12C6C; ?Variant_ValidateBuffer@@YAXPEAKPEAEH@Z; PDB internal.
inline void global_Variant_ValidateBuffer(void* p0, void* p1, std::int32_t p2) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12C6CU)));
    target(p0, p1, p2);
}

// RVA 0x13EB8; ?SafeArray_ValidateBuffer@@YAXPEAKPEAEPEBUtagSAFEARRAY@@H@Z; PDB internal.
inline void global_SafeArray_ValidateBuffer(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x13EB8U)));
    target(p0, p1, p2, p3);
}

// RVA 0x14750; ?SafeArray_ValidateVt@@YAXAEAVSafeBuffer@@GG@Z; PDB internal.
inline void global_SafeArray_ValidateVt(void* p0, std::uint16_t p1, std::uint16_t p2) {
    using Fn = void (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14750U)));
    target(p0, p1, p2);
}

// RVA 0x15440; ?RecordClear@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordClear(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15440U)));
    return target(self, p0);
}

// RVA 0x154D0; ?FieldClear@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_FieldClear(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x154D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x15DAC; ?_SafeArrayReleaseDescriptor@@YAXPEAUtagSAFEARRAY@@_NK@Z; PDB internal.
inline void global__SafeArrayReleaseDescriptor(void* p0, bool p1, std::uint32_t p2) {
    using Fn = void (*)(void*, bool, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15DACU)));
    target(p0, p1, p2);
}

// RVA 0x15E60; ?_SafeArrayDestroy@@YAJPEAUtagSAFEARRAY@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__SafeArrayDestroy(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15E60U)));
    return target(p0, p1);
}

// RVA 0x16B08; ?Decrement@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16B08U)));
    return target(self, p0);
}

// RVA 0x16BEC; ?_SafeArrayReleaseData@@YAXPEAX_NK@Z; PDB internal.
inline void global__SafeArrayReleaseData(void* p0, bool p1, std::uint32_t p2) {
    using Fn = void (*)(void*, bool, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16BECU)));
    target(p0, p1, p2);
}

// RVA 0x16CA0; ?_SafeArrayDestroyData@@YAJPEAUtagSAFEARRAY@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__SafeArrayDestroyData(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16CA0U)));
    return target(p0, p1);
}

// RVA 0x16FC8; ?Decrement@?$RefCountMap@PEAX@@QEAAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16FC8U)));
    return target(self, p0);
}

// RVA 0x170AC; ?Get@?$RefCountMap@PEAX@@QEAAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Get(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x170ACU)));
    return target(self, p0);
}

// RVA 0x17180; ?ReleaseResources@@YAXPEAUtagSAFEARRAY@@PEAXKGK@Z; PDB internal.
inline void global_ReleaseResources(void* p0, void* p1, std::uint32_t p2, std::uint16_t p3, std::uint32_t p4) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint16_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17180U)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0x17500; ?Decrement@?$RefCountMap@PEAG@@QEAAHPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_unsigned_short____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17500U)));
    return target(self, p0);
}

// RVA 0x17600; ?FreeCachedMem@APP_DATA@@QEAAXPEAXK@Z; PDB internal.
inline void APP_DATA_FreeCachedMem(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17600U)));
    target(self, p0, p1);
}

// RVA 0x17700; ?_SafeArrayFreeData@@YAXPEAX@Z; PDB internal.
inline void global__SafeArrayFreeData(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17700U)));
    target(p0);
}

// RVA 0x17770; ?Get@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Get(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17770U)));
    return target(self, p0);
}

// RVA 0x17800; ?ReleaseVarDesc@CTypeInfo2@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17800U)));
    target(self, p0);
}

// RVA 0x17AA0; ?Unload@ElemInfoTable@@QEAAXXZ; PDB internal.
inline void ElemInfoTable_Unload(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17AA0U)));
    target(self);
}

// RVA 0x17CFC; ?Destroy@CTypeInfo2@@QEAAXXZ; PDB internal.
inline void CTypeInfo2_Destroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17CFCU)));
    target(self);
}

// RVA 0x17E30; ?ReleaseTLibAttr@CTypeLib2@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void CTypeLib2_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17E30U)));
    target(self, p0);
}

// RVA 0x17FF0; ?Release@CRecordInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CRecordInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17FF0U)));
    return target(self);
}

// RVA 0x181C0; ?TypeLibUnloaded@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@@Z; PDB internal.
inline void OLE_TYPEMGR_TypeLibUnloaded(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x181C0U)));
    target(self, p0);
}

// RVA 0x18260; ?ReleaseFuncDesc@CTypeInfo2@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18260U)));
    target(self, p0);
}

// RVA 0x182E0; ?ReleaseTdesc@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ReleaseTdesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x182E0U)));
    return target(self, p0);
}

// RVA 0x18390; ?Release@FileLockBytesMemory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytesMemory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18390U)));
    return target(self);
}

// RVA 0x183CC; ?UninitLoadInfo@@YAXPEAULoadInfo@@@Z; PDB internal.
inline void global_UninitLoadInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x183CCU)));
    target(p0);
}

// RVA 0x18408; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18408U)));
    target(p0);
}

// RVA 0x1853C; ?Lock@CCritSecLock@ATL@@QEAAXXZ; PDB internal.
inline void CCritSecLock_Lock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1853CU)));
    target(self);
}

// RVA 0x18570; ?ReleaseProcessData@@YAXXZ; PDB internal.
inline void global_ReleaseProcessData() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18570U)));
    target();
}

// RVA 0x18644; ?InitNumInfo@@YAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InitNumInfo(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18644U)));
    return target(p0);
}

// RVA 0x1870C; ?InitProcessData@@YAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_InitProcessData() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1870CU)));
    return target();
}

// RVA 0x18B9C; ?InitDateInfo@@YAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InitDateInfo(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18B9CU)));
    return target(p0);
}

// RVA 0x19450; ?CopyTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAVCRecordInfo@@1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CopyTypeDesc(void* p0, void* p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19450U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x196DC; ?Lookup@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* HashTable_Lookup(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x196DCU)));
    return target(self, p0);
}

// RVA 0x19894; ?Remove@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* HashTable_Remove(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19894U)));
    return target(self, p0);
}

// RVA 0x19950; ?OaGetEnv@@YAPEADPEBD@Z; PDB internal.
[[nodiscard]] inline void* global_OaGetEnv(const void* p0) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19950U)));
    return target(p0);
}

// RVA 0x199C0; ?RecordCopy@CRecordInfo@@UEAAJPEAX0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordCopy(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x199C0U)));
    return target(self, p0, p1);
}

// RVA 0x19AE0; ?FieldCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_FieldCopy(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19AE0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x19D60; ?ActualSize@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ActualSize(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19D60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x19F80; ?GetRefRecordInfo@CRecordInfo@@UEAAJKPEAPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetRefRecordInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19F80U)));
    return target(self, p0, p1);
}

// RVA 0x19FEC; ?IsEnum@@YAHPEAUITypeInfo@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsEnum(void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19FECU)));
    return target(p0, p1);
}

// RVA 0x1A0E0; ?Unadvise@GEN_CONNECTIONPOINT@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_Unadvise(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A0E0U)));
    return target(self, p0);
}

// RVA 0x1A1A0; ?GetHRefOfRecordInfo@CRecordInfo@@UEAAJPEAUIRecordInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetHRefOfRecordInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A1A0U)));
    return target(self, p0, p1);
}

// RVA 0x1A210; ?Advise@GEN_CONNECTIONPOINT@@UEAAJPEAUIUnknown@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_Advise(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A210U)));
    return target(self, p0, p1);
}

// RVA 0x1A4AC; ?GrowByOne@?$LinearCookieSegManager@$0BN@@@AEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__GrowByOne(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A4ACU)));
    return target(self);
}

// RVA 0x1A518; ?GrowByChunk@?$LinearCookieSegManager@$0BN@@@AEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__GrowByChunk(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A518U)));
    return target(self);
}

// RVA 0x1A5EC; ?Release@CDateInfo@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDateInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A5ECU)));
    return target(self);
}

// RVA 0x1A650; ?Release@GEN_CONNECTIONPOINT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CONNECTIONPOINT_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A650U)));
    return target(self);
}

// RVA 0x1AC3C; ?FFileExists@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FFileExists(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AC3CU)));
    return target(p0);
}

// RVA 0x1BD00; ?FExistsRegisteredTypelib@@YAHPEAUHKEY__@@PEBGPEAPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FExistsRegisteredTypelib(void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD00U)));
    return target(p0, p1, p2);
}

// RVA 0x1BDEC; ?GetTypeLibPathFromRegistry@@YAJPEBGGGKHKPEAG11@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeLibPathFromRegistry(const void* p0, std::uint16_t p1, std::uint16_t p2, std::uint32_t p3, std::int32_t p4, std::uint32_t p5, void* p6, void* p7, void* p8) {
    using Fn = std::int32_t (*)(const void*, std::uint16_t, std::uint16_t, std::uint32_t, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BDECU)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x1C040; ?OpenTypeLibKey@@YAJPEBGGGHPEAUTLIBKEY@@PEAG2@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenTypeLibKey(const void* p0, std::uint16_t p1, std::uint16_t p2, std::int32_t p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(const void*, std::uint16_t, std::uint16_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C040U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x1C344; ?GetBestLcidMatch@@YAJPEAUHKEY__@@KPEAKPEAPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetBestLcidMatch(void* p0, std::uint32_t p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C344U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x1C41C; ?InternalRelease@?$ComPtr@UICallLocalityInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_ICallLocalityInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C41CU)));
    return target(self);
}

// RVA 0x1C41C; ?InternalRelease@?$ComPtr@UIPackagedComProxyStubCatalogInternal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IPackagedComProxyStubCatalogInternal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C41CU)));
    return target(self);
}

// RVA 0x1C41C; ?InternalRelease@?$ComPtr@UITypeInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_ITypeInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C41CU)));
    return target(self);
}

// RVA 0x1C41C; ?InternalRelease@?$ComPtr@UITypeLibCatalogInternal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_ITypeLibCatalogInternal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C41CU)));
    return target(self);
}

// RVA 0x1C450; ?Invoke@CUnivStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CUnivStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C450U)));
    return target(self, p0, p1);
}

// RVA 0x1C6E0; ?CreateStub@CPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_CreateStub(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1C6E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1CA60; ?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CA60U)));
    return target(self, p0);
}

// RVA 0x1CAE0; ?CreateProxy@CPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_CreateProxy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CAE0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1CDC4; ?ProxyStubCLSIDOfInterface@@YAJAEBU_GUID@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ProxyStubCLSIDOfInterface(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CDC4U)));
    return target(p0, p1);
}

// RVA 0x1D0A8; ?GetTypeInfoOfIID@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfIID(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D0A8U)));
    return target(p0, p1);
}

// RVA 0x1D0FC; ?GetTypeInfoOfIIDFwd@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfIIDFwd(const void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D0FCU)));
    return target(p0, p1, p2);
}

// RVA 0x1D7D8; ?MapIIDToFusionTypeInfo@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_MapIIDToFusionTypeInfo(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D7D8U)));
    return target(p0, p1);
}

// RVA 0x1D9A4; ?SzLibIdOfIID@@YAJAEBU_GUID@@PEAGJ11PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SzLibIdOfIID(const void* p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D9A4U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x1DB70; ?Connect@CProxyWrapper@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxyWrapper_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DB70U)));
    return target(self, p0);
}

// RVA 0x1DFD0; ?SuspendImpersonate@@YAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SuspendImpersonate(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DFD0U)));
    return target(p0);
}

// RVA 0x1E050; ?ResumeImpersonate@@YAXPEAX@Z; PDB internal.
inline void global_ResumeImpersonate(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E050U)));
    target(p0);
}

// RVA 0x1E08C; ?CalculateHklmOnlyClassicCOMCatalogGlobalOptionStatus@@YAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_CalculateHklmOnlyClassicCOMCatalogGlobalOptionStatus() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E08CU)));
    return target();
}

// RVA 0x1E164; ?IsUserHiveOK@@YAJPEAXPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUserHiveOK(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E164U)));
    return target(p0, p1);
}

// RVA 0x1E2D4; ?FIsLCID@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FIsLCID(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E2D4U)));
    return target(p0);
}

// RVA 0x1E874; ?RegOpenOtherKeyExW@@YAJPEAUHKEY__@@PEBGKKPEAPEAU1@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RegOpenOtherKeyExW(void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E874U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x1F34C; ?LookupRefdTypeLib@OLE_TYPEMGR@@QEAAPEAUITypeLib@@PEAUREFLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline void* OLE_TYPEMGR_LookupRefdTypeLib(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F34CU)));
    return target(self, p0);
}

// RVA 0x1F408; ?BstrOfHname@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BstrOfHname(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F408U)));
    return target(self, p0, p1);
}

// RVA 0x1F450; ?GetNames@CTypeInfo2@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F450U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1F510; ?GetNamesInternal@CTypeInfo2@@QEAAJJPEAPEAGIPEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetNamesInternal(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F510U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x1F7F0; ?GetImplTypeFlags@CTypeInfo2@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F7F0U)));
    return target(self, p0, p1);
}

// RVA 0x1F8B0; ?GetFuncDesc@CTypeInfo2@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F8B0U)));
    return target(self, p0, p1);
}

// RVA 0x1F950; ?GetFuncDescInternal@CTypeInfo2@@QEAAJIPEAPEAUtagFUNCDESC@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncDescInternal(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F950U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1FD2C; ?EnsureInfoBasesReadable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_EnsureInfoBasesReadable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FD2CU)));
    return target(self);
}

// RVA 0x1FD48; ?GetTypeInfoOfInfoRef@CTypeLib2@@QEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfInfoRef(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1FD48U)));
    return target(self, p0, p1);
}

// RVA 0x20404; ?GetIDsOfNamesHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@KPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNamesHnameBase(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20404U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x204D0; ?GetTypeInfoOfGuid@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x204D0U)));
    return target(self, p0, p1);
}

// RVA 0x2063C; ?GetBaseTypeInfo@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAPEAUITypeInfo@@PEAPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetBaseTypeInfo(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2063CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x20760; ?GetRefTypeInfo@CTypeInfo2@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20760U)));
    return target(self, p0, p1);
}

// RVA 0x20AA8; ?GetTypeInfoOfInfoDef@CTypeLib2@@QEAAJKPEAPEAVCTypeInfo2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfInfoDef(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20AA8U)));
    return target(self, p0, p1);
}

// RVA 0x20C58; ?InternalAddRef@CTypeInfo2@@QEAAXXZ; PDB internal.
inline void CTypeInfo2_InternalAddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20C58U)));
    target(self);
}

// RVA 0x20CC0; ?MakeDual@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_MakeDual(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20CC0U)));
    return target(self, p0);
}

// RVA 0x20D90; ?Release@CTypeInfo2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeInfo2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20D90U)));
    return target(self);
}

// RVA 0x20E00; ?GetIDsOfNames@CTypeInfo2@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20E00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x20E80; ?BstrFromRgbData@@YAJPEAEKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_BstrFromRgbData(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20E80U)));
    return target(p0, p1, p2);
}

// RVA 0x20FBC; ?ReadGuids@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadGuids(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20FBCU)));
    return target(self);
}

// RVA 0x21000; ?GetVarDesc@CTypeInfo2@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21000U)));
    return target(self, p0, p1);
}

// RVA 0x21220; ?ReadHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_ReadHeader(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21220U)));
    return target(self, p0);
}

// RVA 0x212D0; ?Unload@HEAP@@QEAAXXZ; PDB internal.
inline void HEAP_Unload(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x212D0U)));
    target(self);
}

// RVA 0x21F54; ?ReadTypeDescrs@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadTypeDescrs(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21F54U)));
    return target(self);
}

// RVA 0x21F90; ?ReadBytes@CTypeLib2@@QEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadBytes(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21F90U)));
    return target(self, p0, p1);
}

// RVA 0x21FFC; ?GetIDsOfNamesHname@CTypeInfo2@@QEAAJKPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNamesHname(void* self, std::uint32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21FFCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x224F0; ?ReadNames@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadNames(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x224F0U)));
    return target(self);
}

// RVA 0x22530; ?GetDocumentation@CTypeInfo2@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22530U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x22B10; ?Map32To64@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Map32To64(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x22B10U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x24430; ?EnsureTypeDescrsReadable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_EnsureTypeDescrsReadable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24430U)));
    return target(self);
}

// RVA 0x24598; ?ReadHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_ReadHeap(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24598U)));
    return target(self, p0);
}

// RVA 0x24720; ?Read@ElemInfoTable@@QEAAJPEAVCTypeLib2@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_Read(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24720U)));
    return target(self, p0, p1);
}

// RVA 0x24AD0; ?AllocChunk2@HEAP@@AEAAJPEAKKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_AllocChunk2(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24AD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x24E20; ?GetInvokeArgs@CTypeInfo2@@QEAAJPEAUtagFuncDescr@@PEAVInfoDef@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetInvokeArgs(void* self, void* p0, void* p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t, void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x24E20U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x26730; ?Release@CTypeLib2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26730U)));
    return target(self);
}

// RVA 0x267E0; ?InterlockedDecRefCnt@@YAHPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InterlockedDecRefCnt(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x267E0U)));
    return target(p0, p1);
}

// RVA 0x2696C; ?IsBad64BitLayout@ElemInfoTable@@QEAAHPEAVInfoDef@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_IsBad64BitLayout(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2696CU)));
    return target(self, p0);
}

// RVA 0x26A24; ?MarkAllForReLayout@CTypeLib2@@AEAAXXZ; PDB internal.
inline void CTypeLib2_MarkAllForReLayout(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26A24U)));
    target(self);
}

// RVA 0x26F50; ?ReleaseOutParamResources@@YAJPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ReleaseOutParamResources(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x26F50U)));
    return target(p0);
}

// RVA 0x271F0; ?Map64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Map64To32(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x271F0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x27A90; ?UnMap64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_UnMap64To32(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27A90U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2802C; ?InterlockedRestoreRefCnt@@YAHPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InterlockedRestoreRefCnt(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2802CU)));
    return target(p0, p1);
}

// RVA 0x28140; ?IsInfoDef@@YAHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsInfoDef(std::uint32_t p0) {
    using Fn = std::int32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28140U)));
    return target(p0);
}

// RVA 0x28160; ?SaveAllChanges@CTypeLib2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SaveAllChanges(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28160U)));
    return target(self);
}

// RVA 0x286E8; ?Write@ElemInfoTable32Bit@@QEAAJPEAVCTypeLib2@@PEAVElemInfoTable@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable32Bit_Write(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x286E8U)));
    return target(self, p0, p1);
}

// RVA 0x28A4C; ?WriteBytes@CTypeLib2@@QEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteBytes(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28A4CU)));
    return target(self, p0, p1);
}

// RVA 0x28AB8; ?OpenFileLockBytes@@YAJHPEAGPEAPEAUILockBytes@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenFileLockBytes(std::int32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28AB8U)));
    return target(p0, p1, p2);
}

// RVA 0x28C0C; ?CreateFileLockBytesOnHFILE@@YAJHHKKPEAPEAXPEAPEAUILockBytes@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateFileLockBytesOnHFILE(std::int32_t p0, std::int32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28C0CU)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x29840; ?BRECORD_ValidateBuffer@@YAXPEAKPEAEIH@Z; PDB internal.
inline void global_BRECORD_ValidateBuffer(void* p0, void* p1, std::uint32_t p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29840U)));
    target(p0, p1, p2, p3);
}

// RVA 0x2AD90; ?SafeArrayElementSizeFeatures@@YAJGPEAG0PEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeArrayElementSizeFeatures(std::uint16_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2AD90U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x2B110; ?SafeArraySize3@@YAKGKPEAUtagSAFEARRAYBOUND@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_SafeArraySize3(std::uint16_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(std::uint16_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B110U)));
    return target(p0, p1, p2);
}

// RVA 0x2B1B8; ?ReleaseAppData@@YAXXZ; PDB internal.
inline void global_ReleaseAppData() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B1B8U)));
    target();
}

// RVA 0x2B320; ?FlushMemCache@APP_DATA@@QEAAXXZ; PDB internal.
inline void APP_DATA_FlushMemCache(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B320U)));
    target(self);
}

// RVA 0x2B3B4; ?Release@OLE_TYPEMGR@@QEAAXXZ; PDB internal.
inline void OLE_TYPEMGR_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B3B4U)));
    target(self);
}

// RVA 0x2BC78; ?ScaleResult@@YAHPEAKHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScaleResult(void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BC78U)));
    return target(p0, p1, p2);
}

// RVA 0x2C2C0; ?AddChunkToFreeList@HEAP@@AEAAXKK@Z; PDB internal.
inline void HEAP_AddChunkToFreeList(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C2C0U)));
    target(self, p0, p1);
}

// RVA 0x2C758; ?GetFuncIndexOfMemidInvkind@ElemInfoTable@@QEAAJJIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetFuncIndexOfMemidInvkind(void* self, std::int32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C758U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2C860; ?GetDocumentation@CTypeLib2@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C860U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2CAA0; ?GetDocumentation2@CTypeLib2@@UEAAJHKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CAA0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2CB70; ?GetDocumentation2@CTypeInfo2@@UEAAJJKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CB70U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2CE00; ?IndexOfMemid@ElemInfoTable@@QEAAIJI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ElemInfoTable_IndexOfMemid(void* self, std::int32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CE00U)));
    return target(self, p0, p1);
}

// RVA 0x2CE3C; ?GetDocumentation2Helper@CTypeLib2@@QEAAJKKKKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation2Helper(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CE3CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x2D238; ?BstrOfHstring@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BstrOfHstring(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D238U)));
    return target(self, p0, p1);
}

// RVA 0x2D2A0; ?GetHelpFile@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetHelpFile(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D2A0U)));
    return target(self, p0, p1);
}

// RVA 0x2D44C; ?EnsureStringsReadable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_EnsureStringsReadable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D44CU)));
    return target(self);
}

// RVA 0x2D6D0; ?SetVersion@CTypeLib2@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D6D0U)));
    return target(self, p0, p1);
}

// RVA 0x2D820; ?ConstDataFromVariant@CTypeLib2@@QEAAJPEAUtagVARIANT@@PEATHCONST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ConstDataFromVariant(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D820U)));
    return target(self, p0, p1);
}

// RVA 0x2DB2C; ?GetPtlibStdole2@CTypeLib2@@QEAAJPEAPEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetPtlibStdole2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DB2CU)));
    return target(self, p0);
}

// RVA 0x2DBBC; ?GetPathOfLoadedTypelib@OLE_TYPEMGR@@QEAAPEBGPEAUITypeLib@@H@Z; PDB internal.
[[nodiscard]] inline const void* OLE_TYPEMGR_GetPathOfLoadedTypelib(void* self, void* p0, std::int32_t p1) {
    using Fn = const void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DBBCU)));
    return target(self, p0, p1);
}

// RVA 0x2DC70; ?SetImplTypeFlags@CTypeInfo2@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DC70U)));
    return target(self, p0, p1);
}

// RVA 0x2DD28; ?RefLibAttrOfLoadedTypeLib@OLE_TYPEMGR@@QEAAPEAUREFLIBATTR@@PEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline void* OLE_TYPEMGR_RefLibAttrOfLoadedTypeLib(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DD28U)));
    return target(self, p0);
}

// RVA 0x2DD70; ?SetTypeFlags@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DD70U)));
    return target(self, p0);
}

// RVA 0x2DF10; ?SetGuid@CTypeLib2@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DF10U)));
    return target(self, p0);
}

// RVA 0x2DF5C; ?AllocGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_AllocGuidEntry(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DF5CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x2E0AC; ?LookupGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_LookupGuidEntry(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E0ACU)));
    return target(self, p0, p1);
}

// RVA 0x2E148; ?SetGuidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@AEBU_GUID@@@Z; PDB internal.
inline void OLE_TYPEMGR_SetGuidOfLoadedTypelib(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E148U)));
    target(self, p0, p1);
}

// RVA 0x2E1C0; ?SetFuncHelpContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E1C0U)));
    return target(self, p0, p1);
}

// RVA 0x2E2C8; ?AddVarDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E2C8U)));
    return target(self, p0, p1);
}

// RVA 0x2E350; ?AddElemDescr@ElemInfoTable@@QEAAJIGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddElemDescr(void* self, std::uint32_t p0, std::uint16_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E350U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2E480; ?AddFuncDescr@ElemInfoTable@@QEAAJIGHPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddFuncDescr(void* self, std::uint32_t p0, std::uint16_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E480U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2E5F0; ?AddVarDesc@CTypeInfo2@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E5F0U)));
    return target(self, p0, p1);
}

// RVA 0x2E818; ?CreateInfoRef@CTypeLib2@@QEAAJPEAUITypeLib@@PEAUITypeInfo@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_CreateInfoRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E818U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2ECC0; ?AddRefTypeInfo@CTypeInfo2@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2ECC0U)));
    return target(self, p0, p1);
}

// RVA 0x2EDD0; ?AddFuncDesc@CTypeInfo2@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EDD0U)));
    return target(self, p0, p1);
}

// RVA 0x2F388; ?TypeDescrFromTYPEDESC@CTypeInfo2@@QEAAJPEAUtagTYPEDESC@@PEATHTYPE@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_TypeDescrFromTYPEDESC(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F388U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2FC98; ?BindHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@HPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindHnameBase(void* self, void* p0, std::int32_t p1, void* p2, std::uint32_t p3, std::uint32_t p4, std::uint16_t p5, std::int32_t p6, void* p7, void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::uint32_t, std::uint32_t, std::uint16_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FC98U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// RVA 0x2FED0; ?Bind@CTypeLib2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FED0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x30460; ?Bind@CTypeInfo2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30460U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x304F0; ?SetFuncAndParamNames@CTypeInfo2@@UEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x304F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x307B4; ?IndexOfName@ElemInfoTable@@QEAAIKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ElemInfoTable_IndexOfName(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x307B4U)));
    return target(self, p0, p1);
}

// RVA 0x307EC; ?BindHname@CTypeInfo2@@QEAAJPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindHname(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, std::uint16_t p3, std::int32_t p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, std::uint16_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x307ECU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x30B5C; ?HnameOfStrW@CTypeLib2@@QEAAJPEAGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HnameOfStrW(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30B5CU)));
    return target(self, p0, p1);
}

// RVA 0x30D0C; ?HnameOfStrWIfExists@CTypeLib2@@QEAAJPEAGKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HnameOfStrWIfExists(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30D0CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x30DA8; ?HnameOfStrAIfExistsWithHashVal@CTypeLib2@@QEAAKPEADKPEAI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_HnameOfStrAIfExistsWithHashVal(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30DA8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3109C; ?IsDBCS@@YAHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsDBCS(std::uint32_t p0) {
    using Fn = std::int32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3109CU)));
    return target(p0);
}

// RVA 0x310C4; ?HnameOfBucket@CTypeLib2@@AEBAKPEADII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_HnameOfBucket(const void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(const void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x310C4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x311B8; ?DeleteMemberName@CTypeLib2@@QEAAXK@Z; PDB internal.
inline void CTypeLib2_DeleteMemberName(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x311B8U)));
    target(self, p0);
}

// RVA 0x311E4; ?UpdateInfoDefOfName@CTypeInfo2@@QEAAXK@Z; PDB internal.
inline void CTypeInfo2_UpdateInfoDefOfName(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x311E4U)));
    target(self, p0);
}

// RVA 0x31294; ?GetFuncIndexOfElemInvkind@ElemInfoTable@@QEAAJIIHPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetFuncIndexOfElemInvkind(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31294U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x31380; ?QueryInterface@CTypeInfo2@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31380U)));
    return target(self, p0, p1);
}

// RVA 0x31670; ?AddRef@CTypeInfo2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeInfo2_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31670U)));
    return target(self);
}

// RVA 0x316E0; ?IsName@CTypeLib2@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x316E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x3189C; ?IsNameHname@CTypeInfo2@@QEAAJPEAGKKHPEAPEAUNameEntry@@PEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_IsNameHname(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, std::int32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3189CU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x31AA0; ?BindType@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31AA0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x31E00; ?GetTypeComp@CTypeInfo2@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31E00U)));
    return target(self, p0);
}

// RVA 0x31E40; ?SetVarName@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31E40U)));
    return target(self, p0, p1);
}

// RVA 0x31F5C; ?SetTypeInfoName@CTypeInfo2@@QEAAXPEAVInfoDef@@KPEAUNameEntry@@@Z; PDB internal.
inline void CTypeInfo2_SetTypeInfoName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31F5CU)));
    target(self, p0, p1, p2);
}

// RVA 0x31FA8; ?AllocCTypeInfo2@CTypeLib2@@QEAAJPEAPEAVCTypeInfo2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_AllocCTypeInfo2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31FA8U)));
    return target(self, p0);
}

// RVA 0x32008; ?ReleaseDesc@@YAXPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
inline void global_ReleaseDesc(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32008U)));
    target(p0, p1, p2);
}

// RVA 0x32044; ?AllocVardescPredeclared@CTypeInfo2@@QEAAJPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AllocVardescPredeclared(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32044U)));
    return target(self, p0);
}

// RVA 0x320D0; ?AddImplType@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x320D0U)));
    return target(self, p0, p1);
}

// RVA 0x323B0; ?SetGuid@CTypeInfo2@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x323B0U)));
    return target(self, p0);
}

// RVA 0x324B0; ?SetLcid@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetLcid(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x324B0U)));
    return target(self, p0);
}

// RVA 0x327E8; ?InitGuidTable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_InitGuidTable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x327E8U)));
    return target(self);
}

// RVA 0x3286C; ?InitNameTable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_InitNameTable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3286CU)));
    return target(self);
}

// RVA 0x328F8; ?Create@GDTINFO_CP@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* GDTINFO_CP_Create() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x328F8U)));
    return target();
}

// RVA 0x32970; ?Invoke@CDispTypeInfo@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32970U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x32C30; ?GetInvokeArgs@CDispTypeInfo@@AEAAJPEAUtagMETHODDATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagINVOKEARGS@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetInvokeArgs(void* self, void* p0, std::uint16_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32C30U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x32E64; ?ReleaseInvokeArgs@CDispTypeInfo@@AEAAXPEAUtagINVOKEARGS@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseInvokeArgs(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32E64U)));
    target(self, p0);
}

// RVA 0x332A4; ?AllocInvokeArgs@CDispTypeInfo@@AEAAJIPEAPEAUtagINVOKEARGS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_AllocInvokeArgs(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x332A4U)));
    return target(self, p0, p1);
}

// RVA 0x33B90; ?GetOffsetOfResource@@YAJHPEADHPEAU_IMAGE_DOS_HEADER@@PEAJ2@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetOffsetOfResource(std::int32_t p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(std::int32_t, void*, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33B90U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x34058; ?GetRsrcDirEntry@@YAJHKPEAGKPEAU_IMAGE_RESOURCE_DIRECTORY_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRsrcDirEntry(std::int32_t p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(std::int32_t, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34058U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x343FC; ??$Read@I@SafeBuffer@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SafeBuffer_Read_unsigned_int(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x343FCU)));
    return target(self);
}

// RVA 0x34EA4; ?Layout@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUITypeInfo@@G@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_Layout(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34EA4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x352B0; ?VerifyPropFuncs@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUtagFuncDescr@@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_VerifyPropFuncs(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x352B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x35594; ?SafeArray_RetrieveRecordSize@@YAIPEAKAEAVSafeBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_SafeArray_RetrieveRecordSize(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35594U)));
    return target(p0, p1, p2);
}

// RVA 0x356A0; ?_Confirm@SafeBuffer@@QEAAXH@Z; PDB internal.
inline void SafeBuffer__Confirm(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x356A0U)));
    target(self, p0);
}

// RVA 0x356C4; ?Increment@SafeBuffer@@QEAAXI@Z; PDB internal.
inline void SafeBuffer_Increment(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x356C4U)));
    target(self, p0);
}

// RVA 0x35820; ?QueryInterface@CPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35820U)));
    return target(self, p0, p1);
}

// RVA 0x35930; ?DecFixInt@@YAKPEAUtagDEC@@0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_DecFixInt(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35930U)));
    return target(p0, p1);
}

// RVA 0x35B0C; ?Div96By32@@YAKPEAKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_Div96By32(void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35B0CU)));
    return target(p0, p1);
}

// RVA 0x35F44; ?ULongAdd_RpcRaiseIfFailed@@YAXKKPEAK@Z; PDB internal.
inline void global_ULongAdd_RpcRaiseIfFailed(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35F44U)));
    target(p0, p1, p2);
}

// RVA 0x35F74; ?Safe_Length_Align@@YAXAEAKH@Z; PDB internal.
inline void global_Safe_Length_Align(void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35F74U)));
    target(p0, p1);
}

// RVA 0x35FAC; ??$Read@G@SafeBuffer@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t SafeBuffer_Read_unsigned_short(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35FACU)));
    return target(self);
}

// RVA 0x363A8; ?ULongMult_RpcRaiseIfFailed@@YAXKKPEAK@Z; PDB internal.
inline void global_ULongMult_RpcRaiseIfFailed(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x363A8U)));
    target(p0, p1, p2);
}

// RVA 0x3641C; ?HrRead@@YAJHPEAXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HrRead(std::int32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(std::int32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3641CU)));
    return target(p0, p1, p2);
}

// RVA 0x36450; ?GetLibAttr@CTypeLib2@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36450U)));
    return target(self, p0);
}

// RVA 0x36580; ?QueryInterface@CProxyWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxyWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36580U)));
    return target(self, p0, p1);
}

// RVA 0x3678C; ?PGuid@CTypeLib2@@QEAAPEBU_GUID@@K@Z; PDB internal.
[[nodiscard]] inline const void* CTypeLib2_PGuid(void* self, std::uint32_t p0) {
    using Fn = const void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3678CU)));
    return target(self, p0);
}

// RVA 0x36D8C; ?MapDBChar@@YAGGK@Z; PDB internal.
[[nodiscard]] inline std::uint16_t global_MapDBChar(std::uint16_t p0, std::uint32_t p1) {
    using Fn = std::uint16_t (*)(std::uint16_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36D8CU)));
    return target(p0, p1);
}

// RVA 0x36E30; ?Release@CProxyWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CProxyWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36E30U)));
    return target(self);
}

// RVA 0x37030; ?HrSeek@@YAJHJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HrSeek(std::int32_t p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37030U)));
    return target(p0, p1, p2);
}

// RVA 0x37060; ?Disconnect@CProxyWrapper@@UEAAXXZ; PDB internal.
inline void CProxyWrapper_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37060U)));
    target(self);
}

// RVA 0x370C0; ?AddRef@CTypeLib2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x370C0U)));
    return target(self);
}

// RVA 0x371D0; ?Release@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x371D0U)));
    return target(self);
}

// RVA 0x37210; ?Invoke@CStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37210U)));
    return target(self, p0, p1);
}

// RVA 0x374B0; ?EmptyTheList@InfodefOffsetsPatched@@QEAAXXZ; PDB internal.
inline void InfodefOffsetsPatched_EmptyTheList(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x374B0U)));
    target(self);
}

// RVA 0x374E0; ?IsLegalInvokeFlags@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsLegalInvokeFlags(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x374E0U)));
    return target(p0);
}

// RVA 0x37504; ?VerifyIsExeOrTlb@@YAJPEAULoadInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VerifyIsExeOrTlb(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37504U)));
    return target(p0);
}

// RVA 0x37604; ?ErrOpen@@YAJPEBGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ErrOpen(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37604U)));
    return target(p0, p1);
}

// RVA 0x3772C; ?TiperrOfOFErr@@YAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TiperrOfOFErr(std::uint32_t p0) {
    using Fn = std::int32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3772CU)));
    return target(p0);
}

// RVA 0x3785C; ?HrCurPos@@YAJHPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HrCurPos(std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3785CU)));
    return target(p0, p1);
}

// RVA 0x378A0; ?Disconnect@CStubWrapper@@UEAAXXZ; PDB internal.
inline void CStubWrapper_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x378A0U)));
    target(self);
}

// RVA 0x378FC; ?SplitResID@@YAJPEAGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SplitResID(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x378FCU)));
    return target(p0, p1);
}

// RVA 0x37960; ?LookupVarDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_LookupVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37960U)));
    return target(self, p0, p1);
}

// RVA 0x37AEC; ?IsTypesCLSID@@YAHAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsTypesCLSID(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37AECU)));
    return target(p0);
}

// RVA 0x37B54; ?IsAutomationCLSID@@YAHAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsAutomationCLSID(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37B54U)));
    return target(p0);
}

// RVA 0x37C40; ?QueryInterface@CStubRecordInfoCF@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37C40U)));
    return target(self, p0, p1);
}

// RVA 0x37C90; ?DeleteCTypeInfo2@CTypeLib2@@QEAAXPEAVCTypeInfo2@@@Z; PDB internal.
inline void CTypeLib2_DeleteCTypeInfo2(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37C90U)));
    target(self, p0);
}

// RVA 0x37DF0; ?ReleaseTypeAttr@CTypeInfo2@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37DF0U)));
    target(self, p0);
}

// RVA 0x38E94; ?Init@CNumInfo@@AEAAJKKPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CNumInfo_Init(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38E94U)));
    return target(self, p0, p1, p2);
}

// RVA 0x39840; ?GetRefTypeOfImplType@CTypeInfo2@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39840U)));
    return target(self, p0, p1);
}

// RVA 0x39930; ?QueryInterface@CRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39930U)));
    return target(self, p0, p1);
}

// RVA 0x39A10; ?AddRef@CRecordInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CRecordInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39A10U)));
    return target(self);
}

// RVA 0x39C90; ?InvokeStubPreCheck@@YAJPEAUtagDISPPARAMS@@PEAPEAGKPEAPEAUtagVARIANT@@PEAPEAUtagEXCEPINFO@@PEAPEAIIPEAIPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InvokeStubPreCheck(void* p0, void* p1, std::uint32_t p2, void* p3, void* p4, void* p5, std::uint32_t p6, void* p7, void* p8) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39C90U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x39E30; ?InvokeStubPostCheck@@YAJJPEAUtagDISPPARAMS@@PEAUtagEXCEPINFO@@PEAGIPEAIPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InvokeStubPostCheck(std::int32_t p0, void* p1, void* p2, void* p3, std::uint32_t p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(std::int32_t, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39E30U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x39F50; ?QueryInterface@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39F50U)));
    return target(self, p0, p1);
}

// RVA 0x3A090; ?MakeWriteable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_MakeWriteable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A090U)));
    return target(self);
}

// RVA 0x3A284; ?LookupFuncDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_LookupFuncDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A284U)));
    return target(self, p0, p1);
}

// RVA 0x3A364; ?IntOfString@@YAJKPEAGPEAH1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IntOfString(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A364U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x3C50C; ?ParseFormatString@@YAJPEAGHPEAEHHHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseFormatString(void* p0, std::int32_t p1, void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::int32_t, std::int32_t, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3C50CU)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x3D2E0; ?Invoke@CDispStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D2E0U)));
    return target(self, p0, p1);
}

// RVA 0x3D6C0; ?GetGuid@CRecordInfo@@UEAAJPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetGuid(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D6C0U)));
    return target(self, p0);
}

// RVA 0x3D710; ?FindConnectionPoint@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAUIConnectionPoint@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_FindConnectionPoint(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D710U)));
    return target(self, p0, p1);
}

// RVA 0x3D778; ?CanPack@?$LinearCookieSegManager@$0BN@@@AEAAHAEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__CanPack(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D778U)));
    return target(self, p0, p1);
}

// RVA 0x3DD38; ?FastRegCreateSubKey@@YAJPEAUHKEY__@@PEBGPEAGHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegCreateSubKey(void* p0, const void* p1, void* p2, std::int32_t p3, std::uint32_t p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DD38U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x3DDBC; ?FastRegCreateKey@@YAJPEAUHKEY__@@PEBGPEAPEAU1@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegCreateKey(void* p0, const void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DDBCU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x3DE7C; ?FastRegSetValueEx@@YAJPEAUHKEY__@@PEBGK1K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegSetValueEx(void* p0, const void* p1, std::uint32_t p2, const void* p3, std::uint32_t p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DE7CU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x3DF60; ?GetContainingTypeLib@CTypeInfo2@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DF60U)));
    return target(self, p0, p1);
}

// RVA 0x3DFFC; ?InvokeProxyPreCheck@@YAJPEAKPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAIPEAPEAIPEAPEAU2@5@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InvokeProxyPreCheck(void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DFFCU)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x3E170; ?AddRef@CDispWrapper@CDispStubWrapper@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CDispWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E170U)));
    return target(self);
}

// RVA 0x3E170; ?AddRef@CPSFactory@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CPSFactory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E170U)));
    return target(self);
}

// RVA 0x3E170; ?AddRef@CStubRecordInfo@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E170U)));
    return target(self);
}

// RVA 0x3E170; ?AddRef@CStubRecordInfoCF@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfoCF_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E170U)));
    return target(self);
}

// RVA 0x3E170; ?Release@CPSFactory@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CPSFactory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E170U)));
    return target(self);
}

// RVA 0x3E170; ?Release@CStubRecordInfo@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E170U)));
    return target(self);
}

// RVA 0x3E170; ?Release@CStubRecordInfoCF@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfoCF_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E170U)));
    return target(self);
}

// RVA 0x3F08C; ?DoReleaseVarDesc@@YAXPEAUtagVARDESC@@@Z; PDB internal.
inline void global_DoReleaseVarDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F08CU)));
    target(p0);
}

// RVA 0x3F0E4; ?DoReleaseFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_DoReleaseFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F0E4U)));
    target(p0);
}

// RVA 0x3F180; ?DoReleaseDanglingParamDesc@@YAXPEAUtagPARAMDESC@@@Z; PDB internal.
inline void global_DoReleaseDanglingParamDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F180U)));
    target(p0);
}

// RVA 0x3F1BC; ?DoReleaseDanglingTypeDesc@@YAXPEAUtagTYPEDESC@@@Z; PDB internal.
inline void global_DoReleaseDanglingTypeDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F1BCU)));
    target(p0);
}

// RVA 0x3F3C0; ?Increment@?$RefCountMap@PEAG@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_unsigned_short____Increment(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F3C0U)));
    return target(self, p0);
}

// RVA 0x3F5D4; ?BeginInitialize@InitOnceHolder@@QEAA_NPEAT_RTL_RUN_ONCE@@@Z; PDB internal.
[[nodiscard]] inline bool InitOnceHolder_BeginInitialize(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F5D4U)));
    return target(self, p0);
}

// RVA 0x3F680; ?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3F680U)));
    return target(self, p0, p1);
}

// RVA 0x3FAC4; ?SecureFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_SecureFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FAC4U)));
    target(p0);
}

// RVA 0x40948; ?Init@CDateInfo@@AEAAJKKPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDateInfo_Init(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40948U)));
    return target(self, p0, p1, p2);
}

// RVA 0x41730; ?GetDateWindow@@YAJKPEAUtagDATEINFO@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetDateWindow(std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41730U)));
    return target(p0, p1, p2);
}

// RVA 0x41A18; ?SafeGetLocaleInfoPooled@@YAJPEAUtagDATEINFO@@KPEAPEAGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeGetLocaleInfoPooled(void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41A18U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x41B90; ?SafeGetLocaleInfo@@YAJKKPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeGetLocaleInfo(std::uint32_t p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41B90U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x41D30; ?GetSize@CRecordInfo@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetSize(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41D30U)));
    return target(self, p0);
}

// RVA 0x41D4C; ?AdjustElemDescrs@ElemInfoTable@@QEAAXKIH@Z; PDB internal.
inline void ElemInfoTable_AdjustElemDescrs(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41D4CU)));
    target(self, p0, p1, p2);
}

// RVA 0x41F20; ?GetTypeInfoType@CTypeLib2@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F20U)));
    return target(self, p0, p1);
}

// RVA 0x41F80; ?AddRef@CDispTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispTypeInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x41F80; ?AddRef@COleAutomationPSFactory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t COleAutomationPSFactory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x41F80; ?AddRef@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x41F80; ?AddRef@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x41F80; ?AddRef@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x41F80; ?AddRef@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x41F80; ?AddRef@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x41F80; ?AddRef@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x41F80; ?AddRef@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x41F80; ?AddRef@FileLockBytes@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytes_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x41F80; ?AddRef@FileLockBytesMemory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytesMemory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x41F80; ?AddRef@GEN_CONNECTIONPOINT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CONNECTIONPOINT_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x41F80; ?AddRef@GEN_CPCONTAINER@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CPCONTAINER_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x41F80; ?AddRef@GTLibStorage@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStorage_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x41F80; ?AddRef@GTLibStream@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStream_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x41F80U)));
    return target(self);
}

// RVA 0x42070; ?DpMul@@YAXAEAUDBLPREC@@0@Z; PDB internal.
inline void global_DpMul(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42070U)));
    target(p0, p1);
}

// RVA 0x423F0; ?InternalRelease@?$ComPtr@UITypeLib@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_ITypeLib__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x423F0U)));
    return target(self);
}

// RVA 0x4258C; ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ; PDB internal.
[[nodiscard]] inline void* global_wil_details_GetNtDllModuleHandle() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4258CU)));
    return target();
}

// RVA 0x425D0; ?Release@GEN_CPCONTAINER@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CPCONTAINER_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x425D0U)));
    return target(self);
}

// RVA 0x426D0; ?SecureElemDesc@@YAXPEAUtagELEMDESC@@@Z; PDB internal.
inline void global_SecureElemDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x426D0U)));
    target(p0);
}

// RVA 0x42930; ?GetTypeInfo@CTypeLib2@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self, p0, p1);
}

// RVA 0x432B8; ?HstringOfStr@CTypeLib2@@QEAAJPEAGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HstringOfStr(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x432B8U)));
    return target(self, p0, p1);
}

// RVA 0x4343C; ?ConvertStringToA@@YAJPEBGPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringToA(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4343CU)));
    return target(p0, p1);
}

// RVA 0x43950; ?ConvertPathToUNC@@YAJPEBGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertPathToUNC(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43950U)));
    return target(p0, p1);
}

// RVA 0x43F20; ?Invoke@CStdDisp@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_Invoke(void* self, std::int32_t p0, const void* p1, std::uint32_t p2, std::uint16_t p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, const void*, std::uint32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43F20U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x44010; ?LayOut@CTypeInfo2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44010U)));
    return target(self);
}

// RVA 0x4402C; ?DoReleaseTypeAttr@@YAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void global_DoReleaseTypeAttr(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4402CU)));
    target(p0);
}

// RVA 0x44064; ?FindTypeLibUnqual@@YAJPEBGPEAULoadInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindTypeLibUnqual(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44064U)));
    return target(p0, p1);
}

// RVA 0x441E4; ?ErrOpenFile@@YAJPEBGPEAHPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ErrOpenFile(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x441E4U)));
    return target(p0, p1, p2);
}

// RVA 0x44630; ?Unmarshal@CRecordInfo@@UEAAJPEAXKKPEAEPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Unmarshal(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44630U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x44A60; ?GetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44A60U)));
    return target(self, p0, p1);
}

// RVA 0x44AB0; ?GetItemCustomData@CTypeLib2@@QEAAJKPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetItemCustomData(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44AB0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x44C90; ?IsMatchingType@CRecordInfo@@UEAAHPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IsMatchingType(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44C90U)));
    return target(self, p0);
}

// RVA 0x44D30; ?GetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44D30U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x44D8C; ?GetFuncCustDataInternal@CTypeInfo2@@QEAAJIKIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncCustDataInternal(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44D8CU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x455B4; ?RegDeleteEntireKey@@YAJPEAUHKEY__@@PEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RegDeleteEntireKey(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x455B4U)));
    return target(p0, p1);
}

// RVA 0x458B0; ?Marshal@CRecordInfo@@UEAAJPEAXK0KPEAEPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Marshal(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x458B0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x45B80; ?QueryInterface@CStdDispUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDispUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45B80U)));
    return target(self, p0, p1);
}

// RVA 0x45C00; ?AddRef@CStdDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDisp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45C00U)));
    return target(self);
}

// RVA 0x45D70; ?GetIDsOfNames@CDispTypeInfo@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45D70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x45EB0; ?StrICmp@CDispTypeInfo@@QEAAHPEAGH0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_StrICmp(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45EB0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x46950; ?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46950U)));
    return target(self, p0);
}

// RVA 0x46D10; ?Size@CRecordInfo@@UEAAJPEAXK0PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Size(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46D10U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x46EC0; ?GetTypeComp@CTypeLib2@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46EC0U)));
    return target(self, p0);
}

// RVA 0x46EF8; ?InitializeUserCalendars@@YAXXZ; PDB internal.
inline void global_InitializeUserCalendars() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46EF8U)));
    target();
}

// RVA 0x47060; ?Free@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Free(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47060U)));
    return target(self, p0);
}

// RVA 0x47104; ?IsValidDate@@YAJN@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidDate(double p0) {
    using Fn = std::int32_t (*)(double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47104U)));
    return target(p0);
}

// RVA 0x47390; ?RecordCreate@CRecordInfo@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CRecordInfo_RecordCreate(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47390U)));
    return target(self);
}

// RVA 0x47630; ?MarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47630U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x47760; ?GetIDsOfNames@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetIDsOfNames(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47760U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x477A4; ?Create@CStdDisp@@SAJPEAUIUnknown@@PEAXPEAUITypeInfo@@PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_Create(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x477A4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x478A0; ?GetMops@CPTITypeInfoImpl@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x478A0U)));
    return target(self, p0, p1);
}

// RVA 0x478A0; ?GetMops@CTypeInfo2@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x478A0U)));
    return target(self, p0, p1);
}

// RVA 0x478A0; ?GetMops@GEN_DTINFO@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x478A0U)));
    return target(self, p0, p1);
}

// RVA 0x478BC; ?RemoveConnectionPoint@GEN_CPCONTAINER@@QEAAJPEAVGEN_CONNECTIONPOINT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_RemoveConnectionPoint(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x478BCU)));
    return target(self, p0);
}

// RVA 0x47FE0; ?Release@CDispTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispTypeInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47FE0U)));
    return target(self);
}

// RVA 0x48010; ?ReleaseFuncDesc@CPTITypeInfoImpl@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48010U)));
    target(self, p0);
}

// RVA 0x48020; ?ReleaseTypeAttr@CPTITypeInfoImpl@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48020U)));
    target(self, p0);
}

// RVA 0x48030; ?SetVarHelpContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48030U)));
    return target(self, p0, p1);
}

// RVA 0x480F4; ?PmdataOfDispid@CDispTypeInfo@@AEAAJJGPEAPEAUtagMETHODDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_PmdataOfDispid(void* self, std::int32_t p0, std::uint16_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x480F4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x48140; ?GetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48140U)));
    return target(self, p0, p1, p2);
}

// RVA 0x48190; ?QueryInterface@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48190U)));
    return target(self, p0, p1);
}

// RVA 0x486EC; ?BRECORD_GetCbRec@@YAXPEAKPEAE0@Z; PDB internal.
inline void global_BRECORD_GetCbRec(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x486ECU)));
    target(p0, p1, p2);
}

// RVA 0x488F0; ?SetAlignment@CTypeInfo2@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x488F0U)));
    return target(self, p0);
}

// RVA 0x48990; ?Release@CStdDispUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDispUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48990U)));
    return target(self);
}

// RVA 0x489F0; ?GetFuncDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x489F0U)));
    return target(self, p0, p1);
}

// RVA 0x48B90; ?GetTypeKind@CTypeInfo2@@UEAAJPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeKind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48B90U)));
    return target(self, p0);
}

// RVA 0x48BD0; ?SetHelpContext@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48BD0U)));
    return target(self, p0);
}

// RVA 0x48BE0; ?SetVersion@CTypeInfo2@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48BE0U)));
    return target(self, p0, p1);
}

// RVA 0x48D10; ?SetLibFlags@CTypeLib2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetLibFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48D10U)));
    return target(self, p0);
}

// RVA 0x48D40; ?ReleaseVarDesc@CPTITypeInfoImpl@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48D40U)));
    target(self, p0);
}

// RVA 0x48D70; ?GetTypeInfo@CStdDisp@@UEAAJIKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetTypeInfo(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48D70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x48E90; ?GetUnmarshalClass@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48E90U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x48EB0; ?SetName@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48EB0U)));
    return target(self, p0);
}

// RVA 0x4909C; ?Trim@HEAP@@AEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Trim(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4909CU)));
    return target(self, p0);
}

// RVA 0x49150; ?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z; PDB internal.
inline void CStubWrapper_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49150U)));
    target(self, p0);
}

// RVA 0x49270; ?AddRef@CStdDispUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDispUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49270U)));
    return target(self);
}

// RVA 0x492E0; ?Release@CDispWrapper@CDispStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x492E0U)));
    return target(self);
}

// RVA 0x493D4; ?FindTypeLib@@YAJPEBGPEAULoadInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindTypeLib(const void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x493D4U)));
    return target(p0, p1, p2);
}

// RVA 0x4B970; ?UnmarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B970U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4BB50; ?SetHelpContext@CTypeInfo2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BB50U)));
    return target(self, p0);
}

// RVA 0x4BBB8; ?WriteHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_WriteHeap(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BBB8U)));
    return target(self, p0);
}

// RVA 0x4BC00; ?Trim@HEAP@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Trim_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BC00U)));
    return target(self);
}

// RVA 0x4BE78; ?ResizeExtraPool@@YAJPEAUtagDATEINFO@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ResizeExtraPool(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BE78U)));
    return target(p0, p1);
}

// RVA 0x4BFB0; ?GetUserInfo@@YAXPEAPEAD@Z; PDB internal.
inline void global_GetUserInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BFB0U)));
    target(p0);
}

// RVA 0x4C260; ?AddConnectionPoint@GEN_CPCONTAINER@@QEAAJPEAVGEN_CONNECTIONPOINT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_AddConnectionPoint(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C260U)));
    return target(self, p0);
}

// RVA 0x4C2C0; ?DebugServerRelease@CStubDisp@@UEAAXPEAX@Z; PDB internal.
inline void CStubDisp_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2C0U)));
    target(self, p0);
}

// RVA 0x4C2C0; ?DebugServerRelease@CStubEnumVARIANT@@UEAAXPEAX@Z; PDB internal.
inline void CStubEnumVARIANT_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2C0U)));
    target(self, p0);
}

// RVA 0x4C2C0; ?DebugServerRelease@CStubSupportErrorInfo@@UEAAXPEAX@Z; PDB internal.
inline void CStubSupportErrorInfo_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2C0U)));
    target(self, p0);
}

// RVA 0x4C2C0; ?DebugServerRelease@CStubTypeComp@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeComp_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2C0U)));
    target(self, p0);
}

// RVA 0x4C2C0; ?DebugServerRelease@CStubTypeInfo@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeInfo_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2C0U)));
    target(self, p0);
}

// RVA 0x4C2C0; ?DebugServerRelease@CStubTypeLib@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeLib_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2C0U)));
    target(self, p0);
}

// RVA 0x4C2C0; ?DebugServerRelease@CStubUniv@@UEAAXPEAX@Z; PDB internal.
inline void CStubUniv_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2C0U)));
    target(self, p0);
}

// RVA 0x4C2C0; ?PrepareForDestruction@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_PrepareForDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2C0U)));
    target(self);
}

// RVA 0x4C2C0; ?PrepareForDestruction@STL_TYPEINFO@@UEAAXXZ; PDB internal.
inline void STL_TYPEINFO_PrepareForDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2C0U)));
    target(self);
}

// RVA 0x4C2C0; ?ReleaseFuncDesc@STL_TYPEINFO@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2C0U)));
    target(self, p0);
}

// RVA 0x4C2C0; ?ReleaseTypeAttr@STL_TYPEINFO@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2C0U)));
    target(self, p0);
}

// RVA 0x4C2C0; ?ReleaseVarDesc@CDispTypeInfo@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2C0U)));
    target(self, p0);
}

// RVA 0x4C2C0; ?ReleaseVarDesc@STL_TYPEINFO@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2C0U)));
    target(self, p0);
}

// RVA 0x4C600; ?ReadInfoRefs@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadInfoRefs(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C600U)));
    return target(self);
}

// RVA 0x4C778; ?WriteSeek@CTypeLib2@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteSeek(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C778U)));
    return target(self, p0);
}

// RVA 0x4CC10; ?Release@CStdDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDisp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CC10U)));
    return target(self);
}

// RVA 0x4CC54; ?WriteLibHeader@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteLibHeader(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CC54U)));
    return target(self);
}

// RVA 0x4D0F0; ?SetLcidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@K@Z; PDB internal.
inline void OLE_TYPEMGR_SetLcidOfLoadedTypelib(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D0F0U)));
    target(self, p0, p1);
}

// RVA 0x4D68C; ?IsIntOverflow@@YAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsIntOverflow(std::int32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D68CU)));
    return target(p0, p1);
}

// RVA 0x4D824; ?DeleteFuncDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_DeleteFuncDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D824U)));
    return target(self, p0, p1);
}

// RVA 0x4D8B0; ?DeleteVarDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_DeleteVarDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D8B0U)));
    return target(self, p0, p1);
}

// RVA 0x4D92C; ?Create@COleAutomationPSFactory@@SAPEAUIPSFactoryBuffer@@XZ; PDB internal.
[[nodiscard]] inline void* COleAutomationPSFactory_Create() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D92CU)));
    return target();
}

// RVA 0x4DB60; ?AddRef@CProxyWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CProxyWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DB60U)));
    return target(self);
}

// RVA 0x4DD34; ?IsSameUser@@YAHPEAD0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsSameUser(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DD34U)));
    return target(p0, p1);
}

// RVA 0x4E1E4; ??_V@YAXPEAX@Z; PDB internal.
inline void global_operator_delete_2(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E1E4U)));
    target(p0);
}

// RVA 0x4FD10; ?<lambda_invoker_cdecl>@<lambda_0374aa0a5d1201b2358c6bce99369c58>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_0374aa0a5d1201b2358c6bce99369c58___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD10U)));
    target(p0, p1, p2);
}

// RVA 0x4FD20; ?<lambda_invoker_cdecl>@<lambda_152aa9d2a3a0648fa2fa7fcef514b376>@@CA@PEAX@Z; PDB internal.
inline void lambda_152aa9d2a3a0648fa2fa7fcef514b376___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD20U)));
    target(p0);
}

// RVA 0x4FD50; ?<lambda_invoker_cdecl>@<lambda_1ad7ecfab602a777ecf020873216a663>@@CA@PEAX@Z; PDB internal.
inline void lambda_1ad7ecfab602a777ecf020873216a663___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD50U)));
    target(p0);
}

// RVA 0x4FD80; ?<lambda_invoker_cdecl>@<lambda_5035b992506f4af81a770c5842624510>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_5035b992506f4af81a770c5842624510___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FD80U)));
    target(p0, p1, p2);
}

// RVA 0x4FDF0; ?<lambda_invoker_cdecl>@<lambda_aa194dc0bf891154933407eb98fb868a>@@CA@PEAX@Z; PDB internal.
inline void lambda_aa194dc0bf891154933407eb98fb868a___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FDF0U)));
    target(p0);
}

// RVA 0x4FE10; ?<lambda_invoker_cdecl>@<lambda_d51448ba32f8ef42e59400edd4566183>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z; PDB internal.
inline void lambda_d51448ba32f8ef42e59400edd4566183___lambda_invoker_cdecl(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FE10U)));
    target(p0, p1, p2);
}

// RVA 0x4FE20; ?<lambda_invoker_cdecl>@<lambda_fee8cea507d2413a58be13acfb66740a>@@CA@PEAX@Z; PDB internal.
inline void lambda_fee8cea507d2413a58be13acfb66740a___lambda_invoker_cdecl(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4FE20U)));
    target(p0);
}

// RVA 0x50DD0; ?Add@GenericTypeLibOLE@@QEAAJPEAVGEN_DTINFO@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Add(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50DD0U)));
    return target(self, p0, p1);
}

// RVA 0x50EE0; ?AddRef@GenericTypeLibOLE@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50EE0U)));
    return target(self);
}

// RVA 0x50F10; ?AddTypeEntry@GenericTypeLibOLE@@IEAAJPEADPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_AddTypeEntry(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x50F10U)));
    return target(self, p0, p1);
}

// RVA 0x51290; ?Create@GenericTypeLibOLE@@SAJPEAUIStorage@@PEAPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51290U)));
    return target(p0, p1);
}

// RVA 0x51438; ?CreateHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_CreateHsz(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51438U)));
    return target(self, p0, p1);
}

// RVA 0x51584; ?DeleteHsz@GenericTypeLibOLE@@IEAAXI@Z; PDB internal.
inline void GenericTypeLibOLE_DeleteHsz(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51584U)));
    target(self, p0);
}

// RVA 0x51A40; ?FindMembers@GenericTypeLibOLE@@QEAAJPEADKPEAPEAUITypeInfo@@PEAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_FindMembers(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51A40U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x51DF0; ?FindName@GenericTypeLibOLE@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x51DF0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x52050; ?Free@BLK_DESC@@QEAAXXZ; PDB internal.
inline void BLK_DESC_Free(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52050U)));
    target(self);
}

// RVA 0x520AC; ?GetBinddescOfSzName@GenericTypeLibOLE@@QEAAJPEADPEAUGENPROJ_BIND_DESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetBinddescOfSzName(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x520ACU)));
    return target(self, p0, p1);
}

// RVA 0x52510; ?GetCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAUITypeInfo@@PEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetCompressedTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52510U)));
    return target(self, p0, p1);
}

// RVA 0x52920; ?GetDocumentation@GenericTypeLibOLE@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52920U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x52C48; ?GetDstrMgr@GenericTypeLibOLE@@QEAAJPEAPEAVDOCSTR_MGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetDstrMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52C48U)));
    return target(self, p0);
}

// RVA 0x52FE0; ?GetGdtiOfItyp@GenericTypeLibOLE@@QEAAJIPEAPEAVGEN_DTINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetGdtiOfItyp(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52FE0U)));
    return target(self, p0, p1);
}

// RVA 0x53050; ?GetLibAttr@GenericTypeLibOLE@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53050U)));
    return target(self, p0);
}

// RVA 0x530F4; ?GetNamMgr@GenericTypeLibOLE@@QEAAJPEAPEAVNAMMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetNamMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x530F4U)));
    return target(self, p0);
}

// RVA 0x53218; ?GetSampleHashVal@GenericTypeLibOLE@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_GetSampleHashVal(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53218U)));
    return target(self);
}

// RVA 0x5328C; ?GetStorage@GenericTypeLibOLE@@QEAAJKPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetStorage(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5328CU)));
    return target(self, p0, p1);
}

// RVA 0x53568; ?GetTypeBind@GenericTypeLibOLE@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeBind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53568U)));
    return target(self);
}

// RVA 0x536A0; ?GetTypeComp@GenericTypeLibOLE@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x536A0U)));
    return target(self, p0);
}

// RVA 0x53740; ?GetTypeInfo@GenericTypeLibOLE@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53740U)));
    return target(self, p0, p1);
}

// RVA 0x538A0; ?GetTypeInfoCount@GenericTypeLibOLE@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x538A0U)));
    return target(self);
}

// RVA 0x538B0; ?GetTypeInfoOfGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x538B0U)));
    return target(self, p0, p1);
}

// RVA 0x53920; ?GetTypeInfoType@GenericTypeLibOLE@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53920U)));
    return target(self, p0, p1);
}

// RVA 0x53960; ?Init@GenericTypeLibOLE@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53960U)));
    return target(self);
}

// RVA 0x53A98; ?InvalidateNameCache@GenericTypeLibOLE@@QEAAXI@Z; PDB internal.
inline void GenericTypeLibOLE_InvalidateNameCache(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53A98U)));
    target(self, p0);
}

// RVA 0x53AC4; ?IsDualDispinterface@GEN_DTINFO@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IsDualDispinterface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53AC4U)));
    return target(self);
}

// RVA 0x53BE0; ?IsName@GenericTypeLibOLE@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53BE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x53D10; ?IsNameInCache@GenericTypeLibOLE@@QEBAHIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsNameInCache(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53D10U)));
    return target(self, p0, p1);
}

// RVA 0x53D54; ?IsValidNameCache@GenericTypeLibOLE@@QEBAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsValidNameCache(const void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53D54U)));
    return target(self, p0);
}

// RVA 0x53EC0; ?LoadNameCache@GenericTypeLibOLE@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_LoadNameCache(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53EC0U)));
    return target(self);
}

// RVA 0x5425C; ?MakeLocalTypeId@GenericTypeLibOLE@@IEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_MakeLocalTypeId(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5425CU)));
    return target(self, p0);
}

// RVA 0x547A8; ?QHteRef@GenericTypeLibOLE@@IEAAPEAGG@Z; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QHteRef(void* self, std::uint16_t p0) {
    using Fn = void* (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x547A8U)));
    return target(self, p0);
}

// RVA 0x54884; ?QszLibIdOrFile@GenericTypeLibOLE@@IEAAPEAGXZ; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QszLibIdOrFile(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54884U)));
    return target(self);
}

// RVA 0x548A4; ?QszOfHsz@GenericTypeLibOLE@@IEAAPEAGI@Z; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QszOfHsz(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x548A4U)));
    return target(self, p0);
}

// RVA 0x548C4; ?QtrOfHChunk@GenericTypeLibOLE@@IEAAPEAXI@Z; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QtrOfHChunk(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x548C4U)));
    return target(self, p0);
}

// RVA 0x548E0; ?QueryInterface@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x548E0U)));
    return target(self, p0, p1);
}

// RVA 0x54B74; ?Read@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54B74U)));
    return target(self, p0);
}

// RVA 0x54FF8; ?Read@GenericTypeLibOLE@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Read_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54FF8U)));
    return target(self);
}

// RVA 0x55174; ?ReadNameCacheArray@GenericTypeLibOLE@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ReadNameCacheArray(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55174U)));
    return target(self);
}

// RVA 0x55288; ?ReadString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ReadString(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55288U)));
    return target(self, p0, p1);
}

// RVA 0x55D90; ?Release@GenericTypeLibOLE@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55D90U)));
    return target(self);
}

// RVA 0x55E90; ?ReleaseTLibAttr@GenericTypeLibOLE@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void GenericTypeLibOLE_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55E90U)));
    target(self, p0);
}

// RVA 0x56228; ?ResetHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ResetHsz(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56228U)));
    return target(self, p0, p1);
}

// RVA 0x56340; ?SaveAllChanges@GenericTypeLibOLE@@UEAAJPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveAllChanges(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56340U)));
    return target(self, p0);
}

// RVA 0x56350; ?SaveAllChanges@GenericTypeLibOLE@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveAllChanges_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56350U)));
    return target(self);
}

// RVA 0x56528; ?SaveOrCopyChanges@GenericTypeLibOLE@@QEAAJPEAUIStorage@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveOrCopyChanges(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56528U)));
    return target(self, p0, p1);
}

// RVA 0x567B0; ?SetDocString@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x567B0U)));
    return target(self, p0);
}

// RVA 0x567E0; ?SetGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x567E0U)));
    return target(self, p0);
}

// RVA 0x56800; ?SetHelpContext@GenericTypeLibOLE@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56800U)));
    return target(self, p0);
}

// RVA 0x56810; ?SetHelpFileName@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetHelpFileName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56810U)));
    return target(self, p0);
}

// RVA 0x568E0; ?SetLcid@GenericTypeLibOLE@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLcid(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x568E0U)));
    return target(self, p0);
}

// RVA 0x56970; ?SetLibFlags@GenericTypeLibOLE@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLibFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56970U)));
    return target(self, p0);
}

// RVA 0x56998; ?SetLibId@GenericTypeLibOLE@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLibId(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56998U)));
    return target(self, p0);
}

// RVA 0x569CC; ?SetModified@GenericTypeLibOLE@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetModified(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x569CCU)));
    return target(self, p0);
}

// RVA 0x569F0; ?SetName@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x569F0U)));
    return target(self, p0);
}

// RVA 0x56A98; ?SetTypeDocString@GenericTypeLibOLE@@QEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetTypeDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56A98U)));
    return target(self, p0, p1);
}

// RVA 0x56B30; ?SetVersion@GenericTypeLibOLE@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56B30U)));
    return target(self, p0, p1);
}

// RVA 0x57074; ?TypeInfoFromCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAGPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_TypeInfoFromCompressedTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57074U)));
    return target(self, p0, p1);
}

// RVA 0x571C4; ?UnAddTypeEntry@GenericTypeLibOLE@@IEAAXI@Z; PDB internal.
inline void GenericTypeLibOLE_UnAddTypeEntry(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x571C4U)));
    target(self, p0);
}

// RVA 0x57360; ?UpdateTypeId@GenericTypeLibOLE@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_UpdateTypeId(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57360U)));
    return target(self, p0);
}

// RVA 0x57878; ?Write@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57878U)));
    return target(self, p0);
}

// RVA 0x57E50; ?WriteString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_WriteString(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57E50U)));
    return target(self, p0, p1);
}

// RVA 0x57F80; ?WriteTypeId@GenericTypeLibOLE@@QEAAJPEAVSTREAM@@PEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_WriteTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57F80U)));
    return target(self, p0, p1);
}

// RVA 0x59820; ?CheckProtectedProcessForHardening@@YAJPEA_NPEAU_PS_PROTECTION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CheckProtectedProcessForHardening(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59820U)));
    return target(p0, p1);
}

// RVA 0x59C68; ?GetRsrcIdList@@YAJHKPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRsrcIdList(std::int32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::int32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59C68U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x59D78; ?GetTypeLibResIdList@@YAJPEBGPEAK1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeLibResIdList(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59D78U)));
    return target(p0, p1, p2);
}

// RVA 0x59F80; ?IsUserHiveOK@@YAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUserHiveOK_2(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59F80U)));
    return target(p0);
}

// RVA 0x5A164; ?VerifyTrust@@YAJPEAULoadInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VerifyTrust(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A164U)));
    return target(p0);
}

// RVA 0x5A48C; ?ClearTypeDesc@@YAXPEAUtagTYPEDESC@@@Z; PDB internal.
inline void global_ClearTypeDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A48CU)));
    target(p0);
}

// RVA 0x5A4CC; ?CompareHimptypes@@YAJQEAVTYPE_DATA@@I0IPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CompareHimptypes(const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A4CCU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x5A570; ?FreeFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_FreeFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A570U)));
    target(p0);
}

// RVA 0x5A5DC; ?FreeVarDesc@@YAXPEAUtagVARDESC@@@Z; PDB internal.
inline void global_FreeVarDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A5DCU)));
    target(p0);
}

// RVA 0x5A660; ?GetLibIdOfRegLib@@YAJPEBGGGK00PEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetLibIdOfRegLib(const void* p0, std::uint16_t p1, std::uint16_t p2, std::uint32_t p3, const void* p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(const void*, std::uint16_t, std::uint16_t, std::uint32_t, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A660U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x5A88C; ?GetRegLibOfLibId@@YAJPEAGPEAPEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRegLibOfLibId(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A88CU)));
    return target(p0, p1);
}

// RVA 0x5A96C; ?GetTimeStamp@@YAXPEAG@Z; PDB internal.
inline void global_GetTimeStamp(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A96CU)));
    target(p0);
}

// RVA 0x5A9B8; ?GetTypeInfoOfTypeId@@YAJPEAGPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfTypeId(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A9B8U)));
    return target(p0, p1);
}

// RVA 0x5AB34; ?IsUnqualifiable@@YAHPEAVGEN_DTINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUnqualifiable(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AB34U)));
    return target(p0);
}

// RVA 0x5AB64; ?QuickSortIndex@@YAXPEAKPEAII@Z; PDB internal.
inline void global_QuickSortIndex(void* p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AB64U)));
    target(p0, p1, p2);
}

// RVA 0x5AC84; ?SplitGuidLibId@@YAJPEAGPEAPEAG100PEAK11@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SplitGuidLibId(void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AC84U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x5ADC4; ?SwapElementIndex@@YAXPEAKPEAIII@Z; PDB internal.
inline void global_SwapElementIndex(void* p0, void* p1, std::uint32_t p2, std::uint32_t p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ADC4U)));
    target(p0, p1, p2, p3);
}

// RVA 0x5B370; ?Clone@GTLibStream@@UEAAJPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self, p0);
}

// RVA 0x5B370; ?CopyTo@GTLibStorage@@UEAAJKPEBU_GUID@@PEAPEAGPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CopyTo(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5B370; ?CreateStorage@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CreateStorage(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5B370; ?DestroyElement@GTLibStorage@@UEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_DestroyElement(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self, p0);
}

// RVA 0x5B370; ?EnumElements@GTLibStorage@@UEAAJKPEAXKPEAPEAUIEnumSTATSTG@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_EnumElements(void* self, std::uint32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5B370; ?MoveElementTo@GTLibStorage@@UEAAJPEBGPEAUIStorage@@0K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_MoveElementTo(void* self, const void* p0, void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5B370; ?OpenStorage@GTLibStorage@@UEAAJPEBGPEAUIStorage@@KPEAPEAGKPEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenStorage(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5B370; ?RenameElement@GTLibStorage@@UEAAJPEBG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_RenameElement(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self, p0, p1);
}

// RVA 0x5B370; ?Revert@GTLibStorage@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self);
}

// RVA 0x5B370; ?Revert@GTLibStream@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self);
}

// RVA 0x5B370; ?SetElementTimes@GTLibStorage@@UEAAJPEBGPEBU_FILETIME@@11@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetElementTimes(void* self, const void* p0, const void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5B370; ?SetStateBits@GTLibStorage@@UEAAJKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetStateBits(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self, p0, p1);
}

// RVA 0x5B370; ?Stat@FileLockBytes@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self, p0, p1);
}

// RVA 0x5B370; ?Stat@FileLockBytesMemory@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self, p0, p1);
}

// RVA 0x5B370; ?Stat@GTLibStream@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B370U)));
    return target(self, p0, p1);
}

// RVA 0x5B380; ?Commit@GTLibStorage@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B380U)));
    return target(self, p0);
}

// RVA 0x5B570; ?AddFuncDesc@STL_TYPEINFO@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?AddImplType@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?AddRefTypeInfo@STL_TYPEINFO@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?AddVarDesc@STL_TYPEINFO@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?AllDepReady@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AllDepReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self);
}

// RVA 0x5B570; ?BeginDepIteration@GEN_DTINFO@@UEAAJPEAPEAUTINODE@@PEAPEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_BeginDepIteration(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?BindType@DEFN_TYPEBIND@@UEAAJKPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DEFN_TYPEBIND_BindType(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5B570; ?Commit@GTLibStream@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?CreateInstance@STL_TYPEINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5B570; ?DefineFuncAsDllEntry@STL_TYPEINFO@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5B570; ?DisconnectObject@CStubRecordInfo@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?Flush@FileLockBytes@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self);
}

// RVA 0x5B570; ?Flush@FileLockBytesMemory@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self);
}

// RVA 0x5B570; ?GetCbSizeVft@DEFN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DEFN_TYPEBIND_GetCbSizeVft(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self);
}

// RVA 0x5B570; ?GetDocumentation@STL_TYPEINFO@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5B570; ?GetFuncDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?GetIDsOfNames@STL_TYPEINFO@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5B570; ?GetImplTypeFlags@STL_TYPEINFO@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?GetMops@STL_TYPEINFO@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?GetNames@STL_TYPEINFO@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5B570; ?GetRefTypeInfo@STL_TYPEINFO@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?GetRefTypeOfImplType@STL_TYPEINFO@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?GetTypeAttr@STL_TYPEINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?GetTypeComp@STL_TYPEINFO@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?GetTypeFixups@GEN_DTINFO@@UEAAJPEAPEAVTYPEFIXUPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeFixups(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?GetVarDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?Invoke@STL_TYPEINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x5B570; ?IsProtocol@GENPROJ_TYPEBIND@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_IsProtocol(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self);
}

// RVA 0x5B570; ?LayOut@STL_TYPEINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self);
}

// RVA 0x5B570; ?LockServer@CStubRecordInfoCF@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_LockServer(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?ReleaseMarshalData@CStubRecordInfo@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?SetAlignment@STL_TYPEINFO@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?SetDocString@STL_TYPEINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?SetFuncAndParamNames@STL_TYPEINFO@@UEAAJIPEAPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5B570; ?SetFuncDocString@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?SetFuncHelpContext@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?SetGuid@STL_TYPEINFO@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?SetHelpContext@STL_TYPEINFO@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?SetImplTypeFlags@STL_TYPEINFO@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?SetMops@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?SetSchema@STL_TYPEINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?SetTypeDescAlias@STL_TYPEINFO@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?SetTypeFlags@STL_TYPEINFO@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?SetTypeIdldesc@STL_TYPEINFO@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0);
}

// RVA 0x5B570; ?SetVarDocString@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?SetVarHelpContext@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?SetVarName@STL_TYPEINFO@@UEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B570; ?SetVersion@STL_TYPEINFO@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B570U)));
    return target(self, p0, p1);
}

// RVA 0x5B57C; ?Create@GTLibStorage@@SAJPEAUILockBytes@@IPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Create(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B57CU)));
    return target(p0, p1, p2);
}

// RVA 0x5B6A8; ?Create@GTLibStream@@SAJPEAUILockBytes@@KPEAVGTLibStorage@@PEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Create(void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B6A8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5B770; ?CreateStream@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CreateStream(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B770U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5B890; ?LookupStream@GTLibStorage@@IEAAPEAUStreamInfo@@PEBD@Z; PDB internal.
[[nodiscard]] inline void* GTLibStorage_LookupStream(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B890U)));
    return target(self, p0);
}

// RVA 0x5B91C; ?Open@GTLibStream@@SAJPEAUILockBytes@@KKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Open(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B91CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5B9B4; ?OpenForReadOnly@GTLibStorage@@SAJPEAUILockBytes@@PEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenForReadOnly(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B9B4U)));
    return target(p0, p1);
}

// RVA 0x5BC70; ?OpenStream@GTLibStorage@@UEAAJPEBGPEAXKKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenStream(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BC70U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5BD40; ?QueryInterface@GTLibStorage@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BD40U)));
    return target(self, p0, p1);
}

// RVA 0x5BDA0; ?QueryInterface@GTLibStream@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BDA0U)));
    return target(self, p0, p1);
}

// RVA 0x5BDE0; ?Read@GTLibStream@@UEAAJPEAXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Read(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BDE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5BE40; ?Release@GTLibStorage@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStorage_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BE40U)));
    return target(self);
}

// RVA 0x5BE80; ?Release@GTLibStream@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStream_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BE80U)));
    return target(self);
}

// RVA 0x5BF20; ?SetClass@GTLibStorage@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetClass(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BF20U)));
    return target(self, p0);
}

// RVA 0x5BF34; ?SortStreamInfo@GTLibStorage@@IEAAXPEAUStreamInfo@@I@Z; PDB internal.
inline void GTLibStorage_SortStreamInfo(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BF34U)));
    target(self, p0, p1);
}

// RVA 0x5C0D0; ?Stat@GTLibStorage@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C0D0U)));
    return target(self, p0, p1);
}

// RVA 0x5C10C; ?SwapStreamInfos@GTLibStorage@@IEAAXPEAUStreamInfo@@0@Z; PDB internal.
inline void GTLibStorage_SwapStreamInfos(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C10CU)));
    target(self, p0, p1);
}

// RVA 0x5C1A0; ?Write@GTLibStream@@UEAAJPEBXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Write(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C1A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5C288; ?Create@SHEAP_MGR@@SAJPEAPEAV1@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t SHEAP_MGR_Create(void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C288U)));
    return target(p0, p1);
}

// RVA 0x5C2C4; ?Init@BLK_DESC@@QEAAJPEAVSHEAP_MGR@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Init(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C2C4U)));
    return target(self, p0, p1);
}

// RVA 0x5C344; ?Read@BLK_DESC@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C344U)));
    return target(self, p0);
}

// RVA 0x5C3A8; ?Realloc@BLK_DESC@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Realloc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C3A8U)));
    return target(self, p0);
}

// RVA 0x5C414; ?Write@BLK_DESC@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C414U)));
    return target(self, p0);
}

// RVA 0x5C4C0; ?QueryInterface@FileLockBytes@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C4C0U)));
    return target(self, p0, p1);
}

// RVA 0x5C4C0; ?QueryInterface@FileLockBytesMemory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C4C0U)));
    return target(self, p0, p1);
}

// RVA 0x5C5C0; ?Release@FileLockBytes@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytes_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C5C0U)));
    return target(self);
}

// RVA 0x5C640; ?AddEntry@NAMMGR@@AEAAXI@Z; PDB internal.
inline void NAMMGR_AddEntry(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C640U)));
    target(self, p0);
}

// RVA 0x5C6DC; ?BstrOfHlnam@NAMMGR@@QEBAJIPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_BstrOfHlnam(const void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C6DCU)));
    return target(self, p0, p1);
}

// RVA 0x5C718; ?BstrWOfHlnam@NAMMGR@@QEBAJIPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_BstrWOfHlnam(const void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C718U)));
    return target(self, p0, p1);
}

// RVA 0x5C7DC; ?FindTextNam@NAMMGR@@AEAAIPEBDIHPEAHH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_FindTextNam(void* self, const void* p0, std::uint32_t p1, std::int32_t p2, void* p3, std::int32_t p4) {
    using Fn = std::uint32_t (*)(void*, const void*, std::uint32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C7DCU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5C964; ?GetHgnamOfStrLhash@NAMMGR@@QEAAJPEADKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_GetHgnamOfStrLhash(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C964U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5CA18; ?HashOfHlnam@NAMMGR@@QEAAKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_HashOfHlnam(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CA18U)));
    return target(self, p0);
}

// RVA 0x5CA4C; ?HgnamOfHlnam@NAMMGR@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HgnamOfHlnam(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CA4CU)));
    return target(self, p0, p1);
}

// RVA 0x5CA84; ?HgnamOfStr@NAMMGR@@QEAAJPEADPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HgnamOfStr(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CA84U)));
    return target(self, p0, p1);
}

// RVA 0x5CADC; ?HlnamOfStr@NAMMGR@@QEAAJPEBDPEAIHPEAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HlnamOfStr(void* self, const void* p0, void* p1, std::int32_t p2, void* p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::int32_t, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CADCU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5CC28; ?HlnamOfStrIfExist@NAMMGR@@QEAAIPEBD@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_HlnamOfStrIfExist(void* self, const void* p0) {
    using Fn = std::uint32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CC28U)));
    return target(self, p0);
}

// RVA 0x5CC80; ?HlnamOfStrW@NAMMGR@@QEAAJPEBGPEAIHPEAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HlnamOfStrW(void* self, const void* p0, void* p1, std::int32_t p2, void* p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::int32_t, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CC80U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5CCE8; ?Init@NAMMGR@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CCE8U)));
    return target(self, p0, p1);
}

// RVA 0x5CD8C; ?IsName@NAMMGR@@QEAAJPEADKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CD8CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5CE3C; ?StriEq@NAMMGR@@QEAAHPEBD0@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_StriEq(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CE3CU)));
    return target(self, p0, p1);
}

// RVA 0x5CF70; ?SysAllocStringA@@YAPEADPEBD@Z; PDB internal.
[[nodiscard]] inline void* global_SysAllocStringA(const void* p0) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CF70U)));
    return target(p0);
}

// RVA 0x5CF94; ?AddChunkToFreeList@BLK_MGR@@AEAAXII@Z; PDB internal.
inline void BLK_MGR_AddChunkToFreeList(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CF94U)));
    target(self, p0, p1);
}

// RVA 0x5D0B8; ?AllocChunk2@BLK_MGR@@AEAAJPEAIII@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_AllocChunk2(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D0B8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5D16C; ?CbSizeChunkTrue@BLK_MGR@@AEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t BLK_MGR_CbSizeChunkTrue(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D16CU)));
    return target(self, p0);
}

// RVA 0x5D19C; ?CreateStandalone@BLK_MGR@@SAJPEAPEAV1@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_CreateStandalone(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D19CU)));
    return target(p0, p1);
}

// RVA 0x5D240; ?Free@BLK_MGR@@QEAAXXZ; PDB internal.
inline void BLK_MGR_Free(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D240U)));
    target(self);
}

// RVA 0x5D26C; ?FreeChunk@BLK_MGR@@QEAAXII@Z; PDB internal.
inline void BLK_MGR_FreeChunk(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D26CU)));
    target(self, p0, p1);
}

// RVA 0x5D290; ?HfreechunkOfCbSize@BLK_MGR@@AEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t BLK_MGR_HfreechunkOfCbSize(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D290U)));
    return target(self, p0);
}

// RVA 0x5D338; ?Init@BLK_MGR@@QEAAJPEAVSHEAP_MGR@@HH@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Init(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D338U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5D3A4; ?Read@BLK_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D3A4U)));
    return target(self, p0);
}

// RVA 0x5D414; ?Trim@BLK_MGR@@AEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Trim(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D414U)));
    return target(self, p0);
}

// RVA 0x5D4EC; ?Write@BLK_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D4ECU)));
    return target(self, p0);
}

// RVA 0x5D5CC; ?AddNameToTable@GENPROJ_TYPEBIND@@QEAAJPEADIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_AddNameToTable(void* self, void* p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D5CCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5D6A0; ?AddRef@GENPROJ_TYPEBIND@@UEAAXXZ; PDB internal.
inline void GENPROJ_TYPEBIND_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D6A0U)));
    target(self);
}

// RVA 0x5E1C0; ?GetAlignment@GENPROJ_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t GENPROJ_TYPEBIND_GetAlignment(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E1C0U)));
    return target(self);
}

// RVA 0x5E1C0; ?GetCbSize@GENPROJ_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t GENPROJ_TYPEBIND_GetCbSize(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E1C0U)));
    return target(self);
}

// RVA 0x5E1D0; ?GetTypeInfo@GENPROJ_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E1D0U)));
    return target(self, p0);
}

// RVA 0x5E1E0; ?Init@GENPROJ_TYPEBIND@@QEAAJPEAVSHEAP_MGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_Init(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E1E0U)));
    return target(self, p0);
}

// RVA 0x5E280; ?QueryProtocol@GENPROJ_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* GENPROJ_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E280U)));
    return target(self, p0);
}

// RVA 0x5E2D0; ?Release@GENPROJ_TYPEBIND@@UEAAXXZ; PDB internal.
inline void GENPROJ_TYPEBIND_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E2D0U)));
    target(self);
}

// RVA 0x5E2E4; ?RemoveNameFromTable@GENPROJ_TYPEBIND@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_RemoveNameFromTable(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E2E4U)));
    return target(self, p0);
}

// RVA 0x5E4D0; ?AddNewWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_AddNewWord(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4D0U)));
    return target(self, p0, p1);
}

// RVA 0x5E5A0; ?AddWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_AddWord(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E5A0U)));
    return target(self, p0, p1);
}

// RVA 0x5E644; ?BuildCmptHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_BuildCmptHuffmanTree(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E644U)));
    return target(self, p0);
}

// RVA 0x5E718; ?BuildHuffmanTree@DOCSTR_MGR@@AEAAJPEAPEAUWORD_ENTRY@@PEAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_BuildHuffmanTree(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E718U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5E910; ?CreateSubTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@0PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_CreateSubTree(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E910U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5E9B0; ?GetDecodedDocStrOfHst@DOCSTR_MGR@@QEAAJPEAEPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetDecodedDocStrOfHst(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E9B0U)));
    return target(self, p0, p1);
}

// RVA 0x5EB98; ?GetEncodedDocStrOfHst@DOCSTR_MGR@@QEAAJIPEAPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetEncodedDocStrOfHst(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EB98U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5EC78; ?GetHstOfHelpString@DOCSTR_MGR@@QEAAJPEBDPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetHstOfHelpString(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EC78U)));
    return target(self, p0, p1);
}

// RVA 0x5EF00; ?GetWord@DOCSTR_MGR@@AEAAJPEAXPEAEPEAIPEADH@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetWord(void* self, void* p0, void* p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EF00U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5EF94; ?Init@DOCSTR_MGR@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EF94U)));
    return target(self);
}

// RVA 0x5F03C; ?ParseString@DOCSTR_MGR@@AEAAJPEBDPEAPEAPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_ParseString(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F03CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5F1B0; ?ProcessDocStrings@DOCSTR_MGR@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_ProcessDocStrings(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F1B0U)));
    return target(self);
}

// RVA 0x5F428; ?Read@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F428U)));
    return target(self, p0);
}

// RVA 0x5F57C; ?ReleaseHuffmanTree@DOCSTR_MGR@@AEAAXPEAUHUFFMAN_TREE_MEM@@@Z; PDB internal.
inline void DOCSTR_MGR_ReleaseHuffmanTree(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F57CU)));
    target(self, p0);
}

// RVA 0x5F708; ?TraverseHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@PEAEI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_TraverseHuffmanTree(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F708U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5F7CC; ?Write@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F7CCU)));
    return target(self, p0);
}

// RVA 0x5F870; ?FlushBuffer@DOCFILE_STREAM@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_FlushBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F870U)));
    return target(self);
}

// RVA 0x5F900; ?GetPos@DOCFILE_STREAM@@UEAAJPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_GetPos(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F900U)));
    return target(self, p0);
}

// RVA 0x5FAC0; ?Read@DOCFILE_STREAM@@UEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Read(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FAC0U)));
    return target(self, p0, p1);
}

// RVA 0x5FBB0; ?Clone@CStreamOnBuffer@@UEAAJPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0);
}

// RVA 0x5FBB0; ?Commit@CStreamOnBuffer@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0);
}

// RVA 0x5FBB0; ?CreateInstance@CDispTypeInfo@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5FBB0; ?DisconnectObject@CRecordInfo@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0);
}

// RVA 0x5FBB0; ?GetContainingTypeLib@CDispTypeInfo@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1);
}

// RVA 0x5FBB0; ?GetEmbeddedTypeInfo@GEN_DTINFO@@UEAAJPEAGPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetEmbeddedTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1);
}

// RVA 0x5FBB0; ?GetIDsOfNames@CPTITypeInfoImpl@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5FBB0; ?GetImplTypeFlags@CDispTypeInfo@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1);
}

// RVA 0x5FBB0; ?GetMarshalSizeMax@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5FBB0; ?GetMops@CDispTypeInfo@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1);
}

// RVA 0x5FBB0; ?GetTypeComp@CDispTypeInfo@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0);
}

// RVA 0x5FBB0; ?GetUnmarshalClass@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5FBB0; ?Invoke@CPTITypeInfoImpl@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x5FBB0; ?MarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5FBB0; ?ReadTextLine@DOCFILE_STREAM@@UEAAJPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_ReadTextLine(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1);
}

// RVA 0x5FBB0; ?ReleaseMarshalData@CRecordInfo@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0);
}

// RVA 0x5FBB0; ?Revert@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self);
}

// RVA 0x5FBB0; ?SetMops@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1);
}

// RVA 0x5FBB0; ?SetMops@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1);
}

// RVA 0x5FBB0; ?SetSchema@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0);
}

// RVA 0x5FBB0; ?SetSchema@GEN_DTINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0);
}

// RVA 0x5FBB0; ?SetTypeIdldesc@CTypeInfo2@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0);
}

// RVA 0x5FBB0; ?SetTypeIdldesc@GEN_DTINFO@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0);
}

// RVA 0x5FBB0; ?Stat@CStreamOnBuffer@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1);
}

// RVA 0x5FBB0; ?UnmarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBB0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5FBC0; ?Release@DOCFILE_STREAM@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Release(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FBC0U)));
    return target(self);
}

// RVA 0x5FCA0; ?SetPos@DOCFILE_STREAM@@UEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_SetPos(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FCA0U)));
    return target(self, p0);
}

// RVA 0x5FD20; ?Write@DOCFILE_STREAM@@UEAAJPEBXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Write(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FD20U)));
    return target(self, p0, p1);
}

// RVA 0x5FF90; ?AddFuncDesc@GEN_DTINFO@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FF90U)));
    return target(self, p0, p1);
}

// RVA 0x60060; ?AddImplType@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60060U)));
    return target(self, p0, p1);
}

// RVA 0x60230; ?AddRefTypeInfo@GEN_DTINFO@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60230U)));
    return target(self, p0, p1);
}

// RVA 0x60470; ?AddVarDesc@GEN_DTINFO@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60470U)));
    return target(self, p0, p1);
}

// RVA 0x60850; ?CreateInstance@GEN_DTINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60850U)));
    return target(self, p0, p1, p2);
}

// RVA 0x60980; ?DefineFuncAsDllEntry@GEN_DTINFO@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60980U)));
    return target(self, p0, p1, p2);
}

// RVA 0x60B60; ?EndDepIteration@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_EndDepIteration(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60B60U)));
    target(self);
}

// RVA 0x60B74; ?EnsureInDeclaredState@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsureInDeclaredState(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60B74U)));
    return target(self);
}

// RVA 0x60BF4; ?EnsureInSemiDeclaredState@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsureInSemiDeclaredState(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60BF4U)));
    return target(self);
}

// RVA 0x60CC0; ?EnsurePartsRead@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsurePartsRead(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60CC0U)));
    return target(self);
}

// RVA 0x60D40; ?EnsurePartsRead@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_EnsurePartsRead(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60D40U)));
    return target(self);
}

// RVA 0x60D50; ?GetCbSizeVft@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetCbSizeVft(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60D50U)));
    return target(self);
}

// RVA 0x60D60; ?GetDefnTypeBind@GEN_DTINFO@@UEAAJPEAPEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDefnTypeBind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60D60U)));
    return target(self, p0);
}

// RVA 0x61070; ?GetDocumentation@GEN_DTINFO@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61070U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x61240; ?GetDtmbrs@DYN_TYPEROOT@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetDtmbrs(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61240U)));
    return target(self, p0);
}

// RVA 0x613F0; ?GetDynTypeMembers@GEN_DTINFO@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDynTypeMembers(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x613F0U)));
    return target(self, p0);
}

// RVA 0x61428; ?GetEntMgr@DYN_TYPEROOT@@QEAAJPEAPEAVENTRYMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetEntMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61428U)));
    return target(self, p0);
}

// RVA 0x615C0; ?GetFuncDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x615C0U)));
    return target(self, p0, p1);
}

// RVA 0x61804; ?GetImpMgr@DYN_TYPEROOT@@QEAAJPEAPEAVIMPMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetImpMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61804U)));
    return target(self, p0);
}

// RVA 0x619C0; ?GetImplTypeFlags@GEN_DTINFO@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x619C0U)));
    return target(self, p0, p1);
}

// RVA 0x61A74; ?GetNamMgr@DYN_TYPEROOT@@QEAAJPEAPEAVNAMMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetNamMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61A74U)));
    return target(self, p0);
}

// RVA 0x61A90; ?GetNames@GEN_DTINFO@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61A90U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x61D00; ?GetNextDepTypeInfo@GEN_DTINFO@@UEAAJPEAPEAVDYNTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetNextDepTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61D00U)));
    return target(self, p0);
}

// RVA 0x61DB0; ?GetRefTypeInfo@GEN_DTINFO@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61DB0U)));
    return target(self, p0, p1);
}

// RVA 0x62030; ?GetRefTypeOfImplType@GEN_DTINFO@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62030U)));
    return target(self, p0, p1);
}

// RVA 0x62150; ?GetTypeAttr@GEN_DTINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62150U)));
    return target(self, p0);
}

// RVA 0x624A0; ?GetTypeComp@GEN_DTINFO@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x624A0U)));
    return target(self, p0);
}

// RVA 0x62554; ?GetTypeInfoOfImplType@@YAJPEAVGEN_DTINFO@@IPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfImplType(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62554U)));
    return target(p0, p1, p2);
}

// RVA 0x626C0; ?GetVarDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x626C0U)));
    return target(self, p0, p1);
}

// RVA 0x627B8; ?Hdllentrydefn@FUNC_DEFN@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FUNC_DEFN_Hdllentrydefn(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x627B8U)));
    return target(self);
}

// RVA 0x628F0; ?InitializeIteration@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_InitializeIteration(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x628F0U)));
    return target(self);
}

// RVA 0x62908; ?InterfaceFuncdescToDispatch@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_InterfaceFuncdescToDispatch(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62908U)));
    target(p0);
}

// RVA 0x629C4; ?IsFunkyDispinterface@@YAJPEAVGEN_DTINFO@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsFunkyDispinterface(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x629C4U)));
    return target(p0, p1);
}

// RVA 0x62A24; ?IsIdMungable@DYN_TYPEROOT@@QEAAHKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_IsIdMungable(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62A24U)));
    return target(self, p0, p1);
}

// RVA 0x62B34; ?IsInterfaceSupported@@YAJPEAUITypeInfo@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsInterfaceSupported(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62B34U)));
    return target(p0, p1);
}

// RVA 0x62C70; ?IsReady@GEN_DTINFO@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IsReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62C70U)));
    return target(self);
}

// RVA 0x62C90; ?IterationNotInProgress@GEN_DTINFO@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IterationNotInProgress(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62C90U)));
    return target(self);
}

// RVA 0x62CB0; ?LayOut@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62CB0U)));
    return target(self);
}

// RVA 0x62F20; ?MakeDual@GEN_DTINFO@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_MakeDual(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62F20U)));
    return target(self);
}

// RVA 0x630CC; ?MakeHimptypeLevels@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_MakeHimptypeLevels(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x630CCU)));
    return target(self);
}

// RVA 0x63200; ?NotReady@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_NotReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63200U)));
    return target(self);
}

// RVA 0x63224; ?PdfntbindSemiDeclared@DYN_TYPEROOT@@QEAAJPEAPEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_PdfntbindSemiDeclared(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63224U)));
    return target(self, p0);
}

// RVA 0x63280; ?QtdefnResultOfHfdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z; PDB internal.
[[nodiscard]] inline void* TYPE_DATA_QtdefnResultOfHfdefn(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void* (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63280U)));
    return target(self, p0, p1);
}

// RVA 0x632C0; ?QueryInterface@GEN_DTINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x632C0U)));
    return target(self, p0, p1);
}

// RVA 0x63360; ?Read@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_Read(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63360U)));
    return target(self);
}

// RVA 0x63460; ?Read@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Read(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63460U)));
    return target(self);
}

// RVA 0x63470; ?ReadFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_ReadFixed(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63470U)));
    return target(self, p0);
}

// RVA 0x63530; ?ReleaseFuncDesc@GEN_DTINFO@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63530U)));
    target(self, p0);
}

// RVA 0x63540; ?ReleasePublicResources@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_ReleasePublicResources(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63540U)));
    target(self);
}

// RVA 0x63580; ?ReleaseTypeAttr@GEN_DTINFO@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63580U)));
    target(self, p0);
}

// RVA 0x635D0; ?ReleaseVarDesc@GEN_DTINFO@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x635D0U)));
    target(self, p0);
}

// RVA 0x635E0; ?RemoveInternalRefs@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_RemoveInternalRefs(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x635E0U)));
    target(self);
}

// RVA 0x63660; ?SetAlignment@GEN_DTINFO@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63660U)));
    return target(self, p0);
}

// RVA 0x63680; ?SetDocString@GEN_DTINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63680U)));
    return target(self, p0);
}

// RVA 0x636C0; ?SetFuncAndParamNames@GEN_DTINFO@@UEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x636C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x63770; ?SetFuncDocString@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63770U)));
    return target(self, p0, p1);
}

// RVA 0x63860; ?SetFuncHelpContext@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63860U)));
    return target(self, p0, p1);
}

// RVA 0x63910; ?SetGuid@GEN_DTINFO@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63910U)));
    return target(self, p0);
}

// RVA 0x63950; ?SetHelpContext@GEN_DTINFO@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63950U)));
    return target(self, p0);
}

// RVA 0x63990; ?SetImplTypeFlags@GEN_DTINFO@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63990U)));
    return target(self, p0, p1);
}

// RVA 0x63A20; ?SetTypeDescAlias@GEN_DTINFO@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63A20U)));
    return target(self, p0);
}

// RVA 0x63AF0; ?SetTypeFlags@GEN_DTINFO@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63AF0U)));
    return target(self, p0);
}

// RVA 0x63CF0; ?SetVarDocString@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63CF0U)));
    return target(self, p0, p1);
}

// RVA 0x63DE0; ?SetVarHelpContext@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63DE0U)));
    return target(self, p0, p1);
}

// RVA 0x63E90; ?SetVarName@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63E90U)));
    return target(self, p0, p1);
}

// RVA 0x63F20; ?SetVersion@GEN_DTINFO@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63F20U)));
    return target(self, p0, p1);
}

// RVA 0x63F80; ?Write@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_Write(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63F80U)));
    return target(self);
}

// RVA 0x64040; ?Write@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Write(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64040U)));
    return target(self);
}

// RVA 0x64050; ?WriteFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteFixed(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64050U)));
    return target(self, p0);
}

// RVA 0x640F0; ?WriteParts@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteParts(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640F0U)));
    return target(self, p0);
}

// RVA 0x64270; ?WriteToStream@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteToStream(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64270U)));
    return target(self, p0);
}

// RVA 0x64350; ?WriteToStream@GEN_DTINFO@@UEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_WriteToStream(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64350U)));
    return target(self, p0);
}

// RVA 0x64360; ?ConvertBstrAlloc@@YAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrAlloc(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64360U)));
    return target(p0, p1);
}

// RVA 0x64390; ?ConvertBstrToA@@YAJPEAGPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToA(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64390U)));
    return target(p0, p1);
}

// RVA 0x64444; ?ConvertBstrToAInPlace@@YAJPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToAInPlace(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64444U)));
    return target(p0);
}

// RVA 0x6448C; ?ConvertBstrToWInPlace@@YAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToWInPlace(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6448CU)));
    return target(p0);
}

// RVA 0x64534; ?ConvertStringAlloc@@YAJKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringAlloc(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64534U)));
    return target(p0, p1);
}

// RVA 0x64598; ?ConvertStringFree@@YAXPEAD@Z; PDB internal.
inline void global_ConvertStringFree(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64598U)));
    target(p0);
}

// RVA 0x645E0; ?ConvertStringToW@@YAJPEBDPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringToW(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x645E0U)));
    return target(p0, p1);
}

// RVA 0x64730; ?AddRef@STL_TYPEINFO@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t STL_TYPEINFO_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64730U)));
    return target(self);
}

// RVA 0x64770; ?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64770U)));
    return target(self, p0, p1);
}

// RVA 0x647B0; ?QueryInterface@DYNTYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x647B0U)));
    return target(self, p0, p1);
}

// RVA 0x64850; ?QueryInterface@STL_TYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64850U)));
    return target(self, p0, p1);
}

// RVA 0x648F0; ?RelInternalRef@STL_TYPEINFO@@QEAAXXZ; PDB internal.
inline void STL_TYPEINFO_RelInternalRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x648F0U)));
    target(self);
}

// RVA 0x64980; ?Release@STL_TYPEINFO@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t STL_TYPEINFO_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64980U)));
    return target(self);
}

// RVA 0x64A24; ?ReleasePartner@STL_TYPEINFO@@QEAAXXZ; PDB internal.
inline void STL_TYPEINFO_ReleasePartner(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64A24U)));
    target(self);
}

// RVA 0x64A4C; ?SetContainingTypeLib@STL_TYPEINFO@@IEAAXPEAVGenericTypeLibOLE@@@Z; PDB internal.
inline void STL_TYPEINFO_SetContainingTypeLib(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64A4CU)));
    target(self, p0);
}

// RVA 0x64AB0; ?SetModified@STL_TYPEINFO@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetModified(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64AB0U)));
    return target(self, p0);
}

// RVA 0x64B90; ?AddRef@CDefnTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDefnTypeComp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B90U)));
    return target(self);
}

// RVA 0x64B90; ?AddRef@CPriv@CProxUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPriv_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B90U)));
    return target(self);
}

// RVA 0x64B90; ?AddRef@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B90U)));
    return target(self);
}

// RVA 0x64BB0; ?Bind@CDefnTypeComp@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64BB0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x64F30; ?BindType@CDefnTypeComp@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64F30U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6512C; ?Create@CDefnTypeComp@@SAJPEAPEAV1@PEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6512CU)));
    return target(p0, p1);
}

// RVA 0x65190; ?QueryInterface@CDefnTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65190U)));
    return target(self, p0, p1);
}

// RVA 0x652D0; ?Release@CDefnTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDefnTypeComp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x652D0U)));
    return target(self);
}

// RVA 0x6536C; ?AddNameToTable@GENPROJ_BINDNAME_TABLE@@QEAAJIIHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_AddNameToTable(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6536CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6542C; ?AddQgpbinddesc@GENPROJ_BINDNAME_TABLE@@IEAAXPEAUGENPROJ_BIND_DESC@@@Z; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_AddQgpbinddesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6542CU)));
    target(self, p0);
}

// RVA 0x654D8; ?AllocCaches@GENPROJ_BINDNAME_TABLE@@IEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_AllocCaches(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x654D8U)));
    return target(self, p0, p1);
}

// RVA 0x65580; ?FreeCaches@GENPROJ_BINDNAME_TABLE@@IEAAXXZ; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_FreeCaches(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65580U)));
    target(self);
}

// RVA 0x655CC; ?GetBucketOfHlnam@GENPROJ_BINDNAME_TABLE@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BINDNAME_TABLE_GetBucketOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x655CCU)));
    return target(self, p0);
}

// RVA 0x65604; ?Hlnam@GENPROJ_BIND_DESC@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BIND_DESC_Hlnam(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65604U)));
    return target(self);
}

// RVA 0x65628; ?IndexOfHlnam@GENPROJ_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BINDNAME_TABLE_IndexOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65628U)));
    return target(self, p0);
}

// RVA 0x656B4; ?Read@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x656B4U)));
    return target(self, p0);
}

// RVA 0x65768; ?ReleaseResources@GENPROJ_BINDNAME_TABLE@@QEAAXXZ; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_ReleaseResources(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65768U)));
    target(self);
}

// RVA 0x657F4; ?RemoveNameFromTableOfIbucket@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_RemoveNameFromTableOfIbucket(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x657F4U)));
    return target(self, p0);
}

// RVA 0x658B4; ?SetTableSize@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_SetTableSize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x658B4U)));
    return target(self, p0);
}

// RVA 0x65A4C; ?Write@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65A4CU)));
    return target(self, p0);
}

// RVA 0x65B4C; ?AddInternalRef@DYN_TYPEBIND@@QEAAXXZ; PDB internal.
inline void DYN_TYPEBIND_AddInternalRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65B4CU)));
    target(self);
}

// RVA 0x65B70; ?AddRef@DYN_TYPEBIND@@UEAAXXZ; PDB internal.
inline void DYN_TYPEBIND_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65B70U)));
    target(self);
}

// RVA 0x66274; ?BuildBindNameTable@DYN_TYPEBIND@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_BuildBindNameTable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66274U)));
    return target(self);
}

// RVA 0x66300; ?GetAlignment@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetAlignment(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66300U)));
    return target(self);
}

// RVA 0x66310; ?GetCbSize@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetCbSize(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66310U)));
    return target(self);
}

// RVA 0x6631C; ?GetImplTypeFlags@VAR_DEFN@@QEBAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t VAR_DEFN_GetImplTypeFlags(const void* self) {
    using Fn = std::uint16_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6631CU)));
    return target(self);
}

// RVA 0x66350; ?GetOPvft@DYN_TYPEBIND@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_GetOPvft(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66350U)));
    return target(self);
}

// RVA 0x66360; ?GetTypeInfo@DYN_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66360U)));
    return target(self, p0);
}

// RVA 0x663AC; ?HdefnOfIndex@DYN_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_HdefnOfIndex(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663ACU)));
    return target(self, p0);
}

// RVA 0x663D8; ?IndexFirstOfHlnam@DYN_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_IndexFirstOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x663D8U)));
    return target(self, p0);
}

// RVA 0x6640C; ?IndexNextOfHlnam@DYN_BINDNAME_TABLE@@QEBAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_IndexNextOfHlnam(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6640CU)));
    return target(self, p0, p1);
}

// RVA 0x66440; ?QueryProtocol@DYN_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* DYN_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66440U)));
    return target(self, p0);
}

// RVA 0x6648C; ?Read@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6648CU)));
    return target(self, p0);
}

// RVA 0x665B0; ?Release@DYN_TYPEBIND@@UEAAXXZ; PDB internal.
inline void DYN_TYPEBIND_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x665B0U)));
    target(self);
}

// RVA 0x665C4; ?Write@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x665C4U)));
    return target(self, p0);
}

// RVA 0x66678; ?ReadByte@STREAM@@QEAAJPEAE@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_ReadByte(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66678U)));
    return target(self, p0);
}

// RVA 0x66690; ?ReadSz@STREAM@@QEAAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_ReadSz(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66690U)));
    return target(self, p0);
}

// RVA 0x66734; ?ReadULong@STREAM@@QEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_ReadULong(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66734U)));
    return target(self, p0);
}

// RVA 0x6674C; ?ReadUShort@STREAM@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_ReadUShort(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6674CU)));
    return target(self, p0);
}

// RVA 0x66764; ?WriteByte@STREAM@@QEAAJE@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_WriteByte(void* self, std::uint8_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66764U)));
    return target(self, p0);
}

// RVA 0x66790; ?WriteULong@STREAM@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_WriteULong(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66790U)));
    return target(self, p0);
}

// RVA 0x667BC; ?WriteUShort@STREAM@@QEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_WriteUShort(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667BCU)));
    return target(self, p0);
}

// RVA 0x667E8; ?AddFuncDesc@TYPE_DATA@@QEAAJIPEAUtagFUNCDESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddFuncDesc(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x667E8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x66DFC; ?AddImplType@TYPE_DATA@@QEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66DFCU)));
    return target(self, p0, p1);
}

// RVA 0x66F40; ?AddVarDesc@TYPE_DATA@@QEAAJIPEAUtagVARDESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddVarDesc(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66F40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x672B4; ?AllocConstValOfVariant@TYPE_DATA@@AEAAJPEAUtagVARIANT@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocConstValOfVariant(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x672B4U)));
    return target(self, p0, p1);
}

// RVA 0x67574; ?AllocTypeDefnOfTypeDesc@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@IPEAGHPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocTypeDefnOfTypeDesc(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67574U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x679D0; ?AllocTypeDescOfTypeDefn@TYPE_DATA@@QEAAJIHPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocTypeDescOfTypeDefn(void* self, std::uint32_t p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x679D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67C78; ?CArgsOpt@FUNC_TYPE_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_TYPE_DEFN_CArgsOpt(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67C78U)));
    return target(self);
}

// RVA 0x67CA4; ?EquivTypeDefnsIgnoreByRef@@YAJPEAVTYPE_DATA@@HG0HGGPEAHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EquivTypeDefnsIgnoreByRef(void* p0, std::int32_t p1, std::uint16_t p2, void* p3, std::int32_t p4, std::uint16_t p5, std::uint16_t p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t, void*, std::int32_t, std::uint16_t, std::uint16_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67CA4U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x67E5C; ?GetDocumentation@TYPE_DATA@@QEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67E5CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x67FF4; ?GetDynTypeBindOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAVDYN_TYPEBIND@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetDynTypeBindOfHvdefn(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67FF4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x680BC; ?GetEncodedHelpContext@TYPE_DATA@@QEAAJKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetEncodedHelpContext(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x680BCU)));
    return target(self, p0, p1);
}

// RVA 0x68160; ?GetFuncDefnForDoc@TYPE_DATA@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_GetFuncDefnForDoc(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68160U)));
    return target(self, p0);
}

// RVA 0x68244; ?GetFuncDescOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetFuncDescOfHfdefn(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68244U)));
    return target(self, p0, p1);
}

// RVA 0x684FC; ?GetNames@TYPE_DATA@@QEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x684FCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x68700; ?GetRefTypeOfImplType@TYPE_DATA@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68700U)));
    return target(self, p0, p1);
}

// RVA 0x68790; ?GetTypeInfoOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUITypeInfo@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetTypeInfoOfHvdefn(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68790U)));
    return target(self, p0, p1, p2);
}

// RVA 0x688C8; ?GetVarDescOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetVarDescOfHvdefn(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x688C8U)));
    return target(self, p0, p1);
}

// RVA 0x68CF0; ?HchunkConstMbrVal@MBR_VAR_DEFN@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t MBR_VAR_DEFN_HchunkConstMbrVal(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68CF0U)));
    return target(self);
}

// RVA 0x68D24; ?HchunkOfString@TYPE_DATA@@AEAAJPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_HchunkOfString(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68D24U)));
    return target(self, p0, p1);
}

// RVA 0x68D8C; ?HfdefnFirstOfHlnam@TYPE_DATA@@QEAAIIPEAW4tagINVOKEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HfdefnFirstOfHlnam(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68D8CU)));
    return target(self, p0, p1);
}

// RVA 0x68DAC; ?HfdefnNextOfHlnam@TYPE_DATA@@QEAAIIIPEAW4tagINVOKEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HfdefnNextOfHlnam(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68DACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x68DE8; ?HfdefnOfIndex@TYPE_DATA@@QEAAJIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_HfdefnOfIndex(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68DE8U)));
    return target(self, p0, p1);
}

// RVA 0x68E20; ?HmvdefnOfIndex@TYPE_DATA@@AEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HmvdefnOfIndex(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68E20U)));
    return target(self, p0);
}

// RVA 0x68E40; ?HvdefnOfHlnam@TYPE_DATA@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HvdefnOfHlnam(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68E40U)));
    return target(self, p0);
}

// RVA 0x68E74; ?IsSub@FUNC_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_DEFN_IsSub(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68E74U)));
    return target(self);
}

// RVA 0x68EB0; ?PbConstVal@@YAPEAEPEAVTYPE_DATA@@PEAVVAR_DEFN@@@Z; PDB internal.
[[nodiscard]] inline void* global_PbConstVal(void* p0, void* p1) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68EB0U)));
    return target(p0, p1);
}

// RVA 0x68EF4; ?QtdefnOfHvdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z; PDB internal.
[[nodiscard]] inline void* TYPE_DATA_QtdefnOfHvdefn(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void* (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68EF4U)));
    return target(self, p0, p1);
}

// RVA 0x68F2C; ?SetFuncAndParamNamesOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetFuncAndParamNamesOfHfdefn(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68F2CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x690B4; ?SetVarName@TYPE_DATA@@QEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x690B4U)));
    return target(self, p0, p1);
}

// RVA 0x69170; ?StringOfHchunk@TYPE_DATA@@QEAAJIPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_StringOfHchunk(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69170U)));
    return target(self, p0, p1);
}

// RVA 0x691F0; ?UHelpContextOfEncoding@TYPE_DATA@@QEAAKG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_UHelpContextOfEncoding(void* self, std::uint16_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x691F0U)));
    return target(self, p0);
}

// RVA 0x69230; ?UpdateADocString@TYPE_DATA@@QEAAJPEAVDOCSTR_MGR@@IPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_UpdateADocString(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69230U)));
    return target(self, p0, p1, p2);
}

// RVA 0x692D4; ?UpdateDocStrings@TYPE_DATA@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_UpdateDocStrings(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x692D4U)));
    return target(self);
}

// RVA 0x69CEC; ?CheckRemainingDep@IMPMGR@@QEAAJPEAW4DEPEND_KIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_CheckRemainingDep(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69CECU)));
    return target(self, p0);
}

// RVA 0x69F8C; ?GetHimptypeIfExists@IMPMGR@@QEAAIPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t IMPMGR_GetHimptypeIfExists(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69F8CU)));
    return target(self, p0);
}

// RVA 0x6A018; ?HimptypeAlloc@IMPMGR@@AEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_HimptypeAlloc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A018U)));
    return target(self, p0);
}

// RVA 0x6A13C; ?Init@IMPMGR@@QEAAJPEAVSHEAP_MGR@@PEAVBLK_DESC@@1PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Init(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A13CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6A1E0; ?Read@IMPMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A1E0U)));
    return target(self, p0);
}

// RVA 0x6A31C; ?SetPtinfo@IMPMGR@@AEAAJIPEAUITypeInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_SetPtinfo(void* self, std::uint32_t p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A31CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x6A41C; ?Unref@IMPMGR@@QEAAXI@Z; PDB internal.
inline void IMPMGR_Unref(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A41CU)));
    target(self, p0);
}

// RVA 0x6A43C; ?Write@IMPMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A43CU)));
    return target(self, p0);
}

// RVA 0x6A504; ?WriteLayoutEntries@IMPMGR@@QEAAJPEAVSTREAM@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_WriteLayoutEntries(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A504U)));
    return target(self, p0, p1);
}

// RVA 0x6A5B0; ?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DEFN_TYPEBIND_GetOPvft(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A5B0U)));
    return target(self);
}

// RVA 0x6A5C0; ?QueryProtocol@DEFN_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* DEFN_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A5C0U)));
    return target(self, p0);
}

// RVA 0x6A7A0; ?AddRef@DYN_TYPEMEMBERS@@UEAAXXZ; PDB internal.
inline void DYN_TYPEMEMBERS_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A7A0U)));
    target(self);
}

// RVA 0x6A818; ?AllocHmembers@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_AllocHmembers(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A818U)));
    return target(self);
}

// RVA 0x6AB24; ?BuildNameCache@DYN_TYPEMEMBERS@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_BuildNameCache(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AB24U)));
    return target(self, p0);
}

// RVA 0x6AD84; ?GenerateOverrides@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_GenerateOverrides(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AD84U)));
    return target(self);
}

// RVA 0x6AE40; ?GetSize@DYN_TYPEMEMBERS@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_TYPEMEMBERS_GetSize(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AE40U)));
    return target(self);
}

// RVA 0x6B248; ?GetSizeAlignmentOfHtdefnUdt@DYN_TYPEMEMBERS@@QEAAJIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_GetSizeAlignmentOfHtdefnUdt(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B248U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6B340; ?Init@DYN_TYPEMEMBERS@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B340U)));
    return target(self, p0, p1);
}

// RVA 0x6B420; ?IsHresultSub@FUNC_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_DEFN_IsHresultSub(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B420U)));
    return target(self);
}

// RVA 0x6B460; ?IsLaidOut@DYN_TYPEMEMBERS@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_IsLaidOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B460U)));
    return target(self);
}

// RVA 0x6B474; ?Layout@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Layout(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B474U)));
    return target(self);
}

// RVA 0x6B698; ?LayoutMembers@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_LayoutMembers(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B698U)));
    return target(self);
}

// RVA 0x6B9C0; ?MakeLaidOut@DYN_TYPEMEMBERS@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_MakeLaidOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B9C0U)));
    return target(self);
}

// RVA 0x6BA1C; ?PnodeOfHlnam@PROPERTY_NODE@@QEAAPEAU1@I@Z; PDB internal.
[[nodiscard]] inline void* PROPERTY_NODE_PnodeOfHlnam(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BA1CU)));
    return target(self, p0);
}

// RVA 0x6BA40; ?Release@DYN_TYPEMEMBERS@@UEAAXXZ; PDB internal.
inline void DYN_TYPEMEMBERS_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BA40U)));
    target(self);
}

// RVA 0x6BA58; ?UpdateBinderOptimization@DYN_TYPEMEMBERS@@IEAAJIIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_UpdateBinderOptimization(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BA58U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6BC2C; ?UpdateNameCacheOfBaseClass@DYN_TYPEMEMBERS@@IEAAJPEAUITypeInfo@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_UpdateNameCacheOfBaseClass(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BC2CU)));
    return target(self, p0, p1);
}

// RVA 0x6BFFC; ?VerifyProperties@@YAJPEAVDYN_TYPEROOT@@PEAUPROPERTY_NODE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VerifyProperties(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BFFCU)));
    return target(p0, p1);
}

// RVA 0x6C5CC; ?AllocArrayDescriptor@TYPE_DATA@@AEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocArrayDescriptor(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C5CCU)));
    return target(self, p0, p1);
}

// RVA 0x6C658; ?AllocFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocFuncDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C658U)));
    return target(self, p0, p1);
}

// RVA 0x6C6FC; ?AllocMbrVarDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocMbrVarDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C6FCU)));
    return target(self, p0, p1);
}

// RVA 0x6C790; ?AllocVardefnPredeclared@TYPE_DATA@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocVardefnPredeclared(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C790U)));
    return target(self);
}

// RVA 0x6C9B8; ?AllocVirtualFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocVirtualFuncDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C9B8U)));
    return target(self, p0, p1);
}

// RVA 0x6CA5C; ?DefnSize@TYPE_DEFN@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DEFN_DefnSize(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CA5CU)));
    return target(self);
}

// RVA 0x6CAC0; ?FreeArrayDescriptor@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeArrayDescriptor(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CAC0U)));
    target(self, p0);
}

// RVA 0x6CAF8; ?FreeFuncDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeFuncDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CAF8U)));
    target(self, p0);
}

// RVA 0x6CC7C; ?FreeMbrVarDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeMbrVarDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CC7CU)));
    target(self, p0);
}

// RVA 0x6CDBC; ?FreeTypeDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeTypeDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CDBCU)));
    target(self, p0);
}

// RVA 0x6CE04; ?FreeTypeDefnResources@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeTypeDefnResources(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CE04U)));
    target(self, p0);
}

// RVA 0x6CEA0; ?HdefnOfHmember@TYPE_DATA@@QEAAIKPEAI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HdefnOfHmember(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CEA0U)));
    return target(self, p0, p1);
}

// RVA 0x6CF10; ?HfdefnOfHmember@TYPE_DATA@@QEBAIKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HfdefnOfHmember(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CF10U)));
    return target(self, p0, p1);
}

// RVA 0x6CF70; ?Init@TYPE_DATA@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CF70U)));
    return target(self, p0, p1);
}

// RVA 0x6D000; ?Read@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D000U)));
    return target(self, p0);
}

// RVA 0x6D164; ?ReleaseDllentrydefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_ReleaseDllentrydefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D164U)));
    target(self, p0);
}

// RVA 0x6D1F4; ?Write@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D1F4U)));
    return target(self, p0);
}

// RVA 0x6D394; ?AllocDllentrydefn@ENTRYMGR@@AEAAJPEAIIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_AllocDllentrydefn(void* self, void* p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D394U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6D424; ?DllEntryNameOfHchunk@ENTRYMGR@@QEAAJIPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_DllEntryNameOfHchunk(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D424U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6D474; ?GetAddressOfDllentry@ENTRYMGR@@QEAAJIPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_GetAddressOfDllentry(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D474U)));
    return target(self, p0, p1);
}

// RVA 0x6D6B0; ?Read@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D6B0U)));
    return target(self, p0);
}

// RVA 0x6D754; ?ReleaseLibrary@@YAXPEAUHINSTANCE__@@@Z; PDB internal.
inline void global_ReleaseLibrary(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D754U)));
    target(p0);
}

// RVA 0x6D780; ?GetIDsOfNames@GEN_DTINFO@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D780U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6DC54; ?GetInvokeArgs@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetInvokeArgs(void* self, std::uint32_t p0, void* p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint16_t, void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DC54U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x6E2B0; ?Invoke@GEN_DTINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E2B0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x6EC68; ?VariantVtOfHtdefn@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@HPEAGPEAU_GUID@@PEAPEAUIRecordInfo@@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_VariantVtOfHtdefn(void* self, std::uint32_t p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EC68U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x6ED24; ?FindIndexOfHlnam@DYN_BINDNAME_TABLE@@IEBAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_FindIndexOfHlnam(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6ED24U)));
    return target(self, p0, p1);
}

// RVA 0x6ED98; ?GetBucketOfHlnam@DYN_BINDNAME_TABLE@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_GetBucketOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6ED98U)));
    return target(self, p0);
}

// RVA 0x6EDD0; ?ReleaseTable@DYN_BINDNAME_TABLE@@QEAAXXZ; PDB internal.
inline void DYN_BINDNAME_TABLE_ReleaseTable(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EDD0U)));
    target(self);
}

// RVA 0x6EE08; ?SetTableSize@DYN_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_SetTableSize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EE08U)));
    return target(self, p0);
}

// RVA 0x6EEA0; ?TraverseDefnList@DYN_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_TraverseDefnList(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EEA0U)));
    return target(self, p0);
}

// RVA 0x6F580; ?SetItemCustomData@CTypeLib2@@QEAAJAEBU_GUID@@PEAUtagVARIANT@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetItemCustomData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F580U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6FAFC; ?FreeChunk@HEAP@@QEAAXKK@Z; PDB internal.
inline void HEAP_FreeChunk(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FAFCU)));
    target(self, p0, p1);
}

// RVA 0x6FB28; ?WriteHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_WriteHeader(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FB28U)));
    return target(self, p0);
}

// RVA 0x6FC88; ?AddressOfModuleFunc@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAUtagFuncDescr@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddressOfModuleFunc(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FC88U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6FFE0; ?BindType@CTypeInfo2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FFE0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x70010; ?CreateInstance@CTypeInfo2@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70010U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70130; ?DefineFuncAsDllEntry@CTypeInfo2@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70130U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70320; ?DeleteFuncDesc@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteFuncDesc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70320U)));
    return target(self, p0);
}

// RVA 0x70430; ?DeleteImplType@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteImplType(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70430U)));
    return target(self, p0);
}

// RVA 0x70520; ?DeleteVarDesc@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteVarDesc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70520U)));
    return target(self, p0);
}

// RVA 0x705A0; ?DeleteVarDescByMemId@CTypeInfo2@@UEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteVarDescByMemId(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x705A0U)));
    return target(self, p0);
}

// RVA 0x70600; ?GetAllCustData@CTypeInfo2@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70600U)));
    return target(self, p0);
}

// RVA 0x70650; ?GetAllFuncCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllFuncCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70650U)));
    return target(self, p0, p1);
}

// RVA 0x70690; ?GetAllImplTypeCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllImplTypeCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70690U)));
    return target(self, p0, p1);
}

// RVA 0x706D0; ?GetAllParamCustData@CTypeInfo2@@UEAAJIIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x706D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70730; ?GetAllVarCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllVarCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70730U)));
    return target(self, p0, p1);
}

// RVA 0x70770; ?GetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70770U)));
    return target(self, p0, p1, p2);
}

// RVA 0x707A0; ?GetImplTypeCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeCustDataInternal(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x707A0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x70864; ?GetRefCount@CTypeInfo2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetRefCount(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70864U)));
    return target(self);
}

// RVA 0x708D0; ?GetTypeFlags@CTypeInfo2@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeFlags(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x708D0U)));
    return target(self, p0);
}

// RVA 0x70900; ?GetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70900U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70930; ?GetVarCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarCustDataInternal(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70930U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x70A00; ?GetVarIndexOfMemId@CTypeInfo2@@UEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarIndexOfMemId(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70A00U)));
    return target(self, p0, p1);
}

// RVA 0x70A80; ?Invalidate@CTypeInfo2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Invalidate(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70A80U)));
    return target(self);
}

// RVA 0x70AC0; ?SetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70AC0U)));
    return target(self, p0, p1);
}

// RVA 0x70B50; ?SetDocString@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70B50U)));
    return target(self, p0);
}

// RVA 0x70BD0; ?SetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70BD0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70CF0; ?SetFuncDocString@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70CF0U)));
    return target(self, p0, p1);
}

// RVA 0x70E00; ?SetFuncHelpStringContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncHelpStringContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70E00U)));
    return target(self, p0, p1);
}

// RVA 0x70F00; ?SetHelpStringContext@CTypeInfo2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetHelpStringContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70F00U)));
    return target(self, p0);
}

// RVA 0x70F70; ?SetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70F70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71050; ?SetName@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71050U)));
    return target(self, p0);
}

// RVA 0x71170; ?SetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71170U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x712A0; ?SetTypeDescAlias@CTypeInfo2@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x712A0U)));
    return target(self, p0);
}

// RVA 0x71360; ?SetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71360U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71440; ?SetVarDocString@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71440U)));
    return target(self, p0, p1);
}

// RVA 0x71520; ?SetVarHelpStringContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarHelpStringContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71520U)));
    return target(self, p0, p1);
}

// RVA 0x71610; ?DeleteTypeInfo@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_DeleteTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71610U)));
    return target(self, p0);
}

// RVA 0x71804; ?FindAllNamesSlowly@CTypeLib2@@QEAAJPEAGKKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_FindAllNamesSlowly(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71804U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x71A00; ?FindName@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71A00U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x71C40; ?GetAllCustData@CTypeLib2@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71C40U)));
    return target(self, p0);
}

// RVA 0x71C80; ?GetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71C80U)));
    return target(self, p0, p1);
}

// RVA 0x71CC0; ?GetLibStatistics@CTypeLib2@@UEAAJPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetLibStatistics(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71CC0U)));
    return target(self, p0, p1);
}

// RVA 0x71CF0; ?GetTypeInfoCount@CTypeLib2@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71CF0U)));
    return target(self);
}

// RVA 0x71D40; ?SetAFileName@CTypeLib2@@QEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetAFileName(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71D40U)));
    return target(self, p0, p1);
}

// RVA 0x71E10; ?SetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71E10U)));
    return target(self, p0, p1);
}

// RVA 0x71E30; ?SetDocString@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71E30U)));
    return target(self, p0);
}

// RVA 0x71E60; ?SetHelpFileName@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpFileName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71E60U)));
    return target(self, p0);
}

// RVA 0x71E80; ?SetHelpStringContext@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpStringContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71E80U)));
    return target(self, p0);
}

// RVA 0x71E90; ?SetHelpStringDll@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpStringDll(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71E90U)));
    return target(self, p0);
}

// RVA 0x71EA8; ?UpdateNameBindingInfo@CTypeLib2@@QEAAXKPEAUNameEntry@@@Z; PDB internal.
inline void CTypeLib2_UpdateNameBindingInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71EA8U)));
    target(self, p0, p1);
}

// RVA 0x71F58; ?DeleteElemDescr@ElemInfoTable@@QEAAXPEAVCTypeLib2@@I@Z; PDB internal.
inline void ElemInfoTable_DeleteElemDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71F58U)));
    target(self, p0, p1);
}

// RVA 0x71FE0; ?ExpandFuncDescr@ElemInfoTable@@QEAAJKPEAPEAUtagFuncDescr@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_ExpandFuncDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71FE0U)));
    return target(self, p0, p1);
}

// RVA 0x72180; ?ExpandVarDescr@ElemInfoTable@@QEAAJKPEAPEAUtagVarDescr@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_ExpandVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72180U)));
    return target(self, p0, p1);
}

// RVA 0x72248; ?GetVarIndexOfMemid@ElemInfoTable@@QEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetVarIndexOfMemid(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72248U)));
    return target(self, p0, p1);
}

// RVA 0x72D90; ?GetBstr@@YAJAEAPEAG0PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetBstr(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72D90U)));
    return target(p0, p1, p2);
}

// RVA 0x73B94; ?Div128By96@@YAKPEAK0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_Div128By96(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73B94U)));
    return target(p0, p1);
}

// RVA 0x73DAC; ?FullDiv64By32@@YAKPEA_KK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_FullDiv64By32(void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73DACU)));
    return target(p0, p1);
}

// RVA 0x73E4C; ?SearchScale@@YAHKKH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SearchScale(std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73E4CU)));
    return target(p0, p1, p2);
}

// RVA 0x73FC0; ?AlignAndZeroGap@@YAXAEAPEAEE@Z; PDB internal.
inline void global_AlignAndZeroGap(void* p0, std::uint8_t p1) {
    using Fn = void (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73FC0U)));
    target(p0, p1);
}

// RVA 0x749CC; ?GetDispProperty@@YAJPEAUIDispatch@@KGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetDispProperty(void* p0, std::uint32_t p1, std::uint16_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x749CCU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x74A18; ?nls_number_to_bstr@@YAJKKPEAGPEAPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_nls_number_to_bstr(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74A18U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x75780; ?GetDocumentation@CDispTypeInfo@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75780U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x75800; ?GetNames@CDispTypeInfo@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75800U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x75900; ?GetRefTypeInfo@CDispTypeInfo@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75900U)));
    return target(self, p0, p1);
}

// RVA 0x75960; ?GetRefTypeOfImplType@CDispTypeInfo@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75960U)));
    return target(self, p0, p1);
}

// RVA 0x75980; ?GetTypeAttr@CDispTypeInfo@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75980U)));
    return target(self, p0);
}

// RVA 0x75A40; ?GetVarDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75A40U)));
    return target(self, p0, p1);
}

// RVA 0x75A50; ?QueryInterface@CDispTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75A50U)));
    return target(self, p0, p1);
}

// RVA 0x75AB0; ?ReleaseFuncDesc@CDispTypeInfo@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75AB0U)));
    target(self, p0);
}

// RVA 0x75AE0; ?ReleaseTypeAttr@CDispTypeInfo@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75AE0U)));
    target(self, p0);
}

// RVA 0x75B40; ?GetTypeInfoCount@CStdDisp@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75B40U)));
    return target(self, p0);
}

// RVA 0x75BF0; ?CreateProxy@COleAutomationPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_CreateProxy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75BF0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x75F60; ?CreateStub@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_CreateStub(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75F60U)));
    return target(self, p0, p1, p2);
}

// RVA 0x76250; ?QueryInterface@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76250U)));
    return target(self, p0, p1);
}

// RVA 0x762C0; ?Release@COleAutomationPSFactory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t COleAutomationPSFactory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x762C0U)));
    return target(self);
}

// RVA 0x77370; ?CreateInstance@CStubRecordInfoCF@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77370U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7739C; ?DispUDT@@YAHPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DispUDT(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7739CU)));
    return target(p0);
}

// RVA 0x77570; ?GetField@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetField(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77570U)));
    return target(self, p0, p1, p2);
}

// RVA 0x77610; ?GetFieldNames@CRecordInfo@@UEAAJPEAKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetFieldNames(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77610U)));
    return target(self, p0, p1);
}

// RVA 0x77710; ?GetFieldNoCopy@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetFieldNoCopy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77710U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x777C0; ?GetMarshalSizeMax@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x777C0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x777E0; ?GetName@CRecordInfo@@UEAAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x777E0U)));
    return target(self, p0);
}

// RVA 0x7782C; ?GetRpcTypeMarshal@@YAJPEAUITypeInfo@@PEAPEAUITypeMarshal@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRpcTypeMarshal(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7782CU)));
    return target(p0, p1);
}

// RVA 0x778C0; ?GetTypeInfo@CRecordInfo@@UEAAJPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x778C0U)));
    return target(self, p0);
}

// RVA 0x77900; ?IndexOfField@CRecordInfo@@UEAAJPEBGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IndexOfField(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77900U)));
    return target(self, p0, p1);
}

// RVA 0x77AD4; ?IsTrusted@CRecordInfo@@SAHPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IsTrusted(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77AD4U)));
    return target(p0);
}

// RVA 0x77B70; ?MakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MakeVar(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77B70U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x781F0; ?MakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAPEAUtagSAFEARRAY@@PEAXKPEAUtagVARIANT@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MakeVarNoCopy(void* self, void* p0, void* p1, void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x781F0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x78670; ?PutField@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_PutField(void* self, std::uint32_t p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78670U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x78720; ?PutFieldNoCopy@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_PutFieldNoCopy(void* self, std::uint32_t p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78720U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x78800; ?QueryInterface@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78800U)));
    return target(self, p0, p1);
}

// RVA 0x78850; ?RecordCreateCopy@CRecordInfo@@UEAAJPEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordCreateCopy(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78850U)));
    return target(self, p0, p1);
}

// RVA 0x78980; ?RecordDestroy@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordDestroy(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78980U)));
    return target(self, p0);
}

// RVA 0x789C0; ?RecordInit@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordInit(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x789C0U)));
    return target(self, p0);
}

// RVA 0x78A20; ?RemoveInd@@YAXPEAUtagVARIANT@@@Z; PDB internal.
inline void global_RemoveInd(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78A20U)));
    target(p0);
}

// RVA 0x78B30; ?TakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVar(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78B30U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x791C0; ?TakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarNoCopy(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x791C0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x79610; ?TakeVarNoCopyRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarNoCopyRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79610U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x79670; ?TakeVarRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79670U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x798B8; ?VtTdescToVar@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VtTdescToVar(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x798B8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x7AB1C; ?DuplicateString@@YAPEAGPEAG@Z; PDB internal.
[[nodiscard]] inline void* global_DuplicateString(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7AB1CU)));
    return target(p0);
}

// RVA 0x7B588; ?GetMediumDateFormat@@YAXAEAPEAEK@Z; PDB internal.
inline void global_GetMediumDateFormat(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B588U)));
    target(p0, p1);
}

// RVA 0x7B66C; ?GetNlsFormat@@YAXKAEAPEAEK@Z; PDB internal.
inline void global_GetNlsFormat(std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B66CU)));
    target(p0, p1, p2);
}

// RVA 0x7BF50; ?CacheFuncDescs@CProxUniv@@QEAAJPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_CacheFuncDescs(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BF50U)));
    return target(self, p0);
}

// RVA 0x7C0D0; ?CanWeRemoteIt@@YAJPEAUITypeInfo@@PEAPEAU1@PEAGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CanWeRemoteIt(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C0D0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x7C270; ?Connect@CPriv@CProxUniv@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C270U)));
    return target(self, p0);
}

// RVA 0x7C2E0; ?Connect@CStubUniv@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C2E0U)));
    return target(self, p0);
}

// RVA 0x7C340; ?CountRefs@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C340U)));
    return target(self);
}

// RVA 0x7C35C; ?Create@CProxUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C35CU)));
    return target(p0, p1, p2);
}

// RVA 0x7C504; ?Create@CStubUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C504U)));
    return target(p0, p1, p2);
}

// RVA 0x7C5E0; ?DebugServerQueryInterface@CStubUniv@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C5E0U)));
    return target(self, p0);
}

// RVA 0x7C600; ?Disconnect@CPriv@CProxUniv@@UEAAXXZ; PDB internal.
inline void CPriv_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C600U)));
    target(self);
}

// RVA 0x7C640; ?Disconnect@CStubUniv@@UEAAXXZ; PDB internal.
inline void CStubUniv_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C640U)));
    target(self);
}

// RVA 0x7C68C; ?DispatchMethod@CStubUniv@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_DispatchMethod(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C68CU)));
    return target(self, p0);
}

// RVA 0x7CAF4; ?GetVtableSize@CVtableSizeCache@@SAJAEBU_GUID@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CVtableSizeCache_GetVtableSize(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CAF4U)));
    return target(p0, p1);
}

// RVA 0x7CCB0; ?Invoke@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CCB0U)));
    return target(self, p0, p1);
}

// RVA 0x7CE20; ?IsIIDSupported@CStubUniv@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubUniv_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CE20U)));
    return target(self, p0);
}

// RVA 0x7CE4C; ?Lookup@CVtableSizeCache@@CAPEAUVtableSize@1@AEBU_GUID@@PEAH@Z; PDB internal.
[[nodiscard]] inline void* CVtableSizeCache_Lookup(const void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CE4CU)));
    return target(p0, p1);
}

// RVA 0x7CEDC; ?PSInit@CProxUniv@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_PSInit(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CEDCU)));
    return target(self);
}

// RVA 0x7D044; ?PSInit@CStubUniv@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_PSInit(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D044U)));
    return target(self);
}

// RVA 0x7D130; ?QueryInterface@CPriv@CProxUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D130U)));
    return target(self, p0, p1);
}

// RVA 0x7D200; ?QueryInterface@CStubUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D200U)));
    return target(self, p0, p1);
}

// RVA 0x7D2B0; ?Release@CPriv@CProxUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPriv_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D2B0U)));
    return target(self);
}

// RVA 0x7D2F0; ?Release@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D2F0U)));
    return target(self);
}

// RVA 0x7D360; ?ReleaseMarshalBuffer@CPriv@CProxUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D360U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7D370; ?ReleaseMarshalBuffer@CProxUniv@@QEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D370U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7D4C0; ?ReleaseMarshalBuffer@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D4C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7D728; ?TryInvokeCall@@YAJPEAVCProxUniv@@PEAUIStream@@J@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TryInvokeCall(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D728U)));
    return target(p0, p1, p2);
}

// RVA 0x7D764; ?VarVtOfIface@@YAJPEAUITypeInfo@@PEAUtagTYPEATTR@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfIface(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D764U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x7D7A0; ?VarVtOfTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfTypeDesc(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D7A0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x7D984; ?VarVtOfUDT@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfUDT(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D984U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x7E310; ?AddRef@CPDDispImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDDispImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E310U)));
    return target(self);
}

// RVA 0x7E330; ?AddRef@CPDProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E330U)));
    return target(self);
}

// RVA 0x7E350; ?AddRef@CPDUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E350U)));
    return target(self);
}

// RVA 0x7E370; ?Connect@CPDProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E370U)));
    return target(self, p0);
}

// RVA 0x7E3C4; ?Create@CProxDisp@@SAPEAUIUnknown@@PEAU2@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CProxDisp_Create(void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E3C4U)));
    return target(p0, p1);
}

// RVA 0x7E440; ?Disconnect@CPDProxImpl@@UEAAXXZ; PDB internal.
inline void CPDProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E440U)));
    target(self);
}

// RVA 0x7E480; ?GetIDsOfNames@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetIDsOfNames(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E480U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x7E4D0; ?GetTypeInfo@CPDDispImpl@@UEAAJIKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetTypeInfo(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E4D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7E510; ?GetTypeInfoCount@CPDDispImpl@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E510U)));
    return target(self, p0);
}

// RVA 0x7E530; ?Invoke@CPDDispImpl@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_Invoke(void* self, std::int32_t p0, const void* p1, std::uint32_t p2, std::uint16_t p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, const void*, std::uint32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E530U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x7F100; ?QueryInterface@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F100U)));
    return target(self, p0, p1);
}

// RVA 0x7F120; ?QueryInterface@CPDProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F120U)));
    return target(self, p0, p1);
}

// RVA 0x7F130; ?QueryInterface@CPDUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F130U)));
    return target(self, p0, p1);
}

// RVA 0x7F200; ?Release@CPDDispImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDDispImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F200U)));
    return target(self);
}

// RVA 0x7F220; ?Release@CPDProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F220U)));
    return target(self);
}

// RVA 0x7F230; ?Release@CPDUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F230U)));
    return target(self);
}

// RVA 0x7F280; ?SysKind@CPDDispImpl@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F280U)));
    return target(self);
}

// RVA 0x7F410; ?AddRef@CPEVEnumVARIANTImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVEnumVARIANTImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F410U)));
    return target(self);
}

// RVA 0x7F410; ?AddRef@CPSupErrSupImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrSupImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F410U)));
    return target(self);
}

// RVA 0x7F410; ?AddRef@CPTITypeInfoImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTITypeInfoImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F410U)));
    return target(self);
}

// RVA 0x7F430; ?AddRef@CPEVProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F430U)));
    return target(self);
}

// RVA 0x7F430; ?AddRef@CPSupErrProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F430U)));
    return target(self);
}

// RVA 0x7F430; ?AddRef@CPTIProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F430U)));
    return target(self);
}

// RVA 0x7F450; ?AddRef@CPEVUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F450U)));
    return target(self);
}

// RVA 0x7F450; ?AddRef@CPSupErrUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F450U)));
    return target(self);
}

// RVA 0x7F450; ?AddRef@CPTIUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F450U)));
    return target(self);
}

// RVA 0x7F470; ?Clone@CPEVEnumVARIANTImpl@@UEAAJPEAPEAUIEnumVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F470U)));
    return target(self, p0);
}

// RVA 0x7F580; ?Connect@CPEVProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F580U)));
    return target(self, p0);
}

// RVA 0x7F580; ?Connect@CPSupErrProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F580U)));
    return target(self, p0);
}

// RVA 0x7F580; ?Connect@CPTIProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F580U)));
    return target(self, p0);
}

// RVA 0x7F5D0; ?Disconnect@CPEVProxImpl@@UEAAXXZ; PDB internal.
inline void CPEVProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F5D0U)));
    target(self);
}

// RVA 0x7F5D0; ?Disconnect@CPSupErrProxImpl@@UEAAXXZ; PDB internal.
inline void CPSupErrProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F5D0U)));
    target(self);
}

// RVA 0x7F5D0; ?Disconnect@CPTIProxImpl@@UEAAXXZ; PDB internal.
inline void CPTIProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F5D0U)));
    target(self);
}

// RVA 0x7F610; ?Next@CPEVEnumVARIANTImpl@@UEAAJKPEAUtagVARIANT@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Next(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F610U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7F850; ?QueryInterface@CPEVEnumVARIANTImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F850U)));
    return target(self, p0, p1);
}

// RVA 0x7F850; ?QueryInterface@CPSupErrSupImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrSupImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F850U)));
    return target(self, p0, p1);
}

// RVA 0x7F850; ?QueryInterface@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F850U)));
    return target(self, p0, p1);
}

// RVA 0x7F870; ?QueryInterface@CPEVProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F870U)));
    return target(self, p0, p1);
}

// RVA 0x7F880; ?QueryInterface@CPEVUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F880U)));
    return target(self, p0, p1);
}

// RVA 0x7F930; ?Release@CPEVEnumVARIANTImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVEnumVARIANTImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F930U)));
    return target(self);
}

// RVA 0x7F930; ?Release@CPSupErrSupImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrSupImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F930U)));
    return target(self);
}

// RVA 0x7F930; ?Release@CPTITypeInfoImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTITypeInfoImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F930U)));
    return target(self);
}

// RVA 0x7F950; ?Release@CPEVProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F950U)));
    return target(self);
}

// RVA 0x7F960; ?Release@CPEVUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F960U)));
    return target(self);
}

// RVA 0x7F9B0; ?Reset@CPEVEnumVARIANTImpl@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Reset(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F9B0U)));
    return target(self);
}

// RVA 0x7FA90; ?Skip@CPEVEnumVARIANTImpl@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Skip(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FA90U)));
    return target(self, p0);
}

// RVA 0x7FC04; ?Create@CProxTypeInfo@@SAPEAUIUnknown@@PEAU2@H@Z; PDB internal.
[[nodiscard]] inline void* CProxTypeInfo_Create(void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FC04U)));
    return target(p0, p1);
}

// RVA 0x7FC80; ?CreateInstance@CPTITypeInfoImpl@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FC80U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7FF50; ?GetAllCustData@CPTITypeInfoImpl@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FF50U)));
    return target(self, p0);
}

// RVA 0x7FFA0; ?GetAllFuncCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllFuncCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FFA0U)));
    return target(self, p0, p1);
}

// RVA 0x7FFF0; ?GetAllImplTypeCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllImplTypeCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FFF0U)));
    return target(self, p0, p1);
}

// RVA 0x80040; ?GetAllParamCustData@CPTITypeInfoImpl@@UEAAJIIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80040U)));
    return target(self, p0, p1, p2);
}

// RVA 0x800A0; ?GetAllVarCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllVarCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x800A0U)));
    return target(self, p0, p1);
}

// RVA 0x800F0; ?GetContainingTypeLib@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x800F0U)));
    return target(self, p0, p1);
}

// RVA 0x80280; ?GetCustData@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80280U)));
    return target(self, p0, p1);
}

// RVA 0x802D0; ?GetCustDataProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@KPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetCustDataProxy(void* p0, void* p1, const void* p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x802D0U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x80820; ?GetDocumentation2@CPTITypeInfoImpl@@UEAAJJKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80820U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x80860; ?GetDocumentation@CPTITypeInfoImpl@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80860U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x808A0; ?GetDocumentationX@CPTITypeInfoImpl@@EEAAJJPEAPEAG0PEAK0KK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentationX(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x808A0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x80C10; ?GetFuncCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80C10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x80C70; ?GetFuncDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80C70U)));
    return target(self, p0, p1);
}

// RVA 0x80FF0; ?GetImplTypeCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80FF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x81050; ?GetImplTypeFlags@CPTITypeInfoImpl@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81050U)));
    return target(self, p0, p1);
}

// RVA 0x811D0; ?GetNames@CPTITypeInfoImpl@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x811D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x81490; ?GetParamCustData@CPTITypeInfoImpl@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81490U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x81500; ?GetRefTypeInfo@CPTITypeInfoImpl@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81500U)));
    return target(self, p0, p1);
}

// RVA 0x81660; ?GetRefTypeOfImplType@CPTITypeInfoImpl@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81660U)));
    return target(self, p0, p1);
}

// RVA 0x817E0; ?GetTypeAttr@CPTITypeInfoImpl@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x817E0U)));
    return target(self, p0);
}

// RVA 0x819D0; ?GetTypeComp@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x819D0U)));
    return target(self, p0);
}

// RVA 0x81B00; ?GetTypeFlags@CPTITypeInfoImpl@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeFlags(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81B00U)));
    return target(self, p0);
}

// RVA 0x81C50; ?GetTypeKind@CPTITypeInfoImpl@@UEAAJPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeKind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81C50U)));
    return target(self, p0);
}

// RVA 0x81DA0; ?GetVarCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81DA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x81E00; ?GetVarDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81E00U)));
    return target(self, p0, p1);
}

// RVA 0x81FE0; ?GetVarIndexOfMemId@CPTITypeInfoImpl@@UEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarIndexOfMemId(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81FE0U)));
    return target(self, p0, p1);
}

// RVA 0x82154; ?GetVariantProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@K1PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetVariantProxy(void* p0, void* p1, const void* p2, void* p3, std::uint32_t p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82154U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x82590; ?QueryInterface@CPTIProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82590U)));
    return target(self, p0, p1);
}

// RVA 0x825A0; ?QueryInterface@CPTIUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x825A0U)));
    return target(self, p0, p1);
}

// RVA 0x82680; ?Release@CPTIProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82680U)));
    return target(self);
}

// RVA 0x82690; ?Release@CPTIUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82690U)));
    return target(self);
}

// RVA 0x82CE0; ?AddRef@CPTCompProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82CE0U)));
    return target(self);
}

// RVA 0x82CE0; ?AddRef@CPTLibProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82CE0U)));
    return target(self);
}

// RVA 0x82D00; ?AddRef@CPTCompTypeCompImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompTypeCompImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82D00U)));
    return target(self);
}

// RVA 0x82D00; ?AddRef@CPTLibTypeLibImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82D00U)));
    return target(self);
}

// RVA 0x82D20; ?AddRef@CPTCompUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82D20U)));
    return target(self);
}

// RVA 0x82D20; ?AddRef@CPTLibUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82D20U)));
    return target(self);
}

// RVA 0x82D40; ?Connect@CPTLibProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82D40U)));
    return target(self, p0);
}

// RVA 0x82D94; ?Create@CProxTypeLib@@SAPEAUIUnknown@@PEAU2@H@Z; PDB internal.
[[nodiscard]] inline void* CProxTypeLib_Create(void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82D94U)));
    return target(p0, p1);
}

// RVA 0x82E10; ?Disconnect@CPTCompProxImpl@@UEAAXXZ; PDB internal.
inline void CPTCompProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82E10U)));
    target(self);
}

// RVA 0x82E10; ?Disconnect@CPTLibProxImpl@@UEAAXXZ; PDB internal.
inline void CPTLibProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82E10U)));
    target(self);
}

// RVA 0x82E48; ?DoGetTypeInfoCount@CPTLibTypeLibImpl@@QEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_DoGetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82E48U)));
    return target(self, p0);
}

// RVA 0x82F70; ?FindName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82F70U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x832F0; ?GetAllCustData@CPTLibTypeLibImpl@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x832F0U)));
    return target(self, p0);
}

// RVA 0x83340; ?GetCustData@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83340U)));
    return target(self, p0, p1);
}

// RVA 0x83390; ?GetDocumentation2@CPTLibTypeLibImpl@@UEAAJHKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83390U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x833D0; ?GetDocumentation@CPTLibTypeLibImpl@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x833D0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x83410; ?GetDocumentationX@CPTLibTypeLibImpl@@EEAAJHPEAPEAG0PEAK0KK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentationX(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83410U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x837D0; ?GetLibAttr@CPTLibTypeLibImpl@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x837D0U)));
    return target(self, p0);
}

// RVA 0x83930; ?GetLibStatistics@CPTLibTypeLibImpl@@UEAAJPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetLibStatistics(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83930U)));
    return target(self, p0, p1);
}

// RVA 0x83AE0; ?GetTypeComp@CPTLibTypeLibImpl@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83AE0U)));
    return target(self, p0);
}

// RVA 0x83C10; ?GetTypeInfo@CPTLibTypeLibImpl@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83C10U)));
    return target(self, p0, p1);
}

// RVA 0x83D70; ?GetTypeInfoCount@CPTLibTypeLibImpl@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83D70U)));
    return target(self);
}

// RVA 0x83DA0; ?GetTypeInfoOfGuid@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83DA0U)));
    return target(self, p0, p1);
}

// RVA 0x83F00; ?GetTypeInfoType@CPTLibTypeLibImpl@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83F00U)));
    return target(self, p0, p1);
}

// RVA 0x84080; ?IsName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84080U)));
    return target(self, p0, p1, p2);
}

// RVA 0x842A0; ?QueryInterface@CPTLibProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x842A0U)));
    return target(self, p0, p1);
}

// RVA 0x842B0; ?QueryInterface@CPTCompTypeCompImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x842B0U)));
    return target(self, p0, p1);
}

// RVA 0x842B0; ?QueryInterface@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x842B0U)));
    return target(self, p0, p1);
}

// RVA 0x842D0; ?QueryInterface@CPTLibUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x842D0U)));
    return target(self, p0, p1);
}

// RVA 0x843A0; ?ReadLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ReadLibAttr(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x843A0U)));
    return target(p0, p1);
}

// RVA 0x844F0; ?Release@CPTLibProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x844F0U)));
    return target(self);
}

// RVA 0x84500; ?Release@CPTCompTypeCompImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompTypeCompImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84500U)));
    return target(self);
}

// RVA 0x84500; ?Release@CPTLibTypeLibImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84500U)));
    return target(self);
}

// RVA 0x84520; ?Release@CPTLibUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84520U)));
    return target(self);
}

// RVA 0x84570; ?ReleaseTLibAttr@CPTLibTypeLibImpl@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void CPTLibTypeLibImpl_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84570U)));
    target(self, p0);
}

// RVA 0x84598; ?SysKind@CPTLibTypeLibImpl@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84598U)));
    return target(self);
}

// RVA 0x846E8; ?WriteLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_WriteLibAttr(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x846E8U)));
    return target(p0, p1);
}

// RVA 0x84850; ?Bind@CPTCompTypeCompImpl@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84850U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x84B80; ?BindType@CPTCompTypeCompImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84B80U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x84D70; ?Connect@CPTCompProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84D70U)));
    return target(self, p0);
}

// RVA 0x84DD0; ?QueryInterface@CPTCompProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84DD0U)));
    return target(self, p0, p1);
}

// RVA 0x84DE0; ?QueryInterface@CPTCompUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84DE0U)));
    return target(self, p0, p1);
}

// RVA 0x84E80; ?Release@CPTCompProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84E80U)));
    return target(self);
}

// RVA 0x84E90; ?Release@CPTCompUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84E90U)));
    return target(self);
}

// RVA 0x84EDC; ?SysKind@CPTCompTypeCompImpl@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84EDCU)));
    return target(self);
}

// RVA 0x850A0; ?InterfaceSupportsErrorInfo@CPSupErrSupImpl@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrSupImpl_InterfaceSupportsErrorInfo(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x850A0U)));
    return target(self, p0);
}

// RVA 0x851F0; ?QueryInterface@CPSupErrProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x851F0U)));
    return target(self, p0, p1);
}

// RVA 0x85200; ?QueryInterface@CPSupErrUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85200U)));
    return target(self, p0, p1);
}

// RVA 0x852B0; ?Release@CPSupErrProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x852B0U)));
    return target(self);
}

// RVA 0x852C0; ?Release@CPSupErrUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x852C0U)));
    return target(self);
}

// RVA 0x85340; ?Connect@CStubDisp@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85340U)));
    return target(self, p0);
}

// RVA 0x853A0; ?CountRefs@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x853A0U)));
    return target(self);
}

// RVA 0x853A0; ?CountRefs@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x853A0U)));
    return target(self);
}

// RVA 0x853A0; ?CountRefs@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x853A0U)));
    return target(self);
}

// RVA 0x853A0; ?CountRefs@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x853A0U)));
    return target(self);
}

// RVA 0x853A0; ?CountRefs@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x853A0U)));
    return target(self);
}

// RVA 0x853A0; ?CountRefs@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x853A0U)));
    return target(self);
}

// RVA 0x853BC; ?Create@CStubDisp@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x853BCU)));
    return target(p0, p1, p2);
}

// RVA 0x85440; ?DebugServerQueryInterface@CStubDisp@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85440U)));
    return target(self, p0);
}

// RVA 0x85440; ?DebugServerQueryInterface@CStubEnumVARIANT@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85440U)));
    return target(self, p0);
}

// RVA 0x85440; ?DebugServerQueryInterface@CStubSupportErrorInfo@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85440U)));
    return target(self, p0);
}

// RVA 0x85440; ?DebugServerQueryInterface@CStubTypeComp@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85440U)));
    return target(self, p0);
}

// RVA 0x85440; ?DebugServerQueryInterface@CStubTypeInfo@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85440U)));
    return target(self, p0);
}

// RVA 0x85440; ?DebugServerQueryInterface@CStubTypeLib@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85440U)));
    return target(self, p0);
}

// RVA 0x85460; ?Disconnect@CStubDisp@@UEAAXXZ; PDB internal.
inline void CStubDisp_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85460U)));
    target(self);
}

// RVA 0x85460; ?Disconnect@CStubEnumVARIANT@@UEAAXXZ; PDB internal.
inline void CStubEnumVARIANT_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85460U)));
    target(self);
}

// RVA 0x85460; ?Disconnect@CStubSupportErrorInfo@@UEAAXXZ; PDB internal.
inline void CStubSupportErrorInfo_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85460U)));
    target(self);
}

// RVA 0x85460; ?Disconnect@CStubTypeComp@@UEAAXXZ; PDB internal.
inline void CStubTypeComp_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85460U)));
    target(self);
}

// RVA 0x85460; ?Disconnect@CStubTypeInfo@@UEAAXXZ; PDB internal.
inline void CStubTypeInfo_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85460U)));
    target(self);
}

// RVA 0x85460; ?Disconnect@CStubTypeLib@@UEAAXXZ; PDB internal.
inline void CStubTypeLib_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85460U)));
    target(self);
}

// RVA 0x854B0; ?Invoke@CStubDisp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x854B0U)));
    return target(self, p0, p1);
}

// RVA 0x855E0; ?IsIIDSupported@CStubDisp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubDisp_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x855E0U)));
    return target(self, p0);
}

// RVA 0x85620; ?QueryInterface@CStubDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85620U)));
    return target(self, p0, p1);
}

// RVA 0x85620; ?QueryInterface@CStubEnumVARIANT@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85620U)));
    return target(self, p0, p1);
}

// RVA 0x85620; ?QueryInterface@CStubSupportErrorInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85620U)));
    return target(self, p0, p1);
}

// RVA 0x85620; ?QueryInterface@CStubTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85620U)));
    return target(self, p0, p1);
}

// RVA 0x85620; ?QueryInterface@CStubTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85620U)));
    return target(self, p0, p1);
}

// RVA 0x85620; ?QueryInterface@CStubTypeLib@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85620U)));
    return target(self, p0, p1);
}

// RVA 0x85680; ?Release@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85680U)));
    return target(self);
}

// RVA 0x856D0; ?StubGetIDsOfNames@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetIDsOfNames(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x856D0U)));
    return target(p0, p1);
}

// RVA 0x85B1C; ?StubGetTypeInfo@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetTypeInfo(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85B1CU)));
    return target(p0, p1);
}

// RVA 0x85C28; ?StubGetTypeInfoCount@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetTypeInfoCount(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85C28U)));
    return target(p0, p1);
}

// RVA 0x85CB4; ?StubInvoke@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubInvoke(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85CB4U)));
    return target(p0, p1);
}

// RVA 0x86210; ?Connect@CStubEnumVARIANT@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86210U)));
    return target(self, p0);
}

// RVA 0x86590; ?Invoke@CStubEnumVARIANT@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86590U)));
    return target(self, p0, p1);
}

// RVA 0x86690; ?IsIIDSupported@CStubEnumVARIANT@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubEnumVARIANT_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86690U)));
    return target(self, p0);
}

// RVA 0x866D0; ?Release@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x866D0U)));
    return target(self);
}

// RVA 0x86750; ?Connect@CStubTypeInfo@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86750U)));
    return target(self, p0);
}

// RVA 0x867B4; ?Create@CStubTypeInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Create(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x867B4U)));
    return target(p0, p1, p2);
}

// RVA 0x86828; ?CreateInstance@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_CreateInstance(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86828U)));
    return target(self);
}

// RVA 0x86930; ?GetContainingTypeLib@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetContainingTypeLib(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86930U)));
    return target(self);
}

// RVA 0x869F4; ?GetCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x869F4U)));
    return target(self);
}

// RVA 0x86B10; ?GetCustDataStub@CStubTypeInfo@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetCustDataStub(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86B10U)));
    return target(self, p0);
}

// RVA 0x86D9C; ?GetDllEntry@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetDllEntry(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86D9CU)));
    return target(self);
}

// RVA 0x86F64; ?GetDocumentation@CStubTypeInfo@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetDocumentation(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86F64U)));
    return target(self, p0);
}

// RVA 0x87210; ?GetFuncCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87210U)));
    return target(self);
}

// RVA 0x87368; ?GetFuncDesc@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncDesc(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87368U)));
    return target(self);
}

// RVA 0x8749C; ?GetFuncIndexOfMemId@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncIndexOfMemId(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8749CU)));
    return target(self);
}

// RVA 0x8758C; ?GetImplTypeCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetImplTypeCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8758CU)));
    return target(self);
}

// RVA 0x876E4; ?GetImplTypeFlags@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetImplTypeFlags(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x876E4U)));
    return target(self);
}

// RVA 0x8779C; ?GetNames@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetNames(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8779CU)));
    return target(self);
}

// RVA 0x879AC; ?GetParamCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetParamCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x879ACU)));
    return target(self);
}

// RVA 0x87B44; ?GetRefTypeInfo@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetRefTypeInfo(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87B44U)));
    return target(self);
}

// RVA 0x87C14; ?GetRefTypeOfImplType@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetRefTypeOfImplType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87C14U)));
    return target(self);
}

// RVA 0x87CC4; ?GetTypeAttr@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeAttr(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87CC4U)));
    return target(self);
}

// RVA 0x87DF8; ?GetTypeComp@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeComp(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87DF8U)));
    return target(self);
}

// RVA 0x87E88; ?GetVarCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87E88U)));
    return target(self);
}

// RVA 0x87FE0; ?GetVarDesc@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarDesc(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87FE0U)));
    return target(self);
}

// RVA 0x88118; ?GetVarIndexOfMemId@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarIndexOfMemId(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88118U)));
    return target(self);
}

// RVA 0x881E0; ?Invoke@CStubTypeInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x881E0U)));
    return target(self, p0, p1);
}

// RVA 0x88540; ?IsIIDSupported@CStubTypeInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeInfo_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88540U)));
    return target(self, p0);
}

// RVA 0x885A0; ?Release@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x885A0U)));
    return target(self);
}

// RVA 0x88620; ?Connect@CStubTypeLib@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88620U)));
    return target(self, p0);
}

// RVA 0x88684; ?Create@CStubTypeLib@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Create(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88684U)));
    return target(p0, p1, p2);
}

// RVA 0x886F8; ?FindName@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_FindName(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x886F8U)));
    return target(self);
}

// RVA 0x88980; ?GetAllCustData@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetAllCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88980U)));
    return target(self);
}

// RVA 0x88A84; ?GetCustData@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88A84U)));
    return target(self);
}

// RVA 0x88B9C; ?GetDocumentation@CStubTypeLib@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetDocumentation(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88B9CU)));
    return target(self, p0);
}

// RVA 0x88E8C; ?GetLibAttr@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetLibAttr(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88E8CU)));
    return target(self);
}

// RVA 0x88F1C; ?GetLibStatistics@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetLibStatistics(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88F1CU)));
    return target(self);
}

// RVA 0x88FC8; ?GetTypeComp@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeComp(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88FC8U)));
    return target(self);
}

// RVA 0x8905C; ?GetTypeInfo@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfo(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8905CU)));
    return target(self);
}

// RVA 0x89124; ?GetTypeInfoOfGuid@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfoOfGuid(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89124U)));
    return target(self);
}

// RVA 0x8921C; ?GetTypeInfoType@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfoType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8921CU)));
    return target(self);
}

// RVA 0x892E0; ?Invoke@CStubTypeLib@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x892E0U)));
    return target(self, p0, p1);
}

// RVA 0x894B0; ?IsIIDSupported@CStubTypeLib@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeLib_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x894B0U)));
    return target(self, p0);
}

// RVA 0x89504; ?IsName@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_IsName(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89504U)));
    return target(self);
}

// RVA 0x89620; ?Release@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89620U)));
    return target(self);
}

// RVA 0x89670; ?SysKind@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89670U)));
    return target(self);
}

// RVA 0x89670; ?SysKind@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89670U)));
    return target(self);
}

// RVA 0x89738; ?Bind@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Bind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89738U)));
    return target(self);
}

// RVA 0x89980; ?BindType@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_BindType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89980U)));
    return target(self);
}

// RVA 0x89A90; ?Connect@CStubTypeComp@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89A90U)));
    return target(self, p0);
}

// RVA 0x89AF0; ?Invoke@CStubTypeComp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89AF0U)));
    return target(self, p0, p1);
}

// RVA 0x89BC0; ?IsIIDSupported@CStubTypeComp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeComp_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89BC0U)));
    return target(self, p0);
}

// RVA 0x89C00; ?Release@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89C00U)));
    return target(self);
}

// RVA 0x89C80; ?Connect@CStubSupportErrorInfo@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89C80U)));
    return target(self, p0);
}

// RVA 0x89DC0; ?Invoke@CStubSupportErrorInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89DC0U)));
    return target(self, p0, p1);
}

// RVA 0x89E70; ?IsIIDSupported@CStubSupportErrorInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubSupportErrorInfo_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89E70U)));
    return target(self, p0);
}

// RVA 0x89EB0; ?Release@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89EB0U)));
    return target(self);
}

// RVA 0x8A560; ?CountRefs@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A560U)));
    return target(self);
}

// RVA 0x8A5C0; ?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubWrapper_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A5C0U)));
    return target(self, p0);
}

// RVA 0x8A600; ?QueryInterface@CDispWrapper@CDispStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A600U)));
    return target(self, p0, p1);
}

// RVA 0x9AB34; ?DispUnmarshalInterfaceAndRelease@@YAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DispUnmarshalInterfaceAndRelease(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9AB34U)));
    return target(p0);
}

// RVA 0x9D494; ?Win16ScodeFromWin32Scode@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_Win16ScodeFromWin32Scode(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D494U)));
    return target(p0);
}

// RVA 0x9D52C; ?Win32ScodeFromWin16Scode@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_Win32ScodeFromWin16Scode(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D52CU)));
    return target(p0);
}

// RVA 0x9D890; ?AddRef@CStreamOnBuffer@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStreamOnBuffer_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D890U)));
    return target(self);
}

// RVA 0x9D8B0; ?Call@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Call(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D8B0U)));
    return target(self);
}

// RVA 0x9D970; ?QueryInterface@CStreamOnBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D970U)));
    return target(self, p0, p1);
}

// RVA 0x9D9D0; ?Read@CStreamOnBuffer@@UEAAJPEAXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Read(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D9D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9DA50; ?Release@CStreamOnBuffer@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStreamOnBuffer_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DA50U)));
    return target(self);
}

// RVA 0x9DAA0; ?ResetBuffer@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_ResetBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DAA0U)));
    return target(self);
}

// RVA 0x9DB20; ?ResizeBuffer@CStreamOnBuffer@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_ResizeBuffer(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DB20U)));
    return target(self, p0);
}

// RVA 0x9DBB0; ?RewindBuffer@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_RewindBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DBB0U)));
    return target(self);
}

// RVA 0x9DC50; ?Write@CStreamOnBuffer@@UEAAJPEBXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Write(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DC50U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9DD08; ?GetPrimaryInterface@@YAJPEAUITypeInfo@@PEAPEAU1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetPrimaryInterface(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DD08U)));
    return target(p0, p1);
}

// RVA 0x9E06C; ?AtlThrowImpl@ATL@@YAXJ@Z; PDB internal.
inline void ATL_AtlThrowImpl(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E06CU)));
    target(self, p0);
}

// RVA 0x9E094; ?Increment@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAJPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Increment(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E094U)));
    return target(self, p0);
}

// RVA 0x9E188; ?Increment@?$RefCountMap@PEAX@@QEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Increment(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E188U)));
    return target(self, p0);
}

// RVA 0x9E2A0; ?EnumConnectionPoints@GEN_CPCONTAINER@@UEAAJPEAPEAUIEnumConnectionPoints@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_EnumConnectionPoints(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E2A0U)));
    return target(self, p0);
}

// RVA 0x9E2A0; ?EnumConnections@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIEnumConnections@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_EnumConnections(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E2A0U)));
    return target(self, p0);
}

// RVA 0x9E2C0; ?GetConnectionInterface@GEN_CONNECTIONPOINT@@UEAAJPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_GetConnectionInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E2C0U)));
    return target(self, p0);
}

// RVA 0x9E2E0; ?GetConnectionPointContainer@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIConnectionPointContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_GetConnectionPointContainer(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E2E0U)));
    return target(self, p0);
}

// RVA 0x9E3A0; ?QueryInterface@GEN_CONNECTIONPOINT@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E3A0U)));
    return target(self, p0, p1);
}

// RVA 0x9E430; ?QueryInterface@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9E430U)));
    return target(self, p0, p1);
}

} // namespace windissect_calls
