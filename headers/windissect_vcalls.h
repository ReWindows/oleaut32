// Windissect signature-verified virtual-slot helpers. DO NOT EDIT.
#pragma once
#include <cstdint>

#if defined(_M_IX86) || defined(__i386__)
#error "Windissect typed vcalls currently require the Windows x64 ABI"
#endif

namespace windissect_vcalls {

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeComp_vslot_3_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeComp_vslot_4_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib2_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ITypeLib2_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ITypeLib2_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ITypeLib2_vslot_3_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib2_vslot_4_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib2_vslot_5_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib2_vslot_6_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib2_vslot_7_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib2_vslot_8_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib2_vslot_9_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib2_vslot_10_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib2_vslot_11_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
inline void ITypeLib2_vslot_12_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    function_ptr(self, p0);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib2_vslot_13_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0, p1);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib2_vslot_14_GetLibStatistics(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0, p1);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib2_vslot_15_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib2_vslot_16_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib2_vslot_4_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib2_vslot_5_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib2_vslot_6_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib2_vslot_7_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib2_vslot_8_SetHelpFileName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib2_vslot_9_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib2_vslot_10_SetLcid(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib2_vslot_11_SetLibFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib2_vslot_12_SaveAllChanges(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib2_vslot_13_DeleteTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib2_vslot_14_SetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0, p1);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib2_vslot_15_SetHelpStringContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self, p0);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib2_vslot_16_SetHelpStringDll(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t FileLockBytesMemory_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t FileLockBytesMemory_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_vslot_5_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t FileLockBytesMemory_vslot_9_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubWrapper_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubWrapper_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubWrapper_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubWrapper_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void CStubWrapper_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubWrapper_vslot_5_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* CStubWrapper_vslot_6_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubWrapper_vslot_7_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubWrapper_vslot_8_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
inline void CStubWrapper_vslot_9_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    function_ptr(self, p0);
}

// Slot 10; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* CStubWrapper_vslot_10_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CProxyWrapper_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CProxyWrapper_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CProxyWrapper_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CProxyWrapper_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void CProxyWrapper_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CUnivStubWrapper_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CUnivStubWrapper_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CUnivStubWrapper_vslot_5_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* CUnivStubWrapper_vslot_6_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CUnivStubWrapper_vslot_7_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CUnivStubWrapper_vslot_8_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
inline void CUnivStubWrapper_vslot_9_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    function_ptr(self, p0);
}

// Slot 10; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* CUnivStubWrapper_vslot_10_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t FileLockBytes_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t FileLockBytes_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t FileLockBytes_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t FileLockBytes_vslot_5_Flush(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t FileLockBytes_vslot_9_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* type_info_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* DEFN_TYPEBIND_vslot_7_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DEFN_TYPEBIND_vslot_8_GetOPvft(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint16_t DEFN_TYPEBIND_vslot_9_GetCbSizeVft(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DEFN_TYPEBIND_vslot_10_BindType(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_vslot_0_Read(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_vslot_1_ReadTextLine(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self, p0, p1);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_vslot_2_Write(void* self, const void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self, p0, p1);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_vslot_3_GetPos(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_vslot_4_SetPos(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DOCFILE_STREAM_vslot_5_Release(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* wistd____function____base_bool___cdecl__void____uint64_t__void____uint64_t__unsigned_int_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool_109e50c63b9838ef_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
inline void wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool_109e50c63b9838ef_vslot_1_clone(const void* self, void* p0) {
    using Fn = void (*)(const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    function_ptr(self, p0);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
inline void wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool_109e50c63b9838ef_vslot_2_move(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
inline void wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool_109e50c63b9838ef_vslot_3_destroy(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline bool wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool_109e50c63b9838ef_vslot_4_operator(void* self, void* p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = bool (*)(void*, void*, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t DYNTYPEINFO_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t DYNTYPEINFO_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_3_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_4_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_5_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_6_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_7_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_8_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_9_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_10_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_11_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5, p6);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_12_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_14_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0, p1);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_16_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_17_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0, p1);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_18_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0, p1);
}

// Slot 19; identity_ambiguous=false; ABI-equivalent=true.
inline void DYNTYPEINFO_vslot_19_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[19]));
    function_ptr(self, p0);
}

// Slot 20; identity_ambiguous=false; ABI-equivalent=true.
inline void DYNTYPEINFO_vslot_20_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[20]));
    function_ptr(self, p0);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
inline void DYNTYPEINFO_vslot_21_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    function_ptr(self, p0);
}

// Slot 33; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_33_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[33]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 34; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_34_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[34]));
    return function_ptr(self, p0, p1);
}

// Slot 40; identity_ambiguous=false; ABI-equivalent=true.
inline void DYNTYPEINFO_vslot_40_PrepareForDestruction(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[40]));
    function_ptr(self);
}

// Slot 41; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* DYNTYPEINFO_vslot_41_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[41]));
    return function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_3_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_4_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_5_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_6_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_7_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_8_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_9_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_10_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_11_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_12_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_13_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_14_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0, p1);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_17_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_18_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 19; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_19_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[19]));
    return function_ptr(self, p0, p1);
}

// Slot 20; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_20_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[20]));
    return function_ptr(self, p0, p1);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_21_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    return function_ptr(self, p0, p1);
}

// Slot 22; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_22_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[22]));
    return function_ptr(self, p0, p1);
}

// Slot 23; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_23_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[23]));
    return function_ptr(self, p0, p1);
}

// Slot 24; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_24_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[24]));
    return function_ptr(self, p0);
}

// Slot 25; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_25_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[25]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDefnTypeComp_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CDefnTypeComp_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CDefnTypeComp_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDefnTypeComp_vslot_3_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDefnTypeComp_vslot_4_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 5; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* CDefnTypeComp_vslot_5_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* DYN_TYPEBIND_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
inline void DYN_TYPEBIND_vslot_1_Release(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
inline void DYN_TYPEBIND_vslot_2_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_vslot_3_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_vslot_5_GetCbSize(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_vslot_6_GetAlignment(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* DYN_TYPEBIND_vslot_7_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_vslot_8_GetOPvft(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint16_t DYN_TYPEBIND_vslot_9_GetCbSizeVft(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYN_TYPEBIND_vslot_10_BindType(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* DYN_BINDNAME_TABLE_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IReleaseMarshalBuffers_vslot_3_ReleaseMarshalBuffer(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRpcStubBuffer_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IRpcStubBuffer_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IRpcStubBuffer_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRpcStubBuffer_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void IRpcStubBuffer_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRpcStubBuffer_vslot_5_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* IRpcStubBuffer_vslot_6_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IRpcStubBuffer_vslot_7_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRpcStubBuffer_vslot_8_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
inline void IRpcStubBuffer_vslot_9_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPDUnkImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPDUnkImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPDUnkImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubDisp_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubDisp_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubDisp_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubDisp_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void CStubDisp_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubDisp_vslot_5_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* CStubDisp_vslot_6_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubDisp_vslot_7_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubDisp_vslot_8_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
inline void CStubDisp_vslot_9_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void CStubEnumVARIANT_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_vslot_5_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* CStubEnumVARIANT_vslot_6_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubEnumVARIANT_vslot_7_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubEnumVARIANT_vslot_8_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
inline void CStubEnumVARIANT_vslot_9_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubTypeInfo_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubTypeInfo_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void CStubTypeInfo_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubTypeInfo_vslot_5_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* CStubTypeInfo_vslot_6_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubTypeInfo_vslot_7_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubTypeInfo_vslot_8_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
inline void CStubTypeInfo_vslot_9_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubTypeLib_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubTypeLib_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubTypeLib_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubTypeLib_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void CStubTypeLib_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubTypeLib_vslot_5_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* CStubTypeLib_vslot_6_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubTypeLib_vslot_7_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubTypeLib_vslot_8_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
inline void CStubTypeLib_vslot_9_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubTypeComp_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubTypeComp_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubTypeComp_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubTypeComp_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void CStubTypeComp_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubTypeComp_vslot_5_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* CStubTypeComp_vslot_6_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubTypeComp_vslot_7_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubTypeComp_vslot_8_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
inline void CStubTypeComp_vslot_9_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void CStubSupportErrorInfo_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_vslot_5_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* CStubSupportErrorInfo_vslot_6_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubSupportErrorInfo_vslot_7_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubSupportErrorInfo_vslot_8_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
inline void CStubSupportErrorInfo_vslot_9_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispStubWrapper_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CDispStubWrapper_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispStubWrapper_vslot_5_Invoke(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* CDispStubWrapper_vslot_6_IsIIDSupported(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CDispStubWrapper_vslot_7_CountRefs(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispStubWrapper_vslot_8_DebugServerQueryInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
inline void CDispStubWrapper_vslot_9_DebugServerRelease(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    function_ptr(self, p0);
}

// Slot 10; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* CDispStubWrapper_vslot_10_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* std__bad_alloc_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline const void* std__bad_alloc_vslot_1_what(const void* self) {
    using Fn = const void* (*)(const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GDTINFO_CP_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t GDTINFO_CP_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GDTINFO_CP_vslot_3_GetConnectionInterface(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GDTINFO_CP_vslot_4_GetConnectionPointContainer(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GDTINFO_CP_vslot_5_Advise(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GDTINFO_CP_vslot_6_Unadvise(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GDTINFO_CP_vslot_7_EnumConnections(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubRecordInfoCF_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubRecordInfoCF_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_vslot_3_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubRecordInfoCF_vslot_4_LockServer(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeComp_vslot_3_Bind_2(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeComp_vslot_4_BindType_2(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_3_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_4_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_5_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_6_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_7_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_8_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_9_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_10_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_11_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5, p6);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_12_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_14_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0, p1);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_16_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_17_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0, p1);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_18_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0, p1);
}

// Slot 19; identity_ambiguous=false; ABI-equivalent=true.
inline void ITypeInfo2_vslot_19_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[19]));
    function_ptr(self, p0);
}

// Slot 20; identity_ambiguous=false; ABI-equivalent=true.
inline void ITypeInfo2_vslot_20_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[20]));
    function_ptr(self, p0);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
inline void ITypeInfo2_vslot_21_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    function_ptr(self, p0);
}

// Slot 22; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_22_GetTypeKind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[22]));
    return function_ptr(self, p0);
}

// Slot 23; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_23_GetTypeFlags(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[23]));
    return function_ptr(self, p0);
}

// Slot 25; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_25_GetVarIndexOfMemId(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[25]));
    return function_ptr(self, p0, p1);
}

// Slot 26; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_26_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[26]));
    return function_ptr(self, p0, p1);
}

// Slot 27; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_27_GetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[27]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 28; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_28_GetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[28]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 29; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_29_GetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[29]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 30; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_30_GetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[30]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 31; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_31_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[31]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 32; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_32_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[32]));
    return function_ptr(self, p0);
}

// Slot 33; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_33_GetAllFuncCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[33]));
    return function_ptr(self, p0, p1);
}

// Slot 34; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_34_GetAllParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[34]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 35; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_35_GetAllVarCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[35]));
    return function_ptr(self, p0, p1);
}

// Slot 36; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeInfo2_vslot_36_GetAllImplTypeCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[36]));
    return function_ptr(self, p0, p1);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ICreateTypeInfo2_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ICreateTypeInfo2_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_3_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_4_SetTypeFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_5_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_6_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_7_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_8_AddRefTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_9_AddFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_10_AddImplType(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_11_SetImplTypeFlags(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_12_SetAlignment(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_13_SetSchema(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_14_AddVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0, p1);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_15_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_16_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0, p1);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_17_SetTypeDescAlias(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_18_DefineFuncAsDllEntry(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 19; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_19_SetFuncDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[19]));
    return function_ptr(self, p0, p1);
}

// Slot 20; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_20_SetVarDocString(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[20]));
    return function_ptr(self, p0, p1);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_21_SetFuncHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    return function_ptr(self, p0, p1);
}

// Slot 22; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_22_SetVarHelpContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[22]));
    return function_ptr(self, p0, p1);
}

// Slot 23; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_23_SetMops(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[23]));
    return function_ptr(self, p0, p1);
}

// Slot 24; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_24_SetTypeIdldesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[24]));
    return function_ptr(self, p0);
}

// Slot 25; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_25_LayOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[25]));
    return function_ptr(self);
}

// Slot 26; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_26_DeleteFuncDesc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[26]));
    return function_ptr(self, p0);
}

// Slot 28; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_28_DeleteVarDesc(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[28]));
    return function_ptr(self, p0);
}

// Slot 29; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_29_DeleteVarDescByMemId(void* self, std::int32_t p0) {
    using Fn = std::int32_t (*)(void*, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[29]));
    return function_ptr(self, p0);
}

// Slot 30; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_30_DeleteImplType(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[30]));
    return function_ptr(self, p0);
}

// Slot 31; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_31_SetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[31]));
    return function_ptr(self, p0, p1);
}

// Slot 32; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_32_SetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[32]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 33; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_33_SetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[33]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 34; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_34_SetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[34]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 35; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_35_SetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[35]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 36; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_36_SetHelpStringContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[36]));
    return function_ptr(self, p0);
}

// Slot 37; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_37_SetFuncHelpStringContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[37]));
    return function_ptr(self, p0, p1);
}

// Slot 38; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_38_SetVarHelpStringContext(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[38]));
    return function_ptr(self, p0, p1);
}

// Slot 39; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_39_Invalidate(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[39]));
    return function_ptr(self);
}

// Slot 40; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo2_vslot_40_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[40]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib_vslot_4_SetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib_vslot_5_SetVersion(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib_vslot_6_SetGuid(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib_vslot_7_SetDocString(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib_vslot_8_SetHelpFileName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib_vslot_9_SetHelpContext(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib_vslot_10_SetLcid(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib_vslot_11_SetLibFlags(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeLib_vslot_12_SaveAllChanges(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ITypeLib_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ITypeLib_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t ITypeLib_vslot_3_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib_vslot_4_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib_vslot_5_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib_vslot_6_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib_vslot_7_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib_vslot_8_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib_vslot_9_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib_vslot_10_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib_vslot_11_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
inline void ITypeLib_vslot_12_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    function_ptr(self, p0);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib_vslot_13_Init(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeLib_vslot_14_SaveAllChanges(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0);
}

// Slot 15; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* ITypeLib_vslot_15_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStream_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t GTLibStream_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t GTLibStream_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStream_vslot_3_Read(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStream_vslot_4_Write(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStream_vslot_8_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStream_vslot_9_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStream_vslot_12_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0, p1);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStream_vslot_13_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t GTLibStorage_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t GTLibStorage_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_3_CreateStream(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_4_OpenStream(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_5_CreateStorage(void* self, const void* p0, std::uint32_t p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, std::uint32_t, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_6_OpenStorage(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_7_CopyTo(void* self, std::uint32_t p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_8_MoveElementTo(void* self, const void* p0, void* p1, const void* p2, std::uint32_t p3) {
    using Fn = std::int32_t (*)(void*, const void*, void*, const void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_9_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_10_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_11_EnumElements(void* self, std::uint32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_12_DestroyElement(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_13_RenameElement(void* self, const void* p0, const void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0, p1);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_14_SetElementTimes(void* self, const void* p0, const void* p1, const void* p2, const void* p3) {
    using Fn = std::int32_t (*)(void*, const void*, const void*, const void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_15_SetClass(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self, p0);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_16_SetStateBits(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0, p1);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GTLibStorage_vslot_17_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0, p1);
}

// Slot 0; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* GENPROJ_TYPEBIND_vslot_0_abi_equivalent(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
inline void GENPROJ_TYPEBIND_vslot_1_Release(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
inline void GENPROJ_TYPEBIND_vslot_2_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_vslot_3_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint16_t GENPROJ_TYPEBIND_vslot_5_GetCbSize(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint16_t GENPROJ_TYPEBIND_vslot_6_GetAlignment(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* GENPROJ_TYPEBIND_vslot_7_QueryProtocol(void* self, const void* p0) {
    using Fn = void* (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_vslot_8_GetOPvft(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint16_t GENPROJ_TYPEBIND_vslot_9_GetCbSizeVft(void* self) {
    using Fn = std::uint16_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_vslot_10_BindType(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GENPROJ_TYPEBIND_vslot_15_IsProtocol(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_vslot_0_GetDtmbrs(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_vslot_1_Read(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_vslot_2_Write(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_vslot_3_WriteToStream(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_vslot_4_WriteParts(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_vslot_5_ReadFixed(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_vslot_6_EnsurePartsRead(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYN_TYPEROOT_vslot_7_WriteFixed(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_3_SetGuid_2(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_4_SetTypeFlags_2(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_5_SetDocString_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_6_SetHelpContext_2(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_7_SetVersion_2(void* self, std::uint16_t p0, std::uint16_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint16_t, std::uint16_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_8_AddRefTypeInfo_2(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_9_AddFuncDesc_2(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_10_AddImplType_2(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_11_SetImplTypeFlags_2(void* self, std::uint32_t p0, std::int32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::int32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_12_SetAlignment_2(void* self, std::uint16_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint16_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_13_SetSchema_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_14_AddVarDesc_2(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0, p1);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_15_SetFuncAndParamNames(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_16_SetVarName(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0, p1);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_17_SetTypeDescAlias_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_18_DefineFuncAsDllEntry_2(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 19; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_19_SetFuncDocString_2(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[19]));
    return function_ptr(self, p0, p1);
}

// Slot 20; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_20_SetVarDocString_2(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[20]));
    return function_ptr(self, p0, p1);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_21_SetFuncHelpContext_2(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    return function_ptr(self, p0, p1);
}

// Slot 22; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_22_SetVarHelpContext_2(void* self, std::uint32_t p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[22]));
    return function_ptr(self, p0, p1);
}

// Slot 23; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_23_SetMops_2(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[23]));
    return function_ptr(self, p0, p1);
}

// Slot 24; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_24_SetTypeIdldesc_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[24]));
    return function_ptr(self, p0);
}

// Slot 25; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ICreateTypeInfo_vslot_25_LayOut_2(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[25]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_0_QueryInterface_2(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t DYNTYPEINFO_vslot_1_AddRef_2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t DYNTYPEINFO_vslot_2_Release_2(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_3_GetTypeAttr_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_4_GetTypeComp_2(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_5_GetFuncDesc_2(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_6_GetVarDesc_2(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_7_GetNames_2(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_8_GetRefTypeOfImplType_2(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_9_GetImplTypeFlags_2(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_10_GetIDsOfNames_2(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_11_Invoke_2(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5, p6);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_12_GetDocumentation_2(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_14_GetRefTypeInfo_2(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0, p1);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_16_CreateInstance_2(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_17_GetMops_2(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0, p1);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_18_GetContainingTypeLib_2(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0, p1);
}

// Slot 19; identity_ambiguous=false; ABI-equivalent=true.
inline void DYNTYPEINFO_vslot_19_ReleaseTypeAttr_2(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[19]));
    function_ptr(self, p0);
}

// Slot 20; identity_ambiguous=false; ABI-equivalent=true.
inline void DYNTYPEINFO_vslot_20_ReleaseFuncDesc_2(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[20]));
    function_ptr(self, p0);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
inline void DYNTYPEINFO_vslot_21_ReleaseVarDesc_2(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    function_ptr(self, p0);
}

// Slot 22; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_22_GetDynTypeMembers(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[22]));
    return function_ptr(self, p0);
}

// Slot 23; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_23_GetDefnTypeBind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[23]));
    return function_ptr(self, p0);
}

// Slot 24; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_24_GetTypeFixups(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[24]));
    return function_ptr(self, p0);
}

// Slot 25; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_25_Read(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[25]));
    return function_ptr(self);
}

// Slot 26; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_26_Write(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[26]));
    return function_ptr(self);
}

// Slot 27; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_27_BeginDepIteration(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[27]));
    return function_ptr(self, p0, p1);
}

// Slot 28; identity_ambiguous=false; ABI-equivalent=true.
inline void DYNTYPEINFO_vslot_28_EndDepIteration(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[28]));
    function_ptr(self);
}

// Slot 29; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_29_GetNextDepTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[29]));
    return function_ptr(self, p0);
}

// Slot 30; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_30_IsReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[30]));
    return function_ptr(self);
}

// Slot 31; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_31_AllDepReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[31]));
    return function_ptr(self);
}

// Slot 32; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_32_NotReady(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[32]));
    return function_ptr(self);
}

// Slot 33; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_33_SetFuncAndParamNames_2(void* self, std::uint32_t p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[33]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 34; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_34_SetVarName_2(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[34]));
    return function_ptr(self, p0, p1);
}

// Slot 35; identity_ambiguous=false; ABI-equivalent=true.
inline void DYNTYPEINFO_vslot_35_RemoveInternalRefs(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[35]));
    function_ptr(self);
}

// Slot 36; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_36_WriteToStream(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[36]));
    return function_ptr(self, p0);
}

// Slot 37; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_37_EnsurePartsRead(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[37]));
    return function_ptr(self);
}

// Slot 38; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_38_GetEmbeddedTypeInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[38]));
    return function_ptr(self, p0, p1);
}

// Slot 39; identity_ambiguous=false; ABI-equivalent=true.
inline void DYNTYPEINFO_vslot_39_ReleasePublicResources(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[39]));
    function_ptr(self);
}

// Slot 40; identity_ambiguous=false; ABI-equivalent=true.
inline void DYNTYPEINFO_vslot_40_PrepareForDestruction_2(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[40]));
    function_ptr(self);
}

// Slot 41; identity_ambiguous=true; ABI-equivalent=true.
[[nodiscard]] inline void* DYNTYPEINFO_vslot_41_abi_equivalent_2(void* self, std::uint32_t p0) {
    using Fn = void* (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[41]));
    return function_ptr(self, p0);
}

// Slot 42; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_42_IterationNotInProgress(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[42]));
    return function_ptr(self);
}

// Slot 43; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYNTYPEINFO_vslot_43_InitializeIteration(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[43]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
inline void DYN_TYPEMEMBERS_vslot_0_Release(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    function_ptr(self);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
inline void DYN_TYPEMEMBERS_vslot_1_AddRef(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_vslot_3_MakeLaidOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t DYN_TYPEMEMBERS_vslot_4_IsLaidOut(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t DYN_TYPEMEMBERS_vslot_5_GetSize(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CDispTypeInfo_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CDispTypeInfo_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_3_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_4_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_5_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_6_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_7_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_8_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_9_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_10_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_11_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5, p6);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_12_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_14_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0, p1);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_16_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_17_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0, p1);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispTypeInfo_vslot_18_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0, p1);
}

// Slot 19; identity_ambiguous=false; ABI-equivalent=true.
inline void CDispTypeInfo_vslot_19_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[19]));
    function_ptr(self, p0);
}

// Slot 20; identity_ambiguous=false; ABI-equivalent=true.
inline void CDispTypeInfo_vslot_20_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[20]));
    function_ptr(self, p0);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
inline void CDispTypeInfo_vslot_21_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStdDispUnkImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStdDispUnkImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStdDispUnkImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStdDisp_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStdDisp_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStdDisp_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStdDisp_vslot_3_GetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStdDisp_vslot_4_GetTypeInfo(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStdDisp_vslot_5_GetIDsOfNames(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStdDisp_vslot_6_Invoke(void* self, std::int32_t p0, const void* p1, std::uint32_t p2, std::uint16_t p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, const void*, std::uint32_t, std::uint16_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t COleAutomationPSFactory_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t COleAutomationPSFactory_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_vslot_3_CreateProxy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t COleAutomationPSFactory_vslot_4_CreateStub(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubRecordInfo_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubRecordInfo_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStubRecordInfo_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubRecordInfo_vslot_3_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubRecordInfo_vslot_4_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubRecordInfo_vslot_5_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubRecordInfo_vslot_6_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubRecordInfo_vslot_7_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStubRecordInfo_vslot_8_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeMarshal_vslot_3_Size(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeMarshal_vslot_4_Marshal(void* self, void* p0, std::uint32_t p1, void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeMarshal_vslot_5_Unmarshal(void* self, void* p0, std::uint32_t p1, std::uint32_t p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t ITypeMarshal_vslot_6_Free(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IMarshal_vslot_3_GetUnmarshalClass(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IMarshal_vslot_4_GetMarshalSizeMax(void* self, const void* p0, void* p1, std::uint32_t p2, void* p3, std::uint32_t p4, void* p5) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IMarshal_vslot_5_MarshalInterface(void* self, void* p0, const void* p1, void* p2, std::uint32_t p3, void* p4, std::uint32_t p5) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, std::uint32_t, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IMarshal_vslot_6_UnmarshalInterface(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IMarshal_vslot_7_ReleaseMarshalData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IMarshal_vslot_8_DisconnectObject(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IRecordInfo_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IRecordInfo_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_3_RecordInit(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_4_RecordClear(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_5_RecordCopy(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_6_GetGuid(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_7_GetName(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_8_GetSize(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_9_GetTypeInfo(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_10_GetField(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_11_GetFieldNoCopy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_12_PutField(void* self, std::uint32_t p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_13_PutFieldNoCopy(void* self, std::uint32_t p0, void* p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_14_GetFieldNames(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0, p1);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_15_IsMatchingType(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self, p0);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline void* IRecordInfo_vslot_16_RecordCreate(void* self) {
    using Fn = void* (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_17_RecordCreateCopy(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0, p1);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_18_RecordDestroy(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0);
}

// Slot 19; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_19_GetRefRecordInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[19]));
    return function_ptr(self, p0, p1);
}

// Slot 20; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_20_FieldClear(void* self, void* p0, void* p1, std::uint32_t p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[20]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_21_FieldCopy(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 22; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_22_ActualSize(void* self, void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[22]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 23; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_23_ReleaseTdesc(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[23]));
    return function_ptr(self, p0);
}

// Slot 24; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_24_GetHRefOfRecordInfo(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[24]));
    return function_ptr(self, p0, p1);
}

// Slot 25; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_25_MakeVar(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[25]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 26; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_26_MakeVarNoCopy(void* self, void* p0, void* p1, void* p2, std::uint32_t p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, void*, void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[26]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 27; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_27_TakeVar(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[27]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 28; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_28_TakeVarRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[28]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 29; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_29_TakeVarNoCopy(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[29]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 30; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_30_TakeVarNoCopyRef(void* self, void* p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[30]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 31; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRecordInfo_vslot_31_IndexOfField(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[31]));
    return function_ptr(self, p0, p1);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IReleaseMarshalBuffers_vslot_3_ReleaseMarshalBuffer_2(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRpcProxyBuffer_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IRpcProxyBuffer_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t IRpcProxyBuffer_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t IRpcProxyBuffer_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void IRpcProxyBuffer_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPDDispImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPDDispImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPDDispImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPDDispImpl_vslot_3_GetTypeInfoCount(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPDDispImpl_vslot_4_GetTypeInfo(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPDDispImpl_vslot_5_GetIDsOfNames(void* self, const void* p0, void* p1, std::uint32_t p2, std::uint32_t p3, void* p4) {
    using Fn = std::int32_t (*)(void*, const void*, void*, std::uint32_t, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPDDispImpl_vslot_6_Invoke(void* self, std::int32_t p0, const void* p1, std::uint32_t p2, std::uint16_t p3, void* p4, void* p5, void* p6, void* p7) {
    using Fn = std::int32_t (*)(void*, std::int32_t, const void*, std::uint32_t, std::uint16_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5, p6, p7);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPDDispImpl_vslot_7_SysKind(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPDProxImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPDProxImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPDProxImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPDProxImpl_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void CPDProxImpl_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPEVEnumVARIANTImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPEVEnumVARIANTImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_vslot_3_Next(void* self, std::uint32_t p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_vslot_4_Skip(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_vslot_5_Reset(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPEVEnumVARIANTImpl_vslot_6_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPEVProxImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPEVProxImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPEVProxImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPEVProxImpl_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void CPEVProxImpl_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPEVUnkImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPEVUnkImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPEVUnkImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTITypeInfoImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTITypeInfoImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_3_GetTypeAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_4_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_5_GetFuncDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_6_GetVarDesc(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_7_GetNames(void* self, std::int32_t p0, void* p1, std::uint32_t p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_8_GetRefTypeOfImplType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0, p1);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_9_GetImplTypeFlags(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_10_GetIDsOfNames(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_11_Invoke(void* self, void* p0, std::int32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5, void* p6) {
    using Fn = std::int32_t (*)(void*, void*, std::int32_t, std::uint16_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5, p6);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_12_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_14_GetRefTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0, p1);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_16_CreateInstance(void* self, void* p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_17_GetMops(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0, p1);
}

// Slot 18; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_18_GetContainingTypeLib(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[18]));
    return function_ptr(self, p0, p1);
}

// Slot 19; identity_ambiguous=false; ABI-equivalent=true.
inline void CPTITypeInfoImpl_vslot_19_ReleaseTypeAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[19]));
    function_ptr(self, p0);
}

// Slot 20; identity_ambiguous=false; ABI-equivalent=true.
inline void CPTITypeInfoImpl_vslot_20_ReleaseFuncDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[20]));
    function_ptr(self, p0);
}

// Slot 21; identity_ambiguous=false; ABI-equivalent=true.
inline void CPTITypeInfoImpl_vslot_21_ReleaseVarDesc(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[21]));
    function_ptr(self, p0);
}

// Slot 22; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_22_GetTypeKind(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[22]));
    return function_ptr(self, p0);
}

// Slot 23; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_23_GetTypeFlags(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[23]));
    return function_ptr(self, p0);
}

// Slot 25; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_25_GetVarIndexOfMemId(void* self, std::int32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[25]));
    return function_ptr(self, p0, p1);
}

// Slot 26; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_26_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[26]));
    return function_ptr(self, p0, p1);
}

// Slot 27; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_27_GetFuncCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[27]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 28; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_28_GetParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, const void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[28]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 29; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_29_GetVarCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[29]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 30; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_30_GetImplTypeCustData(void* self, std::uint32_t p0, const void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[30]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 31; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_31_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[31]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 32; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_32_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[32]));
    return function_ptr(self, p0);
}

// Slot 33; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_33_GetAllFuncCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[33]));
    return function_ptr(self, p0, p1);
}

// Slot 34; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_34_GetAllParamCustData(void* self, std::uint32_t p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[34]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 35; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_35_GetAllVarCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[35]));
    return function_ptr(self, p0, p1);
}

// Slot 36; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_36_GetAllImplTypeCustData(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[36]));
    return function_ptr(self, p0, p1);
}

// Slot 37; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTITypeInfoImpl_vslot_37_GetDocumentationX(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[37]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5, p6);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTIProxImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTIProxImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTIProxImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTIProxImpl_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void CPTIProxImpl_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTIUnkImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTIUnkImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTIUnkImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTLibTypeLibImpl_vslot_3_GetTypeInfoCount(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_vslot_4_GetTypeInfo(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

// Slot 5; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_vslot_5_GetTypeInfoType(void* self, std::uint32_t p0, void* p1) {
    using Fn = std::int32_t (*)(void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[5]));
    return function_ptr(self, p0, p1);
}

// Slot 6; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_vslot_6_GetTypeInfoOfGuid(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[6]));
    return function_ptr(self, p0, p1);
}

// Slot 7; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_vslot_7_GetLibAttr(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[7]));
    return function_ptr(self, p0);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_vslot_8_GetTypeComp(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_vslot_9_GetDocumentation(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 10; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_vslot_10_IsName(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[10]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 11; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_vslot_11_FindName(void* self, void* p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[11]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
inline void CPTLibTypeLibImpl_vslot_12_ReleaseTLibAttr(void* self, void* p0) {
    using Fn = void (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    function_ptr(self, p0);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_vslot_13_GetCustData(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0, p1);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_vslot_14_GetLibStatistics(void* self, void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self, p0, p1);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_vslot_15_GetDocumentation2(void* self, std::int32_t p0, std::uint32_t p1, void* p2, void* p3, void* p4) {
    using Fn = std::int32_t (*)(void*, std::int32_t, std::uint32_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self, p0, p1, p2, p3, p4);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_vslot_16_GetAllCustData(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibTypeLibImpl_vslot_17_GetDocumentationX(void* self, std::int32_t p0, void* p1, void* p2, void* p3, void* p4, std::uint32_t p5, std::uint32_t p6) {
    using Fn = std::int32_t (*)(void*, std::int32_t, void*, void*, void*, void*, std::uint32_t, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5, p6);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibProxImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTLibProxImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTLibProxImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibProxImpl_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void CPTLibProxImpl_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTLibUnkImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTLibUnkImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTLibUnkImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTCompTypeCompImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTCompTypeCompImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_vslot_3_Bind(void* self, void* p0, std::uint32_t p1, std::uint16_t p2, void* p3, void* p4, void* p5) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, std::uint16_t, void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3, p4, p5);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTCompTypeCompImpl_vslot_4_BindType(void* self, void* p0, std::uint32_t p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTCompProxImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTCompProxImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTCompProxImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTCompProxImpl_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void CPTCompProxImpl_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPTCompUnkImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTCompUnkImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPTCompUnkImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPSupErrSupImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPSupErrSupImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPSupErrSupImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPSupErrSupImpl_vslot_3_InterfaceSupportsErrorInfo(void* self, const void* p0) {
    using Fn = std::int32_t (*)(void*, const void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPSupErrProxImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPSupErrProxImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPSupErrProxImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPSupErrProxImpl_vslot_3_Connect(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
inline void CPSupErrProxImpl_vslot_4_Disconnect(void* self) {
    using Fn = void (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPSupErrUnkImpl_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPSupErrUnkImpl_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPSupErrUnkImpl_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPSFactory_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPSFactory_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CPSFactory_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPSFactory_vslot_3_CreateProxy(void* self, void* p0, const void* p1, void* p2, void* p3) {
    using Fn = std::int32_t (*)(void*, void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2, p3);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CPSFactory_vslot_4_CreateStub(void* self, const void* p0, void* p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CDispStubWrapper__CDispWrapper_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CDispStubWrapper__CDispWrapper_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CDispStubWrapper__CDispWrapper_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStreamOnBuffer_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t CStreamOnBuffer_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_vslot_3_Read(void* self, void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_vslot_4_Write(void* self, const void* p0, std::uint32_t p1, void* p2) {
    using Fn = std::int32_t (*)(void*, const void*, std::uint32_t, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1, p2);
}

// Slot 8; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_vslot_8_Commit(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[8]));
    return function_ptr(self, p0);
}

// Slot 9; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_vslot_9_Revert(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[9]));
    return function_ptr(self);
}

// Slot 12; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_vslot_12_Stat(void* self, void* p0, std::uint32_t p1) {
    using Fn = std::int32_t (*)(void*, void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[12]));
    return function_ptr(self, p0, p1);
}

// Slot 13; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_vslot_13_Clone(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[13]));
    return function_ptr(self, p0);
}

// Slot 14; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_vslot_14_Call(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[14]));
    return function_ptr(self);
}

// Slot 15; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_vslot_15_ResetBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[15]));
    return function_ptr(self);
}

// Slot 16; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_vslot_16_ResizeBuffer(void* self, std::uint32_t p0) {
    using Fn = std::int32_t (*)(void*, std::uint32_t);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[16]));
    return function_ptr(self, p0);
}

// Slot 17; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t CStreamOnBuffer_vslot_17_RewindBuffer(void* self) {
    using Fn = std::int32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[17]));
    return function_ptr(self);
}

// Slot 0; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_vslot_0_QueryInterface(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[0]));
    return function_ptr(self, p0, p1);
}

// Slot 1; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t GEN_CPCONTAINER_vslot_1_AddRef(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[1]));
    return function_ptr(self);
}

// Slot 2; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::uint32_t GEN_CPCONTAINER_vslot_2_Release(void* self) {
    using Fn = std::uint32_t (*)(void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[2]));
    return function_ptr(self);
}

// Slot 3; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_vslot_3_EnumConnectionPoints(void* self, void* p0) {
    using Fn = std::int32_t (*)(void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[3]));
    return function_ptr(self, p0);
}

// Slot 4; identity_ambiguous=false; ABI-equivalent=true.
[[nodiscard]] inline std::int32_t GEN_CPCONTAINER_vslot_4_FindConnectionPoint(void* self, const void* p0, void* p1) {
    using Fn = std::int32_t (*)(void*, const void*, void*);
    auto table = *reinterpret_cast<const void* const* const*>(self);
    auto function_ptr = reinterpret_cast<Fn>(const_cast<void*>(table[4]));
    return function_ptr(self, p0, p1);
}

} // namespace windissect_vcalls
