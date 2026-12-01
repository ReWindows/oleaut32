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
if (live_timestamp != 515956191U || rva >= image_size) return nullptr;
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
namespace windissect_calls { inline constexpr const char* expected_binary_sha256 = "39f4d1d359851ebdab73ab8b43890e44d8d70f8d6a609902f099be1cd583ab92"; }

// RVA 0x2148; ?TokenizeNumericFormat@@YAJPEAEHHHHHHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TokenizeNumericFormat(void* p0, std::int32_t p1, std::int32_t p2, std::int32_t p3, std::int32_t p4, std::int32_t p5, std::int32_t p6, std::uint32_t p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2148U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x36D0; ?ExtractValueProperty@@YAJPEAUIDispatch@@KPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ExtractValueProperty(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36D0U)));
    return target(p0, p1, p2);
}

// RVA 0x5C5C; ?FormatVarToNum@@YAJPEAUtagVARIANT@@0K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FormatVarToNum(void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C5CU)));
    return target(p0, p1, p2);
}

// RVA 0x74CC; ?Realloc@HEAP@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Realloc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74CCU)));
    return target(self, p0);
}

// RVA 0x8150; ?GetAppData@@YAJPEAPEAUAPP_DATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetAppData(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8150U)));
    return target(p0);
}

// RVA 0x82C0; ?Create@OLE_TYPEMGR@@SAJPEAPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t OLE_TYPEMGR_Create(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82C0U)));
    return target(p0);
}

// RVA 0x8348; ?Create@CDateInfo@@SAJKKPEAPEAV1@PEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDateInfo_Create(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8348U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x8ADC; ?IsPrefix@@YAIPEBGI0PEBUtagDATEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_IsPrefix(const void* p0, std::uint32_t p1, const void* p2, const void* p3) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8ADCU)));
    return target(p0, p1, p2, p3);
}

// RVA 0xA824; ?GETOADIGIT@@YAHKG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GETOADIGIT(std::uint32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA824U)));
    return target(p0, p1);
}

// RVA 0xA920; ?ISOADIGIT@@YAHKG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ISOADIGIT(std::uint32_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xA920U)));
    return target(p0, p1);
}

// RVA 0xBB40; ?GetMalloc@@YAJPEAPEAUIMalloc@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetMalloc(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBB40U)));
    return target(p0);
}

// RVA 0xBBB0; ?GetNumInfo@@YAJKKPEAPEAUtagNUMINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetNumInfo(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBBB0U)));
    return target(p0, p1, p2);
}

// RVA 0xBD60; ?Create@CNumInfo@@SAJKKPEAPEAV1@PEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CNumInfo_Create(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xBD60U)));
    return target(p0, p1, p2, p3);
}

// RVA 0xD1CC; ?MulPower10@@YAJPEANNH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_MulPower10(void* p0, double p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, double, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD1CCU)));
    return target(p0, p1, p2);
}

// RVA 0xD43C; ?Release@CNumInfo@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CNumInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xD43CU)));
    return target(self);
}

// RVA 0xDCDC; ?fnDblPower10@@YANH@Z; PDB internal.
[[nodiscard]] inline double global_fnDblPower10(std::int32_t p0) {
    using Fn = double (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDCDCU)));
    return target(p0);
}

// RVA 0xDD10; ?IsLegalVartype@@YAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsLegalVartype(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0xDD10U)));
    return target(p0);
}

// RVA 0x10DE0; ?AllocCachedMem@APP_DATA@@QEAAPEAXK@Z; PDB internal.
[[nodiscard]] inline void* APP_DATA_AllocCachedMem(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10DE0U)));
    return target(self, p0);
}

// RVA 0x10F60; ?Get@?$RefCountMap@PEAG@@QEAAHPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_unsigned_short____Get(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x10F60U)));
    return target(self, p0);
}

// RVA 0x11200; ?GetTypeAttr@CTypeInfo2@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11200U)));
    return target(self, p0);
}

// RVA 0x11464; ?EnsureLayedOut@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_EnsureLayedOut(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x11464U)));
    return target(self, p0);
}

// RVA 0x114C0; ?Invoke@CTypeInfo2@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x114C0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x12644; ?ShieldActivated@@YAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_ShieldActivated() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12644U)));
    return target();
}

// RVA 0x12664; ?Mul@SafeBuffer@@QEAAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t SafeBuffer_Mul(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12664U)));
    return target(self, p0, p1);
}

// RVA 0x12C5C; ?Variant_ValidateBuffer@@YAXPEAKPEAEH@Z; PDB internal.
inline void global_Variant_ValidateBuffer(void* p0, void* p1, std::int32_t p2) {
    using Fn = void (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x12C5CU)));
    target(p0, p1, p2);
}

// RVA 0x14F88; ?SafeArray_ValidateBuffer@@YAXPEAKPEAEPEBUtagSAFEARRAY@@H@Z; PDB internal.
inline void global_SafeArray_ValidateBuffer(void* p0, void* p1, const void* p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, const void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x14F88U)));
    target(p0, p1, p2, p3);
}

// RVA 0x15820; ?SafeArray_ValidateVt@@YAXAEAVSafeBuffer@@GG@Z; PDB internal.
inline void global_SafeArray_ValidateVt(void* p0, std::uint16_t p1, std::uint16_t p2) {
    using Fn = void (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x15820U)));
    target(p0, p1, p2);
}

// RVA 0x16510; ?RecordClear@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordClear(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16510U)));
    return target(self, p0);
}

// RVA 0x165A0; ?FieldClear@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_FieldClear(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x165A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x16E7C; ?_SafeArrayReleaseDescriptor@@YAXPEAUtagSAFEARRAY@@_NK@Z; PDB internal.
inline void global__SafeArrayReleaseDescriptor(void* p0, bool p1, std::uint32_t p2) {
    using Fn = void (*)(void*, bool, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16E7CU)));
    target(p0, p1, p2);
}

// RVA 0x16F30; ?_SafeArrayDestroy@@YAJPEAUtagSAFEARRAY@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__SafeArrayDestroy(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x16F30U)));
    return target(p0, p1);
}

// RVA 0x17BD8; ?Decrement@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17BD8U)));
    return target(self, p0);
}

// RVA 0x17CBC; ?_SafeArrayReleaseData@@YAXPEAX_NK@Z; PDB internal.
inline void global__SafeArrayReleaseData(void* p0, bool p1, std::uint32_t p2) {
    using Fn = void (*)(void*, bool, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17CBCU)));
    target(p0, p1, p2);
}

// RVA 0x17D70; ?_SafeArrayDestroyData@@YAJPEAUtagSAFEARRAY@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global__SafeArrayDestroyData(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x17D70U)));
    return target(p0, p1);
}

// RVA 0x18098; ?Decrement@?$RefCountMap@PEAX@@QEAAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18098U)));
    return target(self, p0);
}

// RVA 0x1817C; ?Get@?$RefCountMap@PEAX@@QEAAHPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Get(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1817CU)));
    return target(self, p0);
}

// RVA 0x18250; ?ReleaseResources@@YAXPEAUtagSAFEARRAY@@PEAXKGK@Z; PDB internal.
inline void global_ReleaseResources(void* p0, void* p1, std::uint32_t p2, std::uint16_t p3, std::uint32_t p4) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint16_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18250U)));
    target(p0, p1, p2, p3, p4);
}

// RVA 0x185D0; ?Decrement@?$RefCountMap@PEAG@@QEAAHPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_unsigned_short____Decrement(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x185D0U)));
    return target(self, p0);
}

// RVA 0x186D0; ?FreeCachedMem@APP_DATA@@QEAAXPEAXK@Z; PDB internal.
inline void APP_DATA_FreeCachedMem(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x186D0U)));
    target(self, p0, p1);
}

// RVA 0x187D0; ?_SafeArrayFreeData@@YAXPEAX@Z; PDB internal.
inline void global__SafeArrayFreeData(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x187D0U)));
    target(p0);
}

// RVA 0x18840; ?Get@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Get(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18840U)));
    return target(self, p0);
}

// RVA 0x188D0; ?ReleaseVarDesc@CTypeInfo2@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x188D0U)));
    target(self, p0);
}

// RVA 0x18B70; ?Unload@ElemInfoTable@@QEAAXXZ; PDB internal.
inline void ElemInfoTable_Unload(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18B70U)));
    target(self);
}

// RVA 0x18DCC; ?Destroy@CTypeInfo2@@QEAAXXZ; PDB internal.
inline void CTypeInfo2_Destroy(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18DCCU)));
    target(self);
}

// RVA 0x18F00; ?ReleaseTLibAttr@CTypeLib2@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void CTypeLib2_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x18F00U)));
    target(self, p0);
}

// RVA 0x190C0; ?Release@CRecordInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CRecordInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x190C0U)));
    return target(self);
}

// RVA 0x19290; ?TypeLibUnloaded@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@@Z; PDB internal.
inline void OLE_TYPEMGR_TypeLibUnloaded(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19290U)));
    target(self, p0);
}

// RVA 0x19330; ?ReleaseFuncDesc@CTypeInfo2@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19330U)));
    target(self, p0);
}

// RVA 0x193B0; ?ReleaseTdesc@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ReleaseTdesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x193B0U)));
    return target(self, p0);
}

// RVA 0x19460; ?Release@FileLockBytesMemory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytesMemory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19460U)));
    return target(self);
}

// RVA 0x1949C; ?UninitLoadInfo@@YAXPEAULoadInfo@@@Z; PDB internal.
inline void global_UninitLoadInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1949CU)));
    target(p0);
}

// RVA 0x194D8; ??3@YAXPEAX@Z; PDB internal.
inline void global_operator_delete(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x194D8U)));
    target(p0);
}

// RVA 0x1960C; ?Lock@CCritSecLock@ATL@@QEAAXXZ; PDB internal.
inline void CCritSecLock_Lock(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1960CU)));
    target(self);
}

// RVA 0x19640; ?ReleaseProcessData@@YAXXZ; PDB internal.
inline void global_ReleaseProcessData() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19640U)));
    target();
}

// RVA 0x19714; ?InitNumInfo@@YAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InitNumInfo(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19714U)));
    return target(p0);
}

// RVA 0x197DC; ?InitProcessData@@YAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_InitProcessData() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x197DCU)));
    return target();
}

// RVA 0x19C6C; ?InitDateInfo@@YAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InitDateInfo(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x19C6CU)));
    return target(p0);
}

// RVA 0x1A520; ?CopyTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAVCRecordInfo@@1H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CopyTypeDesc(void* p0, void* p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A520U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x1A7AC; ?Lookup@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* HashTable_Lookup(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A7ACU)));
    return target(self, p0);
}

// RVA 0x1A964; ?Remove@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* HashTable_Remove(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1A964U)));
    return target(self, p0);
}

// RVA 0x1AA20; ?OaGetEnv@@YAPEADPEBD@Z; PDB internal.
[[nodiscard]] inline void* global_OaGetEnv(const void* p0) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AA20U)));
    return target(p0);
}

// RVA 0x1AA90; ?RecordCopy@CRecordInfo@@UEAAJPEAX0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordCopy(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AA90U)));
    return target(self, p0, p1);
}

// RVA 0x1ABB0; ?FieldCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK1@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_FieldCopy(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1ABB0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1AE30; ?ActualSize@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ActualSize(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1AE30U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1B050; ?GetRefRecordInfo@CRecordInfo@@UEAAJKPEAPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetRefRecordInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B050U)));
    return target(self, p0, p1);
}

// RVA 0x1B0BC; ?IsEnum@@YAHPEAUITypeInfo@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsEnum(void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B0BCU)));
    return target(p0, p1);
}

// RVA 0x1B1B0; ?Unadvise@GEN_CONNECTIONPOINT@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_Unadvise(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B1B0U)));
    return target(self, p0);
}

// RVA 0x1B270; ?GetHRefOfRecordInfo@CRecordInfo@@UEAAJPEAUIRecordInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetHRefOfRecordInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B270U)));
    return target(self, p0, p1);
}

// RVA 0x1B2E0; ?Advise@GEN_CONNECTIONPOINT@@UEAAJPEAUIUnknown@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_Advise(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B2E0U)));
    return target(self, p0, p1);
}

// RVA 0x1B57C; ?GrowByOne@?$LinearCookieSegManager@$0BN@@@AEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__GrowByOne(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B57CU)));
    return target(self);
}

// RVA 0x1B5E8; ?GrowByChunk@?$LinearCookieSegManager@$0BN@@@AEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__GrowByChunk(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B5E8U)));
    return target(self);
}

// RVA 0x1B6BC; ?Release@CDateInfo@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDateInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B6BCU)));
    return target(self);
}

// RVA 0x1B720; ?Release@GEN_CONNECTIONPOINT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CONNECTIONPOINT_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1B720U)));
    return target(self);
}

// RVA 0x1BD0C; ?FFileExists@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FFileExists(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1BD0CU)));
    return target(p0);
}

// RVA 0x1CDD0; ?FExistsRegisteredTypelib@@YAHPEAUHKEY__@@PEBGPEAPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FExistsRegisteredTypelib(void* p0, const void* p1, const void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CDD0U)));
    return target(p0, p1, p2);
}

// RVA 0x1CEBC; ?GetTypeLibPathFromRegistry@@YAJPEBGGGKHKPEAG11@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeLibPathFromRegistry(const void* p0, std::uint16_t p1, std::uint16_t p2, std::uint32_t p3, std::int32_t p4, std::uint32_t p5, void* p6, void* p7, void* p8) {
    using Fn = std::int32_t (*)(const void*, std::uint16_t, std::uint16_t, std::uint32_t, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1CEBCU)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x1D110; ?OpenTypeLibKey@@YAJPEBGGGHPEAUTLIBKEY@@PEAG2@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenTypeLibKey(const void* p0, std::uint16_t p1, std::uint16_t p2, std::int32_t p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(const void*, std::uint16_t, std::uint16_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D110U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x1D414; ?GetBestLcidMatch@@YAJPEAUHKEY__@@KPEAKPEAPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetBestLcidMatch(void* p0, std::uint32_t p1, void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D414U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x1D4EC; ?InternalRelease@?$ComPtr@UIPackagedComProxyStubCatalogInternal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_IPackagedComProxyStubCatalogInternal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D4ECU)));
    return target(self);
}

// RVA 0x1D4EC; ?InternalRelease@?$ComPtr@UITypeInfo@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_ITypeInfo__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D4ECU)));
    return target(self);
}

// RVA 0x1D4EC; ?InternalRelease@?$ComPtr@UITypeLibCatalogInternal@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_ITypeLibCatalogInternal__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D4ECU)));
    return target(self);
}

// RVA 0x1D520; ?Invoke@CUnivStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CUnivStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D520U)));
    return target(self, p0, p1);
}

// RVA 0x1D7B0; ?CreateStub@CPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_CreateStub(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1D7B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x1DB30; ?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DB30U)));
    return target(self, p0);
}

// RVA 0x1DBB0; ?CreateProxy@CPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_CreateProxy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DBB0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x1DE94; ?ProxyStubCLSIDOfInterface@@YAJAEBU_GUID@@PEAU1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ProxyStubCLSIDOfInterface(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1DE94U)));
    return target(p0, p1);
}

// RVA 0x1E178; ?GetTypeInfoOfIID@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfIID(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E178U)));
    return target(p0, p1);
}

// RVA 0x1E1CC; ?GetTypeInfoOfIIDFwd@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfIIDFwd(const void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E1CCU)));
    return target(p0, p1, p2);
}

// RVA 0x1E8A8; ?MapIIDToFusionTypeInfo@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_MapIIDToFusionTypeInfo(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1E8A8U)));
    return target(p0, p1);
}

// RVA 0x1EA74; ?SzLibIdOfIID@@YAJAEBU_GUID@@PEAGJ11PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SzLibIdOfIID(const void* p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EA74U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x1EC40; ?Connect@CProxyWrapper@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxyWrapper_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1EC40U)));
    return target(self, p0);
}

// RVA 0x1F0A0; ?SuspendImpersonate@@YAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SuspendImpersonate(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F0A0U)));
    return target(p0);
}

// RVA 0x1F120; ?ResumeImpersonate@@YAXPEAX@Z; PDB internal.
inline void global_ResumeImpersonate(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F120U)));
    target(p0);
}

// RVA 0x1F15C; ?CalculateHklmOnlyClassicCOMCatalogGlobalOptionStatus@@YAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t global_CalculateHklmOnlyClassicCOMCatalogGlobalOptionStatus() {
    using Fn = std::int32_t (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F15CU)));
    return target();
}

// RVA 0x1F234; ?IsUserHiveOK@@YAJPEAXPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUserHiveOK(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F234U)));
    return target(p0, p1);
}

// RVA 0x1F3A4; ?FIsLCID@@YAHPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FIsLCID(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F3A4U)));
    return target(p0);
}

// RVA 0x1F944; ?RegOpenOtherKeyExW@@YAJPEAUHKEY__@@PEBGKKPEAPEAU1@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RegOpenOtherKeyExW(void* p0, const void* p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x1F944U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x2041C; ?LookupRefdTypeLib@OLE_TYPEMGR@@QEAAPEAUITypeLib@@PEAUREFLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline void* OLE_TYPEMGR_LookupRefdTypeLib(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2041CU)));
    return target(self, p0);
}

// RVA 0x204D8; ?BstrOfHname@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BstrOfHname(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x204D8U)));
    return target(self, p0, p1);
}

// RVA 0x20520; ?GetNames@CTypeInfo2@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20520U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x205E0; ?GetNamesInternal@CTypeInfo2@@QEAAJJPEAPEAGIPEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetNamesInternal(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x205E0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x208C0; ?GetImplTypeFlags@CTypeInfo2@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x208C0U)));
    return target(self, p0, p1);
}

// RVA 0x20980; ?GetFuncDesc@CTypeInfo2@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20980U)));
    return target(self, p0, p1);
}

// RVA 0x20A20; ?GetFuncDescInternal@CTypeInfo2@@QEAAJIPEAPEAUtagFUNCDESC@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncDescInternal(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20A20U)));
    return target(self, p0, p1, p2);
}

// RVA 0x20DFC; ?EnsureInfoBasesReadable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_EnsureInfoBasesReadable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20DFCU)));
    return target(self);
}

// RVA 0x20E18; ?GetTypeInfoOfInfoRef@CTypeLib2@@QEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfInfoRef(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x20E18U)));
    return target(self, p0, p1);
}

// RVA 0x214D4; ?GetIDsOfNamesHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@KPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNamesHnameBase(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x214D4U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x215A0; ?GetTypeInfoOfGuid@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x215A0U)));
    return target(self, p0, p1);
}

// RVA 0x2170C; ?GetBaseTypeInfo@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAPEAUITypeInfo@@PEAPEAV1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetBaseTypeInfo(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2170CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x21830; ?GetRefTypeInfo@CTypeInfo2@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21830U)));
    return target(self, p0, p1);
}

// RVA 0x21B78; ?GetTypeInfoOfInfoDef@CTypeLib2@@QEAAJKPEAPEAVCTypeInfo2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoOfInfoDef(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21B78U)));
    return target(self, p0, p1);
}

// RVA 0x21D28; ?InternalAddRef@CTypeInfo2@@QEAAXXZ; PDB internal.
inline void CTypeInfo2_InternalAddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21D28U)));
    target(self);
}

// RVA 0x21D90; ?MakeDual@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_MakeDual(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21D90U)));
    return target(self, p0);
}

// RVA 0x21E60; ?Release@CTypeInfo2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeInfo2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21E60U)));
    return target(self);
}

// RVA 0x21ED0; ?GetIDsOfNames@CTypeInfo2@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21ED0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x21F50; ?BstrFromRgbData@@YAJPEAEKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_BstrFromRgbData(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x21F50U)));
    return target(p0, p1, p2);
}

// RVA 0x2208C; ?ReadGuids@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadGuids(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2208CU)));
    return target(self);
}

// RVA 0x220D0; ?GetVarDesc@CTypeInfo2@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x220D0U)));
    return target(self, p0, p1);
}

// RVA 0x222F0; ?ReadHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_ReadHeader(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x222F0U)));
    return target(self, p0);
}

// RVA 0x223A0; ?Unload@HEAP@@QEAAXXZ; PDB internal.
inline void HEAP_Unload(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x223A0U)));
    target(self);
}

// RVA 0x23024; ?ReadTypeDescrs@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadTypeDescrs(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23024U)));
    return target(self);
}

// RVA 0x23060; ?ReadBytes@CTypeLib2@@QEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadBytes(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23060U)));
    return target(self, p0, p1);
}

// RVA 0x230CC; ?GetIDsOfNamesHname@CTypeInfo2@@QEAAJKPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetIDsOfNamesHname(void* self, std::uint32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x230CCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x235C0; ?ReadNames@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadNames(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x235C0U)));
    return target(self);
}

// RVA 0x23600; ?GetDocumentation@CTypeInfo2@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23600U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x23BE0; ?Map32To64@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Map32To64(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x23BE0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x25500; ?EnsureTypeDescrsReadable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_EnsureTypeDescrsReadable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25500U)));
    return target(self);
}

// RVA 0x25668; ?ReadHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_ReadHeap(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25668U)));
    return target(self, p0);
}

// RVA 0x257F0; ?Read@ElemInfoTable@@QEAAJPEAVCTypeLib2@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_Read(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x257F0U)));
    return target(self, p0, p1);
}

// RVA 0x25BA0; ?AllocChunk2@HEAP@@AEAAJPEAKKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_AllocChunk2(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25BA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x25EF0; ?GetInvokeArgs@CTypeInfo2@@QEAAJPEAUtagFuncDescr@@PEAVInfoDef@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetInvokeArgs(void* self, void* p0, void* p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t, void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x25EF0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x27800; ?Release@CTypeLib2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27800U)));
    return target(self);
}

// RVA 0x278B0; ?InterlockedDecRefCnt@@YAHPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InterlockedDecRefCnt(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x278B0U)));
    return target(p0, p1);
}

// RVA 0x27A3C; ?IsBad64BitLayout@ElemInfoTable@@QEAAHPEAVInfoDef@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_IsBad64BitLayout(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27A3CU)));
    return target(self, p0);
}

// RVA 0x27AF4; ?MarkAllForReLayout@CTypeLib2@@AEAAXXZ; PDB internal.
inline void CTypeLib2_MarkAllForReLayout(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x27AF4U)));
    target(self);
}

// RVA 0x28020; ?ReleaseOutParamResources@@YAJPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ReleaseOutParamResources(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28020U)));
    return target(p0);
}

// RVA 0x282C0; ?Map64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Map64To32(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x282C0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x28B60; ?UnMap64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_UnMap64To32(void* self, void* p0, void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x28B60U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x290FC; ?InterlockedRestoreRefCnt@@YAHPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InterlockedRestoreRefCnt(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x290FCU)));
    return target(p0, p1);
}

// RVA 0x29210; ?IsInfoDef@@YAHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsInfoDef(std::uint32_t p0) {
    using Fn = std::int32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29210U)));
    return target(p0);
}

// RVA 0x29230; ?SaveAllChanges@CTypeLib2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SaveAllChanges(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29230U)));
    return target(self);
}

// RVA 0x297B8; ?Write@ElemInfoTable32Bit@@QEAAJPEAVCTypeLib2@@PEAVElemInfoTable@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable32Bit_Write(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x297B8U)));
    return target(self, p0, p1);
}

// RVA 0x29B1C; ?WriteBytes@CTypeLib2@@QEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteBytes(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29B1CU)));
    return target(self, p0, p1);
}

// RVA 0x29B88; ?OpenFileLockBytes@@YAJHPEAGPEAPEAUILockBytes@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_OpenFileLockBytes(std::int32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29B88U)));
    return target(p0, p1, p2);
}

// RVA 0x29CDC; ?CreateFileLockBytesOnHFILE@@YAJHHKKPEAPEAXPEAPEAUILockBytes@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CreateFileLockBytesOnHFILE(std::int32_t p0, std::int32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x29CDCU)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x2A910; ?BRECORD_ValidateBuffer@@YAXPEAKPEAEIH@Z; PDB internal.
inline void global_BRECORD_ValidateBuffer(void* p0, void* p1, std::uint32_t p2, std::int32_t p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2A910U)));
    target(p0, p1, p2, p3);
}

// RVA 0x2B6E0; ?SafeArrayElementSizeFeatures@@YAJGPEAG0PEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeArrayElementSizeFeatures(std::uint16_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2B6E0U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x2BA60; ?SafeArraySize3@@YAKGKPEAUtagSAFEARRAYBOUND@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_SafeArraySize3(std::uint16_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(std::uint16_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BA60U)));
    return target(p0, p1, p2);
}

// RVA 0x2BB08; ?ReleaseAppData@@YAXXZ; PDB internal.
inline void global_ReleaseAppData() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BB08U)));
    target();
}

// RVA 0x2BC70; ?FlushMemCache@APP_DATA@@QEAAXXZ; PDB internal.
inline void APP_DATA_FlushMemCache(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BC70U)));
    target(self);
}

// RVA 0x2BD04; ?Release@OLE_TYPEMGR@@QEAAXXZ; PDB internal.
inline void OLE_TYPEMGR_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2BD04U)));
    target(self);
}

// RVA 0x2C5C8; ?ScaleResult@@YAHPEAKHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ScaleResult(void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2C5C8U)));
    return target(p0, p1, p2);
}

// RVA 0x2CC10; ?AddChunkToFreeList@HEAP@@AEAAXKK@Z; PDB internal.
inline void HEAP_AddChunkToFreeList(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2CC10U)));
    target(self, p0, p1);
}

// RVA 0x2D0A8; ?GetFuncIndexOfMemidInvkind@ElemInfoTable@@QEAAJJIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetFuncIndexOfMemidInvkind(void* self, std::int32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D0A8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2D1B0; ?GetDocumentation@CTypeLib2@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D1B0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2D3F0; ?GetDocumentation2@CTypeLib2@@UEAAJHKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D3F0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2D4C0; ?GetDocumentation2@CTypeInfo2@@UEAAJJKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D4C0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x2D750; ?IndexOfMemid@ElemInfoTable@@QEAAIJI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ElemInfoTable_IndexOfMemid(void* self, std::int32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D750U)));
    return target(self, p0, p1);
}

// RVA 0x2D78C; ?GetDocumentation2Helper@CTypeLib2@@QEAAJKKKKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetDocumentation2Helper(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2D78CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x2DB88; ?BstrOfHstring@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BstrOfHstring(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DB88U)));
    return target(self, p0, p1);
}

// RVA 0x2DBF0; ?GetHelpFile@CTypeLib2@@QEAAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetHelpFile(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DBF0U)));
    return target(self, p0, p1);
}

// RVA 0x2DD9C; ?EnsureStringsReadable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_EnsureStringsReadable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2DD9CU)));
    return target(self);
}

// RVA 0x2E020; ?SetVersion@CTypeLib2@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E020U)));
    return target(self, p0, p1);
}

// RVA 0x2E170; ?ConstDataFromVariant@CTypeLib2@@QEAAJPEAUtagVARIANT@@PEATHCONST@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ConstDataFromVariant(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E170U)));
    return target(self, p0, p1);
}

// RVA 0x2E47C; ?GetPtlibStdole2@CTypeLib2@@QEAAJPEAPEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetPtlibStdole2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E47CU)));
    return target(self, p0);
}

// RVA 0x2E50C; ?GetPathOfLoadedTypelib@OLE_TYPEMGR@@QEAAPEBGPEAUITypeLib@@H@Z; PDB internal.
[[nodiscard]] inline const void* OLE_TYPEMGR_GetPathOfLoadedTypelib(void* self, void* p0, std::int32_t p1) {
    using Fn = const void* (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E50CU)));
    return target(self, p0, p1);
}

// RVA 0x2E5C0; ?SetImplTypeFlags@CTypeInfo2@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E5C0U)));
    return target(self, p0, p1);
}

// RVA 0x2E678; ?RefLibAttrOfLoadedTypeLib@OLE_TYPEMGR@@QEAAPEAUREFLIBATTR@@PEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline void* OLE_TYPEMGR_RefLibAttrOfLoadedTypeLib(void* self, void* p0) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E678U)));
    return target(self, p0);
}

// RVA 0x2E6C0; ?SetTypeFlags@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E6C0U)));
    return target(self, p0);
}

// RVA 0x2E860; ?SetGuid@CTypeLib2@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E860U)));
    return target(self, p0);
}

// RVA 0x2E8AC; ?AllocGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_AllocGuidEntry(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E8ACU)));
    return target(self, p0, p1, p2);
}

// RVA 0x2E9FC; ?LookupGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_LookupGuidEntry(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2E9FCU)));
    return target(self, p0, p1);
}

// RVA 0x2EA98; ?SetGuidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@AEBU_GUID@@@Z; PDB internal.
inline void OLE_TYPEMGR_SetGuidOfLoadedTypelib(void* self, void* p0, const void* p1) {
    using Fn = void (*)(void*, void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EA98U)));
    target(self, p0, p1);
}

// RVA 0x2EB10; ?SetFuncHelpContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EB10U)));
    return target(self, p0, p1);
}

// RVA 0x2EC18; ?AddVarDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EC18U)));
    return target(self, p0, p1);
}

// RVA 0x2ECA0; ?AddElemDescr@ElemInfoTable@@QEAAJIGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddElemDescr(void* self, std::uint32_t p0, std::uint16_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2ECA0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x2EDD0; ?AddFuncDescr@ElemInfoTable@@QEAAJIGHPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_AddFuncDescr(void* self, std::uint32_t p0, std::uint16_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EDD0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2EF40; ?AddVarDesc@CTypeInfo2@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2EF40U)));
    return target(self, p0, p1);
}

// RVA 0x2F168; ?CreateInfoRef@CTypeLib2@@QEAAJPEAUITypeLib@@PEAUITypeInfo@@IPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_CreateInfoRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F168U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x2F610; ?AddRefTypeInfo@CTypeInfo2@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F610U)));
    return target(self, p0, p1);
}

// RVA 0x2F720; ?AddFuncDesc@CTypeInfo2@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2F720U)));
    return target(self, p0, p1);
}

// RVA 0x2FCD8; ?TypeDescrFromTYPEDESC@CTypeInfo2@@QEAAJPEAUtagTYPEDESC@@PEATHTYPE@@PEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_TypeDescrFromTYPEDESC(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x2FCD8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x305E8; ?BindHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@HPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindHnameBase(void* self, void* p0, std::int32_t p1, void* p2, std::uint32_t p3, std::uint32_t p4, std::uint16_t p5, std::int32_t p6, void* p7, void* p8, void* p9) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::uint32_t, std::uint32_t, std::uint16_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x305E8U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
}

// RVA 0x30820; ?Bind@CTypeLib2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30820U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x30DB0; ?Bind@CTypeInfo2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30DB0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x30E40; ?SetFuncAndParamNames@CTypeInfo2@@UEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x30E40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x31104; ?IndexOfName@ElemInfoTable@@QEAAIKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t ElemInfoTable_IndexOfName(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31104U)));
    return target(self, p0, p1);
}

// RVA 0x3113C; ?BindHname@CTypeInfo2@@QEAAJPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindHname(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, std::uint16_t p3, std::int32_t p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, std::uint16_t, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3113CU)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x314AC; ?HnameOfStrW@CTypeLib2@@QEAAJPEAGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HnameOfStrW(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x314ACU)));
    return target(self, p0, p1);
}

// RVA 0x3165C; ?HnameOfStrWIfExists@CTypeLib2@@QEAAJPEAGKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HnameOfStrWIfExists(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3165CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x316F8; ?HnameOfStrAIfExistsWithHashVal@CTypeLib2@@QEAAKPEADKPEAI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_HnameOfStrAIfExistsWithHashVal(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x316F8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x319EC; ?IsDBCS@@YAHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsDBCS(std::uint32_t p0) {
    using Fn = std::int32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x319ECU)));
    return target(p0);
}

// RVA 0x31A14; ?HnameOfBucket@CTypeLib2@@AEBAKPEADII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_HnameOfBucket(const void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::uint32_t (*)(const void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31A14U)));
    return target(self, p0, p1, p2);
}

// RVA 0x31B08; ?DeleteMemberName@CTypeLib2@@QEAAXK@Z; PDB internal.
inline void CTypeLib2_DeleteMemberName(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31B08U)));
    target(self, p0);
}

// RVA 0x31B34; ?UpdateInfoDefOfName@CTypeInfo2@@QEAAXK@Z; PDB internal.
inline void CTypeInfo2_UpdateInfoDefOfName(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31B34U)));
    target(self, p0);
}

// RVA 0x31BE4; ?GetFuncIndexOfElemInvkind@ElemInfoTable@@QEAAJIIHPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetFuncIndexOfElemInvkind(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31BE4U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x31CD0; ?QueryInterface@CTypeInfo2@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31CD0U)));
    return target(self, p0, p1);
}

// RVA 0x31FC0; ?AddRef@CTypeInfo2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeInfo2_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x31FC0U)));
    return target(self);
}

// RVA 0x32030; ?IsName@CTypeLib2@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32030U)));
    return target(self, p0, p1, p2);
}

// RVA 0x321EC; ?IsNameHname@CTypeInfo2@@QEAAJPEAGKKHPEAPEAUNameEntry@@PEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_IsNameHname(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, std::int32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, std::int32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x321ECU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x323F0; ?BindType@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x323F0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x32750; ?GetTypeComp@CTypeInfo2@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32750U)));
    return target(self, p0);
}

// RVA 0x32790; ?SetVarName@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32790U)));
    return target(self, p0, p1);
}

// RVA 0x328AC; ?SetTypeInfoName@CTypeInfo2@@QEAAXPEAVInfoDef@@KPEAUNameEntry@@@Z; PDB internal.
inline void CTypeInfo2_SetTypeInfoName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x328ACU)));
    target(self, p0, p1, p2);
}

// RVA 0x328F8; ?AllocCTypeInfo2@CTypeLib2@@QEAAJPEAPEAVCTypeInfo2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_AllocCTypeInfo2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x328F8U)));
    return target(self, p0);
}

// RVA 0x32958; ?ReleaseDesc@@YAXPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
inline void global_ReleaseDesc(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32958U)));
    target(p0, p1, p2);
}

// RVA 0x32994; ?AllocVardescPredeclared@CTypeInfo2@@QEAAJPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AllocVardescPredeclared(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32994U)));
    return target(self, p0);
}

// RVA 0x32A20; ?AddImplType@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32A20U)));
    return target(self, p0, p1);
}

// RVA 0x32D00; ?SetGuid@CTypeInfo2@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32D00U)));
    return target(self, p0);
}

// RVA 0x32E00; ?SetLcid@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetLcid(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x32E00U)));
    return target(self, p0);
}

// RVA 0x33138; ?InitGuidTable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_InitGuidTable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33138U)));
    return target(self);
}

// RVA 0x331BC; ?InitNameTable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_InitNameTable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x331BCU)));
    return target(self);
}

// RVA 0x33248; ?Create@GDTINFO_CP@@SAPEAV1@XZ; PDB internal.
[[nodiscard]] inline void* GDTINFO_CP_Create() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33248U)));
    return target();
}

// RVA 0x332C0; ?Invoke@CDispTypeInfo@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x332C0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x33580; ?GetInvokeArgs@CDispTypeInfo@@AEAAJPEAUtagMETHODDATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagINVOKEARGS@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetInvokeArgs(void* self, void* p0, std::uint16_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33580U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x337B4; ?ReleaseInvokeArgs@CDispTypeInfo@@AEAAXPEAUtagINVOKEARGS@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseInvokeArgs(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x337B4U)));
    target(self, p0);
}

// RVA 0x33BF4; ?AllocInvokeArgs@CDispTypeInfo@@AEAAJIPEAPEAUtagINVOKEARGS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_AllocInvokeArgs(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x33BF4U)));
    return target(self, p0, p1);
}

// RVA 0x344E0; ?GetOffsetOfResource@@YAJHPEADHPEAU_IMAGE_DOS_HEADER@@PEAJ2@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetOffsetOfResource(std::int32_t p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(std::int32_t, void*, std::int32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x344E0U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x349A8; ?GetRsrcDirEntry@@YAJHKPEAGKPEAU_IMAGE_RESOURCE_DIRECTORY_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRsrcDirEntry(std::int32_t p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(std::int32_t, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x349A8U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x34D4C; ??$Read@I@SafeBuffer@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t SafeBuffer_Read_unsigned_int(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x34D4CU)));
    return target(self);
}

// RVA 0x357F4; ?Layout@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUITypeInfo@@G@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_Layout(void* self, void* p0, void* p1, std::uint16_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x357F4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x35C00; ?VerifyPropFuncs@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUtagFuncDescr@@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_VerifyPropFuncs(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35C00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x35EE4; ?SafeArray_RetrieveRecordSize@@YAIPEAKAEAVSafeBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_SafeArray_RetrieveRecordSize(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::uint32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35EE4U)));
    return target(p0, p1, p2);
}

// RVA 0x35FF0; ?_Confirm@SafeBuffer@@QEAAXH@Z; PDB internal.
inline void SafeBuffer__Confirm(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x35FF0U)));
    target(self, p0);
}

// RVA 0x36014; ?Increment@SafeBuffer@@QEAAXI@Z; PDB internal.
inline void SafeBuffer_Increment(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36014U)));
    target(self, p0);
}

// RVA 0x36170; ?QueryInterface@CPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSFactory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36170U)));
    return target(self, p0, p1);
}

// RVA 0x36280; ?DecFixInt@@YAKPEAUtagDEC@@0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_DecFixInt(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36280U)));
    return target(p0, p1);
}

// RVA 0x3645C; ?Div96By32@@YAKPEAKK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_Div96By32(void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3645CU)));
    return target(p0, p1);
}

// RVA 0x36894; ?ULongAdd_RpcRaiseIfFailed@@YAXKKPEAK@Z; PDB internal.
inline void global_ULongAdd_RpcRaiseIfFailed(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36894U)));
    target(p0, p1, p2);
}

// RVA 0x368C4; ?Safe_Length_Align@@YAXAEAKH@Z; PDB internal.
inline void global_Safe_Length_Align(void* p0, std::int32_t p1) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x368C4U)));
    target(p0, p1);
}

// RVA 0x368FC; ??$Read@G@SafeBuffer@@QEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t SafeBuffer_Read_unsigned_short(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x368FCU)));
    return target(self);
}

// RVA 0x36CF8; ?ULongMult_RpcRaiseIfFailed@@YAXKKPEAK@Z; PDB internal.
inline void global_ULongMult_RpcRaiseIfFailed(std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = void (*)(std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36CF8U)));
    target(p0, p1, p2);
}

// RVA 0x36D6C; ?HrRead@@YAJHPEAXI@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HrRead(std::int32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(std::int32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36D6CU)));
    return target(p0, p1, p2);
}

// RVA 0x36DA0; ?GetLibAttr@CTypeLib2@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36DA0U)));
    return target(self, p0);
}

// RVA 0x36ED0; ?QueryInterface@CProxyWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxyWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36ED0U)));
    return target(self, p0, p1);
}

// RVA 0x36F80; ?PGuid@CTypeLib2@@QEAAPEBU_GUID@@K@Z; PDB internal.
[[nodiscard]] inline const void* CTypeLib2_PGuid(void* self, std::uint32_t p0) {
    using Fn = const void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x36F80U)));
    return target(self, p0);
}

// RVA 0x3757C; ?MapDBChar@@YAGGK@Z; PDB internal.
[[nodiscard]] inline std::uint16_t global_MapDBChar(std::uint16_t p0, std::uint32_t p1) {
    using Fn = std::uint16_t (*)(std::uint16_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3757CU)));
    return target(p0, p1);
}

// RVA 0x37620; ?Release@CProxyWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CProxyWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37620U)));
    return target(self);
}

// RVA 0x37820; ?HrSeek@@YAJHJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HrSeek(std::int32_t p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37820U)));
    return target(p0, p1, p2);
}

// RVA 0x37850; ?Disconnect@CProxyWrapper@@UEAAXXZ; PDB internal.
inline void CProxyWrapper_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37850U)));
    target(self);
}

// RVA 0x378B0; ?AddRef@CTypeLib2@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x378B0U)));
    return target(self);
}

// RVA 0x379C0; ?Release@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x379C0U)));
    return target(self);
}

// RVA 0x37A00; ?Invoke@CStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37A00U)));
    return target(self, p0, p1);
}

// RVA 0x37CA0; ?EmptyTheList@InfodefOffsetsPatched@@QEAAXXZ; PDB internal.
inline void InfodefOffsetsPatched_EmptyTheList(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37CA0U)));
    target(self);
}

// RVA 0x37CD0; ?IsLegalInvokeFlags@@YAHG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsLegalInvokeFlags(std::uint16_t p0) {
    using Fn = std::int32_t (*)(std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37CD0U)));
    return target(p0);
}

// RVA 0x37CF4; ?VerifyIsExeOrTlb@@YAJPEAULoadInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VerifyIsExeOrTlb(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37CF4U)));
    return target(p0);
}

// RVA 0x37DF4; ?ErrOpen@@YAJPEBGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ErrOpen(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37DF4U)));
    return target(p0, p1);
}

// RVA 0x37F1C; ?TiperrOfOFErr@@YAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TiperrOfOFErr(std::uint32_t p0) {
    using Fn = std::int32_t (*)(std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x37F1CU)));
    return target(p0);
}

// RVA 0x3804C; ?HrCurPos@@YAJHPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_HrCurPos(std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3804CU)));
    return target(p0, p1);
}

// RVA 0x38090; ?Disconnect@CStubWrapper@@UEAAXXZ; PDB internal.
inline void CStubWrapper_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38090U)));
    target(self);
}

// RVA 0x380EC; ?SplitResID@@YAJPEAGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SplitResID(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x380ECU)));
    return target(p0, p1);
}

// RVA 0x38150; ?LookupVarDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_LookupVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38150U)));
    return target(self, p0, p1);
}

// RVA 0x382DC; ?IsTypesCLSID@@YAHAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsTypesCLSID(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x382DCU)));
    return target(p0);
}

// RVA 0x38344; ?IsAutomationCLSID@@YAHAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsAutomationCLSID(const void* p0) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38344U)));
    return target(p0);
}

// RVA 0x38430; ?QueryInterface@CStubRecordInfoCF@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38430U)));
    return target(self, p0, p1);
}

// RVA 0x38480; ?DeleteCTypeInfo2@CTypeLib2@@QEAAXPEAVCTypeInfo2@@@Z; PDB internal.
inline void CTypeLib2_DeleteCTypeInfo2(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x38480U)));
    target(self, p0);
}

// RVA 0x385E0; ?ReleaseTypeAttr@CTypeInfo2@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CTypeInfo2_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x385E0U)));
    target(self, p0);
}

// RVA 0x39684; ?Init@CNumInfo@@AEAAJKKPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CNumInfo_Init(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39684U)));
    return target(self, p0, p1, p2);
}

// RVA 0x39DE0; ?InvokeStubPreCheck@@YAJPEAUtagDISPPARAMS@@PEAPEAGKPEAPEAUtagVARIANT@@PEAPEAUtagEXCEPINFO@@PEAPEAIIPEAIPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InvokeStubPreCheck(void* p0, void* p1, std::uint32_t p2, void* p3, void* p4, void* p5, std::uint32_t p6, void* p7, void* p8) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39DE0U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x39F2C; ?InvokeStubPostCheck@@YAJJPEAUtagDISPPARAMS@@PEAUtagEXCEPINFO@@PEAGIPEAIPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_InvokeStubPostCheck(std::int32_t p0, void* p1, void* p2, void* p3, std::uint32_t p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(std::int32_t, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x39F2CU)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x3A410; ?GetRefTypeOfImplType@CTypeInfo2@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A410U)));
    return target(self, p0, p1);
}

// RVA 0x3A500; ?QueryInterface@CRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A500U)));
    return target(self, p0, p1);
}

// RVA 0x3A5E0; ?AddRef@CRecordInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CRecordInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3A5E0U)));
    return target(self);
}

// RVA 0x3AA70; ?QueryInterface@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AA70U)));
    return target(self, p0, p1);
}

// RVA 0x3ABB0; ?MakeWriteable@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_MakeWriteable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3ABB0U)));
    return target(self);
}

// RVA 0x3ADA4; ?LookupFuncDescr@ElemInfoTable@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_LookupFuncDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3ADA4U)));
    return target(self, p0, p1);
}

// RVA 0x3AE84; ?IntOfString@@YAJKPEAGPEAH1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IntOfString(std::uint32_t p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3AE84U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x3D02C; ?ParseFormatString@@YAJPEAGHPEAEHHHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ParseFormatString(void* p0, std::int32_t p1, void* p2, std::int32_t p3, std::int32_t p4, std::int32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::int32_t, std::int32_t, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3D02CU)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x3DE00; ?Invoke@CDispStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispStubWrapper_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3DE00U)));
    return target(self, p0, p1);
}

// RVA 0x3E1E0; ?GetGuid@CRecordInfo@@UEAAJPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetGuid(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E1E0U)));
    return target(self, p0);
}

// RVA 0x3E230; ?FindConnectionPoint@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAUIConnectionPoint@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_FindConnectionPoint(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E230U)));
    return target(self, p0, p1);
}

// RVA 0x3E298; ?CanPack@?$LinearCookieSegManager@$0BN@@@AEAAHAEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t LinearCookieSegManager_29__CanPack(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E298U)));
    return target(self, p0, p1);
}

// RVA 0x3E858; ?FastRegCreateSubKey@@YAJPEAUHKEY__@@PEBGPEAGHK@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegCreateSubKey(void* p0, const void* p1, void* p2, std::int32_t p3, std::uint32_t p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::int32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E858U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x3E8DC; ?FastRegCreateKey@@YAJPEAUHKEY__@@PEBGPEAPEAU1@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegCreateKey(void* p0, const void* p1, void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E8DCU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x3E99C; ?FastRegSetValueEx@@YAJPEAUHKEY__@@PEBGK1K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FastRegSetValueEx(void* p0, const void* p1, std::uint32_t p2, const void* p3, std::uint32_t p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3E99CU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x3EA80; ?GetContainingTypeLib@CTypeInfo2@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EA80U)));
    return target(self, p0, p1);
}

// RVA 0x3EB20; ?AddRef@CDispWrapper@CDispStubWrapper@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CDispWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EB20U)));
    return target(self);
}

// RVA 0x3EB20; ?AddRef@CPSFactory@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CPSFactory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EB20U)));
    return target(self);
}

// RVA 0x3EB20; ?AddRef@CStubRecordInfo@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EB20U)));
    return target(self);
}

// RVA 0x3EB20; ?AddRef@CStubRecordInfoCF@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfoCF_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EB20U)));
    return target(self);
}

// RVA 0x3EB20; ?Release@CPSFactory@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CPSFactory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EB20U)));
    return target(self);
}

// RVA 0x3EB20; ?Release@CStubRecordInfo@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EB20U)));
    return target(self);
}

// RVA 0x3EB20; ?Release@CStubRecordInfoCF@@UEAAKXZ; PE export.
[[nodiscard]] inline std::uint32_t CStubRecordInfoCF_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3EB20U)));
    return target(self);
}

// RVA 0x3FA3C; ?DoReleaseVarDesc@@YAXPEAUtagVARDESC@@@Z; PDB internal.
inline void global_DoReleaseVarDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FA3CU)));
    target(p0);
}

// RVA 0x3FA94; ?DoReleaseFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_DoReleaseFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FA94U)));
    target(p0);
}

// RVA 0x3FB30; ?DoReleaseDanglingParamDesc@@YAXPEAUtagPARAMDESC@@@Z; PDB internal.
inline void global_DoReleaseDanglingParamDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FB30U)));
    target(p0);
}

// RVA 0x3FB6C; ?DoReleaseDanglingTypeDesc@@YAXPEAUtagTYPEDESC@@@Z; PDB internal.
inline void global_DoReleaseDanglingTypeDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FB6CU)));
    target(p0);
}

// RVA 0x3FD70; ?Increment@?$RefCountMap@PEAG@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_unsigned_short____Increment(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FD70U)));
    return target(self, p0);
}

// RVA 0x3FF84; ?BeginInitialize@InitOnceHolder@@QEAA_NPEAT_RTL_RUN_ONCE@@@Z; PDB internal.
[[nodiscard]] inline bool InitOnceHolder_BeginInitialize(void* self, void* p0) {
    using Fn = bool (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x3FF84U)));
    return target(self, p0);
}

// RVA 0x40030; ?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40030U)));
    return target(self, p0, p1);
}

// RVA 0x40474; ?SecureFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_SecureFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x40474U)));
    target(p0);
}

// RVA 0x412F8; ?Init@CDateInfo@@AEAAJKKPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDateInfo_Init(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x412F8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x420E0; ?GetDateWindow@@YAJKPEAUtagDATEINFO@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetDateWindow(std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x420E0U)));
    return target(p0, p1, p2);
}

// RVA 0x423C8; ?SafeGetLocaleInfoPooled@@YAJPEAUtagDATEINFO@@KPEAPEAGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeGetLocaleInfoPooled(void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x423C8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x42540; ?SafeGetLocaleInfo@@YAJKKPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SafeGetLocaleInfo(std::uint32_t p0, std::uint32_t p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42540U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x426E0; ?GetSize@CRecordInfo@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetSize(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x426E0U)));
    return target(self, p0);
}

// RVA 0x426FC; ?AdjustElemDescrs@ElemInfoTable@@QEAAXKIH@Z; PDB internal.
inline void ElemInfoTable_AdjustElemDescrs(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x426FCU)));
    target(self, p0, p1, p2);
}

// RVA 0x428D0; ?GetTypeInfoType@CTypeLib2@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x428D0U)));
    return target(self, p0, p1);
}

// RVA 0x42930; ?AddRef@CDispTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispTypeInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42930; ?AddRef@COleAutomationPSFactory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t COleAutomationPSFactory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42930; ?AddRef@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42930; ?AddRef@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42930; ?AddRef@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42930; ?AddRef@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42930; ?AddRef@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42930; ?AddRef@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42930; ?AddRef@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42930; ?AddRef@FileLockBytes@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytes_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42930; ?AddRef@FileLockBytesMemory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytesMemory_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42930; ?AddRef@GEN_CONNECTIONPOINT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CONNECTIONPOINT_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42930; ?AddRef@GEN_CPCONTAINER@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CPCONTAINER_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42930; ?AddRef@GTLibStorage@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStorage_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42930; ?AddRef@GTLibStream@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStream_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42930U)));
    return target(self);
}

// RVA 0x42984; ?DpMul@@YAXAEAUDBLPREC@@0@Z; PDB internal.
inline void global_DpMul(void* p0, void* p1) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42984U)));
    target(p0, p1);
}

// RVA 0x42D00; ?InternalRelease@?$ComPtr@UITypeLib@@@WRL@Microsoft@@IEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t ComPtr_struct_ITypeLib__InternalRelease(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42D00U)));
    return target(self);
}

// RVA 0x42E9C; ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ; PDB internal.
[[nodiscard]] inline void* global_wil_details_GetNtDllModuleHandle() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42E9CU)));
    return target();
}

// RVA 0x42EE0; ?Release@GEN_CPCONTAINER@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GEN_CPCONTAINER_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42EE0U)));
    return target(self);
}

// RVA 0x42FE0; ?SecureElemDesc@@YAXPEAUtagELEMDESC@@@Z; PDB internal.
inline void global_SecureElemDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x42FE0U)));
    target(p0);
}

// RVA 0x43240; ?GetTypeInfo@CTypeLib2@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43240U)));
    return target(self, p0, p1);
}

// RVA 0x43C48; ?HstringOfStr@CTypeLib2@@QEAAJPEAGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_HstringOfStr(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43C48U)));
    return target(self, p0, p1);
}

// RVA 0x43DCC; ?ConvertStringToA@@YAJPEBGPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringToA(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x43DCCU)));
    return target(p0, p1);
}

// RVA 0x442E0; ?ConvertPathToUNC@@YAJPEBGPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertPathToUNC(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x442E0U)));
    return target(p0, p1);
}

// RVA 0x448B0; ?Invoke@CStdDisp@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_Invoke(void* self, std::int32_t p0, const void* p1, std::uint32_t p2, std::uint16_t p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, const void*, std::uint32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x448B0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x449A0; ?LayOut@CTypeInfo2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x449A0U)));
    return target(self);
}

// RVA 0x449BC; ?DoReleaseTypeAttr@@YAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void global_DoReleaseTypeAttr(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x449BCU)));
    target(p0);
}

// RVA 0x449F4; ?FindTypeLibUnqual@@YAJPEBGPEAULoadInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindTypeLibUnqual(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x449F4U)));
    return target(p0, p1);
}

// RVA 0x44B74; ?ErrOpenFile@@YAJPEBGPEAHPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ErrOpenFile(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44B74U)));
    return target(p0, p1, p2);
}

// RVA 0x44FC0; ?Unmarshal@CRecordInfo@@UEAAJPEAXKKPEAEPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Unmarshal(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x44FC0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x45540; ?GetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45540U)));
    return target(self, p0, p1);
}

// RVA 0x45590; ?GetItemCustomData@CTypeLib2@@QEAAJKPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetItemCustomData(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45590U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x45770; ?IsMatchingType@CRecordInfo@@UEAAHPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IsMatchingType(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45770U)));
    return target(self, p0);
}

// RVA 0x45810; ?GetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x45810U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x4586C; ?GetFuncCustDataInternal@CTypeInfo2@@QEAAJIKIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncCustDataInternal(void* self, std::uint32_t p0, std::uint32_t p1, std::uint32_t p2, const void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4586CU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x46094; ?RegDeleteEntireKey@@YAJPEAUHKEY__@@PEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_RegDeleteEntireKey(void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46094U)));
    return target(p0, p1);
}

// RVA 0x46390; ?Marshal@CRecordInfo@@UEAAJPEAXK0KPEAEPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Marshal(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46390U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x46660; ?QueryInterface@CStdDispUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDispUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46660U)));
    return target(self, p0, p1);
}

// RVA 0x466E0; ?AddRef@CStdDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDisp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x466E0U)));
    return target(self);
}

// RVA 0x46850; ?GetIDsOfNames@CDispTypeInfo@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46850U)));
    return target(self, p0, p1, p2);
}

// RVA 0x46990; ?StrICmp@CDispTypeInfo@@QEAAHPEAGH0H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_StrICmp(void* self, void* p0, std::int32_t p1, void* p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x46990U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x47430; ?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubWrapper_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47430U)));
    return target(self, p0);
}

// RVA 0x477F0; ?Size@CRecordInfo@@UEAAJPEAXK0PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Size(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x477F0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x47940; ?GetTypeComp@CTypeLib2@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47940U)));
    return target(self, p0);
}

// RVA 0x47978; ?InitializeUserCalendars@@YAXXZ; PDB internal.
inline void global_InitializeUserCalendars() {
    using Fn = void (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47978U)));
    target();
}

// RVA 0x47AE0; ?Free@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_Free(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47AE0U)));
    return target(self, p0);
}

// RVA 0x47B84; ?IsValidDate@@YAJN@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsValidDate(double p0) {
    using Fn = std::int32_t (*)(double);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47B84U)));
    return target(p0);
}

// RVA 0x47D10; ?RecordCreate@CRecordInfo@@UEAAPEAXXZ; PDB internal.
[[nodiscard]] inline void* CRecordInfo_RecordCreate(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47D10U)));
    return target(self);
}

// RVA 0x47FB0; ?MarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x47FB0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x480E0; ?GetIDsOfNames@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetIDsOfNames(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x480E0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x48124; ?Create@CStdDisp@@SAJPEAUIUnknown@@PEAXPEAUITypeInfo@@PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_Create(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48124U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x48220; ?GetMops@CPTITypeInfoImpl@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48220U)));
    return target(self, p0, p1);
}

// RVA 0x48220; ?GetMops@CTypeInfo2@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48220U)));
    return target(self, p0, p1);
}

// RVA 0x48220; ?GetMops@GEN_DTINFO@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48220U)));
    return target(self, p0, p1);
}

// RVA 0x4823C; ?RemoveConnectionPoint@GEN_CPCONTAINER@@QEAAJPEAVGEN_CONNECTIONPOINT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_RemoveConnectionPoint(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4823CU)));
    return target(self, p0);
}

// RVA 0x48960; ?Release@CDispTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispTypeInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48960U)));
    return target(self);
}

// RVA 0x48990; ?ReleaseFuncDesc@CPTITypeInfoImpl@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48990U)));
    target(self, p0);
}

// RVA 0x489A0; ?ReleaseTypeAttr@CPTITypeInfoImpl@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x489A0U)));
    target(self, p0);
}

// RVA 0x489B0; ?SetVarHelpContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x489B0U)));
    return target(self, p0, p1);
}

// RVA 0x48A74; ?PmdataOfDispid@CDispTypeInfo@@AEAAJJGPEAPEAUtagMETHODDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_PmdataOfDispid(void* self, std::int32_t p0, std::uint16_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48A74U)));
    return target(self, p0, p1, p2);
}

// RVA 0x48AC0; ?GetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48AC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x48B10; ?QueryInterface@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x48B10U)));
    return target(self, p0, p1);
}

// RVA 0x4906C; ?BRECORD_GetCbRec@@YAXPEAKPEAE0@Z; PDB internal.
inline void global_BRECORD_GetCbRec(void* p0, void* p1, void* p2) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4906CU)));
    target(p0, p1, p2);
}

// RVA 0x49270; ?SetAlignment@CTypeInfo2@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49270U)));
    return target(self, p0);
}

// RVA 0x49310; ?Release@CStdDispUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDispUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49310U)));
    return target(self);
}

// RVA 0x49370; ?GetFuncDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49370U)));
    return target(self, p0, p1);
}

// RVA 0x49510; ?GetTypeKind@CTypeInfo2@@UEAAJPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeKind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49510U)));
    return target(self, p0);
}

// RVA 0x49550; ?SetHelpContext@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49550U)));
    return target(self, p0);
}

// RVA 0x49560; ?SetVersion@CTypeInfo2@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49560U)));
    return target(self, p0, p1);
}

// RVA 0x49690; ?SetLibFlags@CTypeLib2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetLibFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49690U)));
    return target(self, p0);
}

// RVA 0x496C0; ?ReleaseVarDesc@CPTITypeInfoImpl@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CPTITypeInfoImpl_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x496C0U)));
    target(self, p0);
}

// RVA 0x496F0; ?GetTypeInfo@CStdDisp@@UEAAJIKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetTypeInfo(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x496F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x49810; ?GetUnmarshalClass@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49810U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x49830; ?SetName@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49830U)));
    return target(self, p0);
}

// RVA 0x49A1C; ?Trim@HEAP@@AEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Trim(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49A1CU)));
    return target(self, p0);
}

// RVA 0x49AD0; ?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z; PDB internal.
inline void CStubWrapper_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49AD0U)));
    target(self, p0);
}

// RVA 0x49BF0; ?AddRef@CStdDispUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDispUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49BF0U)));
    return target(self);
}

// RVA 0x49C60; ?Release@CDispWrapper@CDispStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDispWrapper_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49C60U)));
    return target(self);
}

// RVA 0x49CD4; ?FindTypeLib@@YAJPEBGPEAULoadInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_FindTypeLib(const void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(const void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x49CD4U)));
    return target(p0, p1, p2);
}

// RVA 0x4B930; ?UnmarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4B930U)));
    return target(self, p0, p1, p2);
}

// RVA 0x4BB10; ?SetHelpContext@CTypeInfo2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BB10U)));
    return target(self, p0);
}

// RVA 0x4BB78; ?WriteHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_WriteHeap(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BB78U)));
    return target(self, p0);
}

// RVA 0x4BBC0; ?Trim@HEAP@@AEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_Trim_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BBC0U)));
    return target(self);
}

// RVA 0x4BEA4; ?ResizeExtraPool@@YAJPEAUtagDATEINFO@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ResizeExtraPool(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BEA4U)));
    return target(p0, p1);
}

// RVA 0x4BFDC; ?GetUserInfo@@YAXPEAPEAD@Z; PDB internal.
inline void global_GetUserInfo(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4BFDCU)));
    target(p0);
}

// RVA 0x4C290; ?AddConnectionPoint@GEN_CPCONTAINER@@QEAAJPEAVGEN_CONNECTIONPOINT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_AddConnectionPoint(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C290U)));
    return target(self, p0);
}

// RVA 0x4C2F0; ?DebugServerRelease@CStubDisp@@UEAAXPEAX@Z; PDB internal.
inline void CStubDisp_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2F0U)));
    target(self, p0);
}

// RVA 0x4C2F0; ?DebugServerRelease@CStubEnumVARIANT@@UEAAXPEAX@Z; PDB internal.
inline void CStubEnumVARIANT_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2F0U)));
    target(self, p0);
}

// RVA 0x4C2F0; ?DebugServerRelease@CStubSupportErrorInfo@@UEAAXPEAX@Z; PDB internal.
inline void CStubSupportErrorInfo_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2F0U)));
    target(self, p0);
}

// RVA 0x4C2F0; ?DebugServerRelease@CStubTypeComp@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeComp_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2F0U)));
    target(self, p0);
}

// RVA 0x4C2F0; ?DebugServerRelease@CStubTypeInfo@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeInfo_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2F0U)));
    target(self, p0);
}

// RVA 0x4C2F0; ?DebugServerRelease@CStubTypeLib@@UEAAXPEAX@Z; PDB internal.
inline void CStubTypeLib_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2F0U)));
    target(self, p0);
}

// RVA 0x4C2F0; ?DebugServerRelease@CStubUniv@@UEAAXPEAX@Z; PDB internal.
inline void CStubUniv_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2F0U)));
    target(self, p0);
}

// RVA 0x4C2F0; ?PrepareForDestruction@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_PrepareForDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2F0U)));
    target(self);
}

// RVA 0x4C2F0; ?PrepareForDestruction@STL_TYPEINFO@@UEAAXXZ; PDB internal.
inline void STL_TYPEINFO_PrepareForDestruction(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2F0U)));
    target(self);
}

// RVA 0x4C2F0; ?ReleaseFuncDesc@STL_TYPEINFO@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2F0U)));
    target(self, p0);
}

// RVA 0x4C2F0; ?ReleaseTypeAttr@STL_TYPEINFO@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2F0U)));
    target(self, p0);
}

// RVA 0x4C2F0; ?ReleaseVarDesc@CDispTypeInfo@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2F0U)));
    target(self, p0);
}

// RVA 0x4C2F0; ?ReleaseVarDesc@STL_TYPEINFO@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void STL_TYPEINFO_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C2F0U)));
    target(self, p0);
}

// RVA 0x4C630; ?ReadInfoRefs@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_ReadInfoRefs(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C630U)));
    return target(self);
}

// RVA 0x4C7A8; ?WriteSeek@CTypeLib2@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteSeek(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4C7A8U)));
    return target(self, p0);
}

// RVA 0x4CC40; ?Release@CStdDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStdDisp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CC40U)));
    return target(self);
}

// RVA 0x4CC84; ?WriteLibHeader@CTypeLib2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_WriteLibHeader(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4CC84U)));
    return target(self);
}

// RVA 0x4D120; ?SetLcidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@K@Z; PDB internal.
inline void OLE_TYPEMGR_SetLcidOfLoadedTypelib(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D120U)));
    target(self, p0, p1);
}

// RVA 0x4D6BC; ?IsIntOverflow@@YAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsIntOverflow(std::int32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D6BCU)));
    return target(p0, p1);
}

// RVA 0x4D854; ?DeleteFuncDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_DeleteFuncDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D854U)));
    return target(self, p0, p1);
}

// RVA 0x4D8E0; ?DeleteVarDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_DeleteVarDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D8E0U)));
    return target(self, p0, p1);
}

// RVA 0x4D95C; ?Create@COleAutomationPSFactory@@SAPEAUIPSFactoryBuffer@@XZ; PDB internal.
[[nodiscard]] inline void* COleAutomationPSFactory_Create() {
    using Fn = void* (*)();
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4D95CU)));
    return target();
}

// RVA 0x4DB90; ?AddRef@CProxyWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CProxyWrapper_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DB90U)));
    return target(self);
}

// RVA 0x4DD64; ?IsSameUser@@YAHPEAD0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsSameUser(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4DD64U)));
    return target(p0, p1);
}

// RVA 0x4E214; ??_V@YAXPEAX@Z; PDB internal.
inline void global_operator_delete_2(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x4E214U)));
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

// RVA 0x524F8; ?GetCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAUITypeInfo@@PEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetCompressedTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x524F8U)));
    return target(self, p0, p1);
}

// RVA 0x52910; ?GetDocumentation@GenericTypeLibOLE@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52910U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x52C38; ?GetDstrMgr@GenericTypeLibOLE@@QEAAJPEAPEAVDOCSTR_MGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetDstrMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52C38U)));
    return target(self, p0);
}

// RVA 0x52FD0; ?GetGdtiOfItyp@GenericTypeLibOLE@@QEAAJIPEAPEAVGEN_DTINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetGdtiOfItyp(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x52FD0U)));
    return target(self, p0, p1);
}

// RVA 0x53040; ?GetLibAttr@GenericTypeLibOLE@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53040U)));
    return target(self, p0);
}

// RVA 0x530E4; ?GetNamMgr@GenericTypeLibOLE@@QEAAJPEAPEAVNAMMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetNamMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x530E4U)));
    return target(self, p0);
}

// RVA 0x53208; ?GetSampleHashVal@GenericTypeLibOLE@@QEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_GetSampleHashVal(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53208U)));
    return target(self);
}

// RVA 0x5327C; ?GetStorage@GenericTypeLibOLE@@QEAAJKPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetStorage(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5327CU)));
    return target(self, p0, p1);
}

// RVA 0x53558; ?GetTypeBind@GenericTypeLibOLE@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeBind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53558U)));
    return target(self);
}

// RVA 0x53690; ?GetTypeComp@GenericTypeLibOLE@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53690U)));
    return target(self, p0);
}

// RVA 0x53730; ?GetTypeInfo@GenericTypeLibOLE@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53730U)));
    return target(self, p0, p1);
}

// RVA 0x53890; ?GetTypeInfoCount@GenericTypeLibOLE@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53890U)));
    return target(self);
}

// RVA 0x538A0; ?GetTypeInfoOfGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x538A0U)));
    return target(self, p0, p1);
}

// RVA 0x53910; ?GetTypeInfoType@GenericTypeLibOLE@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53910U)));
    return target(self, p0, p1);
}

// RVA 0x53950; ?Init@GenericTypeLibOLE@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53950U)));
    return target(self);
}

// RVA 0x53A88; ?InvalidateNameCache@GenericTypeLibOLE@@QEAAXI@Z; PDB internal.
inline void GenericTypeLibOLE_InvalidateNameCache(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53A88U)));
    target(self, p0);
}

// RVA 0x53AB4; ?IsDualDispinterface@GEN_DTINFO@@QEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IsDualDispinterface(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53AB4U)));
    return target(self);
}

// RVA 0x53C40; ?IsName@GenericTypeLibOLE@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53C40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x53D70; ?IsNameInCache@GenericTypeLibOLE@@QEBAHIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsNameInCache(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53D70U)));
    return target(self, p0, p1);
}

// RVA 0x53DB4; ?IsValidNameCache@GenericTypeLibOLE@@QEBAHI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_IsValidNameCache(const void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53DB4U)));
    return target(self, p0);
}

// RVA 0x53F20; ?LoadNameCache@GenericTypeLibOLE@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_LoadNameCache(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x53F20U)));
    return target(self);
}

// RVA 0x542BC; ?MakeLocalTypeId@GenericTypeLibOLE@@IEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_MakeLocalTypeId(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x542BCU)));
    return target(self, p0);
}

// RVA 0x54788; ?QHteRef@GenericTypeLibOLE@@IEAAPEAGG@Z; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QHteRef(void* self, std::uint16_t p0) {
    using Fn = void* (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54788U)));
    return target(self, p0);
}

// RVA 0x54864; ?QszLibIdOrFile@GenericTypeLibOLE@@IEAAPEAGXZ; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QszLibIdOrFile(void* self) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54864U)));
    return target(self);
}

// RVA 0x54884; ?QszOfHsz@GenericTypeLibOLE@@IEAAPEAGI@Z; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QszOfHsz(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54884U)));
    return target(self, p0);
}

// RVA 0x548A4; ?QtrOfHChunk@GenericTypeLibOLE@@IEAAPEAXI@Z; PDB internal.
[[nodiscard]] inline void* GenericTypeLibOLE_QtrOfHChunk(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x548A4U)));
    return target(self, p0);
}

// RVA 0x548C0; ?QueryInterface@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x548C0U)));
    return target(self, p0, p1);
}

// RVA 0x54B40; ?Read@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54B40U)));
    return target(self, p0);
}

// RVA 0x54FC4; ?Read@GenericTypeLibOLE@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Read_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x54FC4U)));
    return target(self);
}

// RVA 0x55140; ?ReadNameCacheArray@GenericTypeLibOLE@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ReadNameCacheArray(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55140U)));
    return target(self);
}

// RVA 0x55254; ?ReadString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ReadString(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55254U)));
    return target(self, p0, p1);
}

// RVA 0x55CF0; ?Release@GenericTypeLibOLE@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GenericTypeLibOLE_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55CF0U)));
    return target(self);
}

// RVA 0x55DF0; ?ReleaseTLibAttr@GenericTypeLibOLE@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void GenericTypeLibOLE_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x55DF0U)));
    target(self, p0);
}

// RVA 0x56170; ?ResetHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_ResetHsz(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56170U)));
    return target(self, p0, p1);
}

// RVA 0x56280; ?SaveAllChanges@GenericTypeLibOLE@@UEAAJPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveAllChanges(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56280U)));
    return target(self, p0);
}

// RVA 0x56290; ?SaveAllChanges@GenericTypeLibOLE@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveAllChanges_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56290U)));
    return target(self);
}

// RVA 0x56468; ?SaveOrCopyChanges@GenericTypeLibOLE@@QEAAJPEAUIStorage@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SaveOrCopyChanges(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56468U)));
    return target(self, p0, p1);
}

// RVA 0x566F0; ?SetDocString@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x566F0U)));
    return target(self, p0);
}

// RVA 0x56720; ?SetGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56720U)));
    return target(self, p0);
}

// RVA 0x56740; ?SetHelpContext@GenericTypeLibOLE@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56740U)));
    return target(self, p0);
}

// RVA 0x56750; ?SetHelpFileName@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetHelpFileName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56750U)));
    return target(self, p0);
}

// RVA 0x56820; ?SetLcid@GenericTypeLibOLE@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLcid(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56820U)));
    return target(self, p0);
}

// RVA 0x568B0; ?SetLibFlags@GenericTypeLibOLE@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLibFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x568B0U)));
    return target(self, p0);
}

// RVA 0x568D8; ?SetLibId@GenericTypeLibOLE@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetLibId(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x568D8U)));
    return target(self, p0);
}

// RVA 0x5690C; ?SetModified@GenericTypeLibOLE@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetModified(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5690CU)));
    return target(self, p0);
}

// RVA 0x56930; ?SetName@GenericTypeLibOLE@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56930U)));
    return target(self, p0);
}

// RVA 0x569D8; ?SetTypeDocString@GenericTypeLibOLE@@QEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetTypeDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x569D8U)));
    return target(self, p0, p1);
}

// RVA 0x56A70; ?SetVersion@GenericTypeLibOLE@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56A70U)));
    return target(self, p0, p1);
}

// RVA 0x56F10; ?TypeInfoFromCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAGPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_TypeInfoFromCompressedTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x56F10U)));
    return target(self, p0, p1);
}

// RVA 0x57060; ?UnAddTypeEntry@GenericTypeLibOLE@@IEAAXI@Z; PDB internal.
inline void GenericTypeLibOLE_UnAddTypeEntry(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57060U)));
    target(self, p0);
}

// RVA 0x571FC; ?UpdateTypeId@GenericTypeLibOLE@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_UpdateTypeId(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x571FCU)));
    return target(self, p0);
}

// RVA 0x57718; ?Write@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57718U)));
    return target(self, p0);
}

// RVA 0x57CF0; ?WriteString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_WriteString(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57CF0U)));
    return target(self, p0, p1);
}

// RVA 0x57E20; ?WriteTypeId@GenericTypeLibOLE@@QEAAJPEAVSTREAM@@PEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GenericTypeLibOLE_WriteTypeId(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x57E20U)));
    return target(self, p0, p1);
}

// RVA 0x596A0; ?CheckProtectedProcessForHardening@@YAJPEA_NPEAU_PS_PROTECTION@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CheckProtectedProcessForHardening(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x596A0U)));
    return target(p0, p1);
}

// RVA 0x59AD8; ?GetRsrcIdList@@YAJHKPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRsrcIdList(std::int32_t p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(std::int32_t, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59AD8U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x59BE8; ?GetTypeLibResIdList@@YAJPEBGPEAK1@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeLibResIdList(const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59BE8U)));
    return target(p0, p1, p2);
}

// RVA 0x59DF0; ?IsUserHiveOK@@YAJPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUserHiveOK_2(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59DF0U)));
    return target(p0);
}

// RVA 0x59FC4; ?VerifyTrust@@YAJPEAULoadInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VerifyTrust(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x59FC4U)));
    return target(p0);
}

// RVA 0x5A2EC; ?ClearTypeDesc@@YAXPEAUtagTYPEDESC@@@Z; PDB internal.
inline void global_ClearTypeDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A2ECU)));
    target(p0);
}

// RVA 0x5A32C; ?CompareHimptypes@@YAJQEAVTYPE_DATA@@I0IPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CompareHimptypes(const void* p0, std::uint32_t p1, const void* p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A32CU)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x5A3D0; ?FreeFuncDesc@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_FreeFuncDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A3D0U)));
    target(p0);
}

// RVA 0x5A43C; ?FreeVarDesc@@YAXPEAUtagVARDESC@@@Z; PDB internal.
inline void global_FreeVarDesc(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A43CU)));
    target(p0);
}

// RVA 0x5A4C0; ?GetLibIdOfRegLib@@YAJPEBGGGK00PEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetLibIdOfRegLib(const void* p0, std::uint16_t p1, std::uint16_t p2, std::uint32_t p3, const void* p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(const void*, std::uint16_t, std::uint16_t, std::uint32_t, const void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A4C0U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x5A6EC; ?GetRegLibOfLibId@@YAJPEAGPEAPEAUITypeLib@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRegLibOfLibId(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A6ECU)));
    return target(p0, p1);
}

// RVA 0x5A7CC; ?GetTimeStamp@@YAXPEAG@Z; PDB internal.
inline void global_GetTimeStamp(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A7CCU)));
    target(p0);
}

// RVA 0x5A818; ?GetTypeInfoOfTypeId@@YAJPEAGPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfTypeId(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A818U)));
    return target(p0, p1);
}

// RVA 0x5A994; ?IsUnqualifiable@@YAHPEAVGEN_DTINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsUnqualifiable(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A994U)));
    return target(p0);
}

// RVA 0x5A9C4; ?QuickSortIndex@@YAXPEAKPEAII@Z; PDB internal.
inline void global_QuickSortIndex(void* p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5A9C4U)));
    target(p0, p1, p2);
}

// RVA 0x5AAE4; ?SplitGuidLibId@@YAJPEAGPEAPEAG100PEAK11@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SplitGuidLibId(void* p0, void* p1, void* p2, void* p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AAE4U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x5AC24; ?SwapElementIndex@@YAXPEAKPEAIII@Z; PDB internal.
inline void global_SwapElementIndex(void* p0, void* p1, std::uint32_t p2, std::uint32_t p3) {
    using Fn = void (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5AC24U)));
    target(p0, p1, p2, p3);
}

// RVA 0x5B1D0; ?Clone@GTLibStream@@UEAAJPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self, p0);
}

// RVA 0x5B1D0; ?CopyTo@GTLibStorage@@UEAAJKPEBU_GUID@@PEAPEAGPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CopyTo(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5B1D0; ?CreateStorage@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CreateStorage(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5B1D0; ?DestroyElement@GTLibStorage@@UEAAJPEBG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_DestroyElement(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self, p0);
}

// RVA 0x5B1D0; ?EnumElements@GTLibStorage@@UEAAJKPEAXKPEAPEAUIEnumSTATSTG@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_EnumElements(void* self, std::uint32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5B1D0; ?MoveElementTo@GTLibStorage@@UEAAJPEBGPEAUIStorage@@0K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_MoveElementTo(void* self, const void* p0, void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5B1D0; ?OpenStorage@GTLibStorage@@UEAAJPEBGPEAUIStorage@@KPEAPEAGKPEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenStorage(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5B1D0; ?RenameElement@GTLibStorage@@UEAAJPEBG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_RenameElement(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B1D0; ?Revert@GTLibStorage@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self);
}

// RVA 0x5B1D0; ?Revert@GTLibStream@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self);
}

// RVA 0x5B1D0; ?SetElementTimes@GTLibStorage@@UEAAJPEBGPEBU_FILETIME@@11@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetElementTimes(void* self, const void* p0, const void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5B1D0; ?SetStateBits@GTLibStorage@@UEAAJKK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetStateBits(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B1D0; ?Stat@FileLockBytes@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B1D0; ?Stat@FileLockBytesMemory@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B1D0; ?Stat@GTLibStream@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B1E0; ?Commit@GTLibStorage@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B1E0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?AddFuncDesc@STL_TYPEINFO@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?AddImplType@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?AddRefTypeInfo@STL_TYPEINFO@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?AddVarDesc@STL_TYPEINFO@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?AllDepReady@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AllDepReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self);
}

// RVA 0x5B3D0; ?BeginDepIteration@GEN_DTINFO@@UEAAJPEAPEAUTINODE@@PEAPEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_BeginDepIteration(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?BindType@DEFN_TYPEBIND@@UEAAJKPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DEFN_TYPEBIND_BindType(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5B3D0; ?Commit@GTLibStream@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?CreateInstance@STL_TYPEINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5B3D0; ?DefineFuncAsDllEntry@STL_TYPEINFO@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5B3D0; ?DisconnectObject@CStubRecordInfo@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?Flush@FileLockBytes@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self);
}

// RVA 0x5B3D0; ?Flush@FileLockBytesMemory@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self);
}

// RVA 0x5B3D0; ?GetCbSizeVft@DEFN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DEFN_TYPEBIND_GetCbSizeVft(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self);
}

// RVA 0x5B3D0; ?GetDocumentation@STL_TYPEINFO@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5B3D0; ?GetFuncDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?GetIDsOfNames@STL_TYPEINFO@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5B3D0; ?GetImplTypeFlags@STL_TYPEINFO@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?GetMops@STL_TYPEINFO@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?GetNames@STL_TYPEINFO@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x5B3D0; ?GetRefTypeInfo@STL_TYPEINFO@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?GetRefTypeOfImplType@STL_TYPEINFO@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?GetTypeAttr@STL_TYPEINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?GetTypeComp@STL_TYPEINFO@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?GetTypeFixups@GEN_DTINFO@@UEAAJPEAPEAVTYPEFIXUPS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeFixups(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?GetVarDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?Invoke@STL_TYPEINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x5B3D0; ?IsProtocol@GENPROJ_TYPEBIND@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_IsProtocol(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self);
}

// RVA 0x5B3D0; ?LayOut@STL_TYPEINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self);
}

// RVA 0x5B3D0; ?LockServer@CStubRecordInfoCF@@UEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_LockServer(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?ReleaseMarshalData@CStubRecordInfo@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?SetAlignment@STL_TYPEINFO@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?SetDocString@STL_TYPEINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?SetFuncAndParamNames@STL_TYPEINFO@@UEAAJIPEAPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5B3D0; ?SetFuncDocString@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?SetFuncHelpContext@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?SetGuid@STL_TYPEINFO@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?SetHelpContext@STL_TYPEINFO@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?SetImplTypeFlags@STL_TYPEINFO@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?SetMops@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?SetSchema@STL_TYPEINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?SetTypeDescAlias@STL_TYPEINFO@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?SetTypeFlags@STL_TYPEINFO@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?SetTypeIdldesc@STL_TYPEINFO@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0);
}

// RVA 0x5B3D0; ?SetVarDocString@STL_TYPEINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?SetVarHelpContext@STL_TYPEINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?SetVarName@STL_TYPEINFO@@UEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3D0; ?SetVersion@STL_TYPEINFO@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3D0U)));
    return target(self, p0, p1);
}

// RVA 0x5B3DC; ?Create@GTLibStorage@@SAJPEAUILockBytes@@IPEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Create(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B3DCU)));
    return target(p0, p1, p2);
}

// RVA 0x5B508; ?Create@GTLibStream@@SAJPEAUILockBytes@@KPEAVGTLibStorage@@PEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Create(void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B508U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5B5D0; ?CreateStream@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_CreateStream(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B5D0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5B6F0; ?LookupStream@GTLibStorage@@IEAAPEAUStreamInfo@@PEBD@Z; PDB internal.
[[nodiscard]] inline void* GTLibStorage_LookupStream(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B6F0U)));
    return target(self, p0);
}

// RVA 0x5B77C; ?Open@GTLibStream@@SAJPEAUILockBytes@@KKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Open(void* p0, std::uint32_t p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B77CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x5B814; ?OpenForReadOnly@GTLibStorage@@SAJPEAUILockBytes@@PEAPEAUIStorage@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenForReadOnly(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5B814U)));
    return target(p0, p1);
}

// RVA 0x5BAD0; ?OpenStream@GTLibStorage@@UEAAJPEBGPEAXKKPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_OpenStream(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BAD0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5BBA0; ?QueryInterface@GTLibStorage@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BBA0U)));
    return target(self, p0, p1);
}

// RVA 0x5BC00; ?QueryInterface@GTLibStream@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BC00U)));
    return target(self, p0, p1);
}

// RVA 0x5BC40; ?Read@GTLibStream@@UEAAJPEAXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Read(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BC40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5BCA0; ?Release@GTLibStorage@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStorage_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BCA0U)));
    return target(self);
}

// RVA 0x5BCE0; ?Release@GTLibStream@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GTLibStream_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BCE0U)));
    return target(self);
}

// RVA 0x5BD80; ?SetClass@GTLibStorage@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_SetClass(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BD80U)));
    return target(self, p0);
}

// RVA 0x5BD94; ?SortStreamInfo@GTLibStorage@@IEAAXPEAUStreamInfo@@I@Z; PDB internal.
inline void GTLibStorage_SortStreamInfo(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BD94U)));
    target(self, p0, p1);
}

// RVA 0x5BF30; ?Stat@GTLibStorage@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStorage_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BF30U)));
    return target(self, p0, p1);
}

// RVA 0x5BF6C; ?SwapStreamInfos@GTLibStorage@@IEAAXPEAUStreamInfo@@0@Z; PDB internal.
inline void GTLibStorage_SwapStreamInfos(void* self, void* p0, void* p1) {
    using Fn = void (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5BF6CU)));
    target(self, p0, p1);
}

// RVA 0x5C000; ?Write@GTLibStream@@UEAAJPEBXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GTLibStream_Write(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C000U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5C0E8; ?Create@SHEAP_MGR@@SAJPEAPEAV1@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t SHEAP_MGR_Create(void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C0E8U)));
    return target(p0, p1);
}

// RVA 0x5C124; ?Init@BLK_DESC@@QEAAJPEAVSHEAP_MGR@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Init(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C124U)));
    return target(self, p0, p1);
}

// RVA 0x5C1A4; ?Read@BLK_DESC@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C1A4U)));
    return target(self, p0);
}

// RVA 0x5C208; ?Realloc@BLK_DESC@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Realloc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C208U)));
    return target(self, p0);
}

// RVA 0x5C274; ?Write@BLK_DESC@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_DESC_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C274U)));
    return target(self, p0);
}

// RVA 0x5C320; ?QueryInterface@FileLockBytes@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytes_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C320U)));
    return target(self, p0, p1);
}

// RVA 0x5C320; ?QueryInterface@FileLockBytesMemory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C320U)));
    return target(self, p0, p1);
}

// RVA 0x5C420; ?Release@FileLockBytes@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FileLockBytes_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C420U)));
    return target(self);
}

// RVA 0x5C4A0; ?AddEntry@NAMMGR@@AEAAXI@Z; PDB internal.
inline void NAMMGR_AddEntry(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C4A0U)));
    target(self, p0);
}

// RVA 0x5C53C; ?BstrOfHlnam@NAMMGR@@QEBAJIPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_BstrOfHlnam(const void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C53CU)));
    return target(self, p0, p1);
}

// RVA 0x5C578; ?BstrWOfHlnam@NAMMGR@@QEBAJIPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_BstrWOfHlnam(const void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C578U)));
    return target(self, p0, p1);
}

// RVA 0x5C63C; ?FindTextNam@NAMMGR@@AEAAIPEBDIHPEAHH@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_FindTextNam(void* self, const void* p0, std::uint32_t p1, std::int32_t p2, void* p3, std::int32_t p4) {
    using Fn = std::uint32_t (*)(void*, const void*, std::uint32_t, std::int32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C63CU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5C7C4; ?GetHgnamOfStrLhash@NAMMGR@@QEAAJPEADKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_GetHgnamOfStrLhash(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C7C4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5C878; ?HashOfHlnam@NAMMGR@@QEAAKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_HashOfHlnam(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C878U)));
    return target(self, p0);
}

// RVA 0x5C8AC; ?HgnamOfHlnam@NAMMGR@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HgnamOfHlnam(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C8ACU)));
    return target(self, p0, p1);
}

// RVA 0x5C8E4; ?HgnamOfStr@NAMMGR@@QEAAJPEADPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HgnamOfStr(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C8E4U)));
    return target(self, p0, p1);
}

// RVA 0x5C93C; ?HlnamOfStr@NAMMGR@@QEAAJPEBDPEAIHPEAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HlnamOfStr(void* self, const void* p0, void* p1, std::int32_t p2, void* p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::int32_t, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5C93CU)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5CA88; ?HlnamOfStrIfExist@NAMMGR@@QEAAIPEBD@Z; PDB internal.
[[nodiscard]] inline std::uint32_t NAMMGR_HlnamOfStrIfExist(void* self, const void* p0) {
    using Fn = std::uint32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CA88U)));
    return target(self, p0);
}

// RVA 0x5CAE0; ?HlnamOfStrW@NAMMGR@@QEAAJPEBGPEAIHPEAHHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_HlnamOfStrW(void* self, const void* p0, void* p1, std::int32_t p2, void* p3, std::int32_t p4, std::int32_t p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::int32_t, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CAE0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5CB48; ?Init@NAMMGR@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CB48U)));
    return target(self, p0, p1);
}

// RVA 0x5CBEC; ?IsName@NAMMGR@@QEAAJPEADKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CBECU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5CC9C; ?StriEq@NAMMGR@@QEAAHPEBD0@Z; PDB internal.
[[nodiscard]] inline std::int32_t NAMMGR_StriEq(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CC9CU)));
    return target(self, p0, p1);
}

// RVA 0x5CDD0; ?SysAllocStringA@@YAPEADPEBD@Z; PDB internal.
[[nodiscard]] inline void* global_SysAllocStringA(const void* p0) {
    using Fn = void* (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CDD0U)));
    return target(p0);
}

// RVA 0x5CDF4; ?AddChunkToFreeList@BLK_MGR@@AEAAXII@Z; PDB internal.
inline void BLK_MGR_AddChunkToFreeList(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CDF4U)));
    target(self, p0, p1);
}

// RVA 0x5CF18; ?AllocChunk2@BLK_MGR@@AEAAJPEAIII@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_AllocChunk2(void* self, void* p0, std::uint32_t p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CF18U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5CFCC; ?CbSizeChunkTrue@BLK_MGR@@AEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t BLK_MGR_CbSizeChunkTrue(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CFCCU)));
    return target(self, p0);
}

// RVA 0x5CFFC; ?CreateStandalone@BLK_MGR@@SAJPEAPEAV1@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_CreateStandalone(void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5CFFCU)));
    return target(p0, p1);
}

// RVA 0x5D0A0; ?Free@BLK_MGR@@QEAAXXZ; PDB internal.
inline void BLK_MGR_Free(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D0A0U)));
    target(self);
}

// RVA 0x5D0CC; ?FreeChunk@BLK_MGR@@QEAAXII@Z; PDB internal.
inline void BLK_MGR_FreeChunk(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D0CCU)));
    target(self, p0, p1);
}

// RVA 0x5D0F0; ?HfreechunkOfCbSize@BLK_MGR@@AEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t BLK_MGR_HfreechunkOfCbSize(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D0F0U)));
    return target(self, p0);
}

// RVA 0x5D198; ?Init@BLK_MGR@@QEAAJPEAVSHEAP_MGR@@HH@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Init(void* self, void* p0, std::int32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D198U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5D204; ?Read@BLK_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D204U)));
    return target(self, p0);
}

// RVA 0x5D274; ?Trim@BLK_MGR@@AEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Trim(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D274U)));
    return target(self, p0);
}

// RVA 0x5D34C; ?Write@BLK_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t BLK_MGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D34CU)));
    return target(self, p0);
}

// RVA 0x5D42C; ?AddNameToTable@GENPROJ_TYPEBIND@@QEAAJPEADIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_AddNameToTable(void* self, void* p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D42CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5D500; ?AddRef@GENPROJ_TYPEBIND@@UEAAXXZ; PDB internal.
inline void GENPROJ_TYPEBIND_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5D500U)));
    target(self);
}

// RVA 0x5E020; ?GetAlignment@GENPROJ_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t GENPROJ_TYPEBIND_GetAlignment(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E020U)));
    return target(self);
}

// RVA 0x5E020; ?GetCbSize@GENPROJ_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t GENPROJ_TYPEBIND_GetCbSize(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E020U)));
    return target(self);
}

// RVA 0x5E030; ?GetTypeInfo@GENPROJ_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E030U)));
    return target(self, p0);
}

// RVA 0x5E040; ?Init@GENPROJ_TYPEBIND@@QEAAJPEAVSHEAP_MGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_Init(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E040U)));
    return target(self, p0);
}

// RVA 0x5E0E0; ?QueryProtocol@GENPROJ_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* GENPROJ_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E0E0U)));
    return target(self, p0);
}

// RVA 0x5E130; ?Release@GENPROJ_TYPEBIND@@UEAAXXZ; PDB internal.
inline void GENPROJ_TYPEBIND_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E130U)));
    target(self);
}

// RVA 0x5E144; ?RemoveNameFromTable@GENPROJ_TYPEBIND@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_RemoveNameFromTable(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E144U)));
    return target(self, p0);
}

// RVA 0x5E330; ?AddNewWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_AddNewWord(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E330U)));
    return target(self, p0, p1);
}

// RVA 0x5E400; ?AddWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_AddWord(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E400U)));
    return target(self, p0, p1);
}

// RVA 0x5E4A4; ?BuildCmptHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_BuildCmptHuffmanTree(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E4A4U)));
    return target(self, p0);
}

// RVA 0x5E578; ?BuildHuffmanTree@DOCSTR_MGR@@AEAAJPEAPEAUWORD_ENTRY@@PEAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_BuildHuffmanTree(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E578U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5E770; ?CreateSubTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@0PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_CreateSubTree(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E770U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5E810; ?GetDecodedDocStrOfHst@DOCSTR_MGR@@QEAAJPEAEPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetDecodedDocStrOfHst(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E810U)));
    return target(self, p0, p1);
}

// RVA 0x5E9F8; ?GetEncodedDocStrOfHst@DOCSTR_MGR@@QEAAJIPEAPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetEncodedDocStrOfHst(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5E9F8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5EAD8; ?GetHstOfHelpString@DOCSTR_MGR@@QEAAJPEBDPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetHstOfHelpString(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EAD8U)));
    return target(self, p0, p1);
}

// RVA 0x5ED60; ?GetWord@DOCSTR_MGR@@AEAAJPEAXPEAEPEAIPEADH@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_GetWord(void* self, void* p0, void* p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5ED60U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x5EDF4; ?Init@DOCSTR_MGR@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EDF4U)));
    return target(self);
}

// RVA 0x5EE9C; ?ParseString@DOCSTR_MGR@@AEAAJPEBDPEAPEAPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_ParseString(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5EE9CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x5F010; ?ProcessDocStrings@DOCSTR_MGR@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_ProcessDocStrings(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F010U)));
    return target(self);
}

// RVA 0x5F288; ?Read@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F288U)));
    return target(self, p0);
}

// RVA 0x5F3DC; ?ReleaseHuffmanTree@DOCSTR_MGR@@AEAAXPEAUHUFFMAN_TREE_MEM@@@Z; PDB internal.
inline void DOCSTR_MGR_ReleaseHuffmanTree(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F3DCU)));
    target(self, p0);
}

// RVA 0x5F568; ?TraverseHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@PEAEI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_TraverseHuffmanTree(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F568U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5F62C; ?Write@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCSTR_MGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F62CU)));
    return target(self, p0);
}

// RVA 0x5F6D0; ?FlushBuffer@DOCFILE_STREAM@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_FlushBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F6D0U)));
    return target(self);
}

// RVA 0x5F760; ?GetPos@DOCFILE_STREAM@@UEAAJPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_GetPos(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F760U)));
    return target(self, p0);
}

// RVA 0x5F920; ?Read@DOCFILE_STREAM@@UEAAJPEAXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Read(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5F920U)));
    return target(self, p0, p1);
}

// RVA 0x5FA10; ?Clone@CStreamOnBuffer@@UEAAJPEAPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0);
}

// RVA 0x5FA10; ?Commit@CStreamOnBuffer@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0);
}

// RVA 0x5FA10; ?CreateInstance@CDispTypeInfo@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5FA10; ?DisconnectObject@CRecordInfo@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0);
}

// RVA 0x5FA10; ?GetContainingTypeLib@CDispTypeInfo@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1);
}

// RVA 0x5FA10; ?GetEmbeddedTypeInfo@GEN_DTINFO@@UEAAJPEAGPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetEmbeddedTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1);
}

// RVA 0x5FA10; ?GetIDsOfNames@CPTITypeInfoImpl@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5FA10; ?GetImplTypeFlags@CDispTypeInfo@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1);
}

// RVA 0x5FA10; ?GetMarshalSizeMax@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5FA10; ?GetMops@CDispTypeInfo@@UEAAJJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1);
}

// RVA 0x5FA10; ?GetTypeComp@CDispTypeInfo@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0);
}

// RVA 0x5FA10; ?GetUnmarshalClass@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5FA10; ?Invoke@CPTITypeInfoImpl@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x5FA10; ?MarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x5FA10; ?ReadTextLine@DOCFILE_STREAM@@UEAAJPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_ReadTextLine(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1);
}

// RVA 0x5FA10; ?ReleaseMarshalData@CRecordInfo@@UEAAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0);
}

// RVA 0x5FA10; ?Revert@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self);
}

// RVA 0x5FA10; ?SetMops@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1);
}

// RVA 0x5FA10; ?SetMops@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1);
}

// RVA 0x5FA10; ?SetSchema@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0);
}

// RVA 0x5FA10; ?SetSchema@GEN_DTINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0);
}

// RVA 0x5FA10; ?SetTypeIdldesc@CTypeInfo2@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0);
}

// RVA 0x5FA10; ?SetTypeIdldesc@GEN_DTINFO@@UEAAJPEAUtagIDLDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0);
}

// RVA 0x5FA10; ?Stat@CStreamOnBuffer@@UEAAJPEAUtagSTATSTG@@K@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1);
}

// RVA 0x5FA10; ?UnmarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x5FA20; ?Release@DOCFILE_STREAM@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Release(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FA20U)));
    return target(self);
}

// RVA 0x5FB00; ?SetPos@DOCFILE_STREAM@@UEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_SetPos(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FB00U)));
    return target(self, p0);
}

// RVA 0x5FB80; ?Write@DOCFILE_STREAM@@UEAAJPEBXK@Z; PDB internal.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_Write(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FB80U)));
    return target(self, p0, p1);
}

// RVA 0x5FDF0; ?AddFuncDesc@GEN_DTINFO@@UEAAJIPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FDF0U)));
    return target(self, p0, p1);
}

// RVA 0x5FEC0; ?AddImplType@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x5FEC0U)));
    return target(self, p0, p1);
}

// RVA 0x60090; ?AddRefTypeInfo@GEN_DTINFO@@UEAAJPEAUITypeInfo@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60090U)));
    return target(self, p0, p1);
}

// RVA 0x602D0; ?AddVarDesc@GEN_DTINFO@@UEAAJIPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x602D0U)));
    return target(self, p0, p1);
}

// RVA 0x606B0; ?CreateInstance@GEN_DTINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x606B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x607E0; ?DefineFuncAsDllEntry@GEN_DTINFO@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x607E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x609C0; ?EndDepIteration@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_EndDepIteration(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x609C0U)));
    target(self);
}

// RVA 0x609D4; ?EnsureInDeclaredState@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsureInDeclaredState(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x609D4U)));
    return target(self);
}

// RVA 0x60A54; ?EnsureInSemiDeclaredState@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsureInSemiDeclaredState(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60A54U)));
    return target(self);
}

// RVA 0x60B20; ?EnsurePartsRead@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_EnsurePartsRead(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60B20U)));
    return target(self);
}

// RVA 0x60BA0; ?EnsurePartsRead@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_EnsurePartsRead(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60BA0U)));
    return target(self);
}

// RVA 0x60CE0; ?GetCbSizeVft@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetCbSizeVft(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60CE0U)));
    return target(self);
}

// RVA 0x60DA0; ?GetDefnTypeBind@GEN_DTINFO@@UEAAJPEAPEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDefnTypeBind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x60DA0U)));
    return target(self, p0);
}

// RVA 0x610B0; ?GetDocumentation@GEN_DTINFO@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x610B0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x61280; ?GetDtmbrs@DYN_TYPEROOT@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetDtmbrs(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61280U)));
    return target(self, p0);
}

// RVA 0x61430; ?GetDynTypeMembers@GEN_DTINFO@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetDynTypeMembers(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61430U)));
    return target(self, p0);
}

// RVA 0x61468; ?GetEntMgr@DYN_TYPEROOT@@QEAAJPEAPEAVENTRYMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetEntMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61468U)));
    return target(self, p0);
}

// RVA 0x61600; ?GetFuncDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61600U)));
    return target(self, p0, p1);
}

// RVA 0x61844; ?GetImpMgr@DYN_TYPEROOT@@QEAAJPEAPEAVIMPMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetImpMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61844U)));
    return target(self, p0);
}

// RVA 0x61A00; ?GetImplTypeFlags@GEN_DTINFO@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61A00U)));
    return target(self, p0, p1);
}

// RVA 0x61AB4; ?GetNamMgr@DYN_TYPEROOT@@QEAAJPEAPEAVNAMMGR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_GetNamMgr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61AB4U)));
    return target(self, p0);
}

// RVA 0x61AD0; ?GetNames@GEN_DTINFO@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61AD0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x61D40; ?GetNextDepTypeInfo@GEN_DTINFO@@UEAAJPEAPEAVDYNTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetNextDepTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61D40U)));
    return target(self, p0);
}

// RVA 0x61DF0; ?GetRefTypeInfo@GEN_DTINFO@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x61DF0U)));
    return target(self, p0, p1);
}

// RVA 0x62070; ?GetRefTypeOfImplType@GEN_DTINFO@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62070U)));
    return target(self, p0, p1);
}

// RVA 0x62190; ?GetTypeAttr@GEN_DTINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62190U)));
    return target(self, p0);
}

// RVA 0x624E0; ?GetTypeComp@GEN_DTINFO@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x624E0U)));
    return target(self, p0);
}

// RVA 0x62594; ?GetTypeInfoOfImplType@@YAJPEAVGEN_DTINFO@@IPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetTypeInfoOfImplType(void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62594U)));
    return target(p0, p1, p2);
}

// RVA 0x62700; ?GetVarDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62700U)));
    return target(self, p0, p1);
}

// RVA 0x627F8; ?Hdllentrydefn@FUNC_DEFN@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t FUNC_DEFN_Hdllentrydefn(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x627F8U)));
    return target(self);
}

// RVA 0x62930; ?InitializeIteration@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_InitializeIteration(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62930U)));
    return target(self);
}

// RVA 0x62948; ?InterfaceFuncdescToDispatch@@YAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void global_InterfaceFuncdescToDispatch(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62948U)));
    target(p0);
}

// RVA 0x62A04; ?IsFunkyDispinterface@@YAJPEAVGEN_DTINFO@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsFunkyDispinterface(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62A04U)));
    return target(p0, p1);
}

// RVA 0x62A64; ?IsIdMungable@DYN_TYPEROOT@@QEAAHKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_IsIdMungable(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62A64U)));
    return target(self, p0, p1);
}

// RVA 0x62B74; ?IsInterfaceSupported@@YAJPEAUITypeInfo@@PEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_IsInterfaceSupported(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62B74U)));
    return target(p0, p1);
}

// RVA 0x62D40; ?IsReady@GEN_DTINFO@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IsReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62D40U)));
    return target(self);
}

// RVA 0x62D60; ?IterationNotInProgress@GEN_DTINFO@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_IterationNotInProgress(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62D60U)));
    return target(self);
}

// RVA 0x62D80; ?LayOut@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62D80U)));
    return target(self);
}

// RVA 0x62FF0; ?MakeDual@GEN_DTINFO@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_MakeDual(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x62FF0U)));
    return target(self);
}

// RVA 0x6319C; ?MakeHimptypeLevels@DYN_TYPEROOT@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_MakeHimptypeLevels(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6319CU)));
    return target(self);
}

// RVA 0x632D0; ?NotReady@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_NotReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x632D0U)));
    return target(self);
}

// RVA 0x632F4; ?PdfntbindSemiDeclared@DYN_TYPEROOT@@QEAAJPEAPEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_PdfntbindSemiDeclared(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x632F4U)));
    return target(self, p0);
}

// RVA 0x63350; ?QtdefnResultOfHfdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z; PDB internal.
[[nodiscard]] inline void* TYPE_DATA_QtdefnResultOfHfdefn(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void* (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63350U)));
    return target(self, p0, p1);
}

// RVA 0x63390; ?QueryInterface@GEN_DTINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63390U)));
    return target(self, p0, p1);
}

// RVA 0x63430; ?Read@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_Read(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63430U)));
    return target(self);
}

// RVA 0x63530; ?Read@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Read(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63530U)));
    return target(self);
}

// RVA 0x63540; ?ReadFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_ReadFixed(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63540U)));
    return target(self, p0);
}

// RVA 0x63600; ?ReleaseFuncDesc@GEN_DTINFO@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63600U)));
    target(self, p0);
}

// RVA 0x63610; ?ReleasePublicResources@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_ReleasePublicResources(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63610U)));
    target(self);
}

// RVA 0x63650; ?ReleaseTypeAttr@GEN_DTINFO@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63650U)));
    target(self, p0);
}

// RVA 0x636A0; ?ReleaseVarDesc@GEN_DTINFO@@UEAAXPEAUtagVARDESC@@@Z; PDB internal.
inline void GEN_DTINFO_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x636A0U)));
    target(self, p0);
}

// RVA 0x636B0; ?RemoveInternalRefs@GEN_DTINFO@@UEAAXXZ; PDB internal.
inline void GEN_DTINFO_RemoveInternalRefs(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x636B0U)));
    target(self);
}

// RVA 0x637C0; ?SetAlignment@GEN_DTINFO@@UEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x637C0U)));
    return target(self, p0);
}

// RVA 0x637E0; ?SetDocString@GEN_DTINFO@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x637E0U)));
    return target(self, p0);
}

// RVA 0x63820; ?SetFuncAndParamNames@GEN_DTINFO@@UEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63820U)));
    return target(self, p0, p1, p2);
}

// RVA 0x638D0; ?SetFuncDocString@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x638D0U)));
    return target(self, p0, p1);
}

// RVA 0x639C0; ?SetFuncHelpContext@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x639C0U)));
    return target(self, p0, p1);
}

// RVA 0x63A70; ?SetGuid@GEN_DTINFO@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63A70U)));
    return target(self, p0);
}

// RVA 0x63AB0; ?SetHelpContext@GEN_DTINFO@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63AB0U)));
    return target(self, p0);
}

// RVA 0x63AF0; ?SetImplTypeFlags@GEN_DTINFO@@UEAAJIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63AF0U)));
    return target(self, p0, p1);
}

// RVA 0x63B80; ?SetTypeDescAlias@GEN_DTINFO@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63B80U)));
    return target(self, p0);
}

// RVA 0x63C50; ?SetTypeFlags@GEN_DTINFO@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63C50U)));
    return target(self, p0);
}

// RVA 0x63E50; ?SetVarDocString@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63E50U)));
    return target(self, p0, p1);
}

// RVA 0x63F40; ?SetVarHelpContext@GEN_DTINFO@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63F40U)));
    return target(self, p0, p1);
}

// RVA 0x63FF0; ?SetVarName@GEN_DTINFO@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x63FF0U)));
    return target(self, p0, p1);
}

// RVA 0x64080; ?SetVersion@GEN_DTINFO@@UEAAJGG@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64080U)));
    return target(self, p0, p1);
}

// RVA 0x640E0; ?Write@DYN_TYPEROOT@@MEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_Write(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x640E0U)));
    return target(self);
}

// RVA 0x641A0; ?Write@GEN_DTINFO@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Write(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x641A0U)));
    return target(self);
}

// RVA 0x641B0; ?WriteFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteFixed(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x641B0U)));
    return target(self, p0);
}

// RVA 0x64250; ?WriteParts@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteParts(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64250U)));
    return target(self, p0);
}

// RVA 0x643D0; ?WriteToStream@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_WriteToStream(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x643D0U)));
    return target(self, p0);
}

// RVA 0x644B0; ?WriteToStream@GEN_DTINFO@@UEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_WriteToStream(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x644B0U)));
    return target(self, p0);
}

// RVA 0x644FC; ?ConvertBstrAlloc@@YAJKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrAlloc(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x644FCU)));
    return target(p0, p1);
}

// RVA 0x6452C; ?ConvertBstrToA@@YAJPEAGPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToA(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6452CU)));
    return target(p0, p1);
}

// RVA 0x645E0; ?ConvertBstrToAInPlace@@YAJPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToAInPlace(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x645E0U)));
    return target(p0);
}

// RVA 0x64628; ?ConvertBstrToWInPlace@@YAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertBstrToWInPlace(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64628U)));
    return target(p0);
}

// RVA 0x646D0; ?ConvertStringAlloc@@YAJKPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringAlloc(std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x646D0U)));
    return target(p0, p1);
}

// RVA 0x64734; ?ConvertStringFree@@YAXPEAD@Z; PDB internal.
inline void global_ConvertStringFree(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64734U)));
    target(p0);
}

// RVA 0x6477C; ?ConvertStringToW@@YAJPEBDPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ConvertStringToW(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6477CU)));
    return target(p0, p1);
}

// RVA 0x648D0; ?AddRef@STL_TYPEINFO@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t STL_TYPEINFO_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x648D0U)));
    return target(self);
}

// RVA 0x64910; ?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64910U)));
    return target(self, p0, p1);
}

// RVA 0x64950; ?QueryInterface@DYNTYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64950U)));
    return target(self, p0, p1);
}

// RVA 0x649F0; ?QueryInterface@STL_TYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x649F0U)));
    return target(self, p0, p1);
}

// RVA 0x64A90; ?RelInternalRef@STL_TYPEINFO@@QEAAXXZ; PDB internal.
inline void STL_TYPEINFO_RelInternalRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64A90U)));
    target(self);
}

// RVA 0x64B20; ?Release@STL_TYPEINFO@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t STL_TYPEINFO_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64B20U)));
    return target(self);
}

// RVA 0x64BC4; ?ReleasePartner@STL_TYPEINFO@@QEAAXXZ; PDB internal.
inline void STL_TYPEINFO_ReleasePartner(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64BC4U)));
    target(self);
}

// RVA 0x64BEC; ?SetContainingTypeLib@STL_TYPEINFO@@IEAAXPEAVGenericTypeLibOLE@@@Z; PDB internal.
inline void STL_TYPEINFO_SetContainingTypeLib(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64BECU)));
    target(self, p0);
}

// RVA 0x64C50; ?SetModified@STL_TYPEINFO@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t STL_TYPEINFO_SetModified(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64C50U)));
    return target(self, p0);
}

// RVA 0x64D30; ?AddRef@CDefnTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDefnTypeComp_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64D30U)));
    return target(self);
}

// RVA 0x64D30; ?AddRef@CPriv@CProxUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPriv_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64D30U)));
    return target(self);
}

// RVA 0x64D30; ?AddRef@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64D30U)));
    return target(self);
}

// RVA 0x64D50; ?Bind@CDefnTypeComp@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x64D50U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x650D0; ?BindType@CDefnTypeComp@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x650D0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x652CC; ?Create@CDefnTypeComp@@SAJPEAPEAV1@PEAVDEFN_TYPEBIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_Create(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x652CCU)));
    return target(p0, p1);
}

// RVA 0x65330; ?QueryInterface@CDefnTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDefnTypeComp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65330U)));
    return target(self, p0, p1);
}

// RVA 0x65470; ?Release@CDefnTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CDefnTypeComp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65470U)));
    return target(self);
}

// RVA 0x6550C; ?AddNameToTable@GENPROJ_BINDNAME_TABLE@@QEAAJIIHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_AddNameToTable(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2, std::int32_t p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6550CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x655CC; ?AddQgpbinddesc@GENPROJ_BINDNAME_TABLE@@IEAAXPEAUGENPROJ_BIND_DESC@@@Z; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_AddQgpbinddesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x655CCU)));
    target(self, p0);
}

// RVA 0x65678; ?AllocCaches@GENPROJ_BINDNAME_TABLE@@IEAAJII@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_AllocCaches(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65678U)));
    return target(self, p0, p1);
}

// RVA 0x65720; ?FreeCaches@GENPROJ_BINDNAME_TABLE@@IEAAXXZ; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_FreeCaches(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65720U)));
    target(self);
}

// RVA 0x6576C; ?GetBucketOfHlnam@GENPROJ_BINDNAME_TABLE@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BINDNAME_TABLE_GetBucketOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6576CU)));
    return target(self, p0);
}

// RVA 0x657A4; ?Hlnam@GENPROJ_BIND_DESC@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BIND_DESC_Hlnam(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x657A4U)));
    return target(self);
}

// RVA 0x657C8; ?IndexOfHlnam@GENPROJ_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t GENPROJ_BINDNAME_TABLE_IndexOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x657C8U)));
    return target(self, p0);
}

// RVA 0x65854; ?Read@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65854U)));
    return target(self, p0);
}

// RVA 0x65908; ?ReleaseResources@GENPROJ_BINDNAME_TABLE@@QEAAXXZ; PDB internal.
inline void GENPROJ_BINDNAME_TABLE_ReleaseResources(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65908U)));
    target(self);
}

// RVA 0x65994; ?RemoveNameFromTableOfIbucket@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_RemoveNameFromTableOfIbucket(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65994U)));
    return target(self, p0);
}

// RVA 0x65A54; ?SetTableSize@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_SetTableSize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65A54U)));
    return target(self, p0);
}

// RVA 0x65BEC; ?Write@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GENPROJ_BINDNAME_TABLE_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65BECU)));
    return target(self, p0);
}

// RVA 0x65CEC; ?AddInternalRef@DYN_TYPEBIND@@QEAAXXZ; PDB internal.
inline void DYN_TYPEBIND_AddInternalRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65CECU)));
    target(self);
}

// RVA 0x65D10; ?AddRef@DYN_TYPEBIND@@UEAAXXZ; PDB internal.
inline void DYN_TYPEBIND_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x65D10U)));
    target(self);
}

// RVA 0x66414; ?BuildBindNameTable@DYN_TYPEBIND@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_BuildBindNameTable(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66414U)));
    return target(self);
}

// RVA 0x664A0; ?GetAlignment@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetAlignment(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x664A0U)));
    return target(self);
}

// RVA 0x664B0; ?GetCbSize@DYN_TYPEBIND@@UEAAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_GetCbSize(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x664B0U)));
    return target(self);
}

// RVA 0x664BC; ?GetImplTypeFlags@VAR_DEFN@@QEBAGXZ; PDB internal.
[[nodiscard]] inline std::uint16_t VAR_DEFN_GetImplTypeFlags(const void* self) {
    using Fn = std::uint16_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x664BCU)));
    return target(self);
}

// RVA 0x664F0; ?GetOPvft@DYN_TYPEBIND@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_GetOPvft(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x664F0U)));
    return target(self);
}

// RVA 0x66500; ?GetTypeInfo@DYN_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66500U)));
    return target(self, p0);
}

// RVA 0x6654C; ?HdefnOfIndex@DYN_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_HdefnOfIndex(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6654CU)));
    return target(self, p0);
}

// RVA 0x66578; ?IndexFirstOfHlnam@DYN_BINDNAME_TABLE@@QEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_IndexFirstOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66578U)));
    return target(self, p0);
}

// RVA 0x665AC; ?IndexNextOfHlnam@DYN_BINDNAME_TABLE@@QEBAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_IndexNextOfHlnam(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x665ACU)));
    return target(self, p0, p1);
}

// RVA 0x665E0; ?QueryProtocol@DYN_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* DYN_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x665E0U)));
    return target(self, p0);
}

// RVA 0x6662C; ?Read@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6662CU)));
    return target(self, p0);
}

// RVA 0x66750; ?Release@DYN_TYPEBIND@@UEAAXXZ; PDB internal.
inline void DYN_TYPEBIND_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66750U)));
    target(self);
}

// RVA 0x66764; ?Write@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66764U)));
    return target(self, p0);
}

// RVA 0x66818; ?ReadByte@STREAM@@QEAAJPEAE@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_ReadByte(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66818U)));
    return target(self, p0);
}

// RVA 0x66830; ?ReadSz@STREAM@@QEAAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_ReadSz(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66830U)));
    return target(self, p0);
}

// RVA 0x668D4; ?ReadULong@STREAM@@QEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_ReadULong(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x668D4U)));
    return target(self, p0);
}

// RVA 0x668EC; ?ReadUShort@STREAM@@QEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_ReadUShort(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x668ECU)));
    return target(self, p0);
}

// RVA 0x66904; ?WriteByte@STREAM@@QEAAJE@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_WriteByte(void* self, std::uint8_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66904U)));
    return target(self, p0);
}

// RVA 0x66930; ?WriteULong@STREAM@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_WriteULong(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66930U)));
    return target(self, p0);
}

// RVA 0x6695C; ?WriteUShort@STREAM@@QEAAJG@Z; PDB internal.
[[nodiscard]] inline std::int32_t STREAM_WriteUShort(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6695CU)));
    return target(self, p0);
}

// RVA 0x66988; ?AddFuncDesc@TYPE_DATA@@QEAAJIPEAUtagFUNCDESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddFuncDesc(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66988U)));
    return target(self, p0, p1, p2);
}

// RVA 0x66F9C; ?AddImplType@TYPE_DATA@@QEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x66F9CU)));
    return target(self, p0, p1);
}

// RVA 0x670E0; ?AddVarDesc@TYPE_DATA@@QEAAJIPEAUtagVARDESC@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AddVarDesc(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x670E0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67454; ?AllocConstValOfVariant@TYPE_DATA@@AEAAJPEAUtagVARIANT@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocConstValOfVariant(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67454U)));
    return target(self, p0, p1);
}

// RVA 0x67714; ?AllocTypeDefnOfTypeDesc@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@IPEAGHPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocTypeDefnOfTypeDesc(void* self, void* p0, std::uint32_t p1, void* p2, std::int32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67714U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x67B70; ?AllocTypeDescOfTypeDefn@TYPE_DATA@@QEAAJIHPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocTypeDescOfTypeDefn(void* self, std::uint32_t p0, std::int32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67B70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x67E18; ?CArgsOpt@FUNC_TYPE_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_TYPE_DEFN_CArgsOpt(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67E18U)));
    return target(self);
}

// RVA 0x67E44; ?EquivTypeDefnsIgnoreByRef@@YAJPEAVTYPE_DATA@@HG0HGGPEAHH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_EquivTypeDefnsIgnoreByRef(void* p0, std::int32_t p1, std::uint16_t p2, void* p3, std::int32_t p4, std::uint16_t p5, std::uint16_t p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint16_t, void*, std::int32_t, std::uint16_t, std::uint16_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67E44U)));
    return target(p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x67FFC; ?GetDocumentation@TYPE_DATA@@QEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x67FFCU)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x68194; ?GetDynTypeBindOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAVDYN_TYPEBIND@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetDynTypeBindOfHvdefn(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68194U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6825C; ?GetEncodedHelpContext@TYPE_DATA@@QEAAJKPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetEncodedHelpContext(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6825CU)));
    return target(self, p0, p1);
}

// RVA 0x68300; ?GetFuncDefnForDoc@TYPE_DATA@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_GetFuncDefnForDoc(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68300U)));
    return target(self, p0);
}

// RVA 0x683E4; ?GetFuncDescOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetFuncDescOfHfdefn(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x683E4U)));
    return target(self, p0, p1);
}

// RVA 0x6869C; ?GetNames@TYPE_DATA@@QEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6869CU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x688A0; ?GetRefTypeOfImplType@TYPE_DATA@@QEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x688A0U)));
    return target(self, p0, p1);
}

// RVA 0x68930; ?GetTypeInfoOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUITypeInfo@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetTypeInfoOfHvdefn(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68930U)));
    return target(self, p0, p1, p2);
}

// RVA 0x68A68; ?GetVarDescOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_GetVarDescOfHvdefn(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68A68U)));
    return target(self, p0, p1);
}

// RVA 0x68E90; ?HchunkConstMbrVal@MBR_VAR_DEFN@@QEBAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t MBR_VAR_DEFN_HchunkConstMbrVal(const void* self) {
    using Fn = std::uint32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68E90U)));
    return target(self);
}

// RVA 0x68EC4; ?HchunkOfString@TYPE_DATA@@AEAAJPEADPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_HchunkOfString(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68EC4U)));
    return target(self, p0, p1);
}

// RVA 0x68F2C; ?HfdefnFirstOfHlnam@TYPE_DATA@@QEAAIIPEAW4tagINVOKEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HfdefnFirstOfHlnam(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68F2CU)));
    return target(self, p0, p1);
}

// RVA 0x68F4C; ?HfdefnNextOfHlnam@TYPE_DATA@@QEAAIIIPEAW4tagINVOKEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HfdefnNextOfHlnam(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68F4CU)));
    return target(self, p0, p1, p2);
}

// RVA 0x68F88; ?HfdefnOfIndex@TYPE_DATA@@QEAAJIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_HfdefnOfIndex(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68F88U)));
    return target(self, p0, p1);
}

// RVA 0x68FC0; ?HmvdefnOfIndex@TYPE_DATA@@AEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HmvdefnOfIndex(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68FC0U)));
    return target(self, p0);
}

// RVA 0x68FE0; ?HvdefnOfHlnam@TYPE_DATA@@QEAAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HvdefnOfHlnam(void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x68FE0U)));
    return target(self, p0);
}

// RVA 0x69014; ?IsSub@FUNC_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_DEFN_IsSub(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69014U)));
    return target(self);
}

// RVA 0x69050; ?PbConstVal@@YAPEAEPEAVTYPE_DATA@@PEAVVAR_DEFN@@@Z; PDB internal.
[[nodiscard]] inline void* global_PbConstVal(void* p0, void* p1) {
    using Fn = void* (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69050U)));
    return target(p0, p1);
}

// RVA 0x69094; ?QtdefnOfHvdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z; PDB internal.
[[nodiscard]] inline void* TYPE_DATA_QtdefnOfHvdefn(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void* (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69094U)));
    return target(self, p0, p1);
}

// RVA 0x690CC; ?SetFuncAndParamNamesOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetFuncAndParamNamesOfHfdefn(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x690CCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x69254; ?SetVarName@TYPE_DATA@@QEAAJIPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69254U)));
    return target(self, p0, p1);
}

// RVA 0x69310; ?StringOfHchunk@TYPE_DATA@@QEAAJIPEAPEAD@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_StringOfHchunk(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69310U)));
    return target(self, p0, p1);
}

// RVA 0x69390; ?UHelpContextOfEncoding@TYPE_DATA@@QEAAKG@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_UHelpContextOfEncoding(void* self, std::uint16_t p0) {
    using Fn = std::uint32_t (*)(void*, std::uint16_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69390U)));
    return target(self, p0);
}

// RVA 0x693D0; ?UpdateADocString@TYPE_DATA@@QEAAJPEAVDOCSTR_MGR@@IPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_UpdateADocString(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x693D0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x69474; ?UpdateDocStrings@TYPE_DATA@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_UpdateDocStrings(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69474U)));
    return target(self);
}

// RVA 0x69E8C; ?CheckRemainingDep@IMPMGR@@QEAAJPEAW4DEPEND_KIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_CheckRemainingDep(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x69E8CU)));
    return target(self, p0);
}

// RVA 0x6A12C; ?GetHimptypeIfExists@IMPMGR@@QEAAIPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::uint32_t IMPMGR_GetHimptypeIfExists(void* self, void* p0) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A12CU)));
    return target(self, p0);
}

// RVA 0x6A1B8; ?HimptypeAlloc@IMPMGR@@AEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_HimptypeAlloc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A1B8U)));
    return target(self, p0);
}

// RVA 0x6A2DC; ?Init@IMPMGR@@QEAAJPEAVSHEAP_MGR@@PEAVBLK_DESC@@1PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Init(void* self, void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A2DCU)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x6A380; ?Read@IMPMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A380U)));
    return target(self, p0);
}

// RVA 0x6A4BC; ?SetPtinfo@IMPMGR@@AEAAJIPEAUITypeInfo@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_SetPtinfo(void* self, std::uint32_t p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A4BCU)));
    return target(self, p0, p1, p2);
}

// RVA 0x6A5BC; ?Unref@IMPMGR@@QEAAXI@Z; PDB internal.
inline void IMPMGR_Unref(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A5BCU)));
    target(self, p0);
}

// RVA 0x6A5DC; ?Write@IMPMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A5DCU)));
    return target(self, p0);
}

// RVA 0x6A6A4; ?WriteLayoutEntries@IMPMGR@@QEAAJPEAVSTREAM@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t IMPMGR_WriteLayoutEntries(void* self, void* p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A6A4U)));
    return target(self, p0, p1);
}

// RVA 0x6A750; ?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DEFN_TYPEBIND_GetOPvft(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A750U)));
    return target(self);
}

// RVA 0x6A760; ?QueryProtocol@DEFN_TYPEBIND@@UEAAPEAXPEBG@Z; PDB internal.
[[nodiscard]] inline void* DEFN_TYPEBIND_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A760U)));
    return target(self, p0);
}

// RVA 0x6A940; ?AddRef@DYN_TYPEMEMBERS@@UEAAXXZ; PDB internal.
inline void DYN_TYPEMEMBERS_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A940U)));
    target(self);
}

// RVA 0x6A9B8; ?AllocHmembers@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_AllocHmembers(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6A9B8U)));
    return target(self);
}

// RVA 0x6ACC4; ?BuildNameCache@DYN_TYPEMEMBERS@@QEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_BuildNameCache(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6ACC4U)));
    return target(self, p0);
}

// RVA 0x6AF24; ?GenerateOverrides@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_GenerateOverrides(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AF24U)));
    return target(self);
}

// RVA 0x6AFE0; ?GetSize@DYN_TYPEMEMBERS@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_TYPEMEMBERS_GetSize(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6AFE0U)));
    return target(self);
}

// RVA 0x6B3E8; ?GetSizeAlignmentOfHtdefnUdt@DYN_TYPEMEMBERS@@QEAAJIPEAI0@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_GetSizeAlignmentOfHtdefnUdt(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B3E8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6B4E0; ?Init@DYN_TYPEMEMBERS@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B4E0U)));
    return target(self, p0, p1);
}

// RVA 0x6B5C0; ?IsHresultSub@FUNC_DEFN@@QEBAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t FUNC_DEFN_IsHresultSub(const void* self) {
    using Fn = std::int32_t (*)(const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B5C0U)));
    return target(self);
}

// RVA 0x6B600; ?IsLaidOut@DYN_TYPEMEMBERS@@UEAAHXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_IsLaidOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B600U)));
    return target(self);
}

// RVA 0x6B614; ?Layout@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_Layout(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B614U)));
    return target(self);
}

// RVA 0x6B838; ?LayoutMembers@DYN_TYPEMEMBERS@@IEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_LayoutMembers(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6B838U)));
    return target(self);
}

// RVA 0x6BB60; ?MakeLaidOut@DYN_TYPEMEMBERS@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_MakeLaidOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BB60U)));
    return target(self);
}

// RVA 0x6BBBC; ?PnodeOfHlnam@PROPERTY_NODE@@QEAAPEAU1@I@Z; PDB internal.
[[nodiscard]] inline void* PROPERTY_NODE_PnodeOfHlnam(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BBBCU)));
    return target(self, p0);
}

// RVA 0x6BBE0; ?Release@DYN_TYPEMEMBERS@@UEAAXXZ; PDB internal.
inline void DYN_TYPEMEMBERS_Release(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BBE0U)));
    target(self);
}

// RVA 0x6BBF8; ?UpdateBinderOptimization@DYN_TYPEMEMBERS@@IEAAJIIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_UpdateBinderOptimization(void* self, std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BBF8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6BDCC; ?UpdateNameCacheOfBaseClass@DYN_TYPEMEMBERS@@IEAAJPEAUITypeInfo@@I@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_UpdateNameCacheOfBaseClass(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6BDCCU)));
    return target(self, p0, p1);
}

// RVA 0x6C19C; ?VerifyProperties@@YAJPEAVDYN_TYPEROOT@@PEAUPROPERTY_NODE@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VerifyProperties(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C19CU)));
    return target(p0, p1);
}

// RVA 0x6C76C; ?AllocArrayDescriptor@TYPE_DATA@@AEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocArrayDescriptor(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C76CU)));
    return target(self, p0, p1);
}

// RVA 0x6C7F8; ?AllocFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocFuncDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C7F8U)));
    return target(self, p0, p1);
}

// RVA 0x6C89C; ?AllocMbrVarDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocMbrVarDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C89CU)));
    return target(self, p0, p1);
}

// RVA 0x6C930; ?AllocVardefnPredeclared@TYPE_DATA@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocVardefnPredeclared(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6C930U)));
    return target(self);
}

// RVA 0x6CB58; ?AllocVirtualFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_AllocVirtualFuncDefn(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CB58U)));
    return target(self, p0, p1);
}

// RVA 0x6CBFC; ?DefnSize@TYPE_DEFN@@QEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DEFN_DefnSize(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CBFCU)));
    return target(self);
}

// RVA 0x6CC60; ?FreeArrayDescriptor@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeArrayDescriptor(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CC60U)));
    target(self, p0);
}

// RVA 0x6CC98; ?FreeFuncDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeFuncDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CC98U)));
    target(self, p0);
}

// RVA 0x6CE1C; ?FreeMbrVarDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeMbrVarDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CE1CU)));
    target(self, p0);
}

// RVA 0x6CF5C; ?FreeTypeDefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeTypeDefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CF5CU)));
    target(self, p0);
}

// RVA 0x6CFA4; ?FreeTypeDefnResources@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_FreeTypeDefnResources(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6CFA4U)));
    target(self, p0);
}

// RVA 0x6D040; ?HdefnOfHmember@TYPE_DATA@@QEAAIKPEAI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HdefnOfHmember(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D040U)));
    return target(self, p0, p1);
}

// RVA 0x6D0B0; ?HfdefnOfHmember@TYPE_DATA@@QEBAIKI@Z; PDB internal.
[[nodiscard]] inline std::uint32_t TYPE_DATA_HfdefnOfHmember(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D0B0U)));
    return target(self, p0, p1);
}

// RVA 0x6D110; ?Init@TYPE_DATA@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Init(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D110U)));
    return target(self, p0, p1);
}

// RVA 0x6D1A0; ?Read@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D1A0U)));
    return target(self, p0);
}

// RVA 0x6D304; ?ReleaseDllentrydefn@TYPE_DATA@@QEAAXI@Z; PDB internal.
inline void TYPE_DATA_ReleaseDllentrydefn(void* self, std::uint32_t p0) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D304U)));
    target(self, p0);
}

// RVA 0x6D394; ?Write@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t TYPE_DATA_Write(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D394U)));
    return target(self, p0);
}

// RVA 0x6D534; ?AllocDllentrydefn@ENTRYMGR@@AEAAJPEAIIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_AllocDllentrydefn(void* self, void* p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D534U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6D5C4; ?DllEntryNameOfHchunk@ENTRYMGR@@QEAAJIPEADI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_DllEntryNameOfHchunk(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D5C4U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6D614; ?GetAddressOfDllentry@ENTRYMGR@@QEAAJIPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_GetAddressOfDllentry(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D614U)));
    return target(self, p0, p1);
}

// RVA 0x6D850; ?Read@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ENTRYMGR_Read(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D850U)));
    return target(self, p0);
}

// RVA 0x6D8F4; ?ReleaseLibrary@@YAXPEAUHINSTANCE__@@@Z; PDB internal.
inline void global_ReleaseLibrary(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D8F4U)));
    target(p0);
}

// RVA 0x6D920; ?GetIDsOfNames@GEN_DTINFO@@UEAAJPEAPEAGIPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6D920U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6DDF4; ?GetInvokeArgs@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_GetInvokeArgs(void* self, std::uint32_t p0, void* p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6, void* p7, std::int32_t p8) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint16_t, void*, void*, void*, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6DDF4U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7, p8);
}

// RVA 0x6E450; ?Invoke@GEN_DTINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6E450U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x6EE08; ?VariantVtOfHtdefn@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@HPEAGPEAU_GUID@@PEAPEAUIRecordInfo@@1@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_DTINFO_VariantVtOfHtdefn(void* self, std::uint32_t p0, void* p1, std::int32_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EE08U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x6EEC4; ?FindIndexOfHlnam@DYN_BINDNAME_TABLE@@IEBAIII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_FindIndexOfHlnam(const void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EEC4U)));
    return target(self, p0, p1);
}

// RVA 0x6EF38; ?GetBucketOfHlnam@DYN_BINDNAME_TABLE@@IEBAII@Z; PDB internal.
[[nodiscard]] inline std::uint32_t DYN_BINDNAME_TABLE_GetBucketOfHlnam(const void* self, std::uint32_t p0) {
    using Fn = std::uint32_t (*)(const void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EF38U)));
    return target(self, p0);
}

// RVA 0x6EF70; ?ReleaseTable@DYN_BINDNAME_TABLE@@QEAAXXZ; PDB internal.
inline void DYN_BINDNAME_TABLE_ReleaseTable(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EF70U)));
    target(self);
}

// RVA 0x6EFA8; ?SetTableSize@DYN_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_SetTableSize(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6EFA8U)));
    return target(self, p0);
}

// RVA 0x6F040; ?TraverseDefnList@DYN_BINDNAME_TABLE@@IEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t DYN_BINDNAME_TABLE_TraverseDefnList(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F040U)));
    return target(self, p0);
}

// RVA 0x6F710; ?SetItemCustomData@CTypeLib2@@QEAAJAEBU_GUID@@PEAUtagVARIANT@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetItemCustomData(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6F710U)));
    return target(self, p0, p1, p2);
}

// RVA 0x6FC38; ?FreeChunk@HEAP@@QEAAXKK@Z; PDB internal.
inline void HEAP_FreeChunk(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FC38U)));
    target(self, p0, p1);
}

// RVA 0x6FC64; ?WriteHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t HEAP_WriteHeader(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FC64U)));
    return target(self, p0);
}

// RVA 0x6FDC8; ?AddressOfModuleFunc@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAUtagFuncDescr@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_AddressOfModuleFunc(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x6FDC8U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70120; ?BindType@CTypeInfo2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70120U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x70150; ?CreateInstance@CTypeInfo2@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70150U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70270; ?DefineFuncAsDllEntry@CTypeInfo2@@UEAAJIPEAG0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70270U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70460; ?DeleteFuncDesc@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteFuncDesc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70460U)));
    return target(self, p0);
}

// RVA 0x70570; ?DeleteImplType@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteImplType(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70570U)));
    return target(self, p0);
}

// RVA 0x70660; ?DeleteVarDesc@CTypeInfo2@@UEAAJI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteVarDesc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70660U)));
    return target(self, p0);
}

// RVA 0x706E0; ?DeleteVarDescByMemId@CTypeInfo2@@UEAAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_DeleteVarDescByMemId(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x706E0U)));
    return target(self, p0);
}

// RVA 0x70740; ?GetAllCustData@CTypeInfo2@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70740U)));
    return target(self, p0);
}

// RVA 0x70790; ?GetAllFuncCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllFuncCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70790U)));
    return target(self, p0, p1);
}

// RVA 0x707D0; ?GetAllImplTypeCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllImplTypeCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x707D0U)));
    return target(self, p0, p1);
}

// RVA 0x70810; ?GetAllParamCustData@CTypeInfo2@@UEAAJIIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70810U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70870; ?GetAllVarCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetAllVarCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70870U)));
    return target(self, p0, p1);
}

// RVA 0x708B0; ?GetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x708B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x708E0; ?GetImplTypeCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetImplTypeCustDataInternal(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x708E0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x709A4; ?GetRefCount@CTypeInfo2@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetRefCount(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x709A4U)));
    return target(self);
}

// RVA 0x70A10; ?GetTypeFlags@CTypeInfo2@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetTypeFlags(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70A10U)));
    return target(self, p0);
}

// RVA 0x70A40; ?GetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70A40U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70A70; ?GetVarCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarCustDataInternal(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70A70U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x70B40; ?GetVarIndexOfMemId@CTypeInfo2@@UEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_GetVarIndexOfMemId(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70B40U)));
    return target(self, p0, p1);
}

// RVA 0x70BC0; ?Invalidate@CTypeInfo2@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_Invalidate(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70BC0U)));
    return target(self);
}

// RVA 0x70C00; ?SetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70C00U)));
    return target(self, p0, p1);
}

// RVA 0x70C90; ?SetDocString@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70C90U)));
    return target(self, p0);
}

// RVA 0x70D10; ?SetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70D10U)));
    return target(self, p0, p1, p2);
}

// RVA 0x70E30; ?SetFuncDocString@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70E30U)));
    return target(self, p0, p1);
}

// RVA 0x70F40; ?SetFuncHelpStringContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetFuncHelpStringContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x70F40U)));
    return target(self, p0, p1);
}

// RVA 0x71040; ?SetHelpStringContext@CTypeInfo2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetHelpStringContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71040U)));
    return target(self, p0);
}

// RVA 0x710B0; ?SetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x710B0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71190; ?SetName@CTypeInfo2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71190U)));
    return target(self, p0);
}

// RVA 0x712B0; ?SetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x712B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x713E0; ?SetTypeDescAlias@CTypeInfo2@@UEAAJPEAUtagTYPEDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x713E0U)));
    return target(self, p0);
}

// RVA 0x714A0; ?SetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x714A0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x71580; ?SetVarDocString@CTypeInfo2@@UEAAJIPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71580U)));
    return target(self, p0, p1);
}

// RVA 0x71660; ?SetVarHelpStringContext@CTypeInfo2@@UEAAJIK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeInfo2_SetVarHelpStringContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71660U)));
    return target(self, p0, p1);
}

// RVA 0x71750; ?DeleteTypeInfo@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_DeleteTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71750U)));
    return target(self, p0);
}

// RVA 0x71944; ?FindAllNamesSlowly@CTypeLib2@@QEAAJPEAGKKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_FindAllNamesSlowly(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71944U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x71B40; ?FindName@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71B40U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x71D80; ?GetAllCustData@CTypeLib2@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71D80U)));
    return target(self, p0);
}

// RVA 0x71DC0; ?GetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71DC0U)));
    return target(self, p0, p1);
}

// RVA 0x71E00; ?GetLibStatistics@CTypeLib2@@UEAAJPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_GetLibStatistics(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71E00U)));
    return target(self, p0, p1);
}

// RVA 0x71E30; ?GetTypeInfoCount@CTypeLib2@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CTypeLib2_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71E30U)));
    return target(self);
}

// RVA 0x71E80; ?SetAFileName@CTypeLib2@@QEAAJPEAGI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetAFileName(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71E80U)));
    return target(self, p0, p1);
}

// RVA 0x71F50; ?SetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71F50U)));
    return target(self, p0, p1);
}

// RVA 0x71F70; ?SetDocString@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71F70U)));
    return target(self, p0);
}

// RVA 0x71FA0; ?SetHelpFileName@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpFileName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71FA0U)));
    return target(self, p0);
}

// RVA 0x71FC0; ?SetHelpStringContext@CTypeLib2@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpStringContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71FC0U)));
    return target(self, p0);
}

// RVA 0x71FD0; ?SetHelpStringDll@CTypeLib2@@UEAAJPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CTypeLib2_SetHelpStringDll(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71FD0U)));
    return target(self, p0);
}

// RVA 0x71FE8; ?UpdateNameBindingInfo@CTypeLib2@@QEAAXKPEAUNameEntry@@@Z; PDB internal.
inline void CTypeLib2_UpdateNameBindingInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = void (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x71FE8U)));
    target(self, p0, p1);
}

// RVA 0x72098; ?DeleteElemDescr@ElemInfoTable@@QEAAXPEAVCTypeLib2@@I@Z; PDB internal.
inline void ElemInfoTable_DeleteElemDescr(void* self, void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72098U)));
    target(self, p0, p1);
}

// RVA 0x72120; ?ExpandFuncDescr@ElemInfoTable@@QEAAJKPEAPEAUtagFuncDescr@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_ExpandFuncDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72120U)));
    return target(self, p0, p1);
}

// RVA 0x722C0; ?ExpandVarDescr@ElemInfoTable@@QEAAJKPEAPEAUtagVarDescr@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_ExpandVarDescr(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x722C0U)));
    return target(self, p0, p1);
}

// RVA 0x72388; ?GetVarIndexOfMemid@ElemInfoTable@@QEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t ElemInfoTable_GetVarIndexOfMemid(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72388U)));
    return target(self, p0, p1);
}

// RVA 0x72ED0; ?GetBstr@@YAJAEAPEAG0PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetBstr(void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x72ED0U)));
    return target(p0, p1, p2);
}

// RVA 0x73CD4; ?Div128By96@@YAKPEAK0@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_Div128By96(void* p0, void* p1) {
    using Fn = std::uint32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73CD4U)));
    return target(p0, p1);
}

// RVA 0x73EEC; ?FullDiv64By32@@YAKPEA_KK@Z; PDB internal.
[[nodiscard]] inline std::uint32_t global_FullDiv64By32(void* p0, std::uint32_t p1) {
    using Fn = std::uint32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73EECU)));
    return target(p0, p1);
}

// RVA 0x73F8C; ?SearchScale@@YAHKKH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_SearchScale(std::uint32_t p0, std::uint32_t p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x73F8CU)));
    return target(p0, p1, p2);
}

// RVA 0x74100; ?AlignAndZeroGap@@YAXAEAPEAEE@Z; PDB internal.
inline void global_AlignAndZeroGap(void* p0, std::uint8_t p1) {
    using Fn = void (*)(void*, std::uint8_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74100U)));
    target(p0, p1);
}

// RVA 0x7454C; ?GetDispProperty@@YAJPEAUIDispatch@@KGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetDispProperty(void* p0, std::uint32_t p1, std::uint16_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint16_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7454CU)));
    return target(p0, p1, p2, p3);
}

// RVA 0x74598; ?nls_number_to_bstr@@YAJKKPEAGPEAPEAGH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_nls_number_to_bstr(std::uint32_t p0, std::uint32_t p1, void* p2, void* p3, std::int32_t p4) {
    using Fn = std::int32_t (*)(std::uint32_t, std::uint32_t, void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x74598U)));
    return target(p0, p1, p2, p3, p4);
}

// RVA 0x75300; ?GetDocumentation@CDispTypeInfo@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75300U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x75380; ?GetNames@CDispTypeInfo@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75380U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x75480; ?GetRefTypeInfo@CDispTypeInfo@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75480U)));
    return target(self, p0, p1);
}

// RVA 0x754E0; ?GetRefTypeOfImplType@CDispTypeInfo@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x754E0U)));
    return target(self, p0, p1);
}

// RVA 0x75500; ?GetTypeAttr@CDispTypeInfo@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75500U)));
    return target(self, p0);
}

// RVA 0x755C0; ?GetVarDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x755C0U)));
    return target(self, p0, p1);
}

// RVA 0x755D0; ?QueryInterface@CDispTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispTypeInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x755D0U)));
    return target(self, p0, p1);
}

// RVA 0x75630; ?ReleaseFuncDesc@CDispTypeInfo@@UEAAXPEAUtagFUNCDESC@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75630U)));
    target(self, p0);
}

// RVA 0x75660; ?ReleaseTypeAttr@CDispTypeInfo@@UEAAXPEAUtagTYPEATTR@@@Z; PDB internal.
inline void CDispTypeInfo_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75660U)));
    target(self, p0);
}

// RVA 0x756C0; ?GetTypeInfoCount@CStdDisp@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStdDisp_GetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x756C0U)));
    return target(self, p0);
}

// RVA 0x75770; ?CreateProxy@COleAutomationPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_CreateProxy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75770U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x75AE0; ?CreateStub@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_CreateStub(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75AE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x75DD0; ?QueryInterface@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75DD0U)));
    return target(self, p0, p1);
}

// RVA 0x75E40; ?Release@COleAutomationPSFactory@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t COleAutomationPSFactory_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x75E40U)));
    return target(self);
}

// RVA 0x76EF0; ?CreateInstance@CStubRecordInfoCF@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76EF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x76F1C; ?DispUDT@@YAHPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DispUDT(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x76F1CU)));
    return target(p0);
}

// RVA 0x770F0; ?GetField@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetField(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x770F0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x77190; ?GetFieldNames@CRecordInfo@@UEAAJPEAKPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetFieldNames(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77190U)));
    return target(self, p0, p1);
}

// RVA 0x77290; ?GetFieldNoCopy@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetFieldNoCopy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77290U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x77340; ?GetMarshalSizeMax@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77340U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x77360; ?GetName@CRecordInfo@@UEAAJPEAPEAG@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77360U)));
    return target(self, p0);
}

// RVA 0x773AC; ?GetRpcTypeMarshal@@YAJPEAUITypeInfo@@PEAPEAUITypeMarshal@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetRpcTypeMarshal(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x773ACU)));
    return target(p0, p1);
}

// RVA 0x77440; ?GetTypeInfo@CRecordInfo@@UEAAJPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77440U)));
    return target(self, p0);
}

// RVA 0x77480; ?IndexOfField@CRecordInfo@@UEAAJPEBGPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IndexOfField(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77480U)));
    return target(self, p0, p1);
}

// RVA 0x77654; ?IsTrusted@CRecordInfo@@SAHPEAUIRecordInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_IsTrusted(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77654U)));
    return target(p0);
}

// RVA 0x776F0; ?MakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MakeVar(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x776F0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x77D70; ?MakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAPEAUtagSAFEARRAY@@PEAXKPEAUtagVARIANT@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_MakeVarNoCopy(void* self, void* p0, void* p1, void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x77D70U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x781F0; ?PutField@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_PutField(void* self, std::uint32_t p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x781F0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x782A0; ?PutFieldNoCopy@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_PutFieldNoCopy(void* self, std::uint32_t p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x782A0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x78380; ?QueryInterface@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubRecordInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78380U)));
    return target(self, p0, p1);
}

// RVA 0x783D0; ?RecordCreateCopy@CRecordInfo@@UEAAJPEAXPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordCreateCopy(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x783D0U)));
    return target(self, p0, p1);
}

// RVA 0x78500; ?RecordDestroy@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordDestroy(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78500U)));
    return target(self, p0);
}

// RVA 0x78540; ?RecordInit@CRecordInfo@@UEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_RecordInit(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78540U)));
    return target(self, p0);
}

// RVA 0x785A0; ?RemoveInd@@YAXPEAUtagVARIANT@@@Z; PDB internal.
inline void global_RemoveInd(void* p0) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x785A0U)));
    target(p0);
}

// RVA 0x786B0; ?TakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVar(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x786B0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x78D40; ?TakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarNoCopy(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x78D40U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x79190; ?TakeVarNoCopyRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarNoCopyRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79190U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x791F0; ?TakeVarRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CRecordInfo_TakeVarRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x791F0U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x79438; ?VtTdescToVar@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VtTdescToVar(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x79438U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x7A69C; ?DuplicateString@@YAPEAGPEAG@Z; PDB internal.
[[nodiscard]] inline void* global_DuplicateString(void* p0) {
    using Fn = void* (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7A69CU)));
    return target(p0);
}

// RVA 0x7B108; ?GetMediumDateFormat@@YAXAEAPEAEK@Z; PDB internal.
inline void global_GetMediumDateFormat(void* p0, std::uint32_t p1) {
    using Fn = void (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B108U)));
    target(p0, p1);
}

// RVA 0x7B1EC; ?GetNlsFormat@@YAXKAEAPEAEK@Z; PDB internal.
inline void global_GetNlsFormat(std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = void (*)(std::uint32_t, void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7B1ECU)));
    target(p0, p1, p2);
}

// RVA 0x7BAD0; ?CacheFuncDescs@CProxUniv@@QEAAJPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_CacheFuncDescs(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BAD0U)));
    return target(self, p0);
}

// RVA 0x7BC50; ?CanWeRemoteIt@@YAJPEAUITypeInfo@@PEAPEAU1@PEAGPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_CanWeRemoteIt(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BC50U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x7BDF0; ?Connect@CPriv@CProxUniv@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BDF0U)));
    return target(self, p0);
}

// RVA 0x7BE60; ?Connect@CStubUniv@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BE60U)));
    return target(self, p0);
}

// RVA 0x7BEC0; ?CountRefs@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BEC0U)));
    return target(self);
}

// RVA 0x7BEDC; ?Create@CProxUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAU2@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7BEDCU)));
    return target(p0, p1, p2);
}

// RVA 0x7C084; ?Create@CStubUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C084U)));
    return target(p0, p1, p2);
}

// RVA 0x7C160; ?DebugServerQueryInterface@CStubUniv@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C160U)));
    return target(self, p0);
}

// RVA 0x7C180; ?Disconnect@CPriv@CProxUniv@@UEAAXXZ; PDB internal.
inline void CPriv_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C180U)));
    target(self);
}

// RVA 0x7C1C0; ?Disconnect@CStubUniv@@UEAAXXZ; PDB internal.
inline void CStubUniv_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C1C0U)));
    target(self);
}

// RVA 0x7C20C; ?DispatchMethod@CStubUniv@@QEAAJH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_DispatchMethod(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C20CU)));
    return target(self, p0);
}

// RVA 0x7C674; ?GetVtableSize@CVtableSizeCache@@SAJAEBU_GUID@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CVtableSizeCache_GetVtableSize(const void* p0, void* p1) {
    using Fn = std::int32_t (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C674U)));
    return target(p0, p1);
}

// RVA 0x7C830; ?Invoke@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C830U)));
    return target(self, p0, p1);
}

// RVA 0x7C9A0; ?IsIIDSupported@CStubUniv@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubUniv_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C9A0U)));
    return target(self, p0);
}

// RVA 0x7C9CC; ?Lookup@CVtableSizeCache@@CAPEAUVtableSize@1@AEBU_GUID@@PEAH@Z; PDB internal.
[[nodiscard]] inline void* CVtableSizeCache_Lookup(const void* p0, void* p1) {
    using Fn = void* (*)(const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7C9CCU)));
    return target(p0, p1);
}

// RVA 0x7CA5C; ?PSInit@CProxUniv@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_PSInit(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CA5CU)));
    return target(self);
}

// RVA 0x7CBC4; ?PSInit@CStubUniv@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_PSInit(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CBC4U)));
    return target(self);
}

// RVA 0x7CCB0; ?QueryInterface@CPriv@CProxUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CCB0U)));
    return target(self, p0, p1);
}

// RVA 0x7CD80; ?QueryInterface@CStubUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CD80U)));
    return target(self, p0, p1);
}

// RVA 0x7CE30; ?Release@CPriv@CProxUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPriv_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CE30U)));
    return target(self);
}

// RVA 0x7CE70; ?Release@CStubUniv@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubUniv_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CE70U)));
    return target(self);
}

// RVA 0x7CEE0; ?ReleaseMarshalBuffer@CPriv@CProxUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPriv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CEE0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7CEF0; ?ReleaseMarshalBuffer@CProxUniv@@QEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CProxUniv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7CEF0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7D040; ?ReleaseMarshalBuffer@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubUniv_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D040U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7D2A8; ?TryInvokeCall@@YAJPEAVCProxUniv@@PEAUIStream@@J@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_TryInvokeCall(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D2A8U)));
    return target(p0, p1, p2);
}

// RVA 0x7D2E4; ?VarVtOfIface@@YAJPEAUITypeInfo@@PEAUtagTYPEATTR@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfIface(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D2E4U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x7D320; ?VarVtOfTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfTypeDesc(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D320U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x7D504; ?VarVtOfUDT@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_VarVtOfUDT(void* p0, void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7D504U)));
    return target(p0, p1, p2, p3);
}

// RVA 0x7DE90; ?AddRef@CPDDispImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDDispImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DE90U)));
    return target(self);
}

// RVA 0x7DEB0; ?AddRef@CPDProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DEB0U)));
    return target(self);
}

// RVA 0x7DED0; ?AddRef@CPDUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DED0U)));
    return target(self);
}

// RVA 0x7DEF0; ?Connect@CPDProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DEF0U)));
    return target(self, p0);
}

// RVA 0x7DF44; ?Create@CProxDisp@@SAPEAUIUnknown@@PEAU2@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CProxDisp_Create(void* p0, const void* p1) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DF44U)));
    return target(p0, p1);
}

// RVA 0x7DFC0; ?Disconnect@CPDProxImpl@@UEAAXXZ; PDB internal.
inline void CPDProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7DFC0U)));
    target(self);
}

// RVA 0x7E000; ?GetIDsOfNames@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetIDsOfNames(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E000U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x7E050; ?GetTypeInfo@CPDDispImpl@@UEAAJIKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetTypeInfo(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E050U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7E090; ?GetTypeInfoCount@CPDDispImpl@@UEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_GetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E090U)));
    return target(self, p0);
}

// RVA 0x7E0B0; ?Invoke@CPDDispImpl@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_Invoke(void* self, std::int32_t p0, const void* p1, std::uint32_t p2, std::uint16_t p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, const void*, std::uint32_t, std::uint16_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7E0B0U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// RVA 0x7EC80; ?QueryInterface@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EC80U)));
    return target(self, p0, p1);
}

// RVA 0x7ECA0; ?QueryInterface@CPDProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ECA0U)));
    return target(self, p0, p1);
}

// RVA 0x7ECB0; ?QueryInterface@CPDUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPDUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ECB0U)));
    return target(self, p0, p1);
}

// RVA 0x7ED80; ?Release@CPDDispImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDDispImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7ED80U)));
    return target(self);
}

// RVA 0x7EDA0; ?Release@CPDProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EDA0U)));
    return target(self);
}

// RVA 0x7EDB0; ?Release@CPDUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPDUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EDB0U)));
    return target(self);
}

// RVA 0x7EE00; ?SysKind@CPDDispImpl@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPDDispImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EE00U)));
    return target(self);
}

// RVA 0x7EF90; ?AddRef@CPEVEnumVARIANTImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVEnumVARIANTImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EF90U)));
    return target(self);
}

// RVA 0x7EF90; ?AddRef@CPSupErrSupImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrSupImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EF90U)));
    return target(self);
}

// RVA 0x7EF90; ?AddRef@CPTITypeInfoImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTITypeInfoImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EF90U)));
    return target(self);
}

// RVA 0x7EFB0; ?AddRef@CPEVProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EFB0U)));
    return target(self);
}

// RVA 0x7EFB0; ?AddRef@CPSupErrProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EFB0U)));
    return target(self);
}

// RVA 0x7EFB0; ?AddRef@CPTIProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EFB0U)));
    return target(self);
}

// RVA 0x7EFD0; ?AddRef@CPEVUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EFD0U)));
    return target(self);
}

// RVA 0x7EFD0; ?AddRef@CPSupErrUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EFD0U)));
    return target(self);
}

// RVA 0x7EFD0; ?AddRef@CPTIUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EFD0U)));
    return target(self);
}

// RVA 0x7EFF0; ?Clone@CPEVEnumVARIANTImpl@@UEAAJPEAPEAUIEnumVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7EFF0U)));
    return target(self, p0);
}

// RVA 0x7F100; ?Connect@CPEVProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F100U)));
    return target(self, p0);
}

// RVA 0x7F100; ?Connect@CPSupErrProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F100U)));
    return target(self, p0);
}

// RVA 0x7F100; ?Connect@CPTIProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F100U)));
    return target(self, p0);
}

// RVA 0x7F150; ?Disconnect@CPEVProxImpl@@UEAAXXZ; PDB internal.
inline void CPEVProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F150U)));
    target(self);
}

// RVA 0x7F150; ?Disconnect@CPSupErrProxImpl@@UEAAXXZ; PDB internal.
inline void CPSupErrProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F150U)));
    target(self);
}

// RVA 0x7F150; ?Disconnect@CPTIProxImpl@@UEAAXXZ; PDB internal.
inline void CPTIProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F150U)));
    target(self);
}

// RVA 0x7F190; ?Next@CPEVEnumVARIANTImpl@@UEAAJKPEAUtagVARIANT@@PEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Next(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F190U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7F3D0; ?QueryInterface@CPEVEnumVARIANTImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F3D0U)));
    return target(self, p0, p1);
}

// RVA 0x7F3D0; ?QueryInterface@CPSupErrSupImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrSupImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F3D0U)));
    return target(self, p0, p1);
}

// RVA 0x7F3D0; ?QueryInterface@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F3D0U)));
    return target(self, p0, p1);
}

// RVA 0x7F3F0; ?QueryInterface@CPEVProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F3F0U)));
    return target(self, p0, p1);
}

// RVA 0x7F400; ?QueryInterface@CPEVUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F400U)));
    return target(self, p0, p1);
}

// RVA 0x7F4B0; ?Release@CPEVEnumVARIANTImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVEnumVARIANTImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F4B0U)));
    return target(self);
}

// RVA 0x7F4B0; ?Release@CPSupErrSupImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrSupImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F4B0U)));
    return target(self);
}

// RVA 0x7F4B0; ?Release@CPTITypeInfoImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTITypeInfoImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F4B0U)));
    return target(self);
}

// RVA 0x7F4D0; ?Release@CPEVProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F4D0U)));
    return target(self);
}

// RVA 0x7F4E0; ?Release@CPEVUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPEVUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F4E0U)));
    return target(self);
}

// RVA 0x7F530; ?Reset@CPEVEnumVARIANTImpl@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Reset(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F530U)));
    return target(self);
}

// RVA 0x7F610; ?Skip@CPEVEnumVARIANTImpl@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_Skip(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F610U)));
    return target(self, p0);
}

// RVA 0x7F784; ?Create@CProxTypeInfo@@SAPEAUIUnknown@@PEAU2@H@Z; PDB internal.
[[nodiscard]] inline void* CProxTypeInfo_Create(void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F784U)));
    return target(p0, p1);
}

// RVA 0x7F800; ?CreateInstance@CPTITypeInfoImpl@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7F800U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7FAD0; ?GetAllCustData@CPTITypeInfoImpl@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FAD0U)));
    return target(self, p0);
}

// RVA 0x7FB20; ?GetAllFuncCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllFuncCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FB20U)));
    return target(self, p0, p1);
}

// RVA 0x7FB70; ?GetAllImplTypeCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllImplTypeCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FB70U)));
    return target(self, p0, p1);
}

// RVA 0x7FBC0; ?GetAllParamCustData@CPTITypeInfoImpl@@UEAAJIIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FBC0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x7FC20; ?GetAllVarCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetAllVarCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FC20U)));
    return target(self, p0, p1);
}

// RVA 0x7FC70; ?GetContainingTypeLib@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeLib@@PEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FC70U)));
    return target(self, p0, p1);
}

// RVA 0x7FE00; ?GetCustData@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FE00U)));
    return target(self, p0, p1);
}

// RVA 0x7FE50; ?GetCustDataProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@KPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetCustDataProxy(void* p0, void* p1, const void* p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x7FE50U)));
    return target(p0, p1, p2, p3, p4, p5);
}

// RVA 0x803A0; ?GetDocumentation2@CPTITypeInfoImpl@@UEAAJJKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x803A0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x803E0; ?GetDocumentation@CPTITypeInfoImpl@@UEAAJJPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x803E0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x80420; ?GetDocumentationX@CPTITypeInfoImpl@@EEAAJJPEAPEAG0PEAK0KK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetDocumentationX(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80420U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x80790; ?GetFuncCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80790U)));
    return target(self, p0, p1, p2);
}

// RVA 0x807F0; ?GetFuncDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagFUNCDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x807F0U)));
    return target(self, p0, p1);
}

// RVA 0x80B70; ?GetImplTypeCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80B70U)));
    return target(self, p0, p1, p2);
}

// RVA 0x80BD0; ?GetImplTypeFlags@CPTITypeInfoImpl@@UEAAJIPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80BD0U)));
    return target(self, p0, p1);
}

// RVA 0x80D50; ?GetNames@CPTITypeInfoImpl@@UEAAJJPEAPEAGIPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x80D50U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x81010; ?GetParamCustData@CPTITypeInfoImpl@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81010U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x81080; ?GetRefTypeInfo@CPTITypeInfoImpl@@UEAAJKPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81080U)));
    return target(self, p0, p1);
}

// RVA 0x811E0; ?GetRefTypeOfImplType@CPTITypeInfoImpl@@UEAAJIPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x811E0U)));
    return target(self, p0, p1);
}

// RVA 0x81360; ?GetTypeAttr@CPTITypeInfoImpl@@UEAAJPEAPEAUtagTYPEATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81360U)));
    return target(self, p0);
}

// RVA 0x81550; ?GetTypeComp@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81550U)));
    return target(self, p0);
}

// RVA 0x81680; ?GetTypeFlags@CPTITypeInfoImpl@@UEAAJPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeFlags(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81680U)));
    return target(self, p0);
}

// RVA 0x817D0; ?GetTypeKind@CPTITypeInfoImpl@@UEAAJPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetTypeKind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x817D0U)));
    return target(self, p0);
}

// RVA 0x81920; ?GetVarCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81920U)));
    return target(self, p0, p1, p2);
}

// RVA 0x81980; ?GetVarDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagVARDESC@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81980U)));
    return target(self, p0, p1);
}

// RVA 0x81B60; ?GetVarIndexOfMemId@CPTITypeInfoImpl@@UEAAJJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_GetVarIndexOfMemId(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81B60U)));
    return target(self, p0, p1);
}

// RVA 0x81CD4; ?GetVariantProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@K1PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetVariantProxy(void* p0, void* p1, const void* p2, void* p3, std::uint32_t p4, const void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x81CD4U)));
    return target(p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x82110; ?QueryInterface@CPTIProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82110U)));
    return target(self, p0, p1);
}

// RVA 0x82120; ?QueryInterface@CPTIUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTIUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82120U)));
    return target(self, p0, p1);
}

// RVA 0x82200; ?Release@CPTIProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82200U)));
    return target(self);
}

// RVA 0x82210; ?Release@CPTIUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTIUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82210U)));
    return target(self);
}

// RVA 0x82860; ?AddRef@CPTCompProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82860U)));
    return target(self);
}

// RVA 0x82860; ?AddRef@CPTLibProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibProxImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82860U)));
    return target(self);
}

// RVA 0x82880; ?AddRef@CPTCompTypeCompImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompTypeCompImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82880U)));
    return target(self);
}

// RVA 0x82880; ?AddRef@CPTLibTypeLibImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82880U)));
    return target(self);
}

// RVA 0x828A0; ?AddRef@CPTCompUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x828A0U)));
    return target(self);
}

// RVA 0x828A0; ?AddRef@CPTLibUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibUnkImpl_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x828A0U)));
    return target(self);
}

// RVA 0x828C0; ?Connect@CPTLibProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x828C0U)));
    return target(self, p0);
}

// RVA 0x82914; ?Create@CProxTypeLib@@SAPEAUIUnknown@@PEAU2@H@Z; PDB internal.
[[nodiscard]] inline void* CProxTypeLib_Create(void* p0, std::int32_t p1) {
    using Fn = void* (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82914U)));
    return target(p0, p1);
}

// RVA 0x82990; ?Disconnect@CPTCompProxImpl@@UEAAXXZ; PDB internal.
inline void CPTCompProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82990U)));
    target(self);
}

// RVA 0x82990; ?Disconnect@CPTLibProxImpl@@UEAAXXZ; PDB internal.
inline void CPTLibProxImpl_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82990U)));
    target(self);
}

// RVA 0x829C8; ?DoGetTypeInfoCount@CPTLibTypeLibImpl@@QEAAJPEAI@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_DoGetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x829C8U)));
    return target(self, p0);
}

// RVA 0x82AF0; ?FindName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82AF0U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x82E70; ?GetAllCustData@CPTLibTypeLibImpl@@UEAAJPEAUtagCUSTDATA@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82E70U)));
    return target(self, p0);
}

// RVA 0x82EC0; ?GetCustData@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82EC0U)));
    return target(self, p0, p1);
}

// RVA 0x82F10; ?GetDocumentation2@CPTLibTypeLibImpl@@UEAAJHKPEAPEAGPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82F10U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x82F50; ?GetDocumentation@CPTLibTypeLibImpl@@UEAAJHPEAPEAG0PEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82F50U)));
    return target(self, p0, p1, p2, p3, p4);
}

// RVA 0x82F90; ?GetDocumentationX@CPTLibTypeLibImpl@@EEAAJHPEAPEAG0PEAK0KK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetDocumentationX(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*, std::uint32_t, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x82F90U)));
    return target(self, p0, p1, p2, p3, p4, p5, p6);
}

// RVA 0x83350; ?GetLibAttr@CPTLibTypeLibImpl@@UEAAJPEAPEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83350U)));
    return target(self, p0);
}

// RVA 0x834B0; ?GetLibStatistics@CPTLibTypeLibImpl@@UEAAJPEAK0@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetLibStatistics(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x834B0U)));
    return target(self, p0, p1);
}

// RVA 0x83660; ?GetTypeComp@CPTLibTypeLibImpl@@UEAAJPEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83660U)));
    return target(self, p0);
}

// RVA 0x83790; ?GetTypeInfo@CPTLibTypeLibImpl@@UEAAJIPEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83790U)));
    return target(self, p0, p1);
}

// RVA 0x838F0; ?GetTypeInfoCount@CPTLibTypeLibImpl@@UEAAIXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x838F0U)));
    return target(self);
}

// RVA 0x83920; ?GetTypeInfoOfGuid@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83920U)));
    return target(self, p0, p1);
}

// RVA 0x83A80; ?GetTypeInfoType@CPTLibTypeLibImpl@@UEAAJIPEAW4tagTYPEKIND@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83A80U)));
    return target(self, p0, p1);
}

// RVA 0x83C00; ?IsName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAH@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83C00U)));
    return target(self, p0, p1, p2);
}

// RVA 0x83E20; ?QueryInterface@CPTLibProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83E20U)));
    return target(self, p0, p1);
}

// RVA 0x83E30; ?QueryInterface@CPTCompTypeCompImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83E30U)));
    return target(self, p0, p1);
}

// RVA 0x83E30; ?QueryInterface@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83E30U)));
    return target(self, p0, p1);
}

// RVA 0x83E50; ?QueryInterface@CPTLibUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83E50U)));
    return target(self, p0, p1);
}

// RVA 0x83F20; ?ReadLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_ReadLibAttr(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x83F20U)));
    return target(p0, p1);
}

// RVA 0x84070; ?Release@CPTLibProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84070U)));
    return target(self);
}

// RVA 0x84080; ?Release@CPTCompTypeCompImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompTypeCompImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84080U)));
    return target(self);
}

// RVA 0x84080; ?Release@CPTLibTypeLibImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84080U)));
    return target(self);
}

// RVA 0x840A0; ?Release@CPTLibUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTLibUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x840A0U)));
    return target(self);
}

// RVA 0x840F0; ?ReleaseTLibAttr@CPTLibTypeLibImpl@@UEAAXPEAUtagTLIBATTR@@@Z; PDB internal.
inline void CPTLibTypeLibImpl_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x840F0U)));
    target(self, p0);
}

// RVA 0x84118; ?SysKind@CPTLibTypeLibImpl@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84118U)));
    return target(self);
}

// RVA 0x84268; ?WriteLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_WriteLibAttr(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84268U)));
    return target(p0, p1);
}

// RVA 0x843D0; ?Bind@CPTCompTypeCompImpl@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x843D0U)));
    return target(self, p0, p1, p2, p3, p4, p5);
}

// RVA 0x84700; ?BindType@CPTCompTypeCompImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84700U)));
    return target(self, p0, p1, p2, p3);
}

// RVA 0x848F0; ?Connect@CPTCompProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompProxImpl_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x848F0U)));
    return target(self, p0);
}

// RVA 0x84950; ?QueryInterface@CPTCompProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84950U)));
    return target(self, p0, p1);
}

// RVA 0x84960; ?QueryInterface@CPTCompUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84960U)));
    return target(self, p0, p1);
}

// RVA 0x84A00; ?Release@CPTCompProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84A00U)));
    return target(self);
}

// RVA 0x84A10; ?Release@CPTCompUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPTCompUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84A10U)));
    return target(self);
}

// RVA 0x84A5C; ?SysKind@CPTCompTypeCompImpl@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84A5CU)));
    return target(self);
}

// RVA 0x84C20; ?InterfaceSupportsErrorInfo@CPSupErrSupImpl@@UEAAJAEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrSupImpl_InterfaceSupportsErrorInfo(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84C20U)));
    return target(self, p0);
}

// RVA 0x84D70; ?QueryInterface@CPSupErrProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrProxImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84D70U)));
    return target(self, p0, p1);
}

// RVA 0x84D80; ?QueryInterface@CPSupErrUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CPSupErrUnkImpl_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84D80U)));
    return target(self, p0, p1);
}

// RVA 0x84E30; ?Release@CPSupErrProxImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrProxImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84E30U)));
    return target(self);
}

// RVA 0x84E40; ?Release@CPSupErrUnkImpl@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CPSupErrUnkImpl_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84E40U)));
    return target(self);
}

// RVA 0x84EC0; ?Connect@CStubDisp@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84EC0U)));
    return target(self, p0);
}

// RVA 0x84F20; ?CountRefs@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84F20U)));
    return target(self);
}

// RVA 0x84F20; ?CountRefs@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84F20U)));
    return target(self);
}

// RVA 0x84F20; ?CountRefs@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84F20U)));
    return target(self);
}

// RVA 0x84F20; ?CountRefs@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84F20U)));
    return target(self);
}

// RVA 0x84F20; ?CountRefs@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84F20U)));
    return target(self);
}

// RVA 0x84F20; ?CountRefs@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84F20U)));
    return target(self);
}

// RVA 0x84F3C; ?Create@CStubDisp@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Create(void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84F3CU)));
    return target(p0, p1, p2);
}

// RVA 0x84FC0; ?DebugServerQueryInterface@CStubDisp@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84FC0U)));
    return target(self, p0);
}

// RVA 0x84FC0; ?DebugServerQueryInterface@CStubEnumVARIANT@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84FC0U)));
    return target(self, p0);
}

// RVA 0x84FC0; ?DebugServerQueryInterface@CStubSupportErrorInfo@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84FC0U)));
    return target(self, p0);
}

// RVA 0x84FC0; ?DebugServerQueryInterface@CStubTypeComp@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84FC0U)));
    return target(self, p0);
}

// RVA 0x84FC0; ?DebugServerQueryInterface@CStubTypeInfo@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84FC0U)));
    return target(self, p0);
}

// RVA 0x84FC0; ?DebugServerQueryInterface@CStubTypeLib@@UEAAJPEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84FC0U)));
    return target(self, p0);
}

// RVA 0x84FE0; ?Disconnect@CStubDisp@@UEAAXXZ; PDB internal.
inline void CStubDisp_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84FE0U)));
    target(self);
}

// RVA 0x84FE0; ?Disconnect@CStubEnumVARIANT@@UEAAXXZ; PDB internal.
inline void CStubEnumVARIANT_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84FE0U)));
    target(self);
}

// RVA 0x84FE0; ?Disconnect@CStubSupportErrorInfo@@UEAAXXZ; PDB internal.
inline void CStubSupportErrorInfo_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84FE0U)));
    target(self);
}

// RVA 0x84FE0; ?Disconnect@CStubTypeComp@@UEAAXXZ; PDB internal.
inline void CStubTypeComp_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84FE0U)));
    target(self);
}

// RVA 0x84FE0; ?Disconnect@CStubTypeInfo@@UEAAXXZ; PDB internal.
inline void CStubTypeInfo_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84FE0U)));
    target(self);
}

// RVA 0x84FE0; ?Disconnect@CStubTypeLib@@UEAAXXZ; PDB internal.
inline void CStubTypeLib_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x84FE0U)));
    target(self);
}

// RVA 0x85030; ?Invoke@CStubDisp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85030U)));
    return target(self, p0, p1);
}

// RVA 0x85160; ?IsIIDSupported@CStubDisp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubDisp_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85160U)));
    return target(self, p0);
}

// RVA 0x851A0; ?QueryInterface@CStubDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubDisp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x851A0U)));
    return target(self, p0, p1);
}

// RVA 0x851A0; ?QueryInterface@CStubEnumVARIANT@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x851A0U)));
    return target(self, p0, p1);
}

// RVA 0x851A0; ?QueryInterface@CStubSupportErrorInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x851A0U)));
    return target(self, p0, p1);
}

// RVA 0x851A0; ?QueryInterface@CStubTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x851A0U)));
    return target(self, p0, p1);
}

// RVA 0x851A0; ?QueryInterface@CStubTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x851A0U)));
    return target(self, p0, p1);
}

// RVA 0x851A0; ?QueryInterface@CStubTypeLib@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x851A0U)));
    return target(self, p0, p1);
}

// RVA 0x85200; ?Release@CStubDisp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubDisp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85200U)));
    return target(self);
}

// RVA 0x85250; ?StubGetIDsOfNames@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetIDsOfNames(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85250U)));
    return target(p0, p1);
}

// RVA 0x8569C; ?StubGetTypeInfo@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetTypeInfo(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8569CU)));
    return target(p0, p1);
}

// RVA 0x857A8; ?StubGetTypeInfoCount@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubGetTypeInfoCount(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x857A8U)));
    return target(p0, p1);
}

// RVA 0x85834; ?StubInvoke@@YAJPEAUIDispatch@@PEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_StubInvoke(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85834U)));
    return target(p0, p1);
}

// RVA 0x85D90; ?Connect@CStubEnumVARIANT@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x85D90U)));
    return target(self, p0);
}

// RVA 0x86110; ?Invoke@CStubEnumVARIANT@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86110U)));
    return target(self, p0, p1);
}

// RVA 0x86210; ?IsIIDSupported@CStubEnumVARIANT@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubEnumVARIANT_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86210U)));
    return target(self, p0);
}

// RVA 0x86250; ?Release@CStubEnumVARIANT@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86250U)));
    return target(self);
}

// RVA 0x862D0; ?Connect@CStubTypeInfo@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x862D0U)));
    return target(self, p0);
}

// RVA 0x86334; ?Create@CStubTypeInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Create(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86334U)));
    return target(p0, p1, p2);
}

// RVA 0x863A8; ?CreateInstance@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_CreateInstance(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x863A8U)));
    return target(self);
}

// RVA 0x864B0; ?GetContainingTypeLib@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetContainingTypeLib(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x864B0U)));
    return target(self);
}

// RVA 0x86574; ?GetCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86574U)));
    return target(self);
}

// RVA 0x86690; ?GetCustDataStub@CStubTypeInfo@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetCustDataStub(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86690U)));
    return target(self, p0);
}

// RVA 0x8691C; ?GetDllEntry@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetDllEntry(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8691CU)));
    return target(self);
}

// RVA 0x86AE4; ?GetDocumentation@CStubTypeInfo@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetDocumentation(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86AE4U)));
    return target(self, p0);
}

// RVA 0x86D90; ?GetFuncCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86D90U)));
    return target(self);
}

// RVA 0x86EE8; ?GetFuncDesc@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncDesc(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x86EE8U)));
    return target(self);
}

// RVA 0x8701C; ?GetFuncIndexOfMemId@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetFuncIndexOfMemId(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8701CU)));
    return target(self);
}

// RVA 0x8710C; ?GetImplTypeCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetImplTypeCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8710CU)));
    return target(self);
}

// RVA 0x87264; ?GetImplTypeFlags@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetImplTypeFlags(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87264U)));
    return target(self);
}

// RVA 0x8731C; ?GetNames@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetNames(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8731CU)));
    return target(self);
}

// RVA 0x8752C; ?GetParamCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetParamCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8752CU)));
    return target(self);
}

// RVA 0x876C4; ?GetRefTypeInfo@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetRefTypeInfo(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x876C4U)));
    return target(self);
}

// RVA 0x87794; ?GetRefTypeOfImplType@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetRefTypeOfImplType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87794U)));
    return target(self);
}

// RVA 0x87844; ?GetTypeAttr@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeAttr(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87844U)));
    return target(self);
}

// RVA 0x87978; ?GetTypeComp@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetTypeComp(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87978U)));
    return target(self);
}

// RVA 0x87A08; ?GetVarCustData@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87A08U)));
    return target(self);
}

// RVA 0x87B60; ?GetVarDesc@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarDesc(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87B60U)));
    return target(self);
}

// RVA 0x87C98; ?GetVarIndexOfMemId@CStubTypeInfo@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_GetVarIndexOfMemId(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87C98U)));
    return target(self);
}

// RVA 0x87D60; ?Invoke@CStubTypeInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeInfo_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x87D60U)));
    return target(self, p0, p1);
}

// RVA 0x880C0; ?IsIIDSupported@CStubTypeInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeInfo_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x880C0U)));
    return target(self, p0);
}

// RVA 0x88120; ?Release@CStubTypeInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88120U)));
    return target(self);
}

// RVA 0x881A0; ?Connect@CStubTypeLib@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x881A0U)));
    return target(self, p0);
}

// RVA 0x88204; ?Create@CStubTypeLib@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Create(void* p0, void* p1, std::int32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88204U)));
    return target(p0, p1, p2);
}

// RVA 0x88278; ?FindName@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_FindName(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88278U)));
    return target(self);
}

// RVA 0x88500; ?GetAllCustData@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetAllCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88500U)));
    return target(self);
}

// RVA 0x88604; ?GetCustData@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetCustData(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88604U)));
    return target(self);
}

// RVA 0x8871C; ?GetDocumentation@CStubTypeLib@@QEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetDocumentation(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8871CU)));
    return target(self, p0);
}

// RVA 0x88A0C; ?GetLibAttr@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetLibAttr(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88A0CU)));
    return target(self);
}

// RVA 0x88A9C; ?GetLibStatistics@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetLibStatistics(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88A9CU)));
    return target(self);
}

// RVA 0x88B48; ?GetTypeComp@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeComp(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88B48U)));
    return target(self);
}

// RVA 0x88BDC; ?GetTypeInfo@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfo(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88BDCU)));
    return target(self);
}

// RVA 0x88CA4; ?GetTypeInfoOfGuid@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfoOfGuid(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88CA4U)));
    return target(self);
}

// RVA 0x88D9C; ?GetTypeInfoType@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_GetTypeInfoType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88D9CU)));
    return target(self);
}

// RVA 0x88E60; ?Invoke@CStubTypeLib@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x88E60U)));
    return target(self, p0, p1);
}

// RVA 0x89030; ?IsIIDSupported@CStubTypeLib@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeLib_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89030U)));
    return target(self, p0);
}

// RVA 0x89084; ?IsName@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_IsName(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89084U)));
    return target(self);
}

// RVA 0x891A0; ?Release@CStubTypeLib@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeLib_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x891A0U)));
    return target(self);
}

// RVA 0x891F0; ?SysKind@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x891F0U)));
    return target(self);
}

// RVA 0x891F0; ?SysKind@CStubTypeLib@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeLib_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x891F0U)));
    return target(self);
}

// RVA 0x892B8; ?Bind@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Bind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x892B8U)));
    return target(self);
}

// RVA 0x89500; ?BindType@CStubTypeComp@@QEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_BindType(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89500U)));
    return target(self);
}

// RVA 0x89610; ?Connect@CStubTypeComp@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89610U)));
    return target(self, p0);
}

// RVA 0x89670; ?Invoke@CStubTypeComp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubTypeComp_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89670U)));
    return target(self, p0, p1);
}

// RVA 0x89740; ?IsIIDSupported@CStubTypeComp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubTypeComp_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89740U)));
    return target(self, p0);
}

// RVA 0x89780; ?Release@CStubTypeComp@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubTypeComp_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89780U)));
    return target(self);
}

// RVA 0x89800; ?Connect@CStubSupportErrorInfo@@UEAAJPEAUIUnknown@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89800U)));
    return target(self, p0);
}

// RVA 0x89940; ?Invoke@CStubSupportErrorInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89940U)));
    return target(self, p0, p1);
}

// RVA 0x899F0; ?IsIIDSupported@CStubSupportErrorInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubSupportErrorInfo_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x899F0U)));
    return target(self, p0);
}

// RVA 0x89A30; ?Release@CStubSupportErrorInfo@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x89A30U)));
    return target(self);
}

// RVA 0x8A0E0; ?CountRefs@CStubWrapper@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStubWrapper_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A0E0U)));
    return target(self);
}

// RVA 0x8A140; ?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z; PDB internal.
[[nodiscard]] inline void* CStubWrapper_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A140U)));
    return target(self, p0);
}

// RVA 0x8A180; ?QueryInterface@CDispWrapper@CDispStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CDispWrapper_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x8A180U)));
    return target(self, p0, p1);
}

// RVA 0x9A6B4; ?DispUnmarshalInterfaceAndRelease@@YAJPEAUIStream@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_DispUnmarshalInterfaceAndRelease(void* p0) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9A6B4U)));
    return target(p0);
}

// RVA 0x9CBE4; ?Win16ScodeFromWin32Scode@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_Win16ScodeFromWin32Scode(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CBE4U)));
    return target(p0);
}

// RVA 0x9CC7C; ?Win32ScodeFromWin16Scode@@YAJJ@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_Win32ScodeFromWin16Scode(std::int32_t p0) {
    using Fn = std::int32_t (*)(std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CC7CU)));
    return target(p0);
}

// RVA 0x9CF80; ?AddRef@CStreamOnBuffer@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStreamOnBuffer_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CF80U)));
    return target(self);
}

// RVA 0x9CFA0; ?Call@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Call(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9CFA0U)));
    return target(self);
}

// RVA 0x9D060; ?QueryInterface@CStreamOnBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D060U)));
    return target(self, p0, p1);
}

// RVA 0x9D0C0; ?Read@CStreamOnBuffer@@UEAAJPEAXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Read(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D0C0U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9D140; ?Release@CStreamOnBuffer@@UEAAKXZ; PDB internal.
[[nodiscard]] inline std::uint32_t CStreamOnBuffer_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D140U)));
    return target(self);
}

// RVA 0x9D190; ?ResetBuffer@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_ResetBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D190U)));
    return target(self);
}

// RVA 0x9D210; ?ResizeBuffer@CStreamOnBuffer@@UEAAJK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_ResizeBuffer(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D210U)));
    return target(self, p0);
}

// RVA 0x9D2A0; ?RewindBuffer@CStreamOnBuffer@@UEAAJXZ; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_RewindBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D2A0U)));
    return target(self);
}

// RVA 0x9D340; ?Write@CStreamOnBuffer@@UEAAJPEBXKPEAK@Z; PDB internal.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_Write(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D340U)));
    return target(self, p0, p1, p2);
}

// RVA 0x9D3F8; ?GetPrimaryInterface@@YAJPEAUITypeInfo@@PEAPEAU1@@Z; PDB internal.
[[nodiscard]] inline std::int32_t global_GetPrimaryInterface(void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D3F8U)));
    return target(p0, p1);
}

// RVA 0x9D75C; ?AtlThrowImpl@ATL@@YAXJ@Z; PDB internal.
inline void ATL_AtlThrowImpl(void* self, std::int32_t p0) {
    using Fn = void (*)(void*, std::int32_t);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D75CU)));
    target(self, p0);
}

// RVA 0x9D784; ?Increment@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAJPEAUtagSAFEARRAY@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_struct_tagSAFEARRAY____Increment(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D784U)));
    return target(self, p0);
}

// RVA 0x9D878; ?Increment@?$RefCountMap@PEAX@@QEAAJPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t RefCountMap_void____Increment(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D878U)));
    return target(self, p0);
}

// RVA 0x9D990; ?EnumConnectionPoints@GEN_CPCONTAINER@@UEAAJPEAPEAUIEnumConnectionPoints@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_EnumConnectionPoints(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D990U)));
    return target(self, p0);
}

// RVA 0x9D990; ?EnumConnections@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIEnumConnections@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_EnumConnections(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D990U)));
    return target(self, p0);
}

// RVA 0x9D9B0; ?GetConnectionInterface@GEN_CONNECTIONPOINT@@UEAAJPEAU_GUID@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_GetConnectionInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D9B0U)));
    return target(self, p0);
}

// RVA 0x9D9D0; ?GetConnectionPointContainer@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIConnectionPointContainer@@@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_GetConnectionPointContainer(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9D9D0U)));
    return target(self, p0);
}

// RVA 0x9DA90; ?QueryInterface@GEN_CONNECTIONPOINT@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CONNECTIONPOINT_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DA90U)));
    return target(self, p0, p1);
}

// RVA 0x9DB20; ?QueryInterface@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAX@Z; PDB internal.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto target = reinterpret_cast<Fn>(const_cast<void*>(require(0x9DB20U)));
    return target(self, p0, p1);
}

} // namespace windissect_calls
