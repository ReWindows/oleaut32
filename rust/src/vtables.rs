//! Evidence-labelled vftable metadata and raw slot access.
//! Slot calls remain the consumer's responsibility until a signature is unique.

use core::ffi::c_void;

#[derive(Clone, Copy, Debug)]
pub struct VTableInfo { pub name: &'static str, pub rva: u32, pub first_slot: usize, pub slot_count: usize, pub confidence: &'static str }

#[derive(Clone, Copy, Debug)]
pub struct VTableSlot { pub table_rva: u32, pub slot: u32, pub byte_offset: u32, pub target_rva: u32, pub target_id: Option<&'static str>, pub target_name: Option<&'static str>, pub ambiguous: bool, pub this_adjustment: Option<i32> }

pub static VTABLES: &[VTableInfo] = &[
    VTableInfo { name: "const CTypeLib2::`vftable'{for `ICreateTypeLib2'}", rva: 0xA26C0, first_slot: 0, slot_count: 17, confidence: "likely" },
    VTableInfo { name: "const CTypeLib2::`vftable'{for `ITypeComp'}", rva: 0xA2748, first_slot: 17, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CTypeLib2::`vftable'{for `ITypeLib2'}", rva: 0xA2770, first_slot: 22, slot_count: 17, confidence: "likely" },
    VTableInfo { name: "const CStubWrapper::`vftable'", rva: 0xA27F8, first_slot: 39, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CProxyWrapper::`vftable'", rva: 0xA2850, first_slot: 50, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const FileLockBytesMemory::`vftable'", rva: 0xA2878, first_slot: 55, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CUnivStubWrapper::`vftable'", rva: 0xA28C8, first_slot: 65, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CDispStubWrapper::CDispWrapper::`vftable'", rva: 0xA2920, first_slot: 76, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CDispStubWrapper::`vftable'", rva: 0xA2938, first_slot: 79, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const GEN_CPCONTAINER::`vftable'", rva: 0xA2A80, first_slot: 90, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CRecordInfo::`vftable'{for `IMarshal'}", rva: 0xA2AA8, first_slot: 95, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CRecordInfo::`vftable'{for `IRecordInfo'}", rva: 0xA2AF0, first_slot: 104, slot_count: 32, confidence: "likely" },
    VTableInfo { name: "const CRecordInfo::`vftable'{for `ITypeChangeEvents'}", rva: 0xA2BF0, first_slot: 136, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CRecordInfo::`vftable'{for `ITypeMarshal'}", rva: 0xA2C18, first_slot: 141, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const CStdDisp::`vftable'", rva: 0xA6128, first_slot: 148, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const CStdDispUnkImpl::`vftable'", rva: 0xA6160, first_slot: 155, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CTypeInfo2::`vftable'{for `ITypeInfo2'}", rva: 0xA6178, first_slot: 158, slot_count: 37, confidence: "likely" },
    VTableInfo { name: "const CTypeInfo2::`vftable'{for `ICreateTypeInfo2'}", rva: 0xA62A0, first_slot: 195, slot_count: 41, confidence: "likely" },
    VTableInfo { name: "const CTypeInfo2::`vftable'{for `ITypeComp'}", rva: 0xA63E8, first_slot: 236, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const std::bad_alloc::`vftable'", rva: 0xA6410, first_slot: 241, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const type_info::`vftable'", rva: 0xA6438, first_slot: 243, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const GenericTypeLibOLE::`vftable'{for `ICreateTypeLib'}", rva: 0xA6460, first_slot: 244, slot_count: 13, confidence: "likely" },
    VTableInfo { name: "const GenericTypeLibOLE::`vftable'{for `ITypeLib'}", rva: 0xA64C8, first_slot: 257, slot_count: 16, confidence: "likely" },
    VTableInfo { name: "const wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)>::`vftable'", rva: 0xA6548, first_slot: 273, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const wistd::__function::__func<class `void __cdecl wil::details_abi::RecordWnfUsageIndex(struct __WIL__WNF_STATE_NAME const *, uint64_t, class wil::details_abi::RawUsageIndex const &)'::`4'::<lambda_1>, bool __cdecl (void *, uint64_t, class `void __cdecl wil::details_abi::RecordWnfUsageIndex(struct __WIL__WNF_STATE_NAME const *, uint64_t, class wil::details_abi::RawUsageIndex const &)'::`4'::<lambda_1>, uint64_t, unsigned int)>::`vftable'", rva: 0xA6570, first_slot: 278, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const GTLibStream::`vftable'", rva: 0xA6598, first_slot: 283, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const GTLibStorage::`vftable'", rva: 0xA6608, first_slot: 297, slot_count: 18, confidence: "likely" },
    VTableInfo { name: "const FileLockBytes::`vftable'", rva: 0xA6698, first_slot: 315, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const DEFN_TYPEBIND::`vftable'", rva: 0xA66E8, first_slot: 325, slot_count: 15, confidence: "likely" },
    VTableInfo { name: "const GENPROJ_TYPEBIND::`vftable'", rva: 0xA6760, first_slot: 340, slot_count: 16, confidence: "likely" },
    VTableInfo { name: "const DOCFILE_STREAM::`vftable'", rva: 0xA67E0, first_slot: 356, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const STREAM::`vftable'", rva: 0xA6810, first_slot: 362, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const DYN_TYPEROOT::`vftable'", rva: 0xA6840, first_slot: 368, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const GEN_DTINFO::`vftable'{for `ICreateTypeInfo'}", rva: 0xA6880, first_slot: 376, slot_count: 26, confidence: "likely" },
    VTableInfo { name: "const GEN_DTINFO::`vftable'{for `DYNTYPEINFO'}", rva: 0xA6950, first_slot: 402, slot_count: 44, confidence: "likely" },
    VTableInfo { name: "const TYPEINFO::`vftable'", rva: 0xA6AB0, first_slot: 446, slot_count: 25, confidence: "likely" },
    VTableInfo { name: "const DYNTYPEINFO::`vftable'", rva: 0xA6B78, first_slot: 471, slot_count: 33, confidence: "likely" },
    VTableInfo { name: "const STL_TYPEINFO::`vftable'{for `DYNTYPEINFO'}", rva: 0xA6C80, first_slot: 504, slot_count: 42, confidence: "likely" },
    VTableInfo { name: "const STL_TYPEINFO::`vftable'{for `ICreateTypeInfo'}", rva: 0xA6DD0, first_slot: 546, slot_count: 26, confidence: "likely" },
    VTableInfo { name: "const CDefnTypeComp::`vftable'", rva: 0xA6EA0, first_slot: 572, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const DYN_TYPEBIND::`vftable'", rva: 0xA6ED0, first_slot: 578, slot_count: 15, confidence: "likely" },
    VTableInfo { name: "const DYN_TYPEMEMBERS::`vftable'", rva: 0xA6F48, first_slot: 593, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const DYN_BINDNAME_TABLE::`vftable'", rva: 0xA6F78, first_slot: 599, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CDispTypeInfo::`vftable'", rva: 0xA6F80, first_slot: 600, slot_count: 22, confidence: "likely" },
    VTableInfo { name: "const COleAutomationPSFactory::`vftable'", rva: 0xA7030, first_slot: 622, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CStubRecordInfoCF::`vftable'", rva: 0xA7058, first_slot: 627, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CStubRecordInfo::`vftable'", rva: 0xA7080, first_slot: 632, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CStubUniv::`vftable'{for `IReleaseMarshalBuffers'}", rva: 0xA70C8, first_slot: 641, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CStubUniv::`vftable'{for `IRpcStubBuffer'}", rva: 0xA70E8, first_slot: 645, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CProxUniv::CPriv::`vftable'{for `IReleaseMarshalBuffers'}", rva: 0xA7138, first_slot: 655, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CProxUniv::CPriv::`vftable'{for `IRpcProxyBuffer'}", rva: 0xA7158, first_slot: 659, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPDDispImpl::`vftable'", rva: 0xA7180, first_slot: 664, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CPDProxImpl::`vftable'", rva: 0xA71C0, first_slot: 672, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPDUnkImpl::`vftable'", rva: 0xA71E8, first_slot: 677, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPEVEnumVARIANTImpl::`vftable'", rva: 0xA7200, first_slot: 680, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const CPEVProxImpl::`vftable'", rva: 0xA7238, first_slot: 687, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPEVUnkImpl::`vftable'", rva: 0xA7260, first_slot: 692, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPTITypeInfoImpl::`vftable'", rva: 0xA7278, first_slot: 695, slot_count: 38, confidence: "likely" },
    VTableInfo { name: "const CPTIProxImpl::`vftable'", rva: 0xA73A8, first_slot: 733, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPTIUnkImpl::`vftable'", rva: 0xA73D0, first_slot: 738, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPTLibTypeLibImpl::`vftable'", rva: 0xA73E8, first_slot: 741, slot_count: 18, confidence: "likely" },
    VTableInfo { name: "const CPTLibProxImpl::`vftable'", rva: 0xA7478, first_slot: 759, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPTLibUnkImpl::`vftable'", rva: 0xA74A0, first_slot: 764, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPTCompTypeCompImpl::`vftable'", rva: 0xA74B8, first_slot: 767, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPTCompProxImpl::`vftable'", rva: 0xA74E0, first_slot: 772, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPTCompUnkImpl::`vftable'", rva: 0xA7508, first_slot: 777, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPSupErrSupImpl::`vftable'", rva: 0xA7520, first_slot: 780, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CPSupErrProxImpl::`vftable'", rva: 0xA7540, first_slot: 784, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPSupErrUnkImpl::`vftable'", rva: 0xA7568, first_slot: 789, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CStubDisp::`vftable'", rva: 0xA7580, first_slot: 792, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubEnumVARIANT::`vftable'", rva: 0xA75D0, first_slot: 802, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubTypeInfo::`vftable'", rva: 0xA7620, first_slot: 812, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubTypeLib::`vftable'", rva: 0xA7670, first_slot: 822, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubTypeComp::`vftable'", rva: 0xA76C0, first_slot: 832, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubSupportErrorInfo::`vftable'", rva: 0xA7710, first_slot: 842, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CPSFactory::`vftable'", rva: 0xA7760, first_slot: 852, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CStreamOnBuffer::`vftable'", rva: 0xAB790, first_slot: 857, slot_count: 18, confidence: "likely" },
    VTableInfo { name: "const GDTINFO_CP::`vftable'", rva: 0xAB868, first_slot: 875, slot_count: 15, confidence: "likely" },
];

pub static VTABLE_SLOTS: &[VTableSlot] = &[
    VTableSlot { table_rva: 0xA26C0, slot: 0, byte_offset: 0, target_rva: 0x6FFC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 1, byte_offset: 8, target_rva: 0x6FFA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 2, byte_offset: 16, target_rva: 0x6FFE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 3, byte_offset: 24, target_rva: 0x26790, target_id: Some("?CreateTypeInfo@CTypeLib2@@UEAAJPEAGW4tagTYPEKIND@@PEAPEAUICreateTypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::CreateTypeInfo(unsigned short *, enum tagTYPEKIND, struct ICreateTypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 4, byte_offset: 32, target_rva: 0x48C90, target_id: Some("?SetName@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 5, byte_offset: 40, target_rva: 0x48B20, target_id: Some("?SetVersion@CTypeLib2@@UEAAJGG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetVersion(unsigned short, unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 6, byte_offset: 48, target_rva: 0x22D20, target_id: Some("?SetGuid@CTypeLib2@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetGuid(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 7, byte_offset: 56, target_rva: 0x722F0, target_id: Some("?SetDocString@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetDocString(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 8, byte_offset: 64, target_rva: 0x72320, target_id: Some("?SetHelpFileName@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetHelpFileName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 9, byte_offset: 72, target_rva: 0x48950, target_id: Some("?SetHelpContext@CTypeLib2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetHelpContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 10, byte_offset: 80, target_rva: 0x26C10, target_id: Some("?SetLcid@CTypeLib2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetLcid(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 11, byte_offset: 88, target_rva: 0x48A90, target_id: Some("?SetLibFlags@CTypeLib2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetLibFlags(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 12, byte_offset: 96, target_rva: 0x34960, target_id: Some("?SaveAllChanges@CTypeLib2@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CTypeLib2::SaveAllChanges(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 13, byte_offset: 104, target_rva: 0x71B00, target_id: Some("?DeleteTypeInfo@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::DeleteTypeInfo(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 14, byte_offset: 112, target_rva: 0x722D0, target_id: Some("?SetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 15, byte_offset: 120, target_rva: 0x72340, target_id: Some("?SetHelpStringContext@CTypeLib2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetHelpStringContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA26C0, slot: 16, byte_offset: 128, target_rva: 0x72350, target_id: Some("?SetHelpStringDll@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetHelpStringDll(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2748, slot: 0, byte_offset: 0, target_rva: 0x6FFD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2748, slot: 1, byte_offset: 8, target_rva: 0x6FFB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2748, slot: 2, byte_offset: 16, target_rva: 0x6FFF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2748, slot: 3, byte_offset: 24, target_rva: 0x247B0, target_id: Some("?Bind@CTypeLib2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2748, slot: 4, byte_offset: 32, target_rva: 0x26690, target_id: Some("?BindType@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 0, byte_offset: 0, target_rva: 0x392F0, target_id: Some("?QueryInterface@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 1, byte_offset: 8, target_rva: 0x36280, target_id: Some("?AddRef@CTypeLib2@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CTypeLib2::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 2, byte_offset: 16, target_rva: 0x16140, target_id: Some("?Release@CTypeLib2@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CTypeLib2::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 3, byte_offset: 24, target_rva: 0x721B0, target_id: Some("?GetTypeInfoCount@CTypeLib2@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CTypeLib2::GetTypeInfoCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 4, byte_offset: 32, target_rva: 0x42C60, target_id: Some("?GetTypeInfo@CTypeLib2@@UEAAJIPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetTypeInfo(unsigned int, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 5, byte_offset: 40, target_rva: 0x42000, target_id: Some("?GetTypeInfoType@CTypeLib2@@UEAAJIPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetTypeInfoType(unsigned int, enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 6, byte_offset: 48, target_rva: 0x1EE80, target_id: Some("?GetTypeInfoOfGuid@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetTypeInfoOfGuid(struct _GUID const &, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 7, byte_offset: 56, target_rva: 0x35BC0, target_id: Some("?GetLibAttr@CTypeLib2@@UEAAJPEAPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetLibAttr(struct tagTLIBATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 8, byte_offset: 64, target_rva: 0x46C30, target_id: Some("?GetTypeComp@CTypeLib2@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 9, byte_offset: 72, target_rva: 0x307C0, target_id: Some("?GetDocumentation@CTypeLib2@@UEAAJHPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 10, byte_offset: 80, target_rva: 0x262C0, target_id: Some("?IsName@CTypeLib2@@UEAAJPEAGKPEAH@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::IsName(unsigned short *, unsigned long, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 11, byte_offset: 88, target_rva: 0x71EC0, target_id: Some("?FindName@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::FindName(unsigned short *, unsigned long, struct ITypeInfo * *, long *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 12, byte_offset: 96, target_rva: 0x15800, target_id: Some("?ReleaseTLibAttr@CTypeLib2@@UEAAXPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual void __cdecl CTypeLib2::ReleaseTLibAttr(struct tagTLIBATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 13, byte_offset: 104, target_rva: 0x72140, target_id: Some("?GetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 14, byte_offset: 112, target_rva: 0x72180, target_id: Some("?GetLibStatistics@CTypeLib2@@UEAAJPEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetLibStatistics(unsigned long *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 15, byte_offset: 120, target_rva: 0x30A10, target_id: Some("?GetDocumentation2@CTypeLib2@@UEAAJHKPEAPEAGPEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetDocumentation2(int, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2770, slot: 16, byte_offset: 128, target_rva: 0x72100, target_id: Some("?GetAllCustData@CTypeLib2@@UEAAJPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetAllCustData(struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27F8, slot: 0, byte_offset: 0, target_rva: 0x3F590, target_id: Some("?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27F8, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: Some("?AddRef@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27F8, slot: 2, byte_offset: 16, target_rva: 0x362A0, target_id: Some("?Release@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27F8, slot: 3, byte_offset: 24, target_rva: 0x1CF60, target_id: Some("?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27F8, slot: 4, byte_offset: 32, target_rva: 0x369B0, target_id: Some("?Disconnect@CStubWrapper@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubWrapper::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27F8, slot: 5, byte_offset: 40, target_rva: 0x36310, target_id: Some("?Invoke@CStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27F8, slot: 6, byte_offset: 48, target_rva: 0x8A760, target_id: Some("?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubWrapper::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27F8, slot: 7, byte_offset: 56, target_rva: 0x8A700, target_id: Some("?CountRefs@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27F8, slot: 8, byte_offset: 64, target_rva: 0x467D0, target_id: Some("?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27F8, slot: 9, byte_offset: 72, target_rva: 0x48EF0, target_id: Some("?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubWrapper::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA27F8, slot: 10, byte_offset: 80, target_rva: 0x16270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2850, slot: 0, byte_offset: 0, target_rva: 0x35CF0, target_id: Some("?QueryInterface@CProxyWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CProxyWrapper::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2850, slot: 1, byte_offset: 8, target_rva: 0x4D110, target_id: Some("?AddRef@CProxyWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CProxyWrapper::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2850, slot: 2, byte_offset: 16, target_rva: 0x15940, target_id: Some("?Release@CProxyWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CProxyWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2850, slot: 3, byte_offset: 24, target_rva: 0x1D030, target_id: Some("?Connect@CProxyWrapper@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CProxyWrapper::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2850, slot: 4, byte_offset: 32, target_rva: 0x36220, target_id: Some("?Disconnect@CProxyWrapper@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CProxyWrapper::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2878, slot: 0, byte_offset: 0, target_rva: 0x5C330, target_id: Some("?QueryInterface@FileLockBytesMemory@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl FileLockBytesMemory::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2878, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: Some("?AddRef@FileLockBytesMemory@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl FileLockBytesMemory::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2878, slot: 2, byte_offset: 16, target_rva: 0x15B10, target_id: Some("?Release@FileLockBytesMemory@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl FileLockBytesMemory::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2878, slot: 3, byte_offset: 24, target_rva: 0x2F2C0, target_id: Some("?ReadAt@FileLockBytesMemory@@UEAAJT_ULARGE_INTEGER@@PEAXKPEAK@Z"), target_name: Some("public: virtual long __cdecl FileLockBytesMemory::ReadAt(union _ULARGE_INTEGER, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2878, slot: 4, byte_offset: 32, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2878, slot: 5, byte_offset: 40, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2878, slot: 6, byte_offset: 48, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2878, slot: 7, byte_offset: 56, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2878, slot: 8, byte_offset: 64, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2878, slot: 9, byte_offset: 72, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA28C8, slot: 0, byte_offset: 0, target_rva: 0x3F590, target_id: Some("?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA28C8, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA28C8, slot: 2, byte_offset: 16, target_rva: 0x362A0, target_id: Some("?Release@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA28C8, slot: 3, byte_offset: 24, target_rva: 0x1CF60, target_id: Some("?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA28C8, slot: 4, byte_offset: 32, target_rva: 0x369B0, target_id: Some("?Disconnect@CStubWrapper@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubWrapper::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA28C8, slot: 5, byte_offset: 40, target_rva: 0x1FA00, target_id: Some("?Invoke@CUnivStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CUnivStubWrapper::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA28C8, slot: 6, byte_offset: 48, target_rva: 0x8A760, target_id: Some("?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubWrapper::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA28C8, slot: 7, byte_offset: 56, target_rva: 0x8A700, target_id: Some("?CountRefs@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA28C8, slot: 8, byte_offset: 64, target_rva: 0x467D0, target_id: Some("?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA28C8, slot: 9, byte_offset: 72, target_rva: 0x48EF0, target_id: Some("?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubWrapper::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA28C8, slot: 10, byte_offset: 80, target_rva: 0x16270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2920, slot: 0, byte_offset: 0, target_rva: 0x8A7A0, target_id: Some("?QueryInterface@CDispWrapper@CDispStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDispStubWrapper::CDispWrapper::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2920, slot: 1, byte_offset: 8, target_rva: 0x3E3B0, target_id: Some("?AddRef@CDispWrapper@CDispStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDispStubWrapper::CDispWrapper::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2920, slot: 2, byte_offset: 16, target_rva: 0x49080, target_id: Some("?Release@CDispWrapper@CDispStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDispStubWrapper::CDispWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2938, slot: 0, byte_offset: 0, target_rva: 0x3F590, target_id: Some("?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2938, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2938, slot: 2, byte_offset: 16, target_rva: 0x362A0, target_id: Some("?Release@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2938, slot: 3, byte_offset: 24, target_rva: 0x1CF60, target_id: Some("?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2938, slot: 4, byte_offset: 32, target_rva: 0x369B0, target_id: Some("?Disconnect@CStubWrapper@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubWrapper::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2938, slot: 5, byte_offset: 40, target_rva: 0x3C960, target_id: Some("?Invoke@CDispStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CDispStubWrapper::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2938, slot: 6, byte_offset: 48, target_rva: 0x8A760, target_id: Some("?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubWrapper::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2938, slot: 7, byte_offset: 56, target_rva: 0x8A700, target_id: Some("?CountRefs@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2938, slot: 8, byte_offset: 64, target_rva: 0x467D0, target_id: Some("?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2938, slot: 9, byte_offset: 72, target_rva: 0x48EF0, target_id: Some("?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubWrapper::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2938, slot: 10, byte_offset: 80, target_rva: 0x486A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2A80, slot: 0, byte_offset: 0, target_rva: 0x9E240, target_id: Some("?QueryInterface@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_CPCONTAINER::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2A80, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: Some("?AddRef@GEN_CPCONTAINER@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GEN_CPCONTAINER::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2A80, slot: 2, byte_offset: 16, target_rva: 0x425C0, target_id: Some("?Release@GEN_CPCONTAINER@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GEN_CPCONTAINER::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2A80, slot: 3, byte_offset: 24, target_rva: 0x9E0B0, target_id: Some("?EnumConnectionPoints@GEN_CPCONTAINER@@UEAAJPEAPEAUIEnumConnectionPoints@@@Z"), target_name: Some("public: virtual long __cdecl GEN_CPCONTAINER::EnumConnectionPoints(struct IEnumConnectionPoints * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2A80, slot: 4, byte_offset: 32, target_rva: 0x3CBE0, target_id: Some("?FindConnectionPoint@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAUIConnectionPoint@@@Z"), target_name: Some("public: virtual long __cdecl GEN_CPCONTAINER::FindConnectionPoint(struct _GUID const &, struct IConnectionPoint * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AA8, slot: 0, byte_offset: 0, target_rva: 0x785D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AA8, slot: 1, byte_offset: 8, target_rva: 0x76C00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AA8, slot: 2, byte_offset: 16, target_rva: 0x78800, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AA8, slot: 3, byte_offset: 24, target_rva: 0x48C70, target_id: Some("?GetUnmarshalClass@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AA8, slot: 4, byte_offset: 32, target_rva: 0x775D0, target_id: Some("?GetMarshalSizeMax@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AA8, slot: 5, byte_offset: 40, target_rva: 0x47D20, target_id: Some("?MarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AA8, slot: 6, byte_offset: 48, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AA8, slot: 7, byte_offset: 56, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AA8, slot: 8, byte_offset: 64, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 0, byte_offset: 0, target_rva: 0x38AB0, target_id: Some("?QueryInterface@CRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 1, byte_offset: 8, target_rva: 0x38BA0, target_id: Some("?AddRef@CRecordInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CRecordInfo::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 2, byte_offset: 16, target_rva: 0x15BB0, target_id: Some("?Release@CRecordInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CRecordInfo::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 3, byte_offset: 24, target_rva: 0x787D0, target_id: Some("?RecordInit@CRecordInfo@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordInit(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 4, byte_offset: 32, target_rva: 0x14B00, target_id: Some("?RecordClear@CRecordInfo@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordClear(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 5, byte_offset: 40, target_rva: 0x2CDC0, target_id: Some("?RecordCopy@CRecordInfo@@UEAAJPEAX0@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordCopy(void *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 6, byte_offset: 48, target_rva: 0x3CB90, target_id: Some("?GetGuid@CRecordInfo@@UEAAJPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetGuid(struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 7, byte_offset: 56, target_rva: 0x775F0, target_id: Some("?GetName@CRecordInfo@@UEAAJPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetName(unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 8, byte_offset: 64, target_rva: 0x41E10, target_id: Some("?GetSize@CRecordInfo@@UEAAJPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetSize(unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 9, byte_offset: 72, target_rva: 0x776E0, target_id: Some("?GetTypeInfo@CRecordInfo@@UEAAJPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetTypeInfo(struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 10, byte_offset: 80, target_rva: 0x77380, target_id: Some("?GetField@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetField(void *, unsigned short const *, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 11, byte_offset: 88, target_rva: 0x77520, target_id: Some("?GetFieldNoCopy@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetFieldNoCopy(void *, unsigned short const *, struct tagVARIANT *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 12, byte_offset: 96, target_rva: 0x78470, target_id: Some("?PutField@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::PutField(unsigned long, void *, unsigned short const *, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 13, byte_offset: 104, target_rva: 0x78520, target_id: Some("?PutFieldNoCopy@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::PutFieldNoCopy(unsigned long, void *, unsigned short const *, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 14, byte_offset: 112, target_rva: 0x77420, target_id: Some("?GetFieldNames@CRecordInfo@@UEAAJPEAKPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetFieldNames(unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 15, byte_offset: 120, target_rva: 0x44550, target_id: Some("?IsMatchingType@CRecordInfo@@UEAAHPEAUIRecordInfo@@@Z"), target_name: Some("public: virtual int __cdecl CRecordInfo::IsMatchingType(struct IRecordInfo *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 16, byte_offset: 128, target_rva: 0x46FF0, target_id: Some("?RecordCreate@CRecordInfo@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CRecordInfo::RecordCreate(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 17, byte_offset: 136, target_rva: 0x78660, target_id: Some("?RecordCreateCopy@CRecordInfo@@UEAAJPEAXPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordCreateCopy(void *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 18, byte_offset: 144, target_rva: 0x78790, target_id: Some("?RecordDestroy@CRecordInfo@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordDestroy(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 19, byte_offset: 152, target_rva: 0x2DF00, target_id: Some("?GetRefRecordInfo@CRecordInfo@@UEAAJKPEAPEAUIRecordInfo@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetRefRecordInfo(unsigned long, struct IRecordInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 20, byte_offset: 160, target_rva: 0x14B90, target_id: Some("?FieldClear@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::FieldClear(struct tagTYPEDESC *, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 21, byte_offset: 168, target_rva: 0x2CEF0, target_id: Some("?FieldCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK1@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::FieldCopy(struct tagTYPEDESC *, void *, unsigned long, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 22, byte_offset: 176, target_rva: 0x2DC20, target_id: Some("?ActualSize@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAKPEAG@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::ActualSize(struct tagTYPEDESC *, unsigned long *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 23, byte_offset: 184, target_rva: 0x162B0, target_id: Some("?ReleaseTdesc@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::ReleaseTdesc(struct tagTYPEDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 24, byte_offset: 192, target_rva: 0x2E730, target_id: Some("?GetHRefOfRecordInfo@CRecordInfo@@UEAAJPEAUIRecordInfo@@PEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetHRefOfRecordInfo(struct IRecordInfo *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 25, byte_offset: 200, target_rva: 0x77990, target_id: Some("?MakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::MakeVar(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 26, byte_offset: 208, target_rva: 0x78000, target_id: Some("?MakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAPEAUtagSAFEARRAY@@PEAXKPEAUtagVARIANT@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::MakeVarNoCopy(struct tagTYPEDESC *, struct tagSAFEARRAY * *, void *, unsigned long, struct tagVARIANT *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 27, byte_offset: 216, target_rva: 0x78960, target_id: Some("?TakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::TakeVar(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 28, byte_offset: 224, target_rva: 0x794A0, target_id: Some("?TakeVarRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::TakeVarRef(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 29, byte_offset: 232, target_rva: 0x78FF0, target_id: Some("?TakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::TakeVarNoCopy(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 30, byte_offset: 240, target_rva: 0x79440, target_id: Some("?TakeVarNoCopyRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::TakeVarNoCopyRef(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2AF0, slot: 31, byte_offset: 248, target_rva: 0x77720, target_id: Some("?IndexOfField@CRecordInfo@@UEAAJPEBGPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::IndexOfField(unsigned short const *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BF0, slot: 0, byte_offset: 0, target_rva: 0x785E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BF0, slot: 1, byte_offset: 8, target_rva: 0x76C10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BF0, slot: 2, byte_offset: 16, target_rva: 0x78810, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BF0, slot: 3, byte_offset: 24, target_rva: 0x5B380, target_id: Some("?RequestTypeChange@CRecordInfo@@UEAAJW4tagCHANGEKIND@@PEAUITypeInfo@@PEAGPEAH@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RequestTypeChange(enum tagCHANGEKIND, struct ITypeInfo *, unsigned short *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2BF0, slot: 4, byte_offset: 32, target_rva: 0x76C30, target_id: Some("?AfterTypeChange@CRecordInfo@@UEAAJW4tagCHANGEKIND@@PEAUITypeInfo@@PEAG@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::AfterTypeChange(enum tagCHANGEKIND, struct ITypeInfo *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C18, slot: 0, byte_offset: 0, target_rva: 0x785F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C18, slot: 1, byte_offset: 8, target_rva: 0x76C20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C18, slot: 2, byte_offset: 16, target_rva: 0x78820, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C18, slot: 3, byte_offset: 24, target_rva: 0x46B00, target_id: Some("?Size@CRecordInfo@@UEAAJPEAXK0PEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::Size(void *, unsigned long, void *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C18, slot: 4, byte_offset: 32, target_rva: 0x45680, target_id: Some("?Marshal@CRecordInfo@@UEAAJPEAXK0KPEAEPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::Marshal(void *, unsigned long, void *, unsigned long, unsigned char *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C18, slot: 5, byte_offset: 40, target_rva: 0x44240, target_id: Some("?Unmarshal@CRecordInfo@@UEAAJPEAXKKPEAEPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::Unmarshal(void *, unsigned long, unsigned long, unsigned char *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA2C18, slot: 6, byte_offset: 48, target_rva: 0x46DE0, target_id: Some("?Free@CRecordInfo@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::Free(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6128, slot: 0, byte_offset: 0, target_rva: 0x47FA0, target_id: Some("?QueryInterface@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6128, slot: 1, byte_offset: 8, target_rva: 0x46520, target_id: Some("?AddRef@CStdDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStdDisp::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6128, slot: 2, byte_offset: 16, target_rva: 0x4BDC0, target_id: Some("?Release@CStdDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStdDisp::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6128, slot: 3, byte_offset: 24, target_rva: 0x75B20, target_id: Some("?GetTypeInfoCount@CStdDisp@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::GetTypeInfoCount(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6128, slot: 4, byte_offset: 32, target_rva: 0x48AE0, target_id: Some("?GetTypeInfo@CStdDisp@@UEAAJIKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::GetTypeInfo(unsigned int, unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6128, slot: 5, byte_offset: 40, target_rva: 0x3D860, target_id: Some("?GetIDsOfNames@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::GetIDsOfNames(struct _GUID const &, unsigned short * *, unsigned int, unsigned long, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6128, slot: 6, byte_offset: 48, target_rva: 0x48420, target_id: Some("?Invoke@CStdDisp@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::Invoke(long, struct _GUID const &, unsigned long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6160, slot: 0, byte_offset: 0, target_rva: 0x464A0, target_id: Some("?QueryInterface@CStdDispUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStdDispUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6160, slot: 1, byte_offset: 8, target_rva: 0x49010, target_id: Some("?AddRef@CStdDispUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStdDispUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6160, slot: 2, byte_offset: 16, target_rva: 0x486E0, target_id: Some("?Release@CStdDispUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStdDispUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 0, byte_offset: 0, target_rva: 0x721C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 1, byte_offset: 8, target_rva: 0x71AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 2, byte_offset: 16, target_rva: 0x721E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 3, byte_offset: 24, target_rva: 0x10DF0, target_id: Some("?GetTypeAttr@CTypeInfo2@@UEAAJPEAPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetTypeAttr(struct tagTYPEATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 4, byte_offset: 32, target_rva: 0x26A00, target_id: Some("?GetTypeComp@CTypeInfo2@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 5, byte_offset: 40, target_rva: 0x16BC0, target_id: Some("?GetFuncDesc@CTypeInfo2@@UEAAJIPEAPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 6, byte_offset: 48, target_rva: 0x16DF0, target_id: Some("?GetVarDesc@CTypeInfo2@@UEAAJIPEAPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetVarDesc(unsigned int, struct tagVARDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 7, byte_offset: 56, target_rva: 0x3C3F0, target_id: Some("?GetNames@CTypeInfo2@@UEAAJJPEAPEAGIPEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetNames(long, unsigned short * *, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 8, byte_offset: 64, target_rva: 0x20F00, target_id: Some("?GetRefTypeOfImplType@CTypeInfo2@@UEAAJIPEAK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetRefTypeOfImplType(unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 9, byte_offset: 72, target_rva: 0x1FD00, target_id: Some("?GetImplTypeFlags@CTypeInfo2@@UEAAJIPEAH@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetImplTypeFlags(unsigned int, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 10, byte_offset: 80, target_rva: 0x1CEE0, target_id: Some("?GetIDsOfNames@CTypeInfo2@@UEAAJPEAPEAGIPEAJ@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetIDsOfNames(unsigned short * *, unsigned int, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 11, byte_offset: 88, target_rva: 0x11540, target_id: Some("?Invoke@CTypeInfo2@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 12, byte_offset: 96, target_rva: 0x186D0, target_id: Some("?GetDocumentation@CTypeInfo2@@UEAAJJPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 13, byte_offset: 104, target_rva: 0x30420, target_id: Some("?GetDllEntry@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetDllEntry(long, enum tagINVOKEKIND, unsigned short * *, unsigned short * *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 14, byte_offset: 112, target_rva: 0x1EAF0, target_id: Some("?GetRefTypeInfo@CTypeInfo2@@UEAAJKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 15, byte_offset: 120, target_rva: 0x70080, target_id: Some("?AddressOfMember@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddressOfMember(long, enum tagINVOKEKIND, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 16, byte_offset: 128, target_rva: 0x70540, target_id: Some("?CreateInstance@CTypeInfo2@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 17, byte_offset: 136, target_rva: 0x47650, target_id: Some("?GetMops@CTypeInfo2@@UEAAJJPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetMops(long, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 18, byte_offset: 144, target_rva: 0x3D440, target_id: Some("?GetContainingTypeLib@CTypeInfo2@@UEAAJPEAPEAUITypeLib@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 19, byte_offset: 152, target_rva: 0x12B10, target_id: Some("?ReleaseTypeAttr@CTypeInfo2@@UEAAXPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual void __cdecl CTypeInfo2::ReleaseTypeAttr(struct tagTYPEATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 20, byte_offset: 160, target_rva: 0x38650, target_id: Some("?ReleaseFuncDesc@CTypeInfo2@@UEAAXPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual void __cdecl CTypeInfo2::ReleaseFuncDesc(struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 21, byte_offset: 168, target_rva: 0x156C0, target_id: Some("?ReleaseVarDesc@CTypeInfo2@@UEAAXPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual void __cdecl CTypeInfo2::ReleaseVarDesc(struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 22, byte_offset: 176, target_rva: 0x488E0, target_id: Some("?GetTypeKind@CTypeInfo2@@UEAAJPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetTypeKind(enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 23, byte_offset: 184, target_rva: 0x70DB0, target_id: Some("?GetTypeFlags@CTypeInfo2@@UEAAJPEAK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetTypeFlags(unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 24, byte_offset: 192, target_rva: 0x30610, target_id: Some("?GetFuncIndexOfMemId@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetFuncIndexOfMemId(long, enum tagINVOKEKIND, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 25, byte_offset: 200, target_rva: 0x70EE0, target_id: Some("?GetVarIndexOfMemId@CTypeInfo2@@UEAAJJPEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetVarIndexOfMemId(long, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 26, byte_offset: 208, target_rva: 0x44320, target_id: Some("?GetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 27, byte_offset: 216, target_rva: 0x47F50, target_id: Some("?GetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetFuncCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 28, byte_offset: 224, target_rva: 0x44960, target_id: Some("?GetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetParamCustData(unsigned int, unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 29, byte_offset: 232, target_rva: 0x70DE0, target_id: Some("?GetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetVarCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 30, byte_offset: 240, target_rva: 0x70CB0, target_id: Some("?GetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetImplTypeCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 31, byte_offset: 248, target_rva: 0x30AE0, target_id: Some("?GetDocumentation2@CTypeInfo2@@UEAAJJKPEAPEAGPEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetDocumentation2(long, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 32, byte_offset: 256, target_rva: 0x70B40, target_id: Some("?GetAllCustData@CTypeInfo2@@UEAAJPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllCustData(struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 33, byte_offset: 264, target_rva: 0x70B90, target_id: Some("?GetAllFuncCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllFuncCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 34, byte_offset: 272, target_rva: 0x70C10, target_id: Some("?GetAllParamCustData@CTypeInfo2@@UEAAJIIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllParamCustData(unsigned int, unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 35, byte_offset: 280, target_rva: 0x70C70, target_id: Some("?GetAllVarCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllVarCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6178, slot: 36, byte_offset: 288, target_rva: 0x70BD0, target_id: Some("?GetAllImplTypeCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllImplTypeCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 0, byte_offset: 0, target_rva: 0x25F00, target_id: Some("?QueryInterface@CTypeInfo2@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 1, byte_offset: 8, target_rva: 0x261F0, target_id: Some("?AddRef@CTypeInfo2@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CTypeInfo2::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 2, byte_offset: 16, target_rva: 0x160F0, target_id: Some("?Release@CTypeInfo2@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CTypeInfo2::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 3, byte_offset: 24, target_rva: 0x27060, target_id: Some("?SetGuid@CTypeInfo2@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetGuid(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 4, byte_offset: 32, target_rva: 0x22B20, target_id: Some("?SetTypeFlags@CTypeInfo2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetTypeFlags(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 5, byte_offset: 40, target_rva: 0x71040, target_id: Some("?SetDocString@CTypeInfo2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetDocString(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 6, byte_offset: 48, target_rva: 0x4AFF0, target_id: Some("?SetHelpContext@CTypeInfo2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetHelpContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 7, byte_offset: 56, target_rva: 0x48960, target_id: Some("?SetVersion@CTypeInfo2@@UEAAJGG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVersion(unsigned short, unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 8, byte_offset: 64, target_rva: 0x23A60, target_id: Some("?AddRefTypeInfo@CTypeInfo2@@UEAAJPEAUITypeInfo@@PEAK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddRefTypeInfo(struct ITypeInfo *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 9, byte_offset: 72, target_rva: 0x23B80, target_id: Some("?AddFuncDesc@CTypeInfo2@@UEAAJIPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddFuncDesc(unsigned int, struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 10, byte_offset: 80, target_rva: 0x22720, target_id: Some("?AddImplType@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddImplType(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 11, byte_offset: 88, target_rva: 0x22A20, target_id: Some("?SetImplTypeFlags@CTypeInfo2@@UEAAJIH@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetImplTypeFlags(unsigned int, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 12, byte_offset: 96, target_rva: 0x271D0, target_id: Some("?SetAlignment@CTypeInfo2@@UEAAJG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetAlignment(unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 13, byte_offset: 104, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 14, byte_offset: 112, target_rva: 0x231A0, target_id: Some("?AddVarDesc@CTypeInfo2@@UEAAJIPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddVarDesc(unsigned int, struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 15, byte_offset: 120, target_rva: 0x25120, target_id: Some("?SetFuncAndParamNames@CTypeInfo2@@UEAAJIPEAPEAGI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncAndParamNames(unsigned int, unsigned short * *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 16, byte_offset: 128, target_rva: 0x26A40, target_id: Some("?SetVarName@CTypeInfo2@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarName(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 17, byte_offset: 136, target_rva: 0x71790, target_id: Some("?SetTypeDescAlias@CTypeInfo2@@UEAAJPEAUtagTYPEDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetTypeDescAlias(struct tagTYPEDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 18, byte_offset: 144, target_rva: 0x70670, target_id: Some("?DefineFuncAsDllEntry@CTypeInfo2@@UEAAJIPEAG0@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DefineFuncAsDllEntry(unsigned int, unsigned short *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 19, byte_offset: 152, target_rva: 0x711E0, target_id: Some("?SetFuncDocString@CTypeInfo2@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncDocString(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 20, byte_offset: 160, target_rva: 0x71930, target_id: Some("?SetVarDocString@CTypeInfo2@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarDocString(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 21, byte_offset: 168, target_rva: 0x22D70, target_id: Some("?SetFuncHelpContext@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncHelpContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 22, byte_offset: 176, target_rva: 0x22510, target_id: Some("?SetVarHelpContext@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarHelpContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 23, byte_offset: 184, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 24, byte_offset: 192, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 25, byte_offset: 200, target_rva: 0x43BD0, target_id: Some("?LayOut@CTypeInfo2@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CTypeInfo2::LayOut(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 26, byte_offset: 208, target_rva: 0x70860, target_id: Some("?DeleteFuncDesc@CTypeInfo2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteFuncDesc(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 27, byte_offset: 216, target_rva: 0x708E0, target_id: Some("?DeleteFuncDescByMemId@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteFuncDescByMemId(long, enum tagINVOKEKIND)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 28, byte_offset: 224, target_rva: 0x70A60, target_id: Some("?DeleteVarDesc@CTypeInfo2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteVarDesc(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 29, byte_offset: 232, target_rva: 0x70AE0, target_id: Some("?DeleteVarDescByMemId@CTypeInfo2@@UEAAJJ@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteVarDescByMemId(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 30, byte_offset: 240, target_rva: 0x70970, target_id: Some("?DeleteImplType@CTypeInfo2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteImplType(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 31, byte_offset: 248, target_rva: 0x70FB0, target_id: Some("?SetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 32, byte_offset: 256, target_rva: 0x710C0, target_id: Some("?SetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 33, byte_offset: 264, target_rva: 0x71660, target_id: Some("?SetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetParamCustData(unsigned int, unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 34, byte_offset: 272, target_rva: 0x71850, target_id: Some("?SetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 35, byte_offset: 280, target_rva: 0x71460, target_id: Some("?SetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetImplTypeCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 36, byte_offset: 288, target_rva: 0x713F0, target_id: Some("?SetHelpStringContext@CTypeInfo2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetHelpStringContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 37, byte_offset: 296, target_rva: 0x712F0, target_id: Some("?SetFuncHelpStringContext@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncHelpStringContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 38, byte_offset: 304, target_rva: 0x71A10, target_id: Some("?SetVarHelpStringContext@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarHelpStringContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 39, byte_offset: 312, target_rva: 0x70F60, target_id: Some("?Invalidate@CTypeInfo2@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CTypeInfo2::Invalidate(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA62A0, slot: 40, byte_offset: 320, target_rva: 0x71540, target_id: Some("?SetName@CTypeInfo2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA63E8, slot: 0, byte_offset: 0, target_rva: 0x721D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA63E8, slot: 1, byte_offset: 8, target_rva: 0x71AF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA63E8, slot: 2, byte_offset: 16, target_rva: 0x721F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA63E8, slot: 3, byte_offset: 24, target_rva: 0x24D10, target_id: Some("?Bind@CTypeInfo2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA63E8, slot: 4, byte_offset: 32, target_rva: 0x70500, target_id: Some("?BindType@CTypeInfo2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6410, slot: 0, byte_offset: 0, target_rva: 0x9DE10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6410, slot: 1, byte_offset: 8, target_rva: 0x9E090, target_id: Some("?what@exception@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6438, slot: 0, byte_offset: 0, target_rva: 0x4E0D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6460, slot: 0, byte_offset: 0, target_rva: 0x51A40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6460, slot: 1, byte_offset: 8, target_rva: 0x4F940, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6460, slot: 2, byte_offset: 16, target_rva: 0x522A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6460, slot: 3, byte_offset: 24, target_rva: 0x4FCA0, target_id: Some("?CreateTypeInfo@GenericTypeLibOLE@@UEAAJPEAGW4tagTYPEKIND@@PEAPEAUICreateTypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::CreateTypeInfo(unsigned short *, enum tagTYPEKIND, struct ICreateTypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6460, slot: 4, byte_offset: 32, target_rva: 0x528E0, target_id: Some("?SetName@GenericTypeLibOLE@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6460, slot: 5, byte_offset: 40, target_rva: 0x52A30, target_id: Some("?SetVersion@GenericTypeLibOLE@@UEAAJGG@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetVersion(unsigned short, unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6460, slot: 6, byte_offset: 48, target_rva: 0x526C0, target_id: Some("?SetGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetGuid(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6460, slot: 7, byte_offset: 56, target_rva: 0x52690, target_id: Some("?SetDocString@GenericTypeLibOLE@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetDocString(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6460, slot: 8, byte_offset: 64, target_rva: 0x526F0, target_id: Some("?SetHelpFileName@GenericTypeLibOLE@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetHelpFileName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6460, slot: 9, byte_offset: 72, target_rva: 0x526E0, target_id: Some("?SetHelpContext@GenericTypeLibOLE@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetHelpContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6460, slot: 10, byte_offset: 80, target_rva: 0x527D0, target_id: Some("?SetLcid@GenericTypeLibOLE@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetLcid(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6460, slot: 11, byte_offset: 88, target_rva: 0x52860, target_id: Some("?SetLibFlags@GenericTypeLibOLE@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetLibFlags(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6460, slot: 12, byte_offset: 96, target_rva: 0x52340, target_id: Some("?SaveAllChanges@GenericTypeLibOLE@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SaveAllChanges(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 0, byte_offset: 0, target_rva: 0x51950, target_id: Some("?QueryInterface@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 1, byte_offset: 8, target_rva: 0x4F920, target_id: Some("?AddRef@GenericTypeLibOLE@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GenericTypeLibOLE::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 2, byte_offset: 16, target_rva: 0x521E0, target_id: Some("?Release@GenericTypeLibOLE@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GenericTypeLibOLE::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 3, byte_offset: 24, target_rva: 0x511B0, target_id: Some("?GetTypeInfoCount@GenericTypeLibOLE@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl GenericTypeLibOLE::GetTypeInfoCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 4, byte_offset: 32, target_rva: 0x51050, target_id: Some("?GetTypeInfo@GenericTypeLibOLE@@UEAAJIPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetTypeInfo(unsigned int, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 5, byte_offset: 40, target_rva: 0x51230, target_id: Some("?GetTypeInfoType@GenericTypeLibOLE@@UEAAJIPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetTypeInfoType(unsigned int, enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 6, byte_offset: 48, target_rva: 0x511C0, target_id: Some("?GetTypeInfoOfGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetTypeInfoOfGuid(struct _GUID const &, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 7, byte_offset: 56, target_rva: 0x50A80, target_id: Some("?GetLibAttr@GenericTypeLibOLE@@UEAAJPEAPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetLibAttr(struct tagTLIBATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 8, byte_offset: 64, target_rva: 0x50FB0, target_id: Some("?GetTypeComp@GenericTypeLibOLE@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 9, byte_offset: 72, target_rva: 0x50640, target_id: Some("?GetDocumentation@GenericTypeLibOLE@@UEAAJHPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 10, byte_offset: 80, target_rva: 0x51480, target_id: Some("?IsName@GenericTypeLibOLE@@UEAAJPEAGKPEAH@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::IsName(unsigned short *, unsigned long, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 11, byte_offset: 88, target_rva: 0x50120, target_id: Some("?FindName@GenericTypeLibOLE@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::FindName(unsigned short *, unsigned long, struct ITypeInfo * *, long *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 12, byte_offset: 96, target_rva: 0x522B0, target_id: Some("?ReleaseTLibAttr@GenericTypeLibOLE@@UEAAXPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual void __cdecl GenericTypeLibOLE::ReleaseTLibAttr(struct tagTLIBATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 13, byte_offset: 104, target_rva: 0x512F0, target_id: Some("?Init@GenericTypeLibOLE@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::Init(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 14, byte_offset: 112, target_rva: 0x52330, target_id: Some("?SaveAllChanges@GenericTypeLibOLE@@UEAAJPEAUIStorage@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SaveAllChanges(struct IStorage *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA64C8, slot: 15, byte_offset: 120, target_rva: 0x4F790, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6548, slot: 0, byte_offset: 0, target_rva: 0x54B50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6548, slot: 1, byte_offset: 8, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6548, slot: 2, byte_offset: 16, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6548, slot: 3, byte_offset: 24, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6548, slot: 4, byte_offset: 32, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6570, slot: 0, byte_offset: 0, target_rva: 0x54B90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6570, slot: 1, byte_offset: 8, target_rva: 0x59140, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6570, slot: 2, byte_offset: 16, target_rva: 0x59140, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6570, slot: 3, byte_offset: 24, target_rva: 0x4BB00, target_id: Some("?destroy@?$__func@V<lambda_1>@?3??RecordWnfUsageIndex@details_abi@wil@@YAXPEBU__WIL__WNF_STATE_NAME@@_KAEBVRawUsageIndex@34@@Z@$$A6A_NPEAX131I@Z@__function@wistd@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl wistd::__function::__func<class `void __cdecl wil::details_abi::RecordWnfUsageIndex(struct __WIL__WNF_STATE_NAME const *, uint64_t, class wil::details_abi::RawUsageIndex const &)'::`4'::<lambda_1>, bool __cdecl (void *, uint64_t, class `void __cdecl wil::details_abi::RecordWnfUsageIndex(struct __WIL__WNF_STATE_NAME const *, uint64_t, class wil::details_abi::RawUsageIndex const &)'::`4'::<lambda_1>, uint64_t, unsigned int)>::destroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6570, slot: 4, byte_offset: 32, target_rva: 0x54AE0, target_id: Some("??R?$__func@V<lambda_1>@?3??RecordWnfUsageIndex@details_abi@wil@@YAXPEBU__WIL__WNF_STATE_NAME@@_KAEBVRawUsageIndex@34@@Z@$$A6A_NPEAX131I@Z@__function@wistd@@UEAA_N$$QEAPEAX$$QEA_K01$$QEAI@Z"), target_name: Some("public: virtual bool __cdecl wistd::__function::__func<class `void __cdecl wil::details_abi::RecordWnfUsageIndex(struct __WIL__WNF_STATE_NAME const *, uint64_t, class wil::details_abi::RawUsageIndex const &)'::`4'::<lambda_1>, bool __cdecl (void *, uint64_t, class `void __cdecl wil::details_abi::RecordWnfUsageIndex(struct __WIL__WNF_STATE_NAME const *, uint64_t, class wil::details_abi::RawUsageIndex const &)'::`4'::<lambda_1>, uint64_t, unsigned int)>::operator()(void * &&, uint64_t &&, void * &&, uint64_t &&, unsigned int &&)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6598, slot: 0, byte_offset: 0, target_rva: 0x5BBF0, target_id: Some("?QueryInterface@GTLibStream@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6598, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: Some("?AddRef@GTLibStream@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GTLibStream::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6598, slot: 2, byte_offset: 16, target_rva: 0x5BCD0, target_id: Some("?Release@GTLibStream@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GTLibStream::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6598, slot: 3, byte_offset: 24, target_rva: 0x5BC30, target_id: Some("?Read@GTLibStream@@UEAAJPEAXKPEAK@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::Read(void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6598, slot: 4, byte_offset: 32, target_rva: 0x5C000, target_id: Some("?Write@GTLibStream@@UEAAJPEBXKPEAK@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::Write(void const *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6598, slot: 5, byte_offset: 40, target_rva: 0x5BD10, target_id: Some("?Seek@GTLibStream@@UEAAJT_LARGE_INTEGER@@KPEAT_ULARGE_INTEGER@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::Seek(union _LARGE_INTEGER, unsigned long, union _ULARGE_INTEGER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6598, slot: 6, byte_offset: 48, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6598, slot: 7, byte_offset: 56, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6598, slot: 8, byte_offset: 64, target_rva: 0x5B380, target_id: Some("?Commit@GTLibStream@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::Commit(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6598, slot: 9, byte_offset: 72, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6598, slot: 10, byte_offset: 80, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6598, slot: 11, byte_offset: 88, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6598, slot: 12, byte_offset: 96, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6598, slot: 13, byte_offset: 104, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 0, byte_offset: 0, target_rva: 0x5BB90, target_id: Some("?QueryInterface@GTLibStorage@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: Some("?AddRef@GTLibStorage@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GTLibStorage::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 2, byte_offset: 16, target_rva: 0x5BC90, target_id: Some("?Release@GTLibStorage@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GTLibStorage::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 3, byte_offset: 24, target_rva: 0x5B5A0, target_id: Some("?CreateStream@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::CreateStream(unsigned short const *, unsigned long, unsigned long, unsigned long, struct IStream * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 4, byte_offset: 32, target_rva: 0x5BAC0, target_id: Some("?OpenStream@GTLibStorage@@UEAAJPEBGPEAXKKPEAPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::OpenStream(unsigned short const *, void *, unsigned long, unsigned long, struct IStream * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 5, byte_offset: 40, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 6, byte_offset: 48, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 7, byte_offset: 56, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 8, byte_offset: 64, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 9, byte_offset: 72, target_rva: 0x5B190, target_id: Some("?Commit@GTLibStorage@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::Commit(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 10, byte_offset: 80, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 11, byte_offset: 88, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 12, byte_offset: 96, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 13, byte_offset: 104, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 14, byte_offset: 112, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 15, byte_offset: 120, target_rva: 0x5BD80, target_id: Some("?SetClass@GTLibStorage@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::SetClass(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 16, byte_offset: 128, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6608, slot: 17, byte_offset: 136, target_rva: 0x5BF30, target_id: Some("?Stat@GTLibStorage@@UEAAJPEAUtagSTATSTG@@K@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::Stat(struct tagSTATSTG *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6698, slot: 0, byte_offset: 0, target_rva: 0x5C330, target_id: Some("?QueryInterface@FileLockBytes@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl FileLockBytes::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6698, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: Some("?AddRef@FileLockBytes@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl FileLockBytes::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6698, slot: 2, byte_offset: 16, target_rva: 0x5C430, target_id: Some("?Release@FileLockBytes@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl FileLockBytes::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6698, slot: 3, byte_offset: 24, target_rva: 0x5C370, target_id: Some("?ReadAt@FileLockBytes@@UEAAJT_ULARGE_INTEGER@@PEAXKPEAK@Z"), target_name: Some("public: virtual long __cdecl FileLockBytes::ReadAt(union _ULARGE_INTEGER, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6698, slot: 4, byte_offset: 32, target_rva: 0x425F0, target_id: Some("?WriteAt@FileLockBytes@@UEAAJT_ULARGE_INTEGER@@PEBXKPEAK@Z"), target_name: Some("public: virtual long __cdecl FileLockBytes::WriteAt(union _ULARGE_INTEGER, void const *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6698, slot: 5, byte_offset: 40, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6698, slot: 6, byte_offset: 48, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6698, slot: 7, byte_offset: 56, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6698, slot: 8, byte_offset: 64, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6698, slot: 9, byte_offset: 72, target_rva: 0x5B180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 0, byte_offset: 0, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 1, byte_offset: 8, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 2, byte_offset: 16, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 3, byte_offset: 24, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 4, byte_offset: 32, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 5, byte_offset: 40, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 6, byte_offset: 48, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 7, byte_offset: 56, target_rva: 0x6AAB0, target_id: Some("?QueryProtocol@DEFN_TYPEBIND@@UEAAPEAXPEBG@Z"), target_name: Some("public: virtual void * __cdecl DEFN_TYPEBIND::QueryProtocol(unsigned short const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 8, byte_offset: 64, target_rva: 0x6AAA0, target_id: Some("?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DEFN_TYPEBIND::GetOPvft(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 9, byte_offset: 72, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 10, byte_offset: 80, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 11, byte_offset: 88, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 12, byte_offset: 96, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 13, byte_offset: 104, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA66E8, slot: 14, byte_offset: 112, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 0, byte_offset: 0, target_rva: 0x5D490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 1, byte_offset: 8, target_rva: 0x5E210, target_id: Some("?Release@GENPROJ_TYPEBIND@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GENPROJ_TYPEBIND::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 2, byte_offset: 16, target_rva: 0x5D5B0, target_id: Some("?AddRef@GENPROJ_TYPEBIND@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GENPROJ_TYPEBIND::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 3, byte_offset: 24, target_rva: 0x5E100, target_id: Some("?GetTypeInfo@GENPROJ_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::GetTypeInfo(class TYPEINFO * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 4, byte_offset: 32, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 5, byte_offset: 40, target_rva: 0x5E0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 6, byte_offset: 48, target_rva: 0x5E0F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 7, byte_offset: 56, target_rva: 0x5E1C0, target_id: Some("?QueryProtocol@GENPROJ_TYPEBIND@@UEAAPEAXPEBG@Z"), target_name: Some("public: virtual void * __cdecl GENPROJ_TYPEBIND::QueryProtocol(unsigned short const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 8, byte_offset: 64, target_rva: 0x6AAA0, target_id: Some("?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DEFN_TYPEBIND::GetOPvft(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 9, byte_offset: 72, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 10, byte_offset: 80, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 11, byte_offset: 88, target_rva: 0x5D690, target_id: Some("?BindDefnStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::BindDefnStr(char *, unsigned int, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 12, byte_offset: 96, target_rva: 0x5E050, target_id: Some("?BindTypeDefnStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::BindTypeDefnStr(char *, unsigned int, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 13, byte_offset: 104, target_rva: 0x5D5C0, target_id: Some("?BindDefnProjLevelStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@1PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::BindDefnProjLevelStr(char *, unsigned int, enum ACCESS, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 14, byte_offset: 112, target_rva: 0x5DF80, target_id: Some("?BindTypeDefnProjLevelStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@1PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::BindTypeDefnProjLevelStr(char *, unsigned int, enum ACCESS, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6760, slot: 15, byte_offset: 120, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA67E0, slot: 0, byte_offset: 0, target_rva: 0x5FA90, target_id: Some("?Read@DOCFILE_STREAM@@UEAAJPEAXK@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::Read(void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA67E0, slot: 1, byte_offset: 8, target_rva: 0x5FB80, target_id: Some("?ReadTextLine@DOCFILE_STREAM@@UEAAJPEADI@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::ReadTextLine(char *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA67E0, slot: 2, byte_offset: 16, target_rva: 0x5FCF0, target_id: Some("?Write@DOCFILE_STREAM@@UEAAJPEBXK@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::Write(void const *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA67E0, slot: 3, byte_offset: 24, target_rva: 0x5F850, target_id: Some("?GetPos@DOCFILE_STREAM@@UEAAJPEAJ@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::GetPos(long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA67E0, slot: 4, byte_offset: 32, target_rva: 0x5FC70, target_id: Some("?SetPos@DOCFILE_STREAM@@UEAAJJ@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::SetPos(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA67E0, slot: 5, byte_offset: 40, target_rva: 0x5FB90, target_id: Some("?Release@DOCFILE_STREAM@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6810, slot: 0, byte_offset: 0, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6810, slot: 1, byte_offset: 8, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6810, slot: 2, byte_offset: 16, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6810, slot: 3, byte_offset: 24, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6810, slot: 4, byte_offset: 32, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6810, slot: 5, byte_offset: 40, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6840, slot: 0, byte_offset: 0, target_rva: 0x61460, target_id: Some("?GetDtmbrs@DYN_TYPEROOT@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z"), target_name: Some("public: virtual long __cdecl DYN_TYPEROOT::GetDtmbrs(class DYN_TYPEMEMBERS * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6840, slot: 1, byte_offset: 8, target_rva: 0x63650, target_id: Some("?Read@DYN_TYPEROOT@@MEAAJXZ"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::Read(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6840, slot: 2, byte_offset: 16, target_rva: 0x64380, target_id: Some("?Write@DYN_TYPEROOT@@MEAAJXZ"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::Write(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6840, slot: 3, byte_offset: 24, target_rva: 0x64680, target_id: Some("?WriteToStream@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::WriteToStream(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6840, slot: 4, byte_offset: 32, target_rva: 0x64500, target_id: Some("?WriteParts@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::WriteParts(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6840, slot: 5, byte_offset: 40, target_rva: 0x63760, target_id: Some("?ReadFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::ReadFixed(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6840, slot: 6, byte_offset: 48, target_rva: 0x60CE0, target_id: Some("?EnsurePartsRead@DYN_TYPEROOT@@MEAAJXZ"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::EnsurePartsRead(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6840, slot: 7, byte_offset: 56, target_rva: 0x64460, target_id: Some("?WriteFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::WriteFixed(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 0, byte_offset: 0, target_rva: 0x63630, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 1, byte_offset: 8, target_rva: 0x60200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 2, byte_offset: 16, target_rva: 0x63820, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 3, byte_offset: 24, target_rva: 0x63CD0, target_id: Some("?SetGuid@GEN_DTINFO@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetGuid(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 4, byte_offset: 32, target_rva: 0x63EB0, target_id: Some("?SetTypeFlags@GEN_DTINFO@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetTypeFlags(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 5, byte_offset: 40, target_rva: 0x63A30, target_id: Some("?SetDocString@GEN_DTINFO@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetDocString(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 6, byte_offset: 48, target_rva: 0x63D10, target_id: Some("?SetHelpContext@GEN_DTINFO@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetHelpContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 7, byte_offset: 56, target_rva: 0x64320, target_id: Some("?SetVersion@GEN_DTINFO@@UEAAJGG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetVersion(unsigned short, unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 8, byte_offset: 64, target_rva: 0x60210, target_id: Some("?AddRefTypeInfo@GEN_DTINFO@@UEAAJPEAUITypeInfo@@PEAK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddRefTypeInfo(struct ITypeInfo *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 9, byte_offset: 72, target_rva: 0x5FF60, target_id: Some("?AddFuncDesc@GEN_DTINFO@@UEAAJIPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddFuncDesc(unsigned int, struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 10, byte_offset: 80, target_rva: 0x60030, target_id: Some("?AddImplType@GEN_DTINFO@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddImplType(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 11, byte_offset: 88, target_rva: 0x63D50, target_id: Some("?SetImplTypeFlags@GEN_DTINFO@@UEAAJIH@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetImplTypeFlags(unsigned int, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 12, byte_offset: 96, target_rva: 0x63A10, target_id: Some("?SetAlignment@GEN_DTINFO@@UEAAJG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetAlignment(unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 13, byte_offset: 104, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 14, byte_offset: 112, target_rva: 0x60460, target_id: Some("?AddVarDesc@GEN_DTINFO@@UEAAJIPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddVarDesc(unsigned int, struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 15, byte_offset: 120, target_rva: 0x63A70, target_id: Some("?SetFuncAndParamNames@GEN_DTINFO@@UEAAJIPEAPEAGI@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetFuncAndParamNames(unsigned int, unsigned short * *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 16, byte_offset: 128, target_rva: 0x64280, target_id: Some("?SetVarName@GEN_DTINFO@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetVarName(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 17, byte_offset: 136, target_rva: 0x63DE0, target_id: Some("?SetTypeDescAlias@GEN_DTINFO@@UEAAJPEAUtagTYPEDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetTypeDescAlias(struct tagTYPEDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 18, byte_offset: 144, target_rva: 0x60980, target_id: Some("?DefineFuncAsDllEntry@GEN_DTINFO@@UEAAJIPEAG0@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::DefineFuncAsDllEntry(unsigned int, unsigned short *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 19, byte_offset: 152, target_rva: 0x63B20, target_id: Some("?SetFuncDocString@GEN_DTINFO@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetFuncDocString(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 20, byte_offset: 160, target_rva: 0x640D0, target_id: Some("?SetVarDocString@GEN_DTINFO@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetVarDocString(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 21, byte_offset: 168, target_rva: 0x63C20, target_id: Some("?SetFuncHelpContext@GEN_DTINFO@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetFuncHelpContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 22, byte_offset: 176, target_rva: 0x641D0, target_id: Some("?SetVarHelpContext@GEN_DTINFO@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetVarHelpContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 23, byte_offset: 184, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 24, byte_offset: 192, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6880, slot: 25, byte_offset: 200, target_rva: 0x62FB0, target_id: Some("?LayOut@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::LayOut(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 0, byte_offset: 0, target_rva: 0x635B0, target_id: Some("?QueryInterface@GEN_DTINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 1, byte_offset: 8, target_rva: 0x64BA0, target_id: Some("?AddRef@STL_TYPEINFO@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl STL_TYPEINFO::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 2, byte_offset: 16, target_rva: 0x64E00, target_id: Some("?Release@STL_TYPEINFO@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl STL_TYPEINFO::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 3, byte_offset: 24, target_rva: 0x62390, target_id: Some("?GetTypeAttr@GEN_DTINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetTypeAttr(struct tagTYPEATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 4, byte_offset: 32, target_rva: 0x626E0, target_id: Some("?GetTypeComp@GEN_DTINFO@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 5, byte_offset: 40, target_rva: 0x617E0, target_id: Some("?GetFuncDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 6, byte_offset: 48, target_rva: 0x62910, target_id: Some("?GetVarDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetVarDesc(unsigned int, struct tagVARDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 7, byte_offset: 56, target_rva: 0x61CB0, target_id: Some("?GetNames@GEN_DTINFO@@UEAAJJPEAPEAGIPEAI@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetNames(long, unsigned short * *, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 8, byte_offset: 64, target_rva: 0x62260, target_id: Some("?GetRefTypeOfImplType@GEN_DTINFO@@UEAAJIPEAK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetRefTypeOfImplType(unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 9, byte_offset: 72, target_rva: 0x61BE0, target_id: Some("?GetImplTypeFlags@GEN_DTINFO@@UEAAJIPEAH@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetImplTypeFlags(unsigned int, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 10, byte_offset: 80, target_rva: 0x6DDA0, target_id: Some("?GetIDsOfNames@GEN_DTINFO@@UEAAJPEAPEAGIPEAJ@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetIDsOfNames(unsigned short * *, unsigned int, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 11, byte_offset: 88, target_rva: 0x6E8E0, target_id: Some("?Invoke@GEN_DTINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 12, byte_offset: 96, target_rva: 0x61290, target_id: Some("?GetDocumentation@GEN_DTINFO@@UEAAJJPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 13, byte_offset: 104, target_rva: 0x60FF0, target_id: Some("?GetDllEntry@GEN_DTINFO@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetDllEntry(long, enum tagINVOKEKIND, unsigned short * *, unsigned short * *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 14, byte_offset: 112, target_rva: 0x61FD0, target_id: Some("?GetRefTypeInfo@GEN_DTINFO@@UEAAJKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 15, byte_offset: 120, target_rva: 0x60540, target_id: Some("?AddressOfMember@GEN_DTINFO@@UEAAJJW4tagINVOKEKIND@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddressOfMember(long, enum tagINVOKEKIND, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 16, byte_offset: 128, target_rva: 0x60840, target_id: Some("?CreateInstance@GEN_DTINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 17, byte_offset: 136, target_rva: 0x47650, target_id: Some("?GetMops@GEN_DTINFO@@UEAAJJPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetMops(long, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 18, byte_offset: 144, target_rva: 0x64BE0, target_id: Some("?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 19, byte_offset: 152, target_rva: 0x63890, target_id: Some("?ReleaseTypeAttr@GEN_DTINFO@@UEAAXPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::ReleaseTypeAttr(struct tagTYPEATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 20, byte_offset: 160, target_rva: 0x63830, target_id: Some("?ReleaseFuncDesc@GEN_DTINFO@@UEAAXPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::ReleaseFuncDesc(struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 21, byte_offset: 168, target_rva: 0x638F0, target_id: Some("?ReleaseVarDesc@GEN_DTINFO@@UEAAXPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::ReleaseVarDesc(struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 22, byte_offset: 176, target_rva: 0x61610, target_id: Some("?GetDynTypeMembers@GEN_DTINFO@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetDynTypeMembers(class DYN_TYPEMEMBERS * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 23, byte_offset: 184, target_rva: 0x60F70, target_id: Some("?GetDefnTypeBind@GEN_DTINFO@@UEAAJPEAPEAVDEFN_TYPEBIND@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetDefnTypeBind(class DEFN_TYPEBIND * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 24, byte_offset: 192, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 25, byte_offset: 200, target_rva: 0x63750, target_id: Some("?Read@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::Read(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 26, byte_offset: 208, target_rva: 0x64450, target_id: Some("?Write@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::Write(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 27, byte_offset: 216, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 28, byte_offset: 224, target_rva: 0x60B70, target_id: Some("?EndDepIteration@GEN_DTINFO@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::EndDepIteration(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 29, byte_offset: 232, target_rva: 0x61F20, target_id: Some("?GetNextDepTypeInfo@GEN_DTINFO@@UEAAJPEAPEAVDYNTYPEINFO@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetNextDepTypeInfo(class DYNTYPEINFO * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 30, byte_offset: 240, target_rva: 0x62F70, target_id: Some("?IsReady@GEN_DTINFO@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl GEN_DTINFO::IsReady(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 31, byte_offset: 248, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 32, byte_offset: 256, target_rva: 0x634F0, target_id: Some("?NotReady@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::NotReady(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 33, byte_offset: 264, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 34, byte_offset: 272, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 35, byte_offset: 280, target_rva: 0x63900, target_id: Some("?RemoveInternalRefs@GEN_DTINFO@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::RemoveInternalRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 36, byte_offset: 288, target_rva: 0x64760, target_id: Some("?WriteToStream@GEN_DTINFO@@UEAAJPEAVSTREAM@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::WriteToStream(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 37, byte_offset: 296, target_rva: 0x60D60, target_id: Some("?EnsurePartsRead@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::EnsurePartsRead(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 38, byte_offset: 304, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 39, byte_offset: 312, target_rva: 0x63840, target_id: Some("?ReleasePublicResources@GEN_DTINFO@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::ReleasePublicResources(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 40, byte_offset: 320, target_rva: 0x4BB00, target_id: Some("?PrepareForDestruction@GEN_DTINFO@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::PrepareForDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 41, byte_offset: 328, target_rva: 0x5FEE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 42, byte_offset: 336, target_rva: 0x62F90, target_id: Some("?IterationNotInProgress@GEN_DTINFO@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl GEN_DTINFO::IterationNotInProgress(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6950, slot: 43, byte_offset: 344, target_rva: 0x62B50, target_id: Some("?InitializeIteration@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::InitializeIteration(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 0, byte_offset: 0, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 1, byte_offset: 8, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 2, byte_offset: 16, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 3, byte_offset: 24, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 4, byte_offset: 32, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 5, byte_offset: 40, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 6, byte_offset: 48, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 7, byte_offset: 56, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 8, byte_offset: 64, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 9, byte_offset: 72, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 10, byte_offset: 80, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 11, byte_offset: 88, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 12, byte_offset: 96, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 13, byte_offset: 104, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 14, byte_offset: 112, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 15, byte_offset: 120, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 16, byte_offset: 128, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 17, byte_offset: 136, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 18, byte_offset: 144, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 19, byte_offset: 152, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 20, byte_offset: 160, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 21, byte_offset: 168, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 22, byte_offset: 176, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 23, byte_offset: 184, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6AB0, slot: 24, byte_offset: 192, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 0, byte_offset: 0, target_rva: 0x64C20, target_id: Some("?QueryInterface@DYNTYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl DYNTYPEINFO::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 1, byte_offset: 8, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 2, byte_offset: 16, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 3, byte_offset: 24, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 4, byte_offset: 32, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 5, byte_offset: 40, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 6, byte_offset: 48, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 7, byte_offset: 56, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 8, byte_offset: 64, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 9, byte_offset: 72, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 10, byte_offset: 80, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 11, byte_offset: 88, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 12, byte_offset: 96, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 13, byte_offset: 104, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 14, byte_offset: 112, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 15, byte_offset: 120, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 16, byte_offset: 128, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 17, byte_offset: 136, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 18, byte_offset: 144, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 19, byte_offset: 152, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 20, byte_offset: 160, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 21, byte_offset: 168, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 22, byte_offset: 176, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 23, byte_offset: 184, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 24, byte_offset: 192, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 25, byte_offset: 200, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 26, byte_offset: 208, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 27, byte_offset: 216, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 28, byte_offset: 224, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 29, byte_offset: 232, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 30, byte_offset: 240, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 31, byte_offset: 248, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6B78, slot: 32, byte_offset: 256, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 0, byte_offset: 0, target_rva: 0x64CC0, target_id: Some("?QueryInterface@STL_TYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 1, byte_offset: 8, target_rva: 0x64BA0, target_id: Some("?AddRef@STL_TYPEINFO@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl STL_TYPEINFO::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 2, byte_offset: 16, target_rva: 0x64E00, target_id: Some("?Release@STL_TYPEINFO@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl STL_TYPEINFO::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 3, byte_offset: 24, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 4, byte_offset: 32, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 5, byte_offset: 40, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 6, byte_offset: 48, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 7, byte_offset: 56, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 8, byte_offset: 64, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 9, byte_offset: 72, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 10, byte_offset: 80, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 11, byte_offset: 88, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 12, byte_offset: 96, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 13, byte_offset: 104, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 14, byte_offset: 112, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 15, byte_offset: 120, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 16, byte_offset: 128, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 17, byte_offset: 136, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 18, byte_offset: 144, target_rva: 0x64BE0, target_id: Some("?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 19, byte_offset: 152, target_rva: 0x4BB00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 20, byte_offset: 160, target_rva: 0x4BB00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 21, byte_offset: 168, target_rva: 0x4BB00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 22, byte_offset: 176, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 23, byte_offset: 184, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 24, byte_offset: 192, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 25, byte_offset: 200, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 26, byte_offset: 208, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 27, byte_offset: 216, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 28, byte_offset: 224, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 29, byte_offset: 232, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 30, byte_offset: 240, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 31, byte_offset: 248, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 32, byte_offset: 256, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 33, byte_offset: 264, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 34, byte_offset: 272, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 35, byte_offset: 280, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 36, byte_offset: 288, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 37, byte_offset: 296, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 38, byte_offset: 304, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 39, byte_offset: 312, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 40, byte_offset: 320, target_rva: 0x4BB00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6C80, slot: 41, byte_offset: 328, target_rva: 0x5FF20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 0, byte_offset: 0, target_rva: 0x63640, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 1, byte_offset: 8, target_rva: 0x60200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 2, byte_offset: 16, target_rva: 0x63820, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 3, byte_offset: 24, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 4, byte_offset: 32, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 5, byte_offset: 40, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 6, byte_offset: 48, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 7, byte_offset: 56, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 8, byte_offset: 64, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 9, byte_offset: 72, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 10, byte_offset: 80, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 11, byte_offset: 88, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 12, byte_offset: 96, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 13, byte_offset: 104, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 14, byte_offset: 112, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 15, byte_offset: 120, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 16, byte_offset: 128, target_rva: 0x4E7C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 17, byte_offset: 136, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 18, byte_offset: 144, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 19, byte_offset: 152, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 20, byte_offset: 160, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 21, byte_offset: 168, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 22, byte_offset: 176, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 23, byte_offset: 184, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 24, byte_offset: 192, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6DD0, slot: 25, byte_offset: 200, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6EA0, slot: 0, byte_offset: 0, target_rva: 0x65630, target_id: Some("?QueryInterface@CDefnTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDefnTypeComp::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6EA0, slot: 1, byte_offset: 8, target_rva: 0x65020, target_id: Some("?AddRef@CDefnTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDefnTypeComp::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6EA0, slot: 2, byte_offset: 16, target_rva: 0x65760, target_id: Some("?Release@CDefnTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDefnTypeComp::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6EA0, slot: 3, byte_offset: 24, target_rva: 0x65040, target_id: Some("?Bind@CDefnTypeComp@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z"), target_name: Some("public: virtual long __cdecl CDefnTypeComp::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6EA0, slot: 4, byte_offset: 32, target_rva: 0x653D0, target_id: Some("?BindType@CDefnTypeComp@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CDefnTypeComp::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6EA0, slot: 5, byte_offset: 40, target_rva: 0x64FE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 0, byte_offset: 0, target_rva: 0x65F80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 1, byte_offset: 8, target_rva: 0x66AA0, target_id: Some("?Release@DYN_TYPEBIND@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl DYN_TYPEBIND::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 2, byte_offset: 16, target_rva: 0x66020, target_id: Some("?AddRef@DYN_TYPEBIND@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl DYN_TYPEBIND::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 3, byte_offset: 24, target_rva: 0x66800, target_id: Some("?GetTypeInfo@DYN_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z"), target_name: Some("public: virtual long __cdecl DYN_TYPEBIND::GetTypeInfo(class TYPEINFO * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 4, byte_offset: 32, target_rva: 0x66830, target_id: Some("?GetTypeKind@DYN_TYPEBIND@@UEAA?AW4tagTYPEKIND@@XZ"), target_name: Some("public: virtual enum tagTYPEKIND __cdecl DYN_TYPEBIND::GetTypeKind(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 5, byte_offset: 40, target_rva: 0x667B0, target_id: Some("?GetCbSize@DYN_TYPEBIND@@UEAAGXZ"), target_name: Some("public: virtual unsigned short __cdecl DYN_TYPEBIND::GetCbSize(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 6, byte_offset: 48, target_rva: 0x667A0, target_id: Some("?GetAlignment@DYN_TYPEBIND@@UEAAGXZ"), target_name: Some("public: virtual unsigned short __cdecl DYN_TYPEBIND::GetAlignment(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 7, byte_offset: 56, target_rva: 0x66930, target_id: Some("?QueryProtocol@DYN_TYPEBIND@@UEAAPEAXPEBG@Z"), target_name: Some("public: virtual void * __cdecl DYN_TYPEBIND::QueryProtocol(unsigned short const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 8, byte_offset: 64, target_rva: 0x667F0, target_id: Some("?GetOPvft@DYN_TYPEBIND@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DYN_TYPEBIND::GetOPvft(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 9, byte_offset: 72, target_rva: 0x60EB0, target_id: Some("?GetCbSizeVft@DYN_TYPEBIND@@UEAAGXZ"), target_name: Some("public: virtual unsigned short __cdecl DYN_TYPEBIND::GetCbSizeVft(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 10, byte_offset: 80, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 11, byte_offset: 88, target_rva: 0x66380, target_id: Some("?BindDefnStr@DYN_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl DYN_TYPEBIND::BindDefnStr(char *, unsigned int, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 12, byte_offset: 96, target_rva: 0x66670, target_id: Some("?BindTypeDefnStr@DYN_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl DYN_TYPEBIND::BindTypeDefnStr(char *, unsigned int, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 13, byte_offset: 104, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6ED0, slot: 14, byte_offset: 112, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F48, slot: 0, byte_offset: 0, target_rva: 0x6BF90, target_id: Some("?Release@DYN_TYPEMEMBERS@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl DYN_TYPEMEMBERS::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F48, slot: 1, byte_offset: 8, target_rva: 0x6ACA0, target_id: Some("?AddRef@DYN_TYPEMEMBERS@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl DYN_TYPEMEMBERS::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F48, slot: 2, byte_offset: 16, target_rva: 0x6B850, target_id: Some("?GetTypeKind@DYN_TYPEMEMBERS@@UEAA?AW4tagTYPEKIND@@XZ"), target_name: Some("public: virtual enum tagTYPEKIND __cdecl DYN_TYPEMEMBERS::GetTypeKind(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F48, slot: 3, byte_offset: 24, target_rva: 0x6BF10, target_id: Some("?MakeLaidOut@DYN_TYPEMEMBERS@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DYN_TYPEMEMBERS::MakeLaidOut(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F48, slot: 4, byte_offset: 32, target_rva: 0x6B9A0, target_id: Some("?IsLaidOut@DYN_TYPEMEMBERS@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl DYN_TYPEMEMBERS::IsLaidOut(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F48, slot: 5, byte_offset: 40, target_rva: 0x6B380, target_id: Some("?GetSize@DYN_TYPEMEMBERS@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl DYN_TYPEMEMBERS::GetSize(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F78, slot: 0, byte_offset: 0, target_rva: 0x6F320, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 0, byte_offset: 0, target_rva: 0x75A20, target_id: Some("?QueryInterface@CDispTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: Some("?AddRef@CDispTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDispTypeInfo::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 2, byte_offset: 16, target_rva: 0x47EE0, target_id: Some("?Release@CDispTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDispTypeInfo::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 3, byte_offset: 24, target_rva: 0x75950, target_id: Some("?GetTypeAttr@CDispTypeInfo@@UEAAJPEAPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetTypeAttr(struct tagTYPEATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 4, byte_offset: 32, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 5, byte_offset: 40, target_rva: 0x48740, target_id: Some("?GetFuncDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 6, byte_offset: 48, target_rva: 0x75A10, target_id: Some("?GetVarDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetVarDesc(unsigned int, struct tagVARDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 7, byte_offset: 56, target_rva: 0x757D0, target_id: Some("?GetNames@CDispTypeInfo@@UEAAJJPEAPEAGIPEAI@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetNames(long, unsigned short * *, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 8, byte_offset: 64, target_rva: 0x75930, target_id: Some("?GetRefTypeOfImplType@CDispTypeInfo@@UEAAJIPEAK@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetRefTypeOfImplType(unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 9, byte_offset: 72, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 10, byte_offset: 80, target_rva: 0x45960, target_id: Some("?GetIDsOfNames@CDispTypeInfo@@UEAAJPEAPEAGIPEAJ@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetIDsOfNames(unsigned short * *, unsigned int, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 11, byte_offset: 88, target_rva: 0x31550, target_id: Some("?Invoke@CDispTypeInfo@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 12, byte_offset: 96, target_rva: 0x75750, target_id: Some("?GetDocumentation@CDispTypeInfo@@UEAAJJPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 13, byte_offset: 104, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 14, byte_offset: 112, target_rva: 0x758D0, target_id: Some("?GetRefTypeInfo@CDispTypeInfo@@UEAAJKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 15, byte_offset: 120, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 16, byte_offset: 128, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 17, byte_offset: 136, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 18, byte_offset: 144, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 19, byte_offset: 152, target_rva: 0x75AB0, target_id: Some("?ReleaseTypeAttr@CDispTypeInfo@@UEAAXPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual void __cdecl CDispTypeInfo::ReleaseTypeAttr(struct tagTYPEATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 20, byte_offset: 160, target_rva: 0x75A80, target_id: Some("?ReleaseFuncDesc@CDispTypeInfo@@UEAAXPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual void __cdecl CDispTypeInfo::ReleaseFuncDesc(struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA6F80, slot: 21, byte_offset: 168, target_rva: 0x4BB00, target_id: Some("?ReleaseVarDesc@CDispTypeInfo@@UEAAXPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual void __cdecl CDispTypeInfo::ReleaseVarDesc(struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7030, slot: 0, byte_offset: 0, target_rva: 0x76240, target_id: Some("?QueryInterface@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl COleAutomationPSFactory::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7030, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: Some("?AddRef@COleAutomationPSFactory@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl COleAutomationPSFactory::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7030, slot: 2, byte_offset: 16, target_rva: 0x762C0, target_id: Some("?Release@COleAutomationPSFactory@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl COleAutomationPSFactory::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7030, slot: 3, byte_offset: 24, target_rva: 0x75BD0, target_id: Some("?CreateProxy@COleAutomationPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl COleAutomationPSFactory::CreateProxy(struct IUnknown *, struct _GUID const &, struct IRpcProxyBuffer * *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7030, slot: 4, byte_offset: 32, target_rva: 0x75F40, target_id: Some("?CreateStub@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z"), target_name: Some("public: virtual long __cdecl COleAutomationPSFactory::CreateStub(struct _GUID const &, struct IUnknown *, struct IRpcStubBuffer * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7058, slot: 0, byte_offset: 0, target_rva: 0x3C4C0, target_id: Some("?QueryInterface@CStubRecordInfoCF@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfoCF::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7058, slot: 1, byte_offset: 8, target_rva: 0x3E3B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7058, slot: 2, byte_offset: 16, target_rva: 0x3E3B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7058, slot: 3, byte_offset: 24, target_rva: 0x77180, target_id: Some("?CreateInstance@CStubRecordInfoCF@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfoCF::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7058, slot: 4, byte_offset: 32, target_rva: 0x5B380, target_id: Some("?LockServer@CStubRecordInfoCF@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfoCF::LockServer(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7080, slot: 0, byte_offset: 0, target_rva: 0x78600, target_id: Some("?QueryInterface@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7080, slot: 1, byte_offset: 8, target_rva: 0x3E3B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7080, slot: 2, byte_offset: 16, target_rva: 0x3E3B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7080, slot: 3, byte_offset: 24, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7080, slot: 4, byte_offset: 32, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7080, slot: 5, byte_offset: 40, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7080, slot: 6, byte_offset: 48, target_rva: 0x4AE00, target_id: Some("?UnmarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfo::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7080, slot: 7, byte_offset: 56, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7080, slot: 8, byte_offset: 64, target_rva: 0x5B380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA70C8, slot: 0, byte_offset: 0, target_rva: 0x7D0E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA70C8, slot: 1, byte_offset: 8, target_rva: 0x7BD20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA70C8, slot: 2, byte_offset: 16, target_rva: 0x7D190, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA70C8, slot: 3, byte_offset: 24, target_rva: 0x7D310, target_id: Some("?ReleaseMarshalBuffer@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::ReleaseMarshalBuffer(struct tagRPCOLEMESSAGE *, unsigned long, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA70E8, slot: 0, byte_offset: 0, target_rva: 0x7D020, target_id: Some("?QueryInterface@CStubUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA70E8, slot: 1, byte_offset: 8, target_rva: 0x65020, target_id: Some("?AddRef@CStubUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubUniv::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA70E8, slot: 2, byte_offset: 16, target_rva: 0x7D130, target_id: Some("?Release@CStubUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubUniv::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA70E8, slot: 3, byte_offset: 24, target_rva: 0x7C0D0, target_id: Some("?Connect@CStubUniv@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA70E8, slot: 4, byte_offset: 32, target_rva: 0x7C440, target_id: Some("?Disconnect@CStubUniv@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubUniv::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA70E8, slot: 5, byte_offset: 40, target_rva: 0x7CAC0, target_id: Some("?Invoke@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA70E8, slot: 6, byte_offset: 48, target_rva: 0x7CC30, target_id: Some("?IsIIDSupported@CStubUniv@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubUniv::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA70E8, slot: 7, byte_offset: 56, target_rva: 0x7C130, target_id: Some("?CountRefs@CStubUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubUniv::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA70E8, slot: 8, byte_offset: 64, target_rva: 0x7C3E0, target_id: Some("?DebugServerQueryInterface@CStubUniv@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA70E8, slot: 9, byte_offset: 72, target_rva: 0x4BB00, target_id: Some("?DebugServerRelease@CStubUniv@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubUniv::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7138, slot: 0, byte_offset: 0, target_rva: 0x7D010, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7138, slot: 1, byte_offset: 8, target_rva: 0x7BD20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7138, slot: 2, byte_offset: 16, target_rva: 0x7D120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7138, slot: 3, byte_offset: 24, target_rva: 0x7D1A0, target_id: Some("?ReleaseMarshalBuffer@CPriv@CProxUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CProxUniv::CPriv::ReleaseMarshalBuffer(struct tagRPCOLEMESSAGE *, unsigned long, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7158, slot: 0, byte_offset: 0, target_rva: 0x7CF50, target_id: Some("?QueryInterface@CPriv@CProxUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CProxUniv::CPriv::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7158, slot: 1, byte_offset: 8, target_rva: 0x65020, target_id: Some("?AddRef@CPriv@CProxUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CProxUniv::CPriv::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7158, slot: 2, byte_offset: 16, target_rva: 0x7D0F0, target_id: Some("?Release@CPriv@CProxUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CProxUniv::CPriv::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7158, slot: 3, byte_offset: 24, target_rva: 0x7C060, target_id: Some("?Connect@CPriv@CProxUniv@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CProxUniv::CPriv::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7158, slot: 4, byte_offset: 32, target_rva: 0x7C400, target_id: Some("?Disconnect@CPriv@CProxUniv@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CProxUniv::CPriv::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7180, slot: 0, byte_offset: 0, target_rva: 0x7EF90, target_id: Some("?QueryInterface@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7180, slot: 1, byte_offset: 8, target_rva: 0x7E180, target_id: Some("?AddRef@CPDDispImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDDispImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7180, slot: 2, byte_offset: 16, target_rva: 0x7F090, target_id: Some("?Release@CPDDispImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDDispImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7180, slot: 3, byte_offset: 24, target_rva: 0x7E380, target_id: Some("?GetTypeInfoCount@CPDDispImpl@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::GetTypeInfoCount(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7180, slot: 4, byte_offset: 32, target_rva: 0x7E340, target_id: Some("?GetTypeInfo@CPDDispImpl@@UEAAJIKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::GetTypeInfo(unsigned int, unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7180, slot: 5, byte_offset: 40, target_rva: 0x7E2F0, target_id: Some("?GetIDsOfNames@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::GetIDsOfNames(struct _GUID const &, unsigned short * *, unsigned int, unsigned long, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7180, slot: 6, byte_offset: 48, target_rva: 0x7E3A0, target_id: Some("?Invoke@CPDDispImpl@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::Invoke(long, struct _GUID const &, unsigned long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7180, slot: 7, byte_offset: 56, target_rva: 0x7F110, target_id: Some("?SysKind@CPDDispImpl@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CPDDispImpl::SysKind(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA71C0, slot: 0, byte_offset: 0, target_rva: 0x7EFB0, target_id: Some("?QueryInterface@CPDProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPDProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA71C0, slot: 1, byte_offset: 8, target_rva: 0x7E1A0, target_id: Some("?AddRef@CPDProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA71C0, slot: 2, byte_offset: 16, target_rva: 0x7F0B0, target_id: Some("?Release@CPDProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA71C0, slot: 3, byte_offset: 24, target_rva: 0x7E1E0, target_id: Some("?Connect@CPDProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPDProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA71C0, slot: 4, byte_offset: 32, target_rva: 0x7E2B0, target_id: Some("?Disconnect@CPDProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPDProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA71E8, slot: 0, byte_offset: 0, target_rva: 0x7EFC0, target_id: Some("?QueryInterface@CPDUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPDUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA71E8, slot: 1, byte_offset: 8, target_rva: 0x7E1C0, target_id: Some("?AddRef@CPDUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA71E8, slot: 2, byte_offset: 16, target_rva: 0x7F0C0, target_id: Some("?Release@CPDUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7200, slot: 0, byte_offset: 0, target_rva: 0x7F710, target_id: Some("?QueryInterface@CPEVEnumVARIANTImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7200, slot: 1, byte_offset: 8, target_rva: 0x7F2B0, target_id: Some("?AddRef@CPEVEnumVARIANTImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVEnumVARIANTImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7200, slot: 2, byte_offset: 16, target_rva: 0x7F7F0, target_id: Some("?Release@CPEVEnumVARIANTImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVEnumVARIANTImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7200, slot: 3, byte_offset: 24, target_rva: 0x7F4C0, target_id: Some("?Next@CPEVEnumVARIANTImpl@@UEAAJKPEAUtagVARIANT@@PEAK@Z"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::Next(unsigned long, struct tagVARIANT *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7200, slot: 4, byte_offset: 32, target_rva: 0x7F950, target_id: Some("?Skip@CPEVEnumVARIANTImpl@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::Skip(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7200, slot: 5, byte_offset: 40, target_rva: 0x7F870, target_id: Some("?Reset@CPEVEnumVARIANTImpl@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::Reset(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7200, slot: 6, byte_offset: 48, target_rva: 0x7F310, target_id: Some("?Clone@CPEVEnumVARIANTImpl@@UEAAJPEAPEAUIEnumVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::Clone(struct IEnumVARIANT * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7238, slot: 0, byte_offset: 0, target_rva: 0x7F730, target_id: Some("?QueryInterface@CPEVProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPEVProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7238, slot: 1, byte_offset: 8, target_rva: 0x7F2D0, target_id: Some("?AddRef@CPEVProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7238, slot: 2, byte_offset: 16, target_rva: 0x7F810, target_id: Some("?Release@CPEVProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7238, slot: 3, byte_offset: 24, target_rva: 0x7F430, target_id: Some("?Connect@CPEVProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPEVProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7238, slot: 4, byte_offset: 32, target_rva: 0x7F480, target_id: Some("?Disconnect@CPEVProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPEVProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7260, slot: 0, byte_offset: 0, target_rva: 0x7F740, target_id: Some("?QueryInterface@CPEVUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPEVUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7260, slot: 1, byte_offset: 8, target_rva: 0x7F2F0, target_id: Some("?AddRef@CPEVUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7260, slot: 2, byte_offset: 16, target_rva: 0x7F820, target_id: Some("?Release@CPEVUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 0, byte_offset: 0, target_rva: 0x7F710, target_id: Some("?QueryInterface@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 1, byte_offset: 8, target_rva: 0x7F2B0, target_id: Some("?AddRef@CPTITypeInfoImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTITypeInfoImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 2, byte_offset: 16, target_rva: 0x7F7F0, target_id: Some("?Release@CPTITypeInfoImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTITypeInfoImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 3, byte_offset: 24, target_rva: 0x816F0, target_id: Some("?GetTypeAttr@CPTITypeInfoImpl@@UEAAJPEAPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetTypeAttr(struct tagTYPEATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 4, byte_offset: 32, target_rva: 0x818F0, target_id: Some("?GetTypeComp@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 5, byte_offset: 40, target_rva: 0x80B50, target_id: Some("?GetFuncDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 6, byte_offset: 48, target_rva: 0x81D40, target_id: Some("?GetVarDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetVarDesc(unsigned int, struct tagVARDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 7, byte_offset: 56, target_rva: 0x810D0, target_id: Some("?GetNames@CPTITypeInfoImpl@@UEAAJJPEAPEAGIPEAI@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetNames(long, unsigned short * *, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 8, byte_offset: 64, target_rva: 0x81570, target_id: Some("?GetRefTypeOfImplType@CPTITypeInfoImpl@@UEAAJIPEAK@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetRefTypeOfImplType(unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 9, byte_offset: 72, target_rva: 0x80F50, target_id: Some("?GetImplTypeFlags@CPTITypeInfoImpl@@UEAAJIPEAH@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetImplTypeFlags(unsigned int, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 10, byte_offset: 80, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 11, byte_offset: 88, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 12, byte_offset: 96, target_rva: 0x80740, target_id: Some("?GetDocumentation@CPTITypeInfoImpl@@UEAAJJPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 13, byte_offset: 104, target_rva: 0x80440, target_id: Some("?GetDllEntry@CPTITypeInfoImpl@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetDllEntry(long, enum tagINVOKEKIND, unsigned short * *, unsigned short * *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 14, byte_offset: 112, target_rva: 0x81410, target_id: Some("?GetRefTypeInfo@CPTITypeInfoImpl@@UEAAJKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 15, byte_offset: 120, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 16, byte_offset: 128, target_rva: 0x7FB40, target_id: Some("?CreateInstance@CPTITypeInfoImpl@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 17, byte_offset: 136, target_rva: 0x47650, target_id: Some("?GetMops@CPTITypeInfoImpl@@UEAAJJPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetMops(long, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 18, byte_offset: 144, target_rva: 0x7FFC0, target_id: Some("?GetContainingTypeLib@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeLib@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 19, byte_offset: 152, target_rva: 0x43B80, target_id: Some("?ReleaseTypeAttr@CPTITypeInfoImpl@@UEAAXPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual void __cdecl CPTITypeInfoImpl::ReleaseTypeAttr(struct tagTYPEATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 20, byte_offset: 160, target_rva: 0x3E210, target_id: Some("?ReleaseFuncDesc@CPTITypeInfoImpl@@UEAAXPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual void __cdecl CPTITypeInfoImpl::ReleaseFuncDesc(struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 21, byte_offset: 168, target_rva: 0x3E190, target_id: Some("?ReleaseVarDesc@CPTITypeInfoImpl@@UEAAXPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual void __cdecl CPTITypeInfoImpl::ReleaseVarDesc(struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 22, byte_offset: 176, target_rva: 0x81B80, target_id: Some("?GetTypeKind@CPTITypeInfoImpl@@UEAAJPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetTypeKind(enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 23, byte_offset: 184, target_rva: 0x81A20, target_id: Some("?GetTypeFlags@CPTITypeInfoImpl@@UEAAJPEAK@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetTypeFlags(unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 24, byte_offset: 192, target_rva: 0x80D40, target_id: Some("?GetFuncIndexOfMemId@CPTITypeInfoImpl@@UEAAJJW4tagINVOKEKIND@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetFuncIndexOfMemId(long, enum tagINVOKEKIND, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 25, byte_offset: 200, target_rva: 0x81F30, target_id: Some("?GetVarIndexOfMemId@CPTITypeInfoImpl@@UEAAJJPEAI@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetVarIndexOfMemId(long, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 26, byte_offset: 208, target_rva: 0x80160, target_id: Some("?GetCustData@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 27, byte_offset: 216, target_rva: 0x80AF0, target_id: Some("?GetFuncCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetFuncCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 28, byte_offset: 224, target_rva: 0x813A0, target_id: Some("?GetParamCustData@CPTITypeInfoImpl@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetParamCustData(unsigned int, unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 29, byte_offset: 232, target_rva: 0x81CE0, target_id: Some("?GetVarCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetVarCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 30, byte_offset: 240, target_rva: 0x80EF0, target_id: Some("?GetImplTypeCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetImplTypeCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 31, byte_offset: 248, target_rva: 0x80700, target_id: Some("?GetDocumentation2@CPTITypeInfoImpl@@UEAAJJKPEAPEAGPEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetDocumentation2(long, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 32, byte_offset: 256, target_rva: 0x7FE20, target_id: Some("?GetAllCustData@CPTITypeInfoImpl@@UEAAJPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllCustData(struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 33, byte_offset: 264, target_rva: 0x7FE70, target_id: Some("?GetAllFuncCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllFuncCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 34, byte_offset: 272, target_rva: 0x7FF10, target_id: Some("?GetAllParamCustData@CPTITypeInfoImpl@@UEAAJIIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllParamCustData(unsigned int, unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 35, byte_offset: 280, target_rva: 0x7FF70, target_id: Some("?GetAllVarCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllVarCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 36, byte_offset: 288, target_rva: 0x7FEC0, target_id: Some("?GetAllImplTypeCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllImplTypeCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7278, slot: 37, byte_offset: 296, target_rva: 0x80780, target_id: Some("?GetDocumentationX@CPTITypeInfoImpl@@EEAAJJPEAPEAG0PEAK0KK@Z"), target_name: Some("private: virtual long __cdecl CPTITypeInfoImpl::GetDocumentationX(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *, unsigned long, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73A8, slot: 0, byte_offset: 0, target_rva: 0x824F0, target_id: Some("?QueryInterface@CPTIProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTIProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73A8, slot: 1, byte_offset: 8, target_rva: 0x7F2D0, target_id: Some("?AddRef@CPTIProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTIProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73A8, slot: 2, byte_offset: 16, target_rva: 0x825E0, target_id: Some("?Release@CPTIProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTIProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73A8, slot: 3, byte_offset: 24, target_rva: 0x7F430, target_id: Some("?Connect@CPTIProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPTIProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73A8, slot: 4, byte_offset: 32, target_rva: 0x7F480, target_id: Some("?Disconnect@CPTIProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPTIProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73D0, slot: 0, byte_offset: 0, target_rva: 0x82500, target_id: Some("?QueryInterface@CPTIUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTIUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73D0, slot: 1, byte_offset: 8, target_rva: 0x7F2F0, target_id: Some("?AddRef@CPTIUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTIUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73D0, slot: 2, byte_offset: 16, target_rva: 0x825F0, target_id: Some("?Release@CPTIUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTIUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 0, byte_offset: 0, target_rva: 0x84240, target_id: Some("?QueryInterface@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 1, byte_offset: 8, target_rva: 0x82C60, target_id: Some("?AddRef@CPTLibTypeLibImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibTypeLibImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 2, byte_offset: 16, target_rva: 0x844B0, target_id: Some("?Release@CPTLibTypeLibImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibTypeLibImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 3, byte_offset: 24, target_rva: 0x83CF0, target_id: Some("?GetTypeInfoCount@CPTLibTypeLibImpl@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CPTLibTypeLibImpl::GetTypeInfoCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 4, byte_offset: 32, target_rva: 0x83B90, target_id: Some("?GetTypeInfo@CPTLibTypeLibImpl@@UEAAJIPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeInfo(unsigned int, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 5, byte_offset: 40, target_rva: 0x83E80, target_id: Some("?GetTypeInfoType@CPTLibTypeLibImpl@@UEAAJIPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeInfoType(unsigned int, enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 6, byte_offset: 48, target_rva: 0x83D20, target_id: Some("?GetTypeInfoOfGuid@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeInfoOfGuid(struct _GUID const &, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 7, byte_offset: 56, target_rva: 0x83740, target_id: Some("?GetLibAttr@CPTLibTypeLibImpl@@UEAAJPEAPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetLibAttr(struct tagTLIBATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 8, byte_offset: 64, target_rva: 0x83A60, target_id: Some("?GetTypeComp@CPTLibTypeLibImpl@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 9, byte_offset: 72, target_rva: 0x83340, target_id: Some("?GetDocumentation@CPTLibTypeLibImpl@@UEAAJHPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 10, byte_offset: 80, target_rva: 0x84000, target_id: Some("?IsName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAH@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::IsName(unsigned short *, unsigned long, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 11, byte_offset: 88, target_rva: 0x82EE0, target_id: Some("?FindName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::FindName(unsigned short *, unsigned long, struct ITypeInfo * *, long *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 12, byte_offset: 96, target_rva: 0x84520, target_id: Some("?ReleaseTLibAttr@CPTLibTypeLibImpl@@UEAAXPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual void __cdecl CPTLibTypeLibImpl::ReleaseTLibAttr(struct tagTLIBATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 13, byte_offset: 104, target_rva: 0x832B0, target_id: Some("?GetCustData@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 14, byte_offset: 112, target_rva: 0x838A0, target_id: Some("?GetLibStatistics@CPTLibTypeLibImpl@@UEAAJPEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetLibStatistics(unsigned long *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 15, byte_offset: 120, target_rva: 0x83300, target_id: Some("?GetDocumentation2@CPTLibTypeLibImpl@@UEAAJHKPEAPEAGPEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetDocumentation2(int, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 16, byte_offset: 128, target_rva: 0x83260, target_id: Some("?GetAllCustData@CPTLibTypeLibImpl@@UEAAJPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetAllCustData(struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA73E8, slot: 17, byte_offset: 136, target_rva: 0x83380, target_id: Some("?GetDocumentationX@CPTLibTypeLibImpl@@EEAAJHPEAPEAG0PEAK0KK@Z"), target_name: Some("private: virtual long __cdecl CPTLibTypeLibImpl::GetDocumentationX(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *, unsigned long, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7478, slot: 0, byte_offset: 0, target_rva: 0x84230, target_id: Some("?QueryInterface@CPTLibProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTLibProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7478, slot: 1, byte_offset: 8, target_rva: 0x82C40, target_id: Some("?AddRef@CPTLibProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7478, slot: 2, byte_offset: 16, target_rva: 0x844A0, target_id: Some("?Release@CPTLibProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7478, slot: 3, byte_offset: 24, target_rva: 0x82CA0, target_id: Some("?Connect@CPTLibProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7478, slot: 4, byte_offset: 32, target_rva: 0x82D70, target_id: Some("?Disconnect@CPTLibProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPTLibProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA74A0, slot: 0, byte_offset: 0, target_rva: 0x84260, target_id: Some("?QueryInterface@CPTLibUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTLibUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA74A0, slot: 1, byte_offset: 8, target_rva: 0x82C80, target_id: Some("?AddRef@CPTLibUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA74A0, slot: 2, byte_offset: 16, target_rva: 0x844D0, target_id: Some("?Release@CPTLibUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA74B8, slot: 0, byte_offset: 0, target_rva: 0x84240, target_id: Some("?QueryInterface@CPTCompTypeCompImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTCompTypeCompImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA74B8, slot: 1, byte_offset: 8, target_rva: 0x82C60, target_id: Some("?AddRef@CPTCompTypeCompImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompTypeCompImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA74B8, slot: 2, byte_offset: 16, target_rva: 0x844B0, target_id: Some("?Release@CPTCompTypeCompImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompTypeCompImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA74B8, slot: 3, byte_offset: 24, target_rva: 0x84800, target_id: Some("?Bind@CPTCompTypeCompImpl@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z"), target_name: Some("public: virtual long __cdecl CPTCompTypeCompImpl::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA74B8, slot: 4, byte_offset: 32, target_rva: 0x84B40, target_id: Some("?BindType@CPTCompTypeCompImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CPTCompTypeCompImpl::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA74E0, slot: 0, byte_offset: 0, target_rva: 0x84DA0, target_id: Some("?QueryInterface@CPTCompProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTCompProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA74E0, slot: 1, byte_offset: 8, target_rva: 0x82C40, target_id: Some("?AddRef@CPTCompProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA74E0, slot: 2, byte_offset: 16, target_rva: 0x84E50, target_id: Some("?Release@CPTCompProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA74E0, slot: 3, byte_offset: 24, target_rva: 0x84D40, target_id: Some("?Connect@CPTCompProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPTCompProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA74E0, slot: 4, byte_offset: 32, target_rva: 0x82D70, target_id: Some("?Disconnect@CPTCompProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPTCompProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7508, slot: 0, byte_offset: 0, target_rva: 0x84DB0, target_id: Some("?QueryInterface@CPTCompUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTCompUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7508, slot: 1, byte_offset: 8, target_rva: 0x82C80, target_id: Some("?AddRef@CPTCompUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7508, slot: 2, byte_offset: 16, target_rva: 0x84E60, target_id: Some("?Release@CPTCompUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7520, slot: 0, byte_offset: 0, target_rva: 0x7F710, target_id: Some("?QueryInterface@CPSupErrSupImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSupErrSupImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7520, slot: 1, byte_offset: 8, target_rva: 0x7F2B0, target_id: Some("?AddRef@CPSupErrSupImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrSupImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7520, slot: 2, byte_offset: 16, target_rva: 0x7F7F0, target_id: Some("?Release@CPSupErrSupImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrSupImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7520, slot: 3, byte_offset: 24, target_rva: 0x85070, target_id: Some("?InterfaceSupportsErrorInfo@CPSupErrSupImpl@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl CPSupErrSupImpl::InterfaceSupportsErrorInfo(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7540, slot: 0, byte_offset: 0, target_rva: 0x851C0, target_id: Some("?QueryInterface@CPSupErrProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSupErrProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7540, slot: 1, byte_offset: 8, target_rva: 0x7F2D0, target_id: Some("?AddRef@CPSupErrProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7540, slot: 2, byte_offset: 16, target_rva: 0x85280, target_id: Some("?Release@CPSupErrProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7540, slot: 3, byte_offset: 24, target_rva: 0x7F430, target_id: Some("?Connect@CPSupErrProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPSupErrProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7540, slot: 4, byte_offset: 32, target_rva: 0x7F480, target_id: Some("?Disconnect@CPSupErrProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPSupErrProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7568, slot: 0, byte_offset: 0, target_rva: 0x851D0, target_id: Some("?QueryInterface@CPSupErrUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSupErrUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7568, slot: 1, byte_offset: 8, target_rva: 0x7F2F0, target_id: Some("?AddRef@CPSupErrUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7568, slot: 2, byte_offset: 16, target_rva: 0x85290, target_id: Some("?Release@CPSupErrUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7580, slot: 0, byte_offset: 0, target_rva: 0x855F0, target_id: Some("?QueryInterface@CStubDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubDisp::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7580, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: Some("?AddRef@CStubDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubDisp::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7580, slot: 2, byte_offset: 16, target_rva: 0x85650, target_id: Some("?Release@CStubDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubDisp::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7580, slot: 3, byte_offset: 24, target_rva: 0x85310, target_id: Some("?Connect@CStubDisp@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubDisp::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7580, slot: 4, byte_offset: 32, target_rva: 0x85430, target_id: Some("?Disconnect@CStubDisp@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubDisp::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7580, slot: 5, byte_offset: 40, target_rva: 0x85480, target_id: Some("?Invoke@CStubDisp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubDisp::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7580, slot: 6, byte_offset: 48, target_rva: 0x855B0, target_id: Some("?IsIIDSupported@CStubDisp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubDisp::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7580, slot: 7, byte_offset: 56, target_rva: 0x85370, target_id: Some("?CountRefs@CStubDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubDisp::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7580, slot: 8, byte_offset: 64, target_rva: 0x85410, target_id: Some("?DebugServerQueryInterface@CStubDisp@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubDisp::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7580, slot: 9, byte_offset: 72, target_rva: 0x4BB00, target_id: Some("?DebugServerRelease@CStubDisp@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubDisp::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA75D0, slot: 0, byte_offset: 0, target_rva: 0x855F0, target_id: Some("?QueryInterface@CStubEnumVARIANT@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubEnumVARIANT::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA75D0, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: Some("?AddRef@CStubEnumVARIANT@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubEnumVARIANT::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA75D0, slot: 2, byte_offset: 16, target_rva: 0x866D0, target_id: Some("?Release@CStubEnumVARIANT@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubEnumVARIANT::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA75D0, slot: 3, byte_offset: 24, target_rva: 0x861F0, target_id: Some("?Connect@CStubEnumVARIANT@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubEnumVARIANT::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA75D0, slot: 4, byte_offset: 32, target_rva: 0x85430, target_id: Some("?Disconnect@CStubEnumVARIANT@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubEnumVARIANT::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA75D0, slot: 5, byte_offset: 40, target_rva: 0x86580, target_id: Some("?Invoke@CStubEnumVARIANT@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubEnumVARIANT::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA75D0, slot: 6, byte_offset: 48, target_rva: 0x86690, target_id: Some("?IsIIDSupported@CStubEnumVARIANT@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubEnumVARIANT::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA75D0, slot: 7, byte_offset: 56, target_rva: 0x85370, target_id: Some("?CountRefs@CStubEnumVARIANT@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubEnumVARIANT::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA75D0, slot: 8, byte_offset: 64, target_rva: 0x85410, target_id: Some("?DebugServerQueryInterface@CStubEnumVARIANT@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubEnumVARIANT::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA75D0, slot: 9, byte_offset: 72, target_rva: 0x4BB00, target_id: Some("?DebugServerRelease@CStubEnumVARIANT@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubEnumVARIANT::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7620, slot: 0, byte_offset: 0, target_rva: 0x855F0, target_id: Some("?QueryInterface@CStubTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7620, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: Some("?AddRef@CStubTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeInfo::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7620, slot: 2, byte_offset: 16, target_rva: 0x88680, target_id: Some("?Release@CStubTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeInfo::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7620, slot: 3, byte_offset: 24, target_rva: 0x86750, target_id: Some("?Connect@CStubTypeInfo@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeInfo::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7620, slot: 4, byte_offset: 32, target_rva: 0x85430, target_id: Some("?Disconnect@CStubTypeInfo@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubTypeInfo::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7620, slot: 5, byte_offset: 40, target_rva: 0x882B0, target_id: Some("?Invoke@CStubTypeInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeInfo::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7620, slot: 6, byte_offset: 48, target_rva: 0x88620, target_id: Some("?IsIIDSupported@CStubTypeInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubTypeInfo::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7620, slot: 7, byte_offset: 56, target_rva: 0x85370, target_id: Some("?CountRefs@CStubTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeInfo::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7620, slot: 8, byte_offset: 64, target_rva: 0x85410, target_id: Some("?DebugServerQueryInterface@CStubTypeInfo@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeInfo::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7620, slot: 9, byte_offset: 72, target_rva: 0x4BB00, target_id: Some("?DebugServerRelease@CStubTypeInfo@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubTypeInfo::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7670, slot: 0, byte_offset: 0, target_rva: 0x855F0, target_id: Some("?QueryInterface@CStubTypeLib@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeLib::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7670, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: Some("?AddRef@CStubTypeLib@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeLib::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7670, slot: 2, byte_offset: 16, target_rva: 0x89740, target_id: Some("?Release@CStubTypeLib@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeLib::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7670, slot: 3, byte_offset: 24, target_rva: 0x88700, target_id: Some("?Connect@CStubTypeLib@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeLib::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7670, slot: 4, byte_offset: 32, target_rva: 0x85430, target_id: Some("?Disconnect@CStubTypeLib@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubTypeLib::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7670, slot: 5, byte_offset: 40, target_rva: 0x893E0, target_id: Some("?Invoke@CStubTypeLib@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeLib::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7670, slot: 6, byte_offset: 48, target_rva: 0x895C0, target_id: Some("?IsIIDSupported@CStubTypeLib@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubTypeLib::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7670, slot: 7, byte_offset: 56, target_rva: 0x85370, target_id: Some("?CountRefs@CStubTypeLib@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeLib::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7670, slot: 8, byte_offset: 64, target_rva: 0x85410, target_id: Some("?DebugServerQueryInterface@CStubTypeLib@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeLib::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7670, slot: 9, byte_offset: 72, target_rva: 0x4BB00, target_id: Some("?DebugServerRelease@CStubTypeLib@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubTypeLib::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA76C0, slot: 0, byte_offset: 0, target_rva: 0x855F0, target_id: Some("?QueryInterface@CStubTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeComp::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA76C0, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: Some("?AddRef@CStubTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeComp::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA76C0, slot: 2, byte_offset: 16, target_rva: 0x89D30, target_id: Some("?Release@CStubTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeComp::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA76C0, slot: 3, byte_offset: 24, target_rva: 0x89BC0, target_id: Some("?Connect@CStubTypeComp@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeComp::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA76C0, slot: 4, byte_offset: 32, target_rva: 0x85430, target_id: Some("?Disconnect@CStubTypeComp@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubTypeComp::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA76C0, slot: 5, byte_offset: 40, target_rva: 0x89C20, target_id: Some("?Invoke@CStubTypeComp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeComp::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA76C0, slot: 6, byte_offset: 48, target_rva: 0x89CF0, target_id: Some("?IsIIDSupported@CStubTypeComp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubTypeComp::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA76C0, slot: 7, byte_offset: 56, target_rva: 0x85370, target_id: Some("?CountRefs@CStubTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeComp::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA76C0, slot: 8, byte_offset: 64, target_rva: 0x85410, target_id: Some("?DebugServerQueryInterface@CStubTypeComp@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeComp::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA76C0, slot: 9, byte_offset: 72, target_rva: 0x4BB00, target_id: Some("?DebugServerRelease@CStubTypeComp@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubTypeComp::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7710, slot: 0, byte_offset: 0, target_rva: 0x855F0, target_id: Some("?QueryInterface@CStubSupportErrorInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubSupportErrorInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7710, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: Some("?AddRef@CStubSupportErrorInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubSupportErrorInfo::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7710, slot: 2, byte_offset: 16, target_rva: 0x89FE0, target_id: Some("?Release@CStubSupportErrorInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubSupportErrorInfo::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7710, slot: 3, byte_offset: 24, target_rva: 0x89DB0, target_id: Some("?Connect@CStubSupportErrorInfo@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubSupportErrorInfo::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7710, slot: 4, byte_offset: 32, target_rva: 0x85430, target_id: Some("?Disconnect@CStubSupportErrorInfo@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubSupportErrorInfo::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7710, slot: 5, byte_offset: 40, target_rva: 0x89EF0, target_id: Some("?Invoke@CStubSupportErrorInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubSupportErrorInfo::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7710, slot: 6, byte_offset: 48, target_rva: 0x89FA0, target_id: Some("?IsIIDSupported@CStubSupportErrorInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubSupportErrorInfo::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7710, slot: 7, byte_offset: 56, target_rva: 0x85370, target_id: Some("?CountRefs@CStubSupportErrorInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubSupportErrorInfo::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7710, slot: 8, byte_offset: 64, target_rva: 0x85410, target_id: Some("?DebugServerQueryInterface@CStubSupportErrorInfo@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubSupportErrorInfo::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7710, slot: 9, byte_offset: 72, target_rva: 0x4BB00, target_id: Some("?DebugServerRelease@CStubSupportErrorInfo@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubSupportErrorInfo::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7760, slot: 0, byte_offset: 0, target_rva: 0x33A30, target_id: Some("?QueryInterface@CPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSFactory::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7760, slot: 1, byte_offset: 8, target_rva: 0x3E3B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7760, slot: 2, byte_offset: 16, target_rva: 0x3E3B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA7760, slot: 3, byte_offset: 24, target_rva: 0x1C0A0, target_id: Some("?CreateProxy@CPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSFactory::CreateProxy(struct IUnknown *, struct _GUID const &, struct IRpcProxyBuffer * *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA7760, slot: 4, byte_offset: 32, target_rva: 0x1C380, target_id: Some("?CreateStub@CPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPSFactory::CreateStub(struct _GUID const &, struct IUnknown *, struct IRpcStubBuffer * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 0, byte_offset: 0, target_rva: 0x9D6F0, target_id: Some("?QueryInterface@CStreamOnBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 1, byte_offset: 8, target_rva: 0x9D610, target_id: Some("?AddRef@CStreamOnBuffer@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStreamOnBuffer::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 2, byte_offset: 16, target_rva: 0x9D7D0, target_id: Some("?Release@CStreamOnBuffer@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStreamOnBuffer::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 3, byte_offset: 24, target_rva: 0x9D750, target_id: Some("?Read@CStreamOnBuffer@@UEAAJPEAXKPEAK@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Read(void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 4, byte_offset: 32, target_rva: 0x9D9E0, target_id: Some("?Write@CStreamOnBuffer@@UEAAJPEBXKPEAK@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Write(void const *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 5, byte_offset: 40, target_rva: 0x9D960, target_id: Some("?Seek@CStreamOnBuffer@@UEAAJT_LARGE_INTEGER@@KPEAT_ULARGE_INTEGER@@@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Seek(union _LARGE_INTEGER, unsigned long, union _ULARGE_INTEGER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 6, byte_offset: 48, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 7, byte_offset: 56, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 8, byte_offset: 64, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 9, byte_offset: 72, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 10, byte_offset: 80, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 11, byte_offset: 88, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 12, byte_offset: 96, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 13, byte_offset: 104, target_rva: 0x5FB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 14, byte_offset: 112, target_rva: 0x9D630, target_id: Some("?Call@CStreamOnBuffer@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Call(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 15, byte_offset: 120, target_rva: 0x9D820, target_id: Some("?ResetBuffer@CStreamOnBuffer@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::ResetBuffer(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 16, byte_offset: 128, target_rva: 0x9D8A0, target_id: Some("?ResizeBuffer@CStreamOnBuffer@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::ResizeBuffer(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB790, slot: 17, byte_offset: 136, target_rva: 0x9D930, target_id: Some("?RewindBuffer@CStreamOnBuffer@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::RewindBuffer(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 0, byte_offset: 0, target_rva: 0x9E1B0, target_id: Some("?QueryInterface@GEN_CONNECTIONPOINT@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 1, byte_offset: 8, target_rva: 0x42060, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 2, byte_offset: 16, target_rva: 0x2F230, target_id: Some("?Release@GEN_CONNECTIONPOINT@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GEN_CONNECTIONPOINT::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 3, byte_offset: 24, target_rva: 0x9E0D0, target_id: Some("?GetConnectionInterface@GEN_CONNECTIONPOINT@@UEAAJPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::GetConnectionInterface(struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 4, byte_offset: 32, target_rva: 0x9E0F0, target_id: Some("?GetConnectionPointContainer@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIConnectionPointContainer@@@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::GetConnectionPointContainer(struct IConnectionPointContainer * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 5, byte_offset: 40, target_rva: 0x2E7A0, target_id: Some("?Advise@GEN_CONNECTIONPOINT@@UEAAJPEAUIUnknown@@PEAK@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::Advise(struct IUnknown *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 6, byte_offset: 48, target_rva: 0x3C7A0, target_id: Some("?Unadvise@GEN_CONNECTIONPOINT@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::Unadvise(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 7, byte_offset: 56, target_rva: 0x9E0B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 8, byte_offset: 64, target_rva: 0x9E350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 9, byte_offset: 72, target_rva: 0x9E400, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 10, byte_offset: 80, target_rva: 0x9E390, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 11, byte_offset: 88, target_rva: 0x9E3D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 12, byte_offset: 96, target_rva: 0x9E320, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 13, byte_offset: 104, target_rva: 0x9E440, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xAB868, slot: 14, byte_offset: 112, target_rva: 0x9E480, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
];

/// Reads a raw function pointer from an object's primary vftable.
///
/// # Safety
/// `object` must point to a live object with a readable primary vftable,
/// and `slot` must be valid for that concrete object. This function does
/// not invent or transmute a callable signature.
pub unsafe fn raw_object_slot(object: *const c_void, slot: usize) -> Option<*const ()> {
if object.is_null() { return None; }
let table = unsafe { *(object.cast::<*const *const ()>()) };
if table.is_null() { return None; }
let target = unsafe { *table.add(slot) };
(!target.is_null()).then_some(target)
}

/// Slot 4: public: virtual long __cdecl CTypeLib2::SetName(unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib2_vslot_4_SetName(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl CTypeLib2::SetVersion(unsigned short, unsigned short)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib2_vslot_5_SetVersion(this: *mut c_void, p0: u16, p1: u16) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u16, u16) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual long __cdecl CTypeLib2::SetGuid(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib2_vslot_6_SetGuid(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual long __cdecl CTypeLib2::SetDocString(unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib2_vslot_7_SetDocString(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl CTypeLib2::SetHelpFileName(unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib2_vslot_8_SetHelpFileName(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl CTypeLib2::SetHelpContext(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib2_vslot_9_SetHelpContext(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual long __cdecl CTypeLib2::SetLcid(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib2_vslot_10_SetLcid(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 11: public: virtual long __cdecl CTypeLib2::SetLibFlags(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib2_vslot_11_SetLibFlags(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 12: public: virtual long __cdecl CTypeLib2::SaveAllChanges(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib2_vslot_12_SaveAllChanges(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 13: public: virtual long __cdecl CTypeLib2::DeleteTypeInfo(unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib2_vslot_13_DeleteTypeInfo(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 14: public: virtual long __cdecl CTypeLib2::SetCustData(struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib2_vslot_14_SetCustData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 15: public: virtual long __cdecl CTypeLib2::SetHelpStringContext(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib2_vslot_15_SetHelpStringContext(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 16: public: virtual long __cdecl CTypeLib2::SetHelpStringDll(unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib2_vslot_16_SetHelpStringDll(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl CTypeLib2::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeComp_vslot_3_Bind(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 4: public: virtual long __cdecl CTypeLib2::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeComp_vslot_4_BindType(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 0: public: virtual long __cdecl CTypeLib2::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CTypeLib2::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CTypeLib2::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual unsigned int __cdecl CTypeLib2::GetTypeInfoCount(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_3_GetTypeInfoCount(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual long __cdecl CTypeLib2::GetTypeInfo(unsigned int, struct ITypeInfo * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_4_GetTypeInfo(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CTypeLib2::GetTypeInfoType(unsigned int, enum tagTYPEKIND *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_5_GetTypeInfoType(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual long __cdecl CTypeLib2::GetTypeInfoOfGuid(struct _GUID const &, struct ITypeInfo * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_6_GetTypeInfoOfGuid(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl CTypeLib2::GetLibAttr(struct tagTLIBATTR * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_7_GetLibAttr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl CTypeLib2::GetTypeComp(struct ITypeComp * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_8_GetTypeComp(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl CTypeLib2::GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_9_GetDocumentation(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 10: public: virtual long __cdecl CTypeLib2::IsName(unsigned short *, unsigned long, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_10_IsName(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 11: public: virtual long __cdecl CTypeLib2::FindName(unsigned short *, unsigned long, struct ITypeInfo * *, long *, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_11_FindName(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 12: public: virtual void __cdecl CTypeLib2::ReleaseTLibAttr(struct tagTLIBATTR *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_12_ReleaseTLibAttr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 13: public: virtual long __cdecl CTypeLib2::GetCustData(struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_13_GetCustData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 14: public: virtual long __cdecl CTypeLib2::GetLibStatistics(unsigned long *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_14_GetLibStatistics(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 15: public: virtual long __cdecl CTypeLib2::GetDocumentation2(int, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_15_GetDocumentation2(this: *mut c_void, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 16: public: virtual long __cdecl CTypeLib2::GetAllCustData(struct tagCUSTDATA *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib2_vslot_16_GetAllCustData(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CStubWrapper::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubWrapper_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CStubWrapper::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubWrapper_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStubWrapper::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubWrapper_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CStubWrapper::Connect(struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubWrapper_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CStubWrapper::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubWrapper_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual long __cdecl CStubWrapper::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubWrapper_vslot_5_Invoke(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual struct IRpcStubBuffer * __cdecl CStubWrapper::IsIIDSupported(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubWrapper_vslot_6_IsIIDSupported(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual unsigned long __cdecl CStubWrapper::CountRefs(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubWrapper_vslot_7_CountRefs(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CStubWrapper::DebugServerQueryInterface(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubWrapper_vslot_8_DebugServerQueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual void __cdecl CStubWrapper::DebugServerRelease(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubWrapper_vslot_9_DebugServerRelease(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubWrapper_vslot_10_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CProxyWrapper::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CProxyWrapper_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CProxyWrapper::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CProxyWrapper_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CProxyWrapper::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CProxyWrapper_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CProxyWrapper::Connect(struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CProxyWrapper_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CProxyWrapper::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CProxyWrapper_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl FileLockBytesMemory::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn FileLockBytesMemory_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl FileLockBytesMemory::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn FileLockBytesMemory_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl FileLockBytesMemory::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn FileLockBytesMemory_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CStubWrapper::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CUnivStubWrapper_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStubWrapper::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CUnivStubWrapper_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CStubWrapper::Connect(struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CUnivStubWrapper_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CStubWrapper::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CUnivStubWrapper_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual long __cdecl CUnivStubWrapper::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CUnivStubWrapper_vslot_5_Invoke(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual struct IRpcStubBuffer * __cdecl CStubWrapper::IsIIDSupported(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CUnivStubWrapper_vslot_6_IsIIDSupported(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual unsigned long __cdecl CStubWrapper::CountRefs(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CUnivStubWrapper_vslot_7_CountRefs(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CStubWrapper::DebugServerQueryInterface(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CUnivStubWrapper_vslot_8_DebugServerQueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual void __cdecl CStubWrapper::DebugServerRelease(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CUnivStubWrapper_vslot_9_DebugServerRelease(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CUnivStubWrapper_vslot_10_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CDispStubWrapper::CDispWrapper::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispStubWrapper__CDispWrapper_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CDispStubWrapper::CDispWrapper::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispStubWrapper__CDispWrapper_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CDispStubWrapper::CDispWrapper::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispStubWrapper__CDispWrapper_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CStubWrapper::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispStubWrapper_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStubWrapper::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispStubWrapper_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CStubWrapper::Connect(struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispStubWrapper_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CStubWrapper::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispStubWrapper_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual long __cdecl CDispStubWrapper::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispStubWrapper_vslot_5_Invoke(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual struct IRpcStubBuffer * __cdecl CStubWrapper::IsIIDSupported(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispStubWrapper_vslot_6_IsIIDSupported(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual unsigned long __cdecl CStubWrapper::CountRefs(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispStubWrapper_vslot_7_CountRefs(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CStubWrapper::DebugServerQueryInterface(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispStubWrapper_vslot_8_DebugServerQueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual void __cdecl CStubWrapper::DebugServerRelease(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispStubWrapper_vslot_9_DebugServerRelease(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispStubWrapper_vslot_10_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl GEN_CPCONTAINER::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GEN_CPCONTAINER_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl GEN_CPCONTAINER::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GEN_CPCONTAINER_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl GEN_CPCONTAINER::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GEN_CPCONTAINER_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl GEN_CPCONTAINER::EnumConnectionPoints(struct IEnumConnectionPoints * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GEN_CPCONTAINER_vslot_3_EnumConnectionPoints(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl GEN_CPCONTAINER::FindConnectionPoint(struct _GUID const &, struct IConnectionPoint * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GEN_CPCONTAINER_vslot_4_FindConnectionPoint(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 3: public: virtual long __cdecl CRecordInfo::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IMarshal_vslot_3_GetUnmarshalClass(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 4: public: virtual long __cdecl CRecordInfo::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IMarshal_vslot_4_GetMarshalSizeMax(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 5: public: virtual long __cdecl CRecordInfo::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IMarshal_vslot_5_MarshalInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 0: public: virtual long __cdecl CRecordInfo::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CRecordInfo::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CRecordInfo::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CRecordInfo::RecordInit(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_3_RecordInit(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl CRecordInfo::RecordClear(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_4_RecordClear(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl CRecordInfo::RecordCopy(void *, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_5_RecordCopy(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual long __cdecl CRecordInfo::GetGuid(struct _GUID *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_6_GetGuid(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual long __cdecl CRecordInfo::GetName(unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_7_GetName(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl CRecordInfo::GetSize(unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_8_GetSize(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl CRecordInfo::GetTypeInfo(struct ITypeInfo * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_9_GetTypeInfo(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual long __cdecl CRecordInfo::GetField(void *, unsigned short const *, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_10_GetField(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 11: public: virtual long __cdecl CRecordInfo::GetFieldNoCopy(void *, unsigned short const *, struct tagVARIANT *, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_11_GetFieldNoCopy(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 12: public: virtual long __cdecl CRecordInfo::PutField(unsigned long, void *, unsigned short const *, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_12_PutField(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 13: public: virtual long __cdecl CRecordInfo::PutFieldNoCopy(unsigned long, void *, unsigned short const *, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_13_PutFieldNoCopy(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 14: public: virtual long __cdecl CRecordInfo::GetFieldNames(unsigned long *, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_14_GetFieldNames(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 15: public: virtual int __cdecl CRecordInfo::IsMatchingType(struct IRecordInfo *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_15_IsMatchingType(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 16: public: virtual void * __cdecl CRecordInfo::RecordCreate(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_16_RecordCreate(this: *mut c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 17: public: virtual long __cdecl CRecordInfo::RecordCreateCopy(void *, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_17_RecordCreateCopy(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 18: public: virtual long __cdecl CRecordInfo::RecordDestroy(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_18_RecordDestroy(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 19: public: virtual long __cdecl CRecordInfo::GetRefRecordInfo(unsigned long, struct IRecordInfo * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_19_GetRefRecordInfo(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 20: public: virtual long __cdecl CRecordInfo::FieldClear(struct tagTYPEDESC *, void *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_20_FieldClear(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 20) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 21: public: virtual long __cdecl CRecordInfo::FieldCopy(struct tagTYPEDESC *, void *, unsigned long, void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_21_FieldCopy(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 22: public: virtual long __cdecl CRecordInfo::ActualSize(struct tagTYPEDESC *, unsigned long *, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_22_ActualSize(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 23: public: virtual long __cdecl CRecordInfo::ReleaseTdesc(struct tagTYPEDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_23_ReleaseTdesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 24: public: virtual long __cdecl CRecordInfo::GetHRefOfRecordInfo(struct IRecordInfo *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_24_GetHRefOfRecordInfo(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 25: public: virtual long __cdecl CRecordInfo::MakeVar(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_25_MakeVar(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 26: public: virtual long __cdecl CRecordInfo::MakeVarNoCopy(struct tagTYPEDESC *, struct tagSAFEARRAY * *, void *, unsigned long, struct tagVARIANT *, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_26_MakeVarNoCopy(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 27: public: virtual long __cdecl CRecordInfo::TakeVar(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_27_TakeVar(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 27) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 28: public: virtual long __cdecl CRecordInfo::TakeVarRef(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_28_TakeVarRef(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 28) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 29: public: virtual long __cdecl CRecordInfo::TakeVarNoCopy(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_29_TakeVarNoCopy(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 29) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 30: public: virtual long __cdecl CRecordInfo::TakeVarNoCopyRef(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_30_TakeVarNoCopyRef(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 31: public: virtual long __cdecl CRecordInfo::IndexOfField(unsigned short const *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRecordInfo_vslot_31_IndexOfField(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 3: public: virtual long __cdecl CRecordInfo::Size(void *, unsigned long, void *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeMarshal_vslot_3_Size(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 4: public: virtual long __cdecl CRecordInfo::Marshal(void *, unsigned long, void *, unsigned long, unsigned char *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeMarshal_vslot_4_Marshal(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 5: public: virtual long __cdecl CRecordInfo::Unmarshal(void *, unsigned long, unsigned long, unsigned char *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeMarshal_vslot_5_Unmarshal(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 6: public: virtual long __cdecl CRecordInfo::Free(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeMarshal_vslot_6_Free(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CStdDisp::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStdDisp_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CStdDisp::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStdDisp_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStdDisp::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStdDisp_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CStdDisp::GetTypeInfoCount(unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStdDisp_vslot_3_GetTypeInfoCount(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl CStdDisp::GetTypeInfo(unsigned int, unsigned long, struct ITypeInfo * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStdDisp_vslot_4_GetTypeInfo(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 5: public: virtual long __cdecl CStdDisp::GetIDsOfNames(struct _GUID const &, unsigned short * *, unsigned int, unsigned long, long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStdDisp_vslot_5_GetIDsOfNames(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 6: public: virtual long __cdecl CStdDisp::Invoke(long, struct _GUID const &, unsigned long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStdDisp_vslot_6_Invoke(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: u16, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6, p7) }
}

/// Slot 0: public: virtual long __cdecl CStdDispUnkImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStdDispUnkImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CStdDispUnkImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStdDispUnkImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStdDispUnkImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStdDispUnkImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CTypeInfo2::GetTypeAttr(struct tagTYPEATTR * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_3_GetTypeAttr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl CTypeInfo2::GetTypeComp(struct ITypeComp * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_4_GetTypeComp(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl CTypeInfo2::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_5_GetFuncDesc(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual long __cdecl CTypeInfo2::GetVarDesc(unsigned int, struct tagVARDESC * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_6_GetVarDesc(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl CTypeInfo2::GetNames(long, unsigned short * *, unsigned int, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_7_GetNames(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 8: public: virtual long __cdecl CTypeInfo2::GetRefTypeOfImplType(unsigned int, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_8_GetRefTypeOfImplType(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 9: public: virtual long __cdecl CTypeInfo2::GetImplTypeFlags(unsigned int, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_9_GetImplTypeFlags(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 10: public: virtual long __cdecl CTypeInfo2::GetIDsOfNames(unsigned short * *, unsigned int, long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_10_GetIDsOfNames(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 11: public: virtual long __cdecl CTypeInfo2::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_11_Invoke(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6) }
}

/// Slot 12: public: virtual long __cdecl CTypeInfo2::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_12_GetDocumentation(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 14: public: virtual long __cdecl CTypeInfo2::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_14_GetRefTypeInfo(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 16: public: virtual long __cdecl CTypeInfo2::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_16_CreateInstance(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 17: public: virtual long __cdecl CTypeInfo2::GetMops(long, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_17_GetMops(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 18: public: virtual long __cdecl CTypeInfo2::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_18_GetContainingTypeLib(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 19: public: virtual void __cdecl CTypeInfo2::ReleaseTypeAttr(struct tagTYPEATTR *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_19_ReleaseTypeAttr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 20: public: virtual void __cdecl CTypeInfo2::ReleaseFuncDesc(struct tagFUNCDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_20_ReleaseFuncDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 20) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 21: public: virtual void __cdecl CTypeInfo2::ReleaseVarDesc(struct tagVARDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_21_ReleaseVarDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 22: public: virtual long __cdecl CTypeInfo2::GetTypeKind(enum tagTYPEKIND *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_22_GetTypeKind(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 23: public: virtual long __cdecl CTypeInfo2::GetTypeFlags(unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_23_GetTypeFlags(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 25: public: virtual long __cdecl CTypeInfo2::GetVarIndexOfMemId(long, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_25_GetVarIndexOfMemId(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 26: public: virtual long __cdecl CTypeInfo2::GetCustData(struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_26_GetCustData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 27: public: virtual long __cdecl CTypeInfo2::GetFuncCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_27_GetFuncCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 27) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 28: public: virtual long __cdecl CTypeInfo2::GetParamCustData(unsigned int, unsigned int, struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_28_GetParamCustData(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 28) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 29: public: virtual long __cdecl CTypeInfo2::GetVarCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_29_GetVarCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 29) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 30: public: virtual long __cdecl CTypeInfo2::GetImplTypeCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_30_GetImplTypeCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 31: public: virtual long __cdecl CTypeInfo2::GetDocumentation2(long, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_31_GetDocumentation2(this: *mut c_void, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 32: public: virtual long __cdecl CTypeInfo2::GetAllCustData(struct tagCUSTDATA *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_32_GetAllCustData(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 33: public: virtual long __cdecl CTypeInfo2::GetAllFuncCustData(unsigned int, struct tagCUSTDATA *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_33_GetAllFuncCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 33) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 34: public: virtual long __cdecl CTypeInfo2::GetAllParamCustData(unsigned int, unsigned int, struct tagCUSTDATA *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_34_GetAllParamCustData(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 35: public: virtual long __cdecl CTypeInfo2::GetAllVarCustData(unsigned int, struct tagCUSTDATA *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_35_GetAllVarCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 35) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 36: public: virtual long __cdecl CTypeInfo2::GetAllImplTypeCustData(unsigned int, struct tagCUSTDATA *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeInfo2_vslot_36_GetAllImplTypeCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: public: virtual long __cdecl CTypeInfo2::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CTypeInfo2::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CTypeInfo2::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CTypeInfo2::SetGuid(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_3_SetGuid(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl CTypeInfo2::SetTypeFlags(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_4_SetTypeFlags(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl CTypeInfo2::SetDocString(unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_5_SetDocString(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 6: public: virtual long __cdecl CTypeInfo2::SetHelpContext(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_6_SetHelpContext(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual long __cdecl CTypeInfo2::SetVersion(unsigned short, unsigned short)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_7_SetVersion(this: *mut c_void, p0: u16, p1: u16) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u16, u16) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 8: public: virtual long __cdecl CTypeInfo2::AddRefTypeInfo(struct ITypeInfo *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_8_AddRefTypeInfo(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 9: public: virtual long __cdecl CTypeInfo2::AddFuncDesc(unsigned int, struct tagFUNCDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_9_AddFuncDesc(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 10: public: virtual long __cdecl CTypeInfo2::AddImplType(unsigned int, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_10_AddImplType(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 11: public: virtual long __cdecl CTypeInfo2::SetImplTypeFlags(unsigned int, int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_11_SetImplTypeFlags(this: *mut c_void, p0: u32, p1: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 12: public: virtual long __cdecl CTypeInfo2::SetAlignment(unsigned short)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_12_SetAlignment(this: *mut c_void, p0: u16) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u16) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 14: public: virtual long __cdecl CTypeInfo2::AddVarDesc(unsigned int, struct tagVARDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_14_AddVarDesc(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 15: public: virtual long __cdecl CTypeInfo2::SetFuncAndParamNames(unsigned int, unsigned short * *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_15_SetFuncAndParamNames(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 16: public: virtual long __cdecl CTypeInfo2::SetVarName(unsigned int, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_16_SetVarName(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 17: public: virtual long __cdecl CTypeInfo2::SetTypeDescAlias(struct tagTYPEDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_17_SetTypeDescAlias(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual long __cdecl CTypeInfo2::DefineFuncAsDllEntry(unsigned int, unsigned short *, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_18_DefineFuncAsDllEntry(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 19: public: virtual long __cdecl CTypeInfo2::SetFuncDocString(unsigned int, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_19_SetFuncDocString(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 20: public: virtual long __cdecl CTypeInfo2::SetVarDocString(unsigned int, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_20_SetVarDocString(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 20) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 21: public: virtual long __cdecl CTypeInfo2::SetFuncHelpContext(unsigned int, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_21_SetFuncHelpContext(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 22: public: virtual long __cdecl CTypeInfo2::SetVarHelpContext(unsigned int, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_22_SetVarHelpContext(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 25: public: virtual long __cdecl CTypeInfo2::LayOut(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_25_LayOut(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 26: public: virtual long __cdecl CTypeInfo2::DeleteFuncDesc(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_26_DeleteFuncDesc(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 28: public: virtual long __cdecl CTypeInfo2::DeleteVarDesc(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_28_DeleteVarDesc(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 28) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 29: public: virtual long __cdecl CTypeInfo2::DeleteVarDescByMemId(long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_29_DeleteVarDescByMemId(this: *mut c_void, p0: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 29) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 30: public: virtual long __cdecl CTypeInfo2::DeleteImplType(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_30_DeleteImplType(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 31: public: virtual long __cdecl CTypeInfo2::SetCustData(struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_31_SetCustData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 32: public: virtual long __cdecl CTypeInfo2::SetFuncCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_32_SetFuncCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 33: public: virtual long __cdecl CTypeInfo2::SetParamCustData(unsigned int, unsigned int, struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_33_SetParamCustData(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 33) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 34: public: virtual long __cdecl CTypeInfo2::SetVarCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_34_SetVarCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 35: public: virtual long __cdecl CTypeInfo2::SetImplTypeCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_35_SetImplTypeCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 35) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 36: public: virtual long __cdecl CTypeInfo2::SetHelpStringContext(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_36_SetHelpStringContext(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 37: public: virtual long __cdecl CTypeInfo2::SetFuncHelpStringContext(unsigned int, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_37_SetFuncHelpStringContext(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 37) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 38: public: virtual long __cdecl CTypeInfo2::SetVarHelpStringContext(unsigned int, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_38_SetVarHelpStringContext(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 38) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 39: public: virtual long __cdecl CTypeInfo2::Invalidate(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_39_Invalidate(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 39) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 40: public: virtual long __cdecl CTypeInfo2::SetName(unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_40_SetName(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 40) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl CTypeInfo2::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeComp_vslot_3_Bind_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 4: public: virtual long __cdecl CTypeInfo2::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeComp_vslot_4_BindType_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__bad_alloc_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual char const * __cdecl std::exception::what(void) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__bad_alloc_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn type_info_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl GenericTypeLibOLE::SetName(unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib_vslot_4_SetName(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl GenericTypeLibOLE::SetVersion(unsigned short, unsigned short)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib_vslot_5_SetVersion(this: *mut c_void, p0: u16, p1: u16) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u16, u16) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual long __cdecl GenericTypeLibOLE::SetGuid(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib_vslot_6_SetGuid(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual long __cdecl GenericTypeLibOLE::SetDocString(unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib_vslot_7_SetDocString(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl GenericTypeLibOLE::SetHelpFileName(unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib_vslot_8_SetHelpFileName(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl GenericTypeLibOLE::SetHelpContext(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib_vslot_9_SetHelpContext(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 10: public: virtual long __cdecl GenericTypeLibOLE::SetLcid(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib_vslot_10_SetLcid(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 11: public: virtual long __cdecl GenericTypeLibOLE::SetLibFlags(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib_vslot_11_SetLibFlags(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 12: public: virtual long __cdecl GenericTypeLibOLE::SaveAllChanges(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeLib_vslot_12_SaveAllChanges(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl GenericTypeLibOLE::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl GenericTypeLibOLE::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl GenericTypeLibOLE::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual unsigned int __cdecl GenericTypeLibOLE::GetTypeInfoCount(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_3_GetTypeInfoCount(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual long __cdecl GenericTypeLibOLE::GetTypeInfo(unsigned int, struct ITypeInfo * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_4_GetTypeInfo(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl GenericTypeLibOLE::GetTypeInfoType(unsigned int, enum tagTYPEKIND *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_5_GetTypeInfoType(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual long __cdecl GenericTypeLibOLE::GetTypeInfoOfGuid(struct _GUID const &, struct ITypeInfo * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_6_GetTypeInfoOfGuid(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl GenericTypeLibOLE::GetLibAttr(struct tagTLIBATTR * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_7_GetLibAttr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl GenericTypeLibOLE::GetTypeComp(struct ITypeComp * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_8_GetTypeComp(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl GenericTypeLibOLE::GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_9_GetDocumentation(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 10: public: virtual long __cdecl GenericTypeLibOLE::IsName(unsigned short *, unsigned long, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_10_IsName(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 11: public: virtual long __cdecl GenericTypeLibOLE::FindName(unsigned short *, unsigned long, struct ITypeInfo * *, long *, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_11_FindName(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 12: public: virtual void __cdecl GenericTypeLibOLE::ReleaseTLibAttr(struct tagTLIBATTR *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_12_ReleaseTLibAttr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 13: public: virtual long __cdecl GenericTypeLibOLE::Init(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_13_Init(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 14: public: virtual long __cdecl GenericTypeLibOLE::SaveAllChanges(struct IStorage *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_14_SaveAllChanges(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 15: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ITypeLib_vslot_15_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____base_bool___cdecl__void____uint64_t__void____uint64_t__unsigned_int_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__void___cdecl_wil__details_abi__RecordWnfUsageIndex_struct___WIL__WNF_STATE_NAME_const____uint64_t__class_wil__details_abi__RawUsageIndex_const_______4____lambda_1___bool___cdecl__void____uint64_t__class__void___cdecl_wil__details_abi__RecordWnfUsageIndex_struct___WIL__WNF_STATE_NAME_const____uint64_t__class_wil__details_abi__RawUsageIndex_const_______4____lambda_1___uint64_t__unsigned_int_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual void __cdecl wistd::__function::__func<class `void __cdecl wil::details_abi::RecordWnfUsageIndex(struct __WIL__WNF_STATE_NAME const *, uint64_t, class wil::details_abi::RawUsageIndex const &)'::`4'::<lambda_1>, bool __cdecl (void *, uint64_t, class `void __cdecl wil::details_abi::RecordWnfUsageIndex(struct __WIL__WNF_STATE_NAME const *, uint64_t, class wil::details_abi::RawUsageIndex const &)'::`4'::<lambda_1>, uint64_t, unsigned int)>::destroy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__void___cdecl_wil__details_abi__RecordWnfUsageIndex_struct___WIL__WNF_STATE_NAME_const____uint64_t__class_wil__details_abi__RawUsageIndex_const_______4____lambda_1___bool___cdecl__void____uint64_t__class__void___cdecl_wil__details_abi__RecordWnfUsageIndex_struct___WIL__WNF_STATE_NAME_const____uint64_t__class_wil__details_abi__RawUsageIndex_const_______4____lambda_1___uint64_t__unsigned_int_vslot_3_destroy(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual bool __cdecl wistd::__function::__func<class `void __cdecl wil::details_abi::RecordWnfUsageIndex(struct __WIL__WNF_STATE_NAME const *, uint64_t, class wil::details_abi::RawUsageIndex const &)'::`4'::<lambda_1>, bool __cdecl (void *, uint64_t, class `void __cdecl wil::details_abi::RecordWnfUsageIndex(struct __WIL__WNF_STATE_NAME const *, uint64_t, class wil::details_abi::RawUsageIndex const &)'::`4'::<lambda_1>, uint64_t, unsigned int)>::operator()(void * &&, uint64_t &&, void * &&, uint64_t &&, unsigned int &&)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__void___cdecl_wil__details_abi__RecordWnfUsageIndex_struct___WIL__WNF_STATE_NAME_const____uint64_t__class_wil__details_abi__RawUsageIndex_const_______4____lambda_1___bool___cdecl__void____uint64_t__class__void___cdecl_wil__details_abi__RecordWnfUsageIndex_struct___WIL__WNF_STATE_NAME_const____uint64_t__class_wil__details_abi__RawUsageIndex_const_______4____lambda_1___uint64_t__unsigned_int_vslot_4_operator(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 0: public: virtual long __cdecl GTLibStream::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStream_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl GTLibStream::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStream_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl GTLibStream::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStream_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl GTLibStream::Read(void *, unsigned long, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStream_vslot_3_Read(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl GTLibStream::Write(void const *, unsigned long, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStream_vslot_4_Write(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 8: public: virtual long __cdecl GTLibStream::Commit(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStream_vslot_8_Commit(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl GTLibStorage::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl GTLibStorage::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl GTLibStorage::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl GTLibStorage::CreateStream(unsigned short const *, unsigned long, unsigned long, unsigned long, struct IStream * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_3_CreateStream(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 4: public: virtual long __cdecl GTLibStorage::OpenStream(unsigned short const *, void *, unsigned long, unsigned long, struct IStream * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_4_OpenStream(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 9: public: virtual long __cdecl GTLibStorage::Commit(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_9_Commit(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 15: public: virtual long __cdecl GTLibStorage::SetClass(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_15_SetClass(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 17: public: virtual long __cdecl GTLibStorage::Stat(struct tagSTATSTG *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_17_Stat(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: public: virtual long __cdecl FileLockBytes::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn FileLockBytes_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl FileLockBytes::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn FileLockBytes_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl FileLockBytes::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn FileLockBytes_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual void * __cdecl DEFN_TYPEBIND::QueryProtocol(unsigned short const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DEFN_TYPEBIND_vslot_7_QueryProtocol(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl DEFN_TYPEBIND::GetOPvft(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DEFN_TYPEBIND_vslot_8_GetOPvft(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GENPROJ_TYPEBIND_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl GENPROJ_TYPEBIND::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GENPROJ_TYPEBIND_vslot_1_Release(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual void __cdecl GENPROJ_TYPEBIND::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GENPROJ_TYPEBIND_vslot_2_AddRef(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl GENPROJ_TYPEBIND::GetTypeInfo(class TYPEINFO * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GENPROJ_TYPEBIND_vslot_3_GetTypeInfo(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GENPROJ_TYPEBIND_vslot_5_abi_equivalent(this: *mut c_void) -> u16 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u16 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GENPROJ_TYPEBIND_vslot_6_abi_equivalent(this: *mut c_void) -> u16 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u16 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual void * __cdecl GENPROJ_TYPEBIND::QueryProtocol(unsigned short const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GENPROJ_TYPEBIND_vslot_7_QueryProtocol(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl DEFN_TYPEBIND::GetOPvft(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GENPROJ_TYPEBIND_vslot_8_GetOPvft(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl DOCFILE_STREAM::Read(void *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DOCFILE_STREAM_vslot_0_Read(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual long __cdecl DOCFILE_STREAM::ReadTextLine(char *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DOCFILE_STREAM_vslot_1_ReadTextLine(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 2: public: virtual long __cdecl DOCFILE_STREAM::Write(void const *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DOCFILE_STREAM_vslot_2_Write(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 3: public: virtual long __cdecl DOCFILE_STREAM::GetPos(long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DOCFILE_STREAM_vslot_3_GetPos(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl DOCFILE_STREAM::SetPos(long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DOCFILE_STREAM_vslot_4_SetPos(this: *mut c_void, p0: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl DOCFILE_STREAM::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DOCFILE_STREAM_vslot_5_Release(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl DYN_TYPEROOT::GetDtmbrs(class DYN_TYPEMEMBERS * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEROOT_vslot_0_GetDtmbrs(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: protected: virtual long __cdecl DYN_TYPEROOT::Read(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEROOT_vslot_1_Read(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: protected: virtual long __cdecl DYN_TYPEROOT::Write(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEROOT_vslot_2_Write(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: protected: virtual long __cdecl DYN_TYPEROOT::WriteToStream(class STREAM *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEROOT_vslot_3_WriteToStream(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: protected: virtual long __cdecl DYN_TYPEROOT::WriteParts(class STREAM *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEROOT_vslot_4_WriteParts(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: protected: virtual long __cdecl DYN_TYPEROOT::ReadFixed(class STREAM *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEROOT_vslot_5_ReadFixed(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 6: protected: virtual long __cdecl DYN_TYPEROOT::EnsurePartsRead(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEROOT_vslot_6_EnsurePartsRead(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: protected: virtual long __cdecl DYN_TYPEROOT::WriteFixed(class STREAM *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEROOT_vslot_7_WriteFixed(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl GEN_DTINFO::SetGuid(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_3_SetGuid(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl GEN_DTINFO::SetTypeFlags(unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_4_SetTypeFlags(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl GEN_DTINFO::SetDocString(unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_5_SetDocString(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 6: public: virtual long __cdecl GEN_DTINFO::SetHelpContext(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_6_SetHelpContext(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual long __cdecl GEN_DTINFO::SetVersion(unsigned short, unsigned short)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_7_SetVersion(this: *mut c_void, p0: u16, p1: u16) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u16, u16) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 8: public: virtual long __cdecl GEN_DTINFO::AddRefTypeInfo(struct ITypeInfo *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_8_AddRefTypeInfo(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 9: public: virtual long __cdecl GEN_DTINFO::AddFuncDesc(unsigned int, struct tagFUNCDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_9_AddFuncDesc(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 10: public: virtual long __cdecl GEN_DTINFO::AddImplType(unsigned int, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_10_AddImplType(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 11: public: virtual long __cdecl GEN_DTINFO::SetImplTypeFlags(unsigned int, int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_11_SetImplTypeFlags(this: *mut c_void, p0: u32, p1: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 12: public: virtual long __cdecl GEN_DTINFO::SetAlignment(unsigned short)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_12_SetAlignment(this: *mut c_void, p0: u16) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u16) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 14: public: virtual long __cdecl GEN_DTINFO::AddVarDesc(unsigned int, struct tagVARDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_14_AddVarDesc(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 15: public: virtual long __cdecl GEN_DTINFO::SetFuncAndParamNames(unsigned int, unsigned short * *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_15_SetFuncAndParamNames(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 16: public: virtual long __cdecl GEN_DTINFO::SetVarName(unsigned int, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_16_SetVarName(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 17: public: virtual long __cdecl GEN_DTINFO::SetTypeDescAlias(struct tagTYPEDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_17_SetTypeDescAlias(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 18: public: virtual long __cdecl GEN_DTINFO::DefineFuncAsDllEntry(unsigned int, unsigned short *, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_18_DefineFuncAsDllEntry(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 19: public: virtual long __cdecl GEN_DTINFO::SetFuncDocString(unsigned int, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_19_SetFuncDocString(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 20: public: virtual long __cdecl GEN_DTINFO::SetVarDocString(unsigned int, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_20_SetVarDocString(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 20) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 21: public: virtual long __cdecl GEN_DTINFO::SetFuncHelpContext(unsigned int, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_21_SetFuncHelpContext(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 22: public: virtual long __cdecl GEN_DTINFO::SetVarHelpContext(unsigned int, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_22_SetVarHelpContext(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 25: public: virtual long __cdecl GEN_DTINFO::LayOut(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_25_LayOut(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl GEN_DTINFO::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl STL_TYPEINFO::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl STL_TYPEINFO::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl GEN_DTINFO::GetTypeAttr(struct tagTYPEATTR * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_3_GetTypeAttr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl GEN_DTINFO::GetTypeComp(struct ITypeComp * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_4_GetTypeComp(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl GEN_DTINFO::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_5_GetFuncDesc(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual long __cdecl GEN_DTINFO::GetVarDesc(unsigned int, struct tagVARDESC * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_6_GetVarDesc(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl GEN_DTINFO::GetNames(long, unsigned short * *, unsigned int, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_7_GetNames(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 8: public: virtual long __cdecl GEN_DTINFO::GetRefTypeOfImplType(unsigned int, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_8_GetRefTypeOfImplType(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 9: public: virtual long __cdecl GEN_DTINFO::GetImplTypeFlags(unsigned int, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_9_GetImplTypeFlags(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 10: public: virtual long __cdecl GEN_DTINFO::GetIDsOfNames(unsigned short * *, unsigned int, long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_10_GetIDsOfNames(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 11: public: virtual long __cdecl GEN_DTINFO::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_11_Invoke(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6) }
}

/// Slot 12: public: virtual long __cdecl GEN_DTINFO::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_12_GetDocumentation(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 14: public: virtual long __cdecl GEN_DTINFO::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_14_GetRefTypeInfo(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 16: public: virtual long __cdecl GEN_DTINFO::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_16_CreateInstance(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 17: public: virtual long __cdecl GEN_DTINFO::GetMops(long, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_17_GetMops(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 18: public: virtual long __cdecl STL_TYPEINFO::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_18_GetContainingTypeLib(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 19: public: virtual void __cdecl GEN_DTINFO::ReleaseTypeAttr(struct tagTYPEATTR *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_19_ReleaseTypeAttr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 20: public: virtual void __cdecl GEN_DTINFO::ReleaseFuncDesc(struct tagFUNCDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_20_ReleaseFuncDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 20) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 21: public: virtual void __cdecl GEN_DTINFO::ReleaseVarDesc(struct tagVARDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_21_ReleaseVarDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 22: public: virtual long __cdecl GEN_DTINFO::GetDynTypeMembers(class DYN_TYPEMEMBERS * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_22_GetDynTypeMembers(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 23: public: virtual long __cdecl GEN_DTINFO::GetDefnTypeBind(class DEFN_TYPEBIND * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_23_GetDefnTypeBind(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 25: public: virtual long __cdecl GEN_DTINFO::Read(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_25_Read(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 26: public: virtual long __cdecl GEN_DTINFO::Write(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_26_Write(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 28: public: virtual void __cdecl GEN_DTINFO::EndDepIteration(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_28_EndDepIteration(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 28) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 29: public: virtual long __cdecl GEN_DTINFO::GetNextDepTypeInfo(class DYNTYPEINFO * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_29_GetNextDepTypeInfo(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 29) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 30: public: virtual int __cdecl GEN_DTINFO::IsReady(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_30_IsReady(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 32: public: virtual long __cdecl GEN_DTINFO::NotReady(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_32_NotReady(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 35: public: virtual void __cdecl GEN_DTINFO::RemoveInternalRefs(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_35_RemoveInternalRefs(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 35) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 36: public: virtual long __cdecl GEN_DTINFO::WriteToStream(class STREAM *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_36_WriteToStream(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 37: public: virtual long __cdecl GEN_DTINFO::EnsurePartsRead(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_37_EnsurePartsRead(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 37) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 39: public: virtual void __cdecl GEN_DTINFO::ReleasePublicResources(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_39_ReleasePublicResources(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 39) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 40: public: virtual void __cdecl GEN_DTINFO::PrepareForDestruction(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_40_PrepareForDestruction(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 40) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 41: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_41_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 41) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 42: public: virtual int __cdecl GEN_DTINFO::IterationNotInProgress(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_42_IterationNotInProgress(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 42) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 43: public: virtual long __cdecl GEN_DTINFO::InitializeIteration(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_43_InitializeIteration(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 43) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl DYNTYPEINFO::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_0_QueryInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 0: public: virtual long __cdecl STL_TYPEINFO::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_0_QueryInterface_3(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl STL_TYPEINFO::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_1_AddRef_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl STL_TYPEINFO::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_2_Release_2(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 18: public: virtual long __cdecl STL_TYPEINFO::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_18_GetContainingTypeLib_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 41: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_41_abi_equivalent_2(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 41) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CDefnTypeComp::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDefnTypeComp_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CDefnTypeComp::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDefnTypeComp_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CDefnTypeComp::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDefnTypeComp_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDefnTypeComp::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDefnTypeComp_vslot_3_Bind(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 4: public: virtual long __cdecl CDefnTypeComp::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDefnTypeComp_vslot_4_BindType(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 5: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDefnTypeComp_vslot_5_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEBIND_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl DYN_TYPEBIND::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEBIND_vslot_1_Release(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual void __cdecl DYN_TYPEBIND::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEBIND_vslot_2_AddRef(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl DYN_TYPEBIND::GetTypeInfo(class TYPEINFO * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEBIND_vslot_3_GetTypeInfo(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual unsigned short __cdecl DYN_TYPEBIND::GetCbSize(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEBIND_vslot_5_GetCbSize(this: *mut c_void) -> u16 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u16 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual unsigned short __cdecl DYN_TYPEBIND::GetAlignment(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEBIND_vslot_6_GetAlignment(this: *mut c_void) -> u16 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u16 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 7: public: virtual void * __cdecl DYN_TYPEBIND::QueryProtocol(unsigned short const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEBIND_vslot_7_QueryProtocol(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl DYN_TYPEBIND::GetOPvft(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEBIND_vslot_8_GetOPvft(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 9: public: virtual unsigned short __cdecl DYN_TYPEBIND::GetCbSizeVft(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEBIND_vslot_9_GetCbSizeVft(this: *mut c_void) -> u16 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u16 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual void __cdecl DYN_TYPEMEMBERS::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEMEMBERS_vslot_0_Release(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 1: public: virtual void __cdecl DYN_TYPEMEMBERS::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEMEMBERS_vslot_1_AddRef(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl DYN_TYPEMEMBERS::MakeLaidOut(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEMEMBERS_vslot_3_MakeLaidOut(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual int __cdecl DYN_TYPEMEMBERS::IsLaidOut(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEMEMBERS_vslot_4_IsLaidOut(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual unsigned int __cdecl DYN_TYPEMEMBERS::GetSize(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEMEMBERS_vslot_5_GetSize(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_BINDNAME_TABLE_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CDispTypeInfo::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CDispTypeInfo::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CDispTypeInfo::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CDispTypeInfo::GetTypeAttr(struct tagTYPEATTR * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_3_GetTypeAttr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl CDispTypeInfo::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_5_GetFuncDesc(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual long __cdecl CDispTypeInfo::GetVarDesc(unsigned int, struct tagVARDESC * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_6_GetVarDesc(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl CDispTypeInfo::GetNames(long, unsigned short * *, unsigned int, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_7_GetNames(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 8: public: virtual long __cdecl CDispTypeInfo::GetRefTypeOfImplType(unsigned int, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_8_GetRefTypeOfImplType(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 10: public: virtual long __cdecl CDispTypeInfo::GetIDsOfNames(unsigned short * *, unsigned int, long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_10_GetIDsOfNames(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 11: public: virtual long __cdecl CDispTypeInfo::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_11_Invoke(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6) }
}

/// Slot 12: public: virtual long __cdecl CDispTypeInfo::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_12_GetDocumentation(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 14: public: virtual long __cdecl CDispTypeInfo::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_14_GetRefTypeInfo(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 19: public: virtual void __cdecl CDispTypeInfo::ReleaseTypeAttr(struct tagTYPEATTR *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_19_ReleaseTypeAttr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 20: public: virtual void __cdecl CDispTypeInfo::ReleaseFuncDesc(struct tagFUNCDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_20_ReleaseFuncDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 20) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 21: public: virtual void __cdecl CDispTypeInfo::ReleaseVarDesc(struct tagVARDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_21_ReleaseVarDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl COleAutomationPSFactory::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn COleAutomationPSFactory_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl COleAutomationPSFactory::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn COleAutomationPSFactory_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl COleAutomationPSFactory::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn COleAutomationPSFactory_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl COleAutomationPSFactory::CreateProxy(struct IUnknown *, struct _GUID const &, struct IRpcProxyBuffer * *, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn COleAutomationPSFactory_vslot_3_CreateProxy(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 4: public: virtual long __cdecl COleAutomationPSFactory::CreateStub(struct _GUID const &, struct IUnknown *, struct IRpcStubBuffer * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn COleAutomationPSFactory_vslot_4_CreateStub(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 0: public: virtual long __cdecl CStubRecordInfoCF::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfoCF_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfoCF_vslot_1_abi_equivalent(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfoCF_vslot_2_abi_equivalent(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CStubRecordInfoCF::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfoCF_vslot_3_CreateInstance(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CStubRecordInfoCF::LockServer(int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfoCF_vslot_4_LockServer(this: *mut c_void, p0: i32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CStubRecordInfo::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfo_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfo_vslot_1_abi_equivalent(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfo_vslot_2_abi_equivalent(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual long __cdecl CStubRecordInfo::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfo_vslot_6_UnmarshalInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 3: public: virtual long __cdecl CStubUniv::ReleaseMarshalBuffer(struct tagRPCOLEMESSAGE *, unsigned long, struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IReleaseMarshalBuffers_vslot_3_ReleaseMarshalBuffer(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 0: public: virtual long __cdecl CStubUniv::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcStubBuffer_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CStubUniv::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcStubBuffer_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStubUniv::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcStubBuffer_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CStubUniv::Connect(struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcStubBuffer_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CStubUniv::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcStubBuffer_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual long __cdecl CStubUniv::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcStubBuffer_vslot_5_Invoke(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual struct IRpcStubBuffer * __cdecl CStubUniv::IsIIDSupported(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcStubBuffer_vslot_6_IsIIDSupported(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual unsigned long __cdecl CStubUniv::CountRefs(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcStubBuffer_vslot_7_CountRefs(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CStubUniv::DebugServerQueryInterface(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcStubBuffer_vslot_8_DebugServerQueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual void __cdecl CStubUniv::DebugServerRelease(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcStubBuffer_vslot_9_DebugServerRelease(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual long __cdecl CProxUniv::CPriv::ReleaseMarshalBuffer(struct tagRPCOLEMESSAGE *, unsigned long, struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IReleaseMarshalBuffers_vslot_3_ReleaseMarshalBuffer_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 0: public: virtual long __cdecl CProxUniv::CPriv::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcProxyBuffer_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CProxUniv::CPriv::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcProxyBuffer_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CProxUniv::CPriv::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcProxyBuffer_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CProxUniv::CPriv::Connect(struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcProxyBuffer_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CProxUniv::CPriv::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IRpcProxyBuffer_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CPDDispImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDDispImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPDDispImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDDispImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPDDispImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDDispImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CPDDispImpl::GetTypeInfoCount(unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDDispImpl_vslot_3_GetTypeInfoCount(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl CPDDispImpl::GetTypeInfo(unsigned int, unsigned long, struct ITypeInfo * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDDispImpl_vslot_4_GetTypeInfo(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 5: public: virtual long __cdecl CPDDispImpl::GetIDsOfNames(struct _GUID const &, unsigned short * *, unsigned int, unsigned long, long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDDispImpl_vslot_5_GetIDsOfNames(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 6: public: virtual long __cdecl CPDDispImpl::Invoke(long, struct _GUID const &, unsigned long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDDispImpl_vslot_6_Invoke(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: u16, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6, p7) }
}

/// Slot 7: public: virtual long __cdecl CPDDispImpl::SysKind(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDDispImpl_vslot_7_SysKind(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CPDProxImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDProxImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPDProxImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDProxImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPDProxImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDProxImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CPDProxImpl::Connect(struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDProxImpl_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CPDProxImpl::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDProxImpl_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CPDUnkImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDUnkImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPDUnkImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDUnkImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPDUnkImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPDUnkImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CPEVEnumVARIANTImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVEnumVARIANTImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPEVEnumVARIANTImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVEnumVARIANTImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPEVEnumVARIANTImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVEnumVARIANTImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CPEVEnumVARIANTImpl::Next(unsigned long, struct tagVARIANT *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVEnumVARIANTImpl_vslot_3_Next(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CPEVEnumVARIANTImpl::Skip(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVEnumVARIANTImpl_vslot_4_Skip(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl CPEVEnumVARIANTImpl::Reset(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVEnumVARIANTImpl_vslot_5_Reset(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual long __cdecl CPEVEnumVARIANTImpl::Clone(struct IEnumVARIANT * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVEnumVARIANTImpl_vslot_6_Clone(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CPEVProxImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVProxImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPEVProxImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVProxImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPEVProxImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVProxImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CPEVProxImpl::Connect(struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVProxImpl_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CPEVProxImpl::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVProxImpl_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CPEVUnkImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVUnkImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPEVUnkImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVUnkImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPEVUnkImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPEVUnkImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CPTITypeInfoImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPTITypeInfoImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPTITypeInfoImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CPTITypeInfoImpl::GetTypeAttr(struct tagTYPEATTR * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_3_GetTypeAttr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl CPTITypeInfoImpl::GetTypeComp(struct ITypeComp * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_4_GetTypeComp(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl CPTITypeInfoImpl::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_5_GetFuncDesc(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual long __cdecl CPTITypeInfoImpl::GetVarDesc(unsigned int, struct tagVARDESC * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_6_GetVarDesc(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl CPTITypeInfoImpl::GetNames(long, unsigned short * *, unsigned int, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_7_GetNames(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 8: public: virtual long __cdecl CPTITypeInfoImpl::GetRefTypeOfImplType(unsigned int, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_8_GetRefTypeOfImplType(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 9: public: virtual long __cdecl CPTITypeInfoImpl::GetImplTypeFlags(unsigned int, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_9_GetImplTypeFlags(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 12: public: virtual long __cdecl CPTITypeInfoImpl::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_12_GetDocumentation(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 14: public: virtual long __cdecl CPTITypeInfoImpl::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_14_GetRefTypeInfo(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 16: public: virtual long __cdecl CPTITypeInfoImpl::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_16_CreateInstance(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 17: public: virtual long __cdecl CPTITypeInfoImpl::GetMops(long, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_17_GetMops(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 18: public: virtual long __cdecl CPTITypeInfoImpl::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_18_GetContainingTypeLib(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 19: public: virtual void __cdecl CPTITypeInfoImpl::ReleaseTypeAttr(struct tagTYPEATTR *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_19_ReleaseTypeAttr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 19) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 20: public: virtual void __cdecl CPTITypeInfoImpl::ReleaseFuncDesc(struct tagFUNCDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_20_ReleaseFuncDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 20) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 21: public: virtual void __cdecl CPTITypeInfoImpl::ReleaseVarDesc(struct tagVARDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_21_ReleaseVarDesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 21) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 22: public: virtual long __cdecl CPTITypeInfoImpl::GetTypeKind(enum tagTYPEKIND *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_22_GetTypeKind(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 23: public: virtual long __cdecl CPTITypeInfoImpl::GetTypeFlags(unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_23_GetTypeFlags(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 25: public: virtual long __cdecl CPTITypeInfoImpl::GetVarIndexOfMemId(long, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_25_GetVarIndexOfMemId(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 25) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 26: public: virtual long __cdecl CPTITypeInfoImpl::GetCustData(struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_26_GetCustData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 26) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 27: public: virtual long __cdecl CPTITypeInfoImpl::GetFuncCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_27_GetFuncCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 27) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 28: public: virtual long __cdecl CPTITypeInfoImpl::GetParamCustData(unsigned int, unsigned int, struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_28_GetParamCustData(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 28) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 29: public: virtual long __cdecl CPTITypeInfoImpl::GetVarCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_29_GetVarCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 29) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 30: public: virtual long __cdecl CPTITypeInfoImpl::GetImplTypeCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_30_GetImplTypeCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 30) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 31: public: virtual long __cdecl CPTITypeInfoImpl::GetDocumentation2(long, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_31_GetDocumentation2(this: *mut c_void, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 32: public: virtual long __cdecl CPTITypeInfoImpl::GetAllCustData(struct tagCUSTDATA *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_32_GetAllCustData(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 32) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 33: public: virtual long __cdecl CPTITypeInfoImpl::GetAllFuncCustData(unsigned int, struct tagCUSTDATA *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_33_GetAllFuncCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 33) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 34: public: virtual long __cdecl CPTITypeInfoImpl::GetAllParamCustData(unsigned int, unsigned int, struct tagCUSTDATA *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_34_GetAllParamCustData(this: *mut c_void, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 35: public: virtual long __cdecl CPTITypeInfoImpl::GetAllVarCustData(unsigned int, struct tagCUSTDATA *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_35_GetAllVarCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 35) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 36: public: virtual long __cdecl CPTITypeInfoImpl::GetAllImplTypeCustData(unsigned int, struct tagCUSTDATA *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_36_GetAllImplTypeCustData(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 36) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 37: private: virtual long __cdecl CPTITypeInfoImpl::GetDocumentationX(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *, unsigned long, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_37_GetDocumentationX(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 37) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6) }
}

/// Slot 0: public: virtual long __cdecl CPTIProxImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTIProxImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPTIProxImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTIProxImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPTIProxImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTIProxImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CPTIProxImpl::Connect(struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTIProxImpl_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CPTIProxImpl::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTIProxImpl_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CPTIUnkImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTIUnkImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPTIUnkImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTIUnkImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPTIUnkImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTIUnkImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CPTLibTypeLibImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPTLibTypeLibImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPTLibTypeLibImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual unsigned int __cdecl CPTLibTypeLibImpl::GetTypeInfoCount(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_3_GetTypeInfoCount(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeInfo(unsigned int, struct ITypeInfo * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_4_GetTypeInfo(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 5: public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeInfoType(unsigned int, enum tagTYPEKIND *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_5_GetTypeInfoType(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeInfoOfGuid(struct _GUID const &, struct ITypeInfo * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_6_GetTypeInfoOfGuid(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 7: public: virtual long __cdecl CPTLibTypeLibImpl::GetLibAttr(struct tagTLIBATTR * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_7_GetLibAttr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeComp(struct ITypeComp * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_8_GetTypeComp(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl CPTLibTypeLibImpl::GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_9_GetDocumentation(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 10: public: virtual long __cdecl CPTLibTypeLibImpl::IsName(unsigned short *, unsigned long, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_10_IsName(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 11: public: virtual long __cdecl CPTLibTypeLibImpl::FindName(unsigned short *, unsigned long, struct ITypeInfo * *, long *, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_11_FindName(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 12: public: virtual void __cdecl CPTLibTypeLibImpl::ReleaseTLibAttr(struct tagTLIBATTR *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_12_ReleaseTLibAttr(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 13: public: virtual long __cdecl CPTLibTypeLibImpl::GetCustData(struct _GUID const &, struct tagVARIANT *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_13_GetCustData(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 14: public: virtual long __cdecl CPTLibTypeLibImpl::GetLibStatistics(unsigned long *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_14_GetLibStatistics(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 15: public: virtual long __cdecl CPTLibTypeLibImpl::GetDocumentation2(int, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_15_GetDocumentation2(this: *mut c_void, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 16: public: virtual long __cdecl CPTLibTypeLibImpl::GetAllCustData(struct tagCUSTDATA *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_16_GetAllCustData(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 17: private: virtual long __cdecl CPTLibTypeLibImpl::GetDocumentationX(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *, unsigned long, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibTypeLibImpl_vslot_17_GetDocumentationX(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6) }
}

/// Slot 0: public: virtual long __cdecl CPTLibProxImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibProxImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPTLibProxImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibProxImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPTLibProxImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibProxImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CPTLibProxImpl::Connect(struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibProxImpl_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CPTLibProxImpl::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibProxImpl_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CPTLibUnkImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibUnkImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPTLibUnkImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibUnkImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPTLibUnkImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTLibUnkImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CPTCompTypeCompImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTCompTypeCompImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPTCompTypeCompImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTCompTypeCompImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPTCompTypeCompImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTCompTypeCompImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CPTCompTypeCompImpl::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTCompTypeCompImpl_vslot_3_Bind(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 4: public: virtual long __cdecl CPTCompTypeCompImpl::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTCompTypeCompImpl_vslot_4_BindType(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 0: public: virtual long __cdecl CPTCompProxImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTCompProxImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPTCompProxImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTCompProxImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPTCompProxImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTCompProxImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CPTCompProxImpl::Connect(struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTCompProxImpl_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CPTCompProxImpl::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTCompProxImpl_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CPTCompUnkImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTCompUnkImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPTCompUnkImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTCompUnkImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPTCompUnkImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTCompUnkImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CPSupErrSupImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSupErrSupImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPSupErrSupImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSupErrSupImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPSupErrSupImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSupErrSupImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CPSupErrSupImpl::InterfaceSupportsErrorInfo(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSupErrSupImpl_vslot_3_InterfaceSupportsErrorInfo(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CPSupErrProxImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSupErrProxImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPSupErrProxImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSupErrProxImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPSupErrProxImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSupErrProxImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CPSupErrProxImpl::Connect(struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSupErrProxImpl_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CPSupErrProxImpl::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSupErrProxImpl_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CPSupErrUnkImpl::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSupErrUnkImpl_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CPSupErrUnkImpl::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSupErrUnkImpl_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPSupErrUnkImpl::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSupErrUnkImpl_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl CStubDisp::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubDisp_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CStubDisp::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubDisp_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStubDisp::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubDisp_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CStubDisp::Connect(struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubDisp_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CStubDisp::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubDisp_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual long __cdecl CStubDisp::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubDisp_vslot_5_Invoke(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual struct IRpcStubBuffer * __cdecl CStubDisp::IsIIDSupported(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubDisp_vslot_6_IsIIDSupported(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual unsigned long __cdecl CStubDisp::CountRefs(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubDisp_vslot_7_CountRefs(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CStubDisp::DebugServerQueryInterface(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubDisp_vslot_8_DebugServerQueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual void __cdecl CStubDisp::DebugServerRelease(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubDisp_vslot_9_DebugServerRelease(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CStubEnumVARIANT::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubEnumVARIANT_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CStubEnumVARIANT::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubEnumVARIANT_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStubEnumVARIANT::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubEnumVARIANT_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CStubEnumVARIANT::Connect(struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubEnumVARIANT_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CStubEnumVARIANT::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubEnumVARIANT_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual long __cdecl CStubEnumVARIANT::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubEnumVARIANT_vslot_5_Invoke(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual struct IRpcStubBuffer * __cdecl CStubEnumVARIANT::IsIIDSupported(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubEnumVARIANT_vslot_6_IsIIDSupported(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual unsigned long __cdecl CStubEnumVARIANT::CountRefs(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubEnumVARIANT_vslot_7_CountRefs(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CStubEnumVARIANT::DebugServerQueryInterface(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubEnumVARIANT_vslot_8_DebugServerQueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual void __cdecl CStubEnumVARIANT::DebugServerRelease(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubEnumVARIANT_vslot_9_DebugServerRelease(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CStubTypeInfo::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeInfo_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CStubTypeInfo::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeInfo_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStubTypeInfo::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeInfo_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CStubTypeInfo::Connect(struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeInfo_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CStubTypeInfo::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeInfo_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual long __cdecl CStubTypeInfo::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeInfo_vslot_5_Invoke(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual struct IRpcStubBuffer * __cdecl CStubTypeInfo::IsIIDSupported(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeInfo_vslot_6_IsIIDSupported(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual unsigned long __cdecl CStubTypeInfo::CountRefs(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeInfo_vslot_7_CountRefs(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CStubTypeInfo::DebugServerQueryInterface(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeInfo_vslot_8_DebugServerQueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual void __cdecl CStubTypeInfo::DebugServerRelease(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeInfo_vslot_9_DebugServerRelease(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CStubTypeLib::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeLib_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CStubTypeLib::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeLib_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStubTypeLib::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeLib_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CStubTypeLib::Connect(struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeLib_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CStubTypeLib::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeLib_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual long __cdecl CStubTypeLib::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeLib_vslot_5_Invoke(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual struct IRpcStubBuffer * __cdecl CStubTypeLib::IsIIDSupported(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeLib_vslot_6_IsIIDSupported(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual unsigned long __cdecl CStubTypeLib::CountRefs(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeLib_vslot_7_CountRefs(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CStubTypeLib::DebugServerQueryInterface(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeLib_vslot_8_DebugServerQueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual void __cdecl CStubTypeLib::DebugServerRelease(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeLib_vslot_9_DebugServerRelease(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CStubTypeComp::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeComp_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CStubTypeComp::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeComp_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStubTypeComp::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeComp_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CStubTypeComp::Connect(struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeComp_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CStubTypeComp::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeComp_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual long __cdecl CStubTypeComp::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeComp_vslot_5_Invoke(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual struct IRpcStubBuffer * __cdecl CStubTypeComp::IsIIDSupported(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeComp_vslot_6_IsIIDSupported(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual unsigned long __cdecl CStubTypeComp::CountRefs(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeComp_vslot_7_CountRefs(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CStubTypeComp::DebugServerQueryInterface(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeComp_vslot_8_DebugServerQueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual void __cdecl CStubTypeComp::DebugServerRelease(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubTypeComp_vslot_9_DebugServerRelease(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CStubSupportErrorInfo::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubSupportErrorInfo_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CStubSupportErrorInfo::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubSupportErrorInfo_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStubSupportErrorInfo::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubSupportErrorInfo_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CStubSupportErrorInfo::Connect(struct IUnknown *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubSupportErrorInfo_vslot_3_Connect(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual void __cdecl CStubSupportErrorInfo::Disconnect(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubSupportErrorInfo_vslot_4_Disconnect(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 5: public: virtual long __cdecl CStubSupportErrorInfo::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubSupportErrorInfo_vslot_5_Invoke(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual struct IRpcStubBuffer * __cdecl CStubSupportErrorInfo::IsIIDSupported(struct _GUID const &)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubSupportErrorInfo_vslot_6_IsIIDSupported(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 7: public: virtual unsigned long __cdecl CStubSupportErrorInfo::CountRefs(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubSupportErrorInfo_vslot_7_CountRefs(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 8: public: virtual long __cdecl CStubSupportErrorInfo::DebugServerQueryInterface(void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubSupportErrorInfo_vslot_8_DebugServerQueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual void __cdecl CStubSupportErrorInfo::DebugServerRelease(void *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubSupportErrorInfo_vslot_9_DebugServerRelease(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 0: public: virtual long __cdecl CPSFactory::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSFactory_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSFactory_vslot_1_abi_equivalent(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSFactory_vslot_2_abi_equivalent(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CPSFactory::CreateProxy(struct IUnknown *, struct _GUID const &, struct IRpcProxyBuffer * *, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSFactory_vslot_3_CreateProxy(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 4: public: virtual long __cdecl CPSFactory::CreateStub(struct _GUID const &, struct IUnknown *, struct IRpcStubBuffer * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSFactory_vslot_4_CreateStub(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 0: public: virtual long __cdecl CStreamOnBuffer::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStreamOnBuffer_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 1: public: virtual unsigned long __cdecl CStreamOnBuffer::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStreamOnBuffer_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStreamOnBuffer::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStreamOnBuffer_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CStreamOnBuffer::Read(void *, unsigned long, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStreamOnBuffer_vslot_3_Read(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 4: public: virtual long __cdecl CStreamOnBuffer::Write(void const *, unsigned long, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStreamOnBuffer_vslot_4_Write(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 14: public: virtual long __cdecl CStreamOnBuffer::Call(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStreamOnBuffer_vslot_14_Call(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 15: public: virtual long __cdecl CStreamOnBuffer::ResetBuffer(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStreamOnBuffer_vslot_15_ResetBuffer(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 16: public: virtual long __cdecl CStreamOnBuffer::ResizeBuffer(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStreamOnBuffer_vslot_16_ResizeBuffer(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 17: public: virtual long __cdecl CStreamOnBuffer::RewindBuffer(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStreamOnBuffer_vslot_17_RewindBuffer(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 0: public: virtual long __cdecl GEN_CONNECTIONPOINT::QueryInterface(struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GDTINFO_CP_vslot_0_QueryInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 2: public: virtual unsigned long __cdecl GEN_CONNECTIONPOINT::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GDTINFO_CP_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl GEN_CONNECTIONPOINT::GetConnectionInterface(struct _GUID *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GDTINFO_CP_vslot_3_GetConnectionInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 4: public: virtual long __cdecl GEN_CONNECTIONPOINT::GetConnectionPointContainer(struct IConnectionPointContainer * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GDTINFO_CP_vslot_4_GetConnectionPointContainer(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 5: public: virtual long __cdecl GEN_CONNECTIONPOINT::Advise(struct IUnknown *, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GDTINFO_CP_vslot_5_Advise(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 6: public: virtual long __cdecl GEN_CONNECTIONPOINT::Unadvise(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GDTINFO_CP_vslot_6_Unadvise(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}
