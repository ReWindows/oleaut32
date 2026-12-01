//! Evidence-labelled vftable metadata and raw slot access.
//! Slot calls remain the consumer's responsibility until a signature is unique.

use core::ffi::c_void;

#[derive(Clone, Copy, Debug)]
pub struct VTableInfo { pub name: &'static str, pub rva: u32, pub first_slot: usize, pub slot_count: usize, pub confidence: &'static str }

#[derive(Clone, Copy, Debug)]
pub struct VTableSlot { pub table_rva: u32, pub slot: u32, pub byte_offset: u32, pub target_rva: u32, pub target_id: Option<&'static str>, pub target_name: Option<&'static str>, pub ambiguous: bool, pub this_adjustment: Option<i32> }

pub static VTABLES: &[VTableInfo] = &[
    VTableInfo { name: "const CTypeLib2::`vftable'{for `ITypeComp'}", rva: 0x9E000, first_slot: 0, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CTypeLib2::`vftable'{for `ICreateTypeLib2'}", rva: 0x9E028, first_slot: 5, slot_count: 17, confidence: "likely" },
    VTableInfo { name: "const CTypeLib2::`vftable'{for `ITypeLib2'}", rva: 0x9E0B0, first_slot: 22, slot_count: 17, confidence: "likely" },
    VTableInfo { name: "const FileLockBytesMemory::`vftable'", rva: 0x9E138, first_slot: 39, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubWrapper::`vftable'", rva: 0x9E188, first_slot: 49, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CProxyWrapper::`vftable'", rva: 0x9E1E0, first_slot: 60, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CUnivStubWrapper::`vftable'", rva: 0x9E208, first_slot: 65, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const FileLockBytes::`vftable'", rva: 0x9E958, first_slot: 76, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const type_info::`vftable'", rva: 0x9EB00, first_slot: 86, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const DEFN_TYPEBIND::`vftable'", rva: 0x9EB28, first_slot: 87, slot_count: 15, confidence: "likely" },
    VTableInfo { name: "const DOCFILE_STREAM::`vftable'", rva: 0x9EBA0, first_slot: 102, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const STREAM::`vftable'", rva: 0x9EBD0, first_slot: 108, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const STL_TYPEINFO::`vftable'{for `DYNTYPEINFO'}", rva: 0x9EC00, first_slot: 114, slot_count: 42, confidence: "likely" },
    VTableInfo { name: "const STL_TYPEINFO::`vftable'{for `ICreateTypeInfo'}", rva: 0x9ED50, first_slot: 156, slot_count: 26, confidence: "likely" },
    VTableInfo { name: "const CDefnTypeComp::`vftable'", rva: 0x9EE20, first_slot: 182, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const DYN_TYPEBIND::`vftable'", rva: 0x9EE50, first_slot: 188, slot_count: 15, confidence: "likely" },
    VTableInfo { name: "const DYN_BINDNAME_TABLE::`vftable'", rva: 0x9EEC8, first_slot: 203, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)>::`vftable'", rva: 0x9EED0, first_slot: 204, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::`vftable'", rva: 0x9EEF8, first_slot: 209, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CStubUniv::`vftable'{for `IReleaseMarshalBuffers'}", rva: 0x9EF20, first_slot: 214, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CStubUniv::`vftable'{for `IRpcStubBuffer'}", rva: 0x9EF40, first_slot: 218, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CPDUnkImpl::`vftable'", rva: 0x9EF90, first_slot: 228, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CStubDisp::`vftable'", rva: 0x9EFA8, first_slot: 231, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubEnumVARIANT::`vftable'", rva: 0x9EFF8, first_slot: 241, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubTypeInfo::`vftable'", rva: 0x9F048, first_slot: 251, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubTypeLib::`vftable'", rva: 0x9F098, first_slot: 261, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubTypeComp::`vftable'", rva: 0x9F0E8, first_slot: 271, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubSupportErrorInfo::`vftable'", rva: 0x9F138, first_slot: 281, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CDispStubWrapper::`vftable'", rva: 0x9F188, first_slot: 291, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const std::bad_alloc::`vftable'", rva: 0x9F1E0, first_slot: 302, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const GDTINFO_CP::`vftable'", rva: 0x9F1F0, first_slot: 304, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CStubRecordInfoCF::`vftable'", rva: 0xA42C0, first_slot: 312, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CTypeInfo2::`vftable'{for `ITypeComp'}", rva: 0xA4310, first_slot: 317, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CTypeInfo2::`vftable'{for `ITypeInfo2'}", rva: 0xA4338, first_slot: 322, slot_count: 37, confidence: "likely" },
    VTableInfo { name: "const CTypeInfo2::`vftable'{for `ICreateTypeInfo2'}", rva: 0xA4460, first_slot: 359, slot_count: 41, confidence: "likely" },
    VTableInfo { name: "const GenericTypeLibOLE::`vftable'{for `ICreateTypeLib'}", rva: 0xA45A8, first_slot: 400, slot_count: 13, confidence: "likely" },
    VTableInfo { name: "const GenericTypeLibOLE::`vftable'{for `ITypeLib'}", rva: 0xA4610, first_slot: 413, slot_count: 16, confidence: "likely" },
    VTableInfo { name: "const GTLibStream::`vftable'", rva: 0xA4690, first_slot: 429, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const GTLibStorage::`vftable'", rva: 0xA4700, first_slot: 443, slot_count: 18, confidence: "likely" },
    VTableInfo { name: "const GENPROJ_TYPEBIND::`vftable'", rva: 0xA4790, first_slot: 461, slot_count: 16, confidence: "likely" },
    VTableInfo { name: "const DYN_TYPEROOT::`vftable'", rva: 0xA4810, first_slot: 477, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const GEN_DTINFO::`vftable'{for `ICreateTypeInfo'}", rva: 0xA4850, first_slot: 485, slot_count: 26, confidence: "likely" },
    VTableInfo { name: "const GEN_DTINFO::`vftable'{for `DYNTYPEINFO'}", rva: 0xA4920, first_slot: 511, slot_count: 44, confidence: "likely" },
    VTableInfo { name: "const DYN_TYPEMEMBERS::`vftable'", rva: 0xA4A80, first_slot: 555, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CDispTypeInfo::`vftable'", rva: 0xA4AB0, first_slot: 561, slot_count: 22, confidence: "likely" },
    VTableInfo { name: "const CStdDispUnkImpl::`vftable'", rva: 0xA4B60, first_slot: 583, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CStdDisp::`vftable'", rva: 0xA4B78, first_slot: 586, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const COleAutomationPSFactory::`vftable'", rva: 0xA4BB0, first_slot: 593, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CStubRecordInfo::`vftable'", rva: 0xA4BD8, first_slot: 598, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CRecordInfo::`vftable'{for `ITypeMarshal'}", rva: 0xA4C20, first_slot: 607, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const CRecordInfo::`vftable'{for `ITypeChangeEvents'}", rva: 0xA4C58, first_slot: 614, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CRecordInfo::`vftable'{for `IMarshal'}", rva: 0xA4C80, first_slot: 619, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CRecordInfo::`vftable'{for `IRecordInfo'}", rva: 0xA4CC8, first_slot: 628, slot_count: 32, confidence: "likely" },
    VTableInfo { name: "const CProxUniv::CPriv::`vftable'{for `IReleaseMarshalBuffers'}", rva: 0xA4DC8, first_slot: 660, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CProxUniv::CPriv::`vftable'{for `IRpcProxyBuffer'}", rva: 0xA4DE8, first_slot: 664, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPDDispImpl::`vftable'", rva: 0xA4E10, first_slot: 669, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CPDProxImpl::`vftable'", rva: 0xA4E50, first_slot: 677, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPEVEnumVARIANTImpl::`vftable'", rva: 0xA4E78, first_slot: 682, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const CPEVProxImpl::`vftable'", rva: 0xA4EB0, first_slot: 689, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPEVUnkImpl::`vftable'", rva: 0xA4ED8, first_slot: 694, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPTITypeInfoImpl::`vftable'", rva: 0xA4EF0, first_slot: 697, slot_count: 38, confidence: "likely" },
    VTableInfo { name: "const CPTIProxImpl::`vftable'", rva: 0xA5020, first_slot: 735, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPTIUnkImpl::`vftable'", rva: 0xA5048, first_slot: 740, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPTLibTypeLibImpl::`vftable'", rva: 0xA5060, first_slot: 743, slot_count: 18, confidence: "likely" },
    VTableInfo { name: "const CPTLibProxImpl::`vftable'", rva: 0xA50F0, first_slot: 761, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPTLibUnkImpl::`vftable'", rva: 0xA5118, first_slot: 766, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPTCompTypeCompImpl::`vftable'", rva: 0xA5130, first_slot: 769, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPTCompProxImpl::`vftable'", rva: 0xA5158, first_slot: 774, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPTCompUnkImpl::`vftable'", rva: 0xA5180, first_slot: 779, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPSupErrSupImpl::`vftable'", rva: 0xA5198, first_slot: 782, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CPSupErrProxImpl::`vftable'", rva: 0xA51B8, first_slot: 786, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPSupErrUnkImpl::`vftable'", rva: 0xA51E0, first_slot: 791, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPSFactory::`vftable'", rva: 0xA51F8, first_slot: 794, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CDispStubWrapper::CDispWrapper::`vftable'", rva: 0xA5220, first_slot: 799, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CStreamOnBuffer::`vftable'", rva: 0xA9240, first_slot: 802, slot_count: 18, confidence: "likely" },
    VTableInfo { name: "const std::bad_array_new_length::`vftable'", rva: 0xA9318, first_slot: 820, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const GEN_CPCONTAINER::`vftable'", rva: 0xA9328, first_slot: 822, slot_count: 5, confidence: "likely" },
];

pub static VTABLE_SLOTS: &[VTableSlot] = &[
    VTableSlot { table_rva: 0x9E000, slot: 0, byte_offset: 0, target_rva: 0x24040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9E000, slot: 1, byte_offset: 8, target_rva: 0x24000, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9E000, slot: 2, byte_offset: 16, target_rva: 0x24080, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9E000, slot: 3, byte_offset: 24, target_rva: 0x54700, target_id: Some("?Bind@CTypeLib2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E000, slot: 4, byte_offset: 32, target_rva: 0x54C40, target_id: Some("?BindType@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 0, byte_offset: 0, target_rva: 0x24020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 1, byte_offset: 8, target_rva: 0x23FE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 2, byte_offset: 16, target_rva: 0x24060, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 3, byte_offset: 24, target_rva: 0x1F860, target_id: Some("?CreateTypeInfo@CTypeLib2@@UEAAJPEAGW4tagTYPEKIND@@PEAPEAUICreateTypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::CreateTypeInfo(unsigned short *, enum tagTYPEKIND, struct ICreateTypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 4, byte_offset: 32, target_rva: 0x1F810, target_id: Some("?SetName@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 5, byte_offset: 40, target_rva: 0x21180, target_id: Some("?SetVersion@CTypeLib2@@UEAAJGG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetVersion(unsigned short, unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 6, byte_offset: 48, target_rva: 0x21130, target_id: Some("?SetGuid@CTypeLib2@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetGuid(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 7, byte_offset: 56, target_rva: 0x213A0, target_id: Some("?SetDocString@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetDocString(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 8, byte_offset: 64, target_rva: 0x55DB0, target_id: Some("?SetHelpFileName@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetHelpFileName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 9, byte_offset: 72, target_rva: 0x1A270, target_id: Some("?SetHelpContext@CTypeLib2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetHelpContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 10, byte_offset: 80, target_rva: 0x21210, target_id: Some("?SetLcid@CTypeLib2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetLcid(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 11, byte_offset: 88, target_rva: 0x55DF0, target_id: Some("?SetLibFlags@CTypeLib2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetLibFlags(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 12, byte_offset: 96, target_rva: 0x1E7D0, target_id: Some("?SaveAllChanges@CTypeLib2@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CTypeLib2::SaveAllChanges(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 13, byte_offset: 104, target_rva: 0x54D40, target_id: Some("?DeleteTypeInfo@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::DeleteTypeInfo(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 14, byte_offset: 112, target_rva: 0x21C20, target_id: Some("?SetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 15, byte_offset: 120, target_rva: 0x1A290, target_id: Some("?SetHelpStringContext@CTypeLib2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetHelpStringContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E028, slot: 16, byte_offset: 128, target_rva: 0x55DD0, target_id: Some("?SetHelpStringDll@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetHelpStringDll(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 0, byte_offset: 0, target_rva: 0x1C0E0, target_id: Some("?QueryInterface@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 1, byte_offset: 8, target_rva: 0x1A240, target_id: Some("?AddRef@CTypeLib2@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CTypeLib2::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 2, byte_offset: 16, target_rva: 0x113B0, target_id: Some("?Release@CTypeLib2@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CTypeLib2::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 3, byte_offset: 24, target_rva: 0x1A260, target_id: Some("?GetTypeInfoCount@CTypeLib2@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CTypeLib2::GetTypeInfoCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 4, byte_offset: 32, target_rva: 0x20470, target_id: Some("?GetTypeInfo@CTypeLib2@@UEAAJIPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetTypeInfo(unsigned int, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 5, byte_offset: 40, target_rva: 0x204E0, target_id: Some("?GetTypeInfoType@CTypeLib2@@UEAAJIPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetTypeInfoType(unsigned int, enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 6, byte_offset: 48, target_rva: 0xDAB0, target_id: Some("?GetTypeInfoOfGuid@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetTypeInfoOfGuid(struct _GUID const &, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 7, byte_offset: 56, target_rva: 0xE430, target_id: Some("?GetLibAttr@CTypeLib2@@UEAAJPEAPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetLibAttr(struct tagTLIBATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 8, byte_offset: 64, target_rva: 0x55A70, target_id: Some("?GetTypeComp@CTypeLib2@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 9, byte_offset: 72, target_rva: 0x202F0, target_id: Some("?GetDocumentation@CTypeLib2@@UEAAJHPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 10, byte_offset: 80, target_rva: 0x55AB0, target_id: Some("?IsName@CTypeLib2@@UEAAJPEAGKPEAH@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::IsName(unsigned short *, unsigned long, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 11, byte_offset: 88, target_rva: 0x550F0, target_id: Some("?FindName@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::FindName(unsigned short *, unsigned long, struct ITypeInfo * *, long *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 12, byte_offset: 96, target_rva: 0xDDF0, target_id: Some("?ReleaseTLibAttr@CTypeLib2@@UEAAXPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual void __cdecl CTypeLib2::ReleaseTLibAttr(struct tagTLIBATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 13, byte_offset: 104, target_rva: 0x55380, target_id: Some("?GetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 14, byte_offset: 112, target_rva: 0x55A40, target_id: Some("?GetLibStatistics@CTypeLib2@@UEAAJPEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetLibStatistics(unsigned long *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 15, byte_offset: 120, target_rva: 0x553C0, target_id: Some("?GetDocumentation2@CTypeLib2@@UEAAJHKPEAPEAGPEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetDocumentation2(int, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E0B0, slot: 16, byte_offset: 128, target_rva: 0x55340, target_id: Some("?GetAllCustData@CTypeLib2@@UEAAJPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetAllCustData(struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E138, slot: 0, byte_offset: 0, target_rva: 0x3D430, target_id: Some("?QueryInterface@FileLockBytesMemory@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl FileLockBytesMemory::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E138, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: Some("?AddRef@FileLockBytesMemory@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl FileLockBytesMemory::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E138, slot: 2, byte_offset: 16, target_rva: 0x10650, target_id: Some("?Release@FileLockBytesMemory@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl FileLockBytesMemory::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E138, slot: 3, byte_offset: 24, target_rva: 0x176E0, target_id: Some("?ReadAt@FileLockBytesMemory@@UEAAJT_ULARGE_INTEGER@@PEAXKPEAK@Z"), target_name: Some("public: virtual long __cdecl FileLockBytesMemory::ReadAt(union _ULARGE_INTEGER, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E138, slot: 4, byte_offset: 32, target_rva: 0x19D00, target_id: Some("?WriteAt@FileLockBytesMemory@@UEAAJT_ULARGE_INTEGER@@PEBXKPEAK@Z"), target_name: Some("public: virtual long __cdecl FileLockBytesMemory::WriteAt(union _ULARGE_INTEGER, void const *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E138, slot: 5, byte_offset: 40, target_rva: 0x19CB0, target_id: Some("?Flush@FileLockBytesMemory@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl FileLockBytesMemory::Flush(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E138, slot: 6, byte_offset: 48, target_rva: 0x19CD0, target_id: Some("?SetSize@FileLockBytesMemory@@UEAAJT_ULARGE_INTEGER@@@Z"), target_name: Some("public: virtual long __cdecl FileLockBytesMemory::SetSize(union _ULARGE_INTEGER)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E138, slot: 7, byte_offset: 56, target_rva: 0x19CC0, target_id: Some("?LockRegion@FileLockBytesMemory@@UEAAJT_ULARGE_INTEGER@@0K@Z"), target_name: Some("public: virtual long __cdecl FileLockBytesMemory::LockRegion(union _ULARGE_INTEGER, union _ULARGE_INTEGER, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E138, slot: 8, byte_offset: 64, target_rva: 0x19CF0, target_id: Some("?UnlockRegion@FileLockBytesMemory@@UEAAJT_ULARGE_INTEGER@@0K@Z"), target_name: Some("public: virtual long __cdecl FileLockBytesMemory::UnlockRegion(union _ULARGE_INTEGER, union _ULARGE_INTEGER, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E138, slot: 9, byte_offset: 72, target_rva: 0x19CE0, target_id: Some("?Stat@FileLockBytesMemory@@UEAAJPEAUtagSTATSTG@@K@Z"), target_name: Some("public: virtual long __cdecl FileLockBytesMemory::Stat(struct tagSTATSTG *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E188, slot: 0, byte_offset: 0, target_rva: 0x12870, target_id: Some("?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E188, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: Some("?AddRef@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E188, slot: 2, byte_offset: 16, target_rva: 0x18650, target_id: Some("?Release@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E188, slot: 3, byte_offset: 24, target_rva: 0x111C0, target_id: Some("?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E188, slot: 4, byte_offset: 32, target_rva: 0x18510, target_id: Some("?Disconnect@CStubWrapper@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubWrapper::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E188, slot: 5, byte_offset: 40, target_rva: 0x26240, target_id: Some("?Invoke@CStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E188, slot: 6, byte_offset: 48, target_rva: 0x85080, target_id: Some("?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubWrapper::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E188, slot: 7, byte_offset: 56, target_rva: 0x84D70, target_id: Some("?CountRefs@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E188, slot: 8, byte_offset: 64, target_rva: 0x84DE0, target_id: Some("?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E188, slot: 9, byte_offset: 72, target_rva: 0x84E20, target_id: Some("?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubWrapper::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E188, slot: 10, byte_offset: 80, target_rva: 0x115D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9E1E0, slot: 0, byte_offset: 0, target_rva: 0x10D80, target_id: Some("?QueryInterface@CProxyWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CProxyWrapper::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E1E0, slot: 1, byte_offset: 8, target_rva: 0x1A590, target_id: Some("?AddRef@CProxyWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CProxyWrapper::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E1E0, slot: 2, byte_offset: 16, target_rva: 0x106F0, target_id: Some("?Release@CProxyWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CProxyWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E1E0, slot: 3, byte_offset: 24, target_rva: 0x11ED0, target_id: Some("?Connect@CProxyWrapper@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CProxyWrapper::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E1E0, slot: 4, byte_offset: 32, target_rva: 0x18A70, target_id: Some("?Disconnect@CProxyWrapper@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CProxyWrapper::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E208, slot: 0, byte_offset: 0, target_rva: 0x12870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9E208, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9E208, slot: 2, byte_offset: 16, target_rva: 0x18650, target_id: Some("?Release@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E208, slot: 3, byte_offset: 24, target_rva: 0x111C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9E208, slot: 4, byte_offset: 32, target_rva: 0x18510, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9E208, slot: 5, byte_offset: 40, target_rva: 0x128D0, target_id: Some("?Invoke@CUnivStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CUnivStubWrapper::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E208, slot: 6, byte_offset: 48, target_rva: 0x85080, target_id: Some("?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubWrapper::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E208, slot: 7, byte_offset: 56, target_rva: 0x84D70, target_id: Some("?CountRefs@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E208, slot: 8, byte_offset: 64, target_rva: 0x84DE0, target_id: Some("?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E208, slot: 9, byte_offset: 72, target_rva: 0x84E20, target_id: Some("?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubWrapper::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E208, slot: 10, byte_offset: 80, target_rva: 0x115D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9E958, slot: 0, byte_offset: 0, target_rva: 0x3D430, target_id: Some("?QueryInterface@FileLockBytes@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl FileLockBytes::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E958, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: Some("?AddRef@FileLockBytes@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl FileLockBytes::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E958, slot: 2, byte_offset: 16, target_rva: 0x21A50, target_id: Some("?Release@FileLockBytes@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl FileLockBytes::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E958, slot: 3, byte_offset: 24, target_rva: 0x21660, target_id: Some("?ReadAt@FileLockBytes@@UEAAJT_ULARGE_INTEGER@@PEAXKPEAK@Z"), target_name: Some("public: virtual long __cdecl FileLockBytes::ReadAt(union _ULARGE_INTEGER, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E958, slot: 4, byte_offset: 32, target_rva: 0x1FFE0, target_id: Some("?WriteAt@FileLockBytes@@UEAAJT_ULARGE_INTEGER@@PEBXKPEAK@Z"), target_name: Some("public: virtual long __cdecl FileLockBytes::WriteAt(union _ULARGE_INTEGER, void const *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E958, slot: 5, byte_offset: 40, target_rva: 0x19CB0, target_id: Some("?Flush@FileLockBytes@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl FileLockBytes::Flush(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E958, slot: 6, byte_offset: 48, target_rva: 0x19CD0, target_id: Some("?SetSize@FileLockBytes@@UEAAJT_ULARGE_INTEGER@@@Z"), target_name: Some("public: virtual long __cdecl FileLockBytes::SetSize(union _ULARGE_INTEGER)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E958, slot: 7, byte_offset: 56, target_rva: 0x19CC0, target_id: Some("?LockRegion@FileLockBytes@@UEAAJT_ULARGE_INTEGER@@0K@Z"), target_name: Some("public: virtual long __cdecl FileLockBytes::LockRegion(union _ULARGE_INTEGER, union _ULARGE_INTEGER, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E958, slot: 8, byte_offset: 64, target_rva: 0x19CF0, target_id: Some("?UnlockRegion@FileLockBytes@@UEAAJT_ULARGE_INTEGER@@0K@Z"), target_name: Some("public: virtual long __cdecl FileLockBytes::UnlockRegion(union _ULARGE_INTEGER, union _ULARGE_INTEGER, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9E958, slot: 9, byte_offset: 72, target_rva: 0x19CE0, target_id: Some("?Stat@FileLockBytes@@UEAAJPEAUtagSTATSTG@@K@Z"), target_name: Some("public: virtual long __cdecl FileLockBytes::Stat(struct tagSTATSTG *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB00, slot: 0, byte_offset: 0, target_rva: 0x22950, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 0, byte_offset: 0, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 1, byte_offset: 8, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 2, byte_offset: 16, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 3, byte_offset: 24, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 4, byte_offset: 32, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 5, byte_offset: 40, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 6, byte_offset: 48, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 7, byte_offset: 56, target_rva: 0x4B930, target_id: Some("?QueryProtocol@DEFN_TYPEBIND@@UEAAPEAXPEBG@Z"), target_name: Some("public: virtual void * __cdecl DEFN_TYPEBIND::QueryProtocol(unsigned short const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 8, byte_offset: 64, target_rva: 0x1A1F0, target_id: Some("?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DEFN_TYPEBIND::GetOPvft(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 9, byte_offset: 72, target_rva: 0x1A1E0, target_id: Some("?GetCbSizeVft@DEFN_TYPEBIND@@UEAAGXZ"), target_name: Some("public: virtual unsigned short __cdecl DEFN_TYPEBIND::GetCbSizeVft(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 10, byte_offset: 80, target_rva: 0x1A1D0, target_id: Some("?BindType@DEFN_TYPEBIND@@UEAAJKPEADI@Z"), target_name: Some("public: virtual long __cdecl DEFN_TYPEBIND::BindType(unsigned long, char *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 11, byte_offset: 88, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 12, byte_offset: 96, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 13, byte_offset: 104, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EB28, slot: 14, byte_offset: 112, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EBA0, slot: 0, byte_offset: 0, target_rva: 0x40EA0, target_id: Some("?Read@DOCFILE_STREAM@@UEAAJPEAXK@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::Read(void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EBA0, slot: 1, byte_offset: 8, target_rva: 0x19D80, target_id: Some("?ReadTextLine@DOCFILE_STREAM@@UEAAJPEADI@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::ReadTextLine(char *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EBA0, slot: 2, byte_offset: 16, target_rva: 0x41130, target_id: Some("?Write@DOCFILE_STREAM@@UEAAJPEBXK@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::Write(void const *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EBA0, slot: 3, byte_offset: 24, target_rva: 0x40C20, target_id: Some("?GetPos@DOCFILE_STREAM@@UEAAJPEAJ@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::GetPos(long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EBA0, slot: 4, byte_offset: 32, target_rva: 0x410A0, target_id: Some("?SetPos@DOCFILE_STREAM@@UEAAJJ@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::SetPos(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EBA0, slot: 5, byte_offset: 40, target_rva: 0x40FA0, target_id: Some("?Release@DOCFILE_STREAM@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EBD0, slot: 0, byte_offset: 0, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EBD0, slot: 1, byte_offset: 8, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EBD0, slot: 2, byte_offset: 16, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EBD0, slot: 3, byte_offset: 24, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EBD0, slot: 4, byte_offset: 32, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EBD0, slot: 5, byte_offset: 40, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 0, byte_offset: 0, target_rva: 0x45A50, target_id: Some("?QueryInterface@STL_TYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 1, byte_offset: 8, target_rva: 0x459D0, target_id: Some("?AddRef@STL_TYPEINFO@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl STL_TYPEINFO::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 2, byte_offset: 16, target_rva: 0x45BA0, target_id: Some("?Release@STL_TYPEINFO@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl STL_TYPEINFO::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 3, byte_offset: 24, target_rva: 0x19EF0, target_id: Some("?GetTypeAttr@STL_TYPEINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetTypeAttr(struct tagTYPEATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 4, byte_offset: 32, target_rva: 0x19F00, target_id: Some("?GetTypeComp@STL_TYPEINFO@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 5, byte_offset: 40, target_rva: 0x19E80, target_id: Some("?GetFuncDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 6, byte_offset: 48, target_rva: 0x19F20, target_id: Some("?GetVarDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetVarDesc(unsigned int, struct tagVARDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 7, byte_offset: 56, target_rva: 0x19EC0, target_id: Some("?GetNames@STL_TYPEINFO@@UEAAJJPEAPEAGIPEAI@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetNames(long, unsigned short * *, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 8, byte_offset: 64, target_rva: 0x19EE0, target_id: Some("?GetRefTypeOfImplType@STL_TYPEINFO@@UEAAJIPEAK@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetRefTypeOfImplType(unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 9, byte_offset: 72, target_rva: 0x19EA0, target_id: Some("?GetImplTypeFlags@STL_TYPEINFO@@UEAAJIPEAH@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetImplTypeFlags(unsigned int, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 10, byte_offset: 80, target_rva: 0x19E90, target_id: Some("?GetIDsOfNames@STL_TYPEINFO@@UEAAJPEAPEAGIPEAJ@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetIDsOfNames(unsigned short * *, unsigned int, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 11, byte_offset: 88, target_rva: 0x1A130, target_id: Some("?Invoke@STL_TYPEINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 12, byte_offset: 96, target_rva: 0x19E60, target_id: Some("?GetDocumentation@STL_TYPEINFO@@UEAAJJPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 13, byte_offset: 104, target_rva: 0x19E50, target_id: Some("?GetDllEntry@STL_TYPEINFO@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetDllEntry(long, enum tagINVOKEKIND, unsigned short * *, unsigned short * *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 14, byte_offset: 112, target_rva: 0x19ED0, target_id: Some("?GetRefTypeInfo@STL_TYPEINFO@@UEAAJKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 15, byte_offset: 120, target_rva: 0x19DD0, target_id: Some("?AddressOfMember@STL_TYPEINFO@@UEAAJJW4tagINVOKEKIND@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::AddressOfMember(long, enum tagINVOKEKIND, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 16, byte_offset: 128, target_rva: 0x19E00, target_id: Some("?CreateInstance@STL_TYPEINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 17, byte_offset: 136, target_rva: 0x19EB0, target_id: Some("?GetMops@STL_TYPEINFO@@UEAAJJPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetMops(long, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 18, byte_offset: 144, target_rva: 0x45A10, target_id: Some("?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 19, byte_offset: 152, target_rva: 0x19FB0, target_id: Some("?ReleaseTypeAttr@STL_TYPEINFO@@UEAAXPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual void __cdecl STL_TYPEINFO::ReleaseTypeAttr(struct tagTYPEATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 20, byte_offset: 160, target_rva: 0x19FA0, target_id: Some("?ReleaseFuncDesc@STL_TYPEINFO@@UEAAXPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual void __cdecl STL_TYPEINFO::ReleaseFuncDesc(struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 21, byte_offset: 168, target_rva: 0x19FC0, target_id: Some("?ReleaseVarDesc@STL_TYPEINFO@@UEAAXPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual void __cdecl STL_TYPEINFO::ReleaseVarDesc(struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 22, byte_offset: 176, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 23, byte_offset: 184, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 24, byte_offset: 192, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 25, byte_offset: 200, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 26, byte_offset: 208, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 27, byte_offset: 216, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 28, byte_offset: 224, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 29, byte_offset: 232, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 30, byte_offset: 240, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 31, byte_offset: 248, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 32, byte_offset: 256, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 33, byte_offset: 264, target_rva: 0x1A010, target_id: Some("?SetFuncAndParamNames@STL_TYPEINFO@@UEAAJIPEAPEADI@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetFuncAndParamNames(unsigned int, char * *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 34, byte_offset: 272, target_rva: 0x1A110, target_id: Some("?SetVarName@STL_TYPEINFO@@UEAAJIPEAD@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetVarName(unsigned int, char *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 35, byte_offset: 280, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 36, byte_offset: 288, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 37, byte_offset: 296, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 38, byte_offset: 304, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 39, byte_offset: 312, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 40, byte_offset: 320, target_rva: 0x19F90, target_id: Some("?PrepareForDestruction@STL_TYPEINFO@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl STL_TYPEINFO::PrepareForDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EC00, slot: 41, byte_offset: 328, target_rva: 0x413A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 0, byte_offset: 0, target_rva: 0x23FA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 1, byte_offset: 8, target_rva: 0x23F60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 2, byte_offset: 16, target_rva: 0x23FC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 3, byte_offset: 24, target_rva: 0x1A040, target_id: Some("?SetGuid@STL_TYPEINFO@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetGuid(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 4, byte_offset: 32, target_rva: 0x1A0C0, target_id: Some("?SetTypeFlags@STL_TYPEINFO@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetTypeFlags(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 5, byte_offset: 40, target_rva: 0x1A000, target_id: Some("?SetDocString@STL_TYPEINFO@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetDocString(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 6, byte_offset: 48, target_rva: 0x1A050, target_id: Some("?SetHelpContext@STL_TYPEINFO@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetHelpContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 7, byte_offset: 56, target_rva: 0x1A120, target_id: Some("?SetVersion@STL_TYPEINFO@@UEAAJGG@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetVersion(unsigned short, unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 8, byte_offset: 64, target_rva: 0x19DB0, target_id: Some("?AddRefTypeInfo@STL_TYPEINFO@@UEAAJPEAUITypeInfo@@PEAK@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::AddRefTypeInfo(struct ITypeInfo *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 9, byte_offset: 72, target_rva: 0x19D90, target_id: Some("?AddFuncDesc@STL_TYPEINFO@@UEAAJIPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::AddFuncDesc(unsigned int, struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 10, byte_offset: 80, target_rva: 0x19DA0, target_id: Some("?AddImplType@STL_TYPEINFO@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::AddImplType(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 11, byte_offset: 88, target_rva: 0x1A060, target_id: Some("?SetImplTypeFlags@STL_TYPEINFO@@UEAAJIH@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetImplTypeFlags(unsigned int, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 12, byte_offset: 96, target_rva: 0x19FF0, target_id: Some("?SetAlignment@STL_TYPEINFO@@UEAAJG@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetAlignment(unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 13, byte_offset: 104, target_rva: 0x1A0A0, target_id: Some("?SetSchema@STL_TYPEINFO@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetSchema(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 14, byte_offset: 112, target_rva: 0x19DC0, target_id: Some("?AddVarDesc@STL_TYPEINFO@@UEAAJIPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::AddVarDesc(unsigned int, struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 15, byte_offset: 120, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 16, byte_offset: 128, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 17, byte_offset: 136, target_rva: 0x1A0B0, target_id: Some("?SetTypeDescAlias@STL_TYPEINFO@@UEAAJPEAUtagTYPEDESC@@@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetTypeDescAlias(struct tagTYPEDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 18, byte_offset: 144, target_rva: 0x19E10, target_id: Some("?DefineFuncAsDllEntry@STL_TYPEINFO@@UEAAJIPEAG0@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::DefineFuncAsDllEntry(unsigned int, unsigned short *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 19, byte_offset: 152, target_rva: 0x1A020, target_id: Some("?SetFuncDocString@STL_TYPEINFO@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetFuncDocString(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 20, byte_offset: 160, target_rva: 0x1A0F0, target_id: Some("?SetVarDocString@STL_TYPEINFO@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetVarDocString(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 21, byte_offset: 168, target_rva: 0x1A030, target_id: Some("?SetFuncHelpContext@STL_TYPEINFO@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetFuncHelpContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 22, byte_offset: 176, target_rva: 0x1A100, target_id: Some("?SetVarHelpContext@STL_TYPEINFO@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetVarHelpContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 23, byte_offset: 184, target_rva: 0x1A080, target_id: Some("?SetMops@STL_TYPEINFO@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetMops(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 24, byte_offset: 192, target_rva: 0x1A0E0, target_id: Some("?SetTypeIdldesc@STL_TYPEINFO@@UEAAJPEAUtagIDLDESC@@@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetTypeIdldesc(struct tagIDLDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9ED50, slot: 25, byte_offset: 200, target_rva: 0x19F50, target_id: Some("?LayOut@STL_TYPEINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::LayOut(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE20, slot: 0, byte_offset: 0, target_rva: 0x463E0, target_id: Some("?QueryInterface@CDefnTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDefnTypeComp::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE20, slot: 1, byte_offset: 8, target_rva: 0x1A140, target_id: Some("?AddRef@CDefnTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDefnTypeComp::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE20, slot: 2, byte_offset: 16, target_rva: 0x46540, target_id: Some("?Release@CDefnTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDefnTypeComp::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE20, slot: 3, byte_offset: 24, target_rva: 0x45DA0, target_id: Some("?Bind@CDefnTypeComp@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z"), target_name: Some("public: virtual long __cdecl CDefnTypeComp::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE20, slot: 4, byte_offset: 32, target_rva: 0x46130, target_id: Some("?BindType@CDefnTypeComp@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CDefnTypeComp::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE20, slot: 5, byte_offset: 40, target_rva: 0x45D40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 0, byte_offset: 0, target_rva: 0x46EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 1, byte_offset: 8, target_rva: 0x47960, target_id: Some("?Release@DYN_TYPEBIND@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl DYN_TYPEBIND::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 2, byte_offset: 16, target_rva: 0x46F10, target_id: Some("?AddRef@DYN_TYPEBIND@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl DYN_TYPEBIND::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 3, byte_offset: 24, target_rva: 0x476B0, target_id: Some("?GetTypeInfo@DYN_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z"), target_name: Some("public: virtual long __cdecl DYN_TYPEBIND::GetTypeInfo(class TYPEINFO * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 4, byte_offset: 32, target_rva: 0x1A1B0, target_id: Some("?GetTypeKind@DYN_TYPEBIND@@UEAA?AW4tagTYPEKIND@@XZ"), target_name: Some("public: virtual enum tagTYPEKIND __cdecl DYN_TYPEBIND::GetTypeKind(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 5, byte_offset: 40, target_rva: 0x1A190, target_id: Some("?GetCbSize@DYN_TYPEBIND@@UEAAGXZ"), target_name: Some("public: virtual unsigned short __cdecl DYN_TYPEBIND::GetCbSize(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 6, byte_offset: 48, target_rva: 0x1A180, target_id: Some("?GetAlignment@DYN_TYPEBIND@@UEAAGXZ"), target_name: Some("public: virtual unsigned short __cdecl DYN_TYPEBIND::GetAlignment(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 7, byte_offset: 56, target_rva: 0x47780, target_id: Some("?QueryProtocol@DYN_TYPEBIND@@UEAAPEAXPEBG@Z"), target_name: Some("public: virtual void * __cdecl DYN_TYPEBIND::QueryProtocol(unsigned short const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 8, byte_offset: 64, target_rva: 0x1A1A0, target_id: Some("?GetOPvft@DYN_TYPEBIND@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DYN_TYPEBIND::GetOPvft(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 9, byte_offset: 72, target_rva: 0x19E40, target_id: Some("?GetCbSizeVft@DYN_TYPEBIND@@UEAAGXZ"), target_name: Some("public: virtual unsigned short __cdecl DYN_TYPEBIND::GetCbSizeVft(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 10, byte_offset: 80, target_rva: 0x1A1D0, target_id: Some("?BindType@DEFN_TYPEBIND@@UEAAJKPEADI@Z"), target_name: Some("public: virtual long __cdecl DEFN_TYPEBIND::BindType(unsigned long, char *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 11, byte_offset: 88, target_rva: 0x472E0, target_id: Some("?BindDefnStr@DYN_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl DYN_TYPEBIND::BindDefnStr(char *, unsigned int, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 12, byte_offset: 96, target_rva: 0x475D0, target_id: Some("?BindTypeDefnStr@DYN_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl DYN_TYPEBIND::BindTypeDefnStr(char *, unsigned int, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 13, byte_offset: 104, target_rva: 0x1A160, target_id: Some("?BindDefnProjLevelStr@DYN_TYPEBIND@@UEAAJPEADIW4ACCESS@@1PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl DYN_TYPEBIND::BindDefnProjLevelStr(char *, unsigned int, enum ACCESS, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EE50, slot: 14, byte_offset: 112, target_rva: 0x1A170, target_id: Some("?BindTypeDefnProjLevelStr@DYN_TYPEBIND@@UEAAJPEADIW4ACCESS@@1PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl DYN_TYPEBIND::BindTypeDefnProjLevelStr(char *, unsigned int, enum ACCESS, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EEC8, slot: 0, byte_offset: 0, target_rva: 0x508F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EED0, slot: 0, byte_offset: 0, target_rva: 0x5C470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EED0, slot: 1, byte_offset: 8, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EED0, slot: 2, byte_offset: 16, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EED0, slot: 3, byte_offset: 24, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EED0, slot: 4, byte_offset: 32, target_rva: 0x22F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EEF8, slot: 0, byte_offset: 0, target_rva: 0x5C4B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EEF8, slot: 1, byte_offset: 8, target_rva: 0x5E8C0, target_id: Some("?__clone@?$__func@V<lambda_8db0ce862824541f40dfb767113f1e28>@@$$A6A_NPEAX_K01I@Z@__function@wistd@@UEBAXPEAV?$__base@$$A6A_NPEAX_K01I@Z@23@@Z"), target_name: Some("public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::__clone(class wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)> *) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EEF8, slot: 2, byte_offset: 16, target_rva: 0x5E8F0, target_id: Some("?__move@?$__func@V<lambda_8db0ce862824541f40dfb767113f1e28>@@$$A6A_NPEAX_K01I@Z@__function@wistd@@UEAAXPEAV?$__base@$$A6A_NPEAX_K01I@Z@23@@Z"), target_name: Some("public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::__move(class wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)> *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EEF8, slot: 3, byte_offset: 24, target_rva: 0x1A2B0, target_id: Some("?destroy@?$__func@V<lambda_8db0ce862824541f40dfb767113f1e28>@@$$A6A_NPEAX_K01I@Z@__function@wistd@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::destroy(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EEF8, slot: 4, byte_offset: 32, target_rva: 0x5C400, target_id: Some("??R?$__func@V<lambda_8db0ce862824541f40dfb767113f1e28>@@$$A6A_NPEAX_K01I@Z@__function@wistd@@UEAA_N$$QEAPEAX$$QEA_K01$$QEAI@Z"), target_name: Some("public: virtual bool __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::operator()(void * &&, uint64_t &&, void * &&, uint64_t &&, unsigned int &&)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF20, slot: 0, byte_offset: 0, target_rva: 0x242E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF20, slot: 1, byte_offset: 8, target_rva: 0x242A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF20, slot: 2, byte_offset: 16, target_rva: 0x24320, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF20, slot: 3, byte_offset: 24, target_rva: 0x76580, target_id: Some("?ReleaseMarshalBuffer@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::ReleaseMarshalBuffer(struct tagRPCOLEMESSAGE *, unsigned long, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF40, slot: 0, byte_offset: 0, target_rva: 0x762D0, target_id: Some("?QueryInterface@CStubUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF40, slot: 1, byte_offset: 8, target_rva: 0x1A140, target_id: Some("?AddRef@CStubUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubUniv::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF40, slot: 2, byte_offset: 16, target_rva: 0x763B0, target_id: Some("?Release@CStubUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubUniv::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF40, slot: 3, byte_offset: 24, target_rva: 0x752B0, target_id: Some("?Connect@CStubUniv@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF40, slot: 4, byte_offset: 32, target_rva: 0x75630, target_id: Some("?Disconnect@CStubUniv@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubUniv::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF40, slot: 5, byte_offset: 40, target_rva: 0x75D10, target_id: Some("?Invoke@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF40, slot: 6, byte_offset: 48, target_rva: 0x75E90, target_id: Some("?IsIIDSupported@CStubUniv@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubUniv::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF40, slot: 7, byte_offset: 56, target_rva: 0x75320, target_id: Some("?CountRefs@CStubUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubUniv::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF40, slot: 8, byte_offset: 64, target_rva: 0x1A460, target_id: Some("?DebugServerQueryInterface@CStubUniv@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF40, slot: 9, byte_offset: 72, target_rva: 0x1A480, target_id: Some("?DebugServerRelease@CStubUniv@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubUniv::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF90, slot: 0, byte_offset: 0, target_rva: 0x78520, target_id: Some("?QueryInterface@CPDUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPDUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF90, slot: 1, byte_offset: 8, target_rva: 0x1A4B0, target_id: Some("?AddRef@CPDUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EF90, slot: 2, byte_offset: 16, target_rva: 0x78650, target_id: Some("?Release@CPDUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFA8, slot: 0, byte_offset: 0, target_rva: 0x7F480, target_id: Some("?QueryInterface@CStubDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubDisp::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFA8, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: Some("?AddRef@CStubDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubDisp::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFA8, slot: 2, byte_offset: 16, target_rva: 0x7F4E0, target_id: Some("?Release@CStubDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubDisp::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFA8, slot: 3, byte_offset: 24, target_rva: 0x7F160, target_id: Some("?Connect@CStubDisp@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubDisp::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFA8, slot: 4, byte_offset: 32, target_rva: 0x7F280, target_id: Some("?Disconnect@CStubDisp@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubDisp::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFA8, slot: 5, byte_offset: 40, target_rva: 0x7F340, target_id: Some("?Invoke@CStubDisp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubDisp::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFA8, slot: 6, byte_offset: 48, target_rva: 0x7F440, target_id: Some("?IsIIDSupported@CStubDisp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubDisp::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFA8, slot: 7, byte_offset: 56, target_rva: 0x7F1D0, target_id: Some("?CountRefs@CStubDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubDisp::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFA8, slot: 8, byte_offset: 64, target_rva: 0x1A570, target_id: Some("?DebugServerQueryInterface@CStubDisp@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubDisp::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFA8, slot: 9, byte_offset: 72, target_rva: 0x1A480, target_id: Some("?DebugServerRelease@CStubDisp@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubDisp::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFF8, slot: 0, byte_offset: 0, target_rva: 0x7F480, target_id: Some("?QueryInterface@CStubEnumVARIANT@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubEnumVARIANT::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFF8, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: Some("?AddRef@CStubEnumVARIANT@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubEnumVARIANT::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFF8, slot: 2, byte_offset: 16, target_rva: 0x80790, target_id: Some("?Release@CStubEnumVARIANT@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubEnumVARIANT::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFF8, slot: 3, byte_offset: 24, target_rva: 0x80170, target_id: Some("?Connect@CStubEnumVARIANT@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubEnumVARIANT::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFF8, slot: 4, byte_offset: 32, target_rva: 0x7F280, target_id: Some("?Disconnect@CStubEnumVARIANT@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubEnumVARIANT::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFF8, slot: 5, byte_offset: 40, target_rva: 0x80660, target_id: Some("?Invoke@CStubEnumVARIANT@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubEnumVARIANT::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFF8, slot: 6, byte_offset: 48, target_rva: 0x80750, target_id: Some("?IsIIDSupported@CStubEnumVARIANT@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubEnumVARIANT::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFF8, slot: 7, byte_offset: 56, target_rva: 0x7F1D0, target_id: Some("?CountRefs@CStubEnumVARIANT@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubEnumVARIANT::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFF8, slot: 8, byte_offset: 64, target_rva: 0x1A570, target_id: Some("?DebugServerQueryInterface@CStubEnumVARIANT@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubEnumVARIANT::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9EFF8, slot: 9, byte_offset: 72, target_rva: 0x1A480, target_id: Some("?DebugServerRelease@CStubEnumVARIANT@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubEnumVARIANT::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F048, slot: 0, byte_offset: 0, target_rva: 0x7F480, target_id: Some("?QueryInterface@CStubTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F048, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: Some("?AddRef@CStubTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeInfo::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F048, slot: 2, byte_offset: 16, target_rva: 0x82A10, target_id: Some("?Release@CStubTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeInfo::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F048, slot: 3, byte_offset: 24, target_rva: 0x807E0, target_id: Some("?Connect@CStubTypeInfo@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeInfo::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F048, slot: 4, byte_offset: 32, target_rva: 0x7F280, target_id: Some("?Disconnect@CStubTypeInfo@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubTypeInfo::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F048, slot: 5, byte_offset: 40, target_rva: 0x82750, target_id: Some("?Invoke@CStubTypeInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeInfo::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F048, slot: 6, byte_offset: 48, target_rva: 0x829B0, target_id: Some("?IsIIDSupported@CStubTypeInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubTypeInfo::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F048, slot: 7, byte_offset: 56, target_rva: 0x7F1D0, target_id: Some("?CountRefs@CStubTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeInfo::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F048, slot: 8, byte_offset: 64, target_rva: 0x1A570, target_id: Some("?DebugServerQueryInterface@CStubTypeInfo@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeInfo::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F048, slot: 9, byte_offset: 72, target_rva: 0x1A480, target_id: Some("?DebugServerRelease@CStubTypeInfo@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubTypeInfo::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F098, slot: 0, byte_offset: 0, target_rva: 0x7F480, target_id: Some("?QueryInterface@CStubTypeLib@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeLib::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F098, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: Some("?AddRef@CStubTypeLib@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeLib::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F098, slot: 2, byte_offset: 16, target_rva: 0x83CC0, target_id: Some("?Release@CStubTypeLib@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeLib::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F098, slot: 3, byte_offset: 24, target_rva: 0x82A60, target_id: Some("?Connect@CStubTypeLib@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeLib::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F098, slot: 4, byte_offset: 32, target_rva: 0x7F280, target_id: Some("?Disconnect@CStubTypeLib@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubTypeLib::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F098, slot: 5, byte_offset: 40, target_rva: 0x83990, target_id: Some("?Invoke@CStubTypeLib@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeLib::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F098, slot: 6, byte_offset: 48, target_rva: 0x83B20, target_id: Some("?IsIIDSupported@CStubTypeLib@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubTypeLib::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F098, slot: 7, byte_offset: 56, target_rva: 0x7F1D0, target_id: Some("?CountRefs@CStubTypeLib@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeLib::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F098, slot: 8, byte_offset: 64, target_rva: 0x1A570, target_id: Some("?DebugServerQueryInterface@CStubTypeLib@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeLib::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F098, slot: 9, byte_offset: 72, target_rva: 0x1A480, target_id: Some("?DebugServerRelease@CStubTypeLib@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubTypeLib::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F0E8, slot: 0, byte_offset: 0, target_rva: 0x7F480, target_id: Some("?QueryInterface@CStubTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeComp::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F0E8, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: Some("?AddRef@CStubTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeComp::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F0E8, slot: 2, byte_offset: 16, target_rva: 0x84390, target_id: Some("?Release@CStubTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeComp::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F0E8, slot: 3, byte_offset: 24, target_rva: 0x841A0, target_id: Some("?Connect@CStubTypeComp@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeComp::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F0E8, slot: 4, byte_offset: 32, target_rva: 0x7F280, target_id: Some("?Disconnect@CStubTypeComp@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubTypeComp::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F0E8, slot: 5, byte_offset: 40, target_rva: 0x84280, target_id: Some("?Invoke@CStubTypeComp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeComp::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F0E8, slot: 6, byte_offset: 48, target_rva: 0x84350, target_id: Some("?IsIIDSupported@CStubTypeComp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubTypeComp::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F0E8, slot: 7, byte_offset: 56, target_rva: 0x7F1D0, target_id: Some("?CountRefs@CStubTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeComp::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F0E8, slot: 8, byte_offset: 64, target_rva: 0x1A570, target_id: Some("?DebugServerQueryInterface@CStubTypeComp@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeComp::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F0E8, slot: 9, byte_offset: 72, target_rva: 0x1A480, target_id: Some("?DebugServerRelease@CStubTypeComp@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubTypeComp::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F138, slot: 0, byte_offset: 0, target_rva: 0x7F480, target_id: Some("?QueryInterface@CStubSupportErrorInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubSupportErrorInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F138, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: Some("?AddRef@CStubSupportErrorInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubSupportErrorInfo::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F138, slot: 2, byte_offset: 16, target_rva: 0x846B0, target_id: Some("?Release@CStubSupportErrorInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubSupportErrorInfo::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F138, slot: 3, byte_offset: 24, target_rva: 0x843E0, target_id: Some("?Connect@CStubSupportErrorInfo@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubSupportErrorInfo::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F138, slot: 4, byte_offset: 32, target_rva: 0x7F280, target_id: Some("?Disconnect@CStubSupportErrorInfo@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubSupportErrorInfo::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F138, slot: 5, byte_offset: 40, target_rva: 0x845C0, target_id: Some("?Invoke@CStubSupportErrorInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubSupportErrorInfo::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F138, slot: 6, byte_offset: 48, target_rva: 0x84670, target_id: Some("?IsIIDSupported@CStubSupportErrorInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubSupportErrorInfo::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F138, slot: 7, byte_offset: 56, target_rva: 0x7F1D0, target_id: Some("?CountRefs@CStubSupportErrorInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubSupportErrorInfo::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F138, slot: 8, byte_offset: 64, target_rva: 0x1A570, target_id: Some("?DebugServerQueryInterface@CStubSupportErrorInfo@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubSupportErrorInfo::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F138, slot: 9, byte_offset: 72, target_rva: 0x1A480, target_id: Some("?DebugServerRelease@CStubSupportErrorInfo@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubSupportErrorInfo::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F188, slot: 0, byte_offset: 0, target_rva: 0x12870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9F188, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9F188, slot: 2, byte_offset: 16, target_rva: 0x18650, target_id: Some("?Release@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F188, slot: 3, byte_offset: 24, target_rva: 0x111C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9F188, slot: 4, byte_offset: 32, target_rva: 0x18510, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9F188, slot: 5, byte_offset: 40, target_rva: 0x84E60, target_id: Some("?Invoke@CDispStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CDispStubWrapper::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F188, slot: 6, byte_offset: 48, target_rva: 0x85080, target_id: Some("?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubWrapper::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F188, slot: 7, byte_offset: 56, target_rva: 0x84D70, target_id: Some("?CountRefs@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F188, slot: 8, byte_offset: 64, target_rva: 0x84DE0, target_id: Some("?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F188, slot: 9, byte_offset: 72, target_rva: 0x84E20, target_id: Some("?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubWrapper::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F188, slot: 10, byte_offset: 80, target_rva: 0x84D00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9F1E0, slot: 0, byte_offset: 0, target_rva: 0x98D70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9F1E0, slot: 1, byte_offset: 8, target_rva: 0x99670, target_id: Some("?what@exception@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F1F0, slot: 0, byte_offset: 0, target_rva: 0x99A00, target_id: Some("?QueryInterface@GEN_CONNECTIONPOINT@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F1F0, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x9F1F0, slot: 2, byte_offset: 16, target_rva: 0x99B20, target_id: Some("?Release@GEN_CONNECTIONPOINT@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GEN_CONNECTIONPOINT::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F1F0, slot: 3, byte_offset: 24, target_rva: 0x998A0, target_id: Some("?GetConnectionInterface@GEN_CONNECTIONPOINT@@UEAAJPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::GetConnectionInterface(struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F1F0, slot: 4, byte_offset: 32, target_rva: 0x998C0, target_id: Some("?GetConnectionPointContainer@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIConnectionPointContainer@@@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::GetConnectionPointContainer(struct IConnectionPointContainer * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F1F0, slot: 5, byte_offset: 40, target_rva: 0x99690, target_id: Some("?Advise@GEN_CONNECTIONPOINT@@UEAAJPEAUIUnknown@@PEAK@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::Advise(struct IUnknown *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F1F0, slot: 6, byte_offset: 48, target_rva: 0x99C80, target_id: Some("?Unadvise@GEN_CONNECTIONPOINT@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::Unadvise(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x9F1F0, slot: 7, byte_offset: 56, target_rva: 0x99800, target_id: Some("?EnumConnections@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIEnumConnections@@@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::EnumConnections(struct IEnumConnections * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA42C0, slot: 0, byte_offset: 0, target_rva: 0x11500, target_id: Some("?QueryInterface@CStubRecordInfoCF@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfoCF::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA42C0, slot: 1, byte_offset: 8, target_rva: 0x1A360, target_id: Some("?AddRef@CStubRecordInfoCF@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubRecordInfoCF::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA42C0, slot: 2, byte_offset: 16, target_rva: 0x1A410, target_id: Some("?Release@CStubRecordInfoCF@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubRecordInfoCF::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA42C0, slot: 3, byte_offset: 24, target_rva: 0x67250, target_id: Some("?CreateInstance@CStubRecordInfoCF@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfoCF::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA42C0, slot: 4, byte_offset: 32, target_rva: 0x1A3F0, target_id: Some("?LockServer@CStubRecordInfoCF@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfoCF::LockServer(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4310, slot: 0, byte_offset: 0, target_rva: 0x24100, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4310, slot: 1, byte_offset: 8, target_rva: 0x240C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4310, slot: 2, byte_offset: 16, target_rva: 0x24140, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4310, slot: 3, byte_offset: 24, target_rva: 0x51CF0, target_id: Some("?Bind@CTypeInfo2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4310, slot: 4, byte_offset: 32, target_rva: 0x522B0, target_id: Some("?BindType@CTypeInfo2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 0, byte_offset: 0, target_rva: 0x240E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 1, byte_offset: 8, target_rva: 0x240A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 2, byte_offset: 16, target_rva: 0x24120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 3, byte_offset: 24, target_rva: 0x69E0, target_id: Some("?GetTypeAttr@CTypeInfo2@@UEAAJPEAPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetTypeAttr(struct tagTYPEATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 4, byte_offset: 32, target_rva: 0x53310, target_id: Some("?GetTypeComp@CTypeInfo2@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 5, byte_offset: 40, target_rva: 0x75C0, target_id: Some("?GetFuncDesc@CTypeInfo2@@UEAAJIPEAPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 6, byte_offset: 48, target_rva: 0x19180, target_id: Some("?GetVarDesc@CTypeInfo2@@UEAAJIPEAPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetVarDesc(unsigned int, struct tagVARDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 7, byte_offset: 56, target_rva: 0x3FE0, target_id: Some("?GetNames@CTypeInfo2@@UEAAJJPEAPEAGIPEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetNames(long, unsigned short * *, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 8, byte_offset: 64, target_rva: 0x18780, target_id: Some("?GetRefTypeOfImplType@CTypeInfo2@@UEAAJIPEAK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetRefTypeOfImplType(unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 9, byte_offset: 72, target_rva: 0x25460, target_id: Some("?GetImplTypeFlags@CTypeInfo2@@UEAAJIPEAH@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetImplTypeFlags(unsigned int, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 10, byte_offset: 80, target_rva: 0x135E0, target_id: Some("?GetIDsOfNames@CTypeInfo2@@UEAAJPEAPEAGIPEAJ@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetIDsOfNames(unsigned short * *, unsigned int, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 11, byte_offset: 88, target_rva: 0x7D10, target_id: Some("?Invoke@CTypeInfo2@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 12, byte_offset: 96, target_rva: 0x6FD0, target_id: Some("?GetDocumentation@CTypeInfo2@@UEAAJJPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 13, byte_offset: 104, target_rva: 0x52B10, target_id: Some("?GetDllEntry@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetDllEntry(long, enum tagINVOKEKIND, unsigned short * *, unsigned short * *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 14, byte_offset: 112, target_rva: 0x4690, target_id: Some("?GetRefTypeInfo@CTypeInfo2@@UEAAJKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 15, byte_offset: 120, target_rva: 0x517E0, target_id: Some("?AddressOfMember@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddressOfMember(long, enum tagINVOKEKIND, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 16, byte_offset: 128, target_rva: 0x522E0, target_id: Some("?CreateInstance@CTypeInfo2@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 17, byte_offset: 136, target_rva: 0x42F90, target_id: Some("?GetMops@CTypeInfo2@@UEAAJJPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetMops(long, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 18, byte_offset: 144, target_rva: 0x210E0, target_id: Some("?GetContainingTypeLib@CTypeInfo2@@UEAAJPEAPEAUITypeLib@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 19, byte_offset: 152, target_rva: 0x6BB0, target_id: Some("?ReleaseTypeAttr@CTypeInfo2@@UEAAXPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual void __cdecl CTypeInfo2::ReleaseTypeAttr(struct tagTYPEATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 20, byte_offset: 160, target_rva: 0x7B10, target_id: Some("?ReleaseFuncDesc@CTypeInfo2@@UEAAXPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual void __cdecl CTypeInfo2::ReleaseFuncDesc(struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 21, byte_offset: 168, target_rva: 0x19820, target_id: Some("?ReleaseVarDesc@CTypeInfo2@@UEAAXPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual void __cdecl CTypeInfo2::ReleaseVarDesc(struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 22, byte_offset: 176, target_rva: 0x533A0, target_id: Some("?GetTypeKind@CTypeInfo2@@UEAAJPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetTypeKind(enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 23, byte_offset: 184, target_rva: 0x53360, target_id: Some("?GetTypeFlags@CTypeInfo2@@UEAAJPEAK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetTypeFlags(unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 24, byte_offset: 192, target_rva: 0x53100, target_id: Some("?GetFuncIndexOfMemId@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetFuncIndexOfMemId(long, enum tagINVOKEKIND, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 25, byte_offset: 200, target_rva: 0x534C0, target_id: Some("?GetVarIndexOfMemId@CTypeInfo2@@UEAAJJPEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetVarIndexOfMemId(long, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 26, byte_offset: 208, target_rva: 0x52AC0, target_id: Some("?GetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 27, byte_offset: 216, target_rva: 0x52F50, target_id: Some("?GetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetFuncCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 28, byte_offset: 224, target_rva: 0x532B0, target_id: Some("?GetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetParamCustData(unsigned int, unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 29, byte_offset: 232, target_rva: 0x533C0, target_id: Some("?GetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetVarCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 30, byte_offset: 240, target_rva: 0x531B0, target_id: Some("?GetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetImplTypeCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 31, byte_offset: 248, target_rva: 0x52CE0, target_id: Some("?GetDocumentation2@CTypeInfo2@@UEAAJJKPEAPEAGPEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetDocumentation2(long, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 32, byte_offset: 256, target_rva: 0x52940, target_id: Some("?GetAllCustData@CTypeInfo2@@UEAAJPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllCustData(struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 33, byte_offset: 264, target_rva: 0x52990, target_id: Some("?GetAllFuncCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllFuncCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 34, byte_offset: 272, target_rva: 0x52A20, target_id: Some("?GetAllParamCustData@CTypeInfo2@@UEAAJIIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllParamCustData(unsigned int, unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 35, byte_offset: 280, target_rva: 0x52A80, target_id: Some("?GetAllVarCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllVarCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4338, slot: 36, byte_offset: 288, target_rva: 0x529E0, target_id: Some("?GetAllImplTypeCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllImplTypeCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 0, byte_offset: 0, target_rva: 0x4170, target_id: Some("?QueryInterface@CTypeInfo2@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 1, byte_offset: 8, target_rva: 0x4290, target_id: Some("?AddRef@CTypeInfo2@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CTypeInfo2::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 2, byte_offset: 16, target_rva: 0x11360, target_id: Some("?Release@CTypeInfo2@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CTypeInfo2::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 3, byte_offset: 24, target_rva: 0x1C010, target_id: Some("?SetGuid@CTypeInfo2@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetGuid(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 4, byte_offset: 32, target_rva: 0x20C10, target_id: Some("?SetTypeFlags@CTypeInfo2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetTypeFlags(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 5, byte_offset: 40, target_rva: 0x53820, target_id: Some("?SetDocString@CTypeInfo2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetDocString(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 6, byte_offset: 48, target_rva: 0x53D10, target_id: Some("?SetHelpContext@CTypeInfo2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetHelpContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 7, byte_offset: 56, target_rva: 0x21060, target_id: Some("?SetVersion@CTypeInfo2@@UEAAJGG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVersion(unsigned short, unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 8, byte_offset: 64, target_rva: 0x205F0, target_id: Some("?AddRefTypeInfo@CTypeInfo2@@UEAAJPEAUITypeInfo@@PEAK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddRefTypeInfo(struct ITypeInfo *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 9, byte_offset: 72, target_rva: 0x1E010, target_id: Some("?AddFuncDesc@CTypeInfo2@@UEAAJIPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddFuncDesc(unsigned int, struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 10, byte_offset: 80, target_rva: 0x20060, target_id: Some("?AddImplType@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddImplType(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 11, byte_offset: 88, target_rva: 0x20FA0, target_id: Some("?SetImplTypeFlags@CTypeInfo2@@UEAAJIH@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetImplTypeFlags(unsigned int, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 12, byte_offset: 96, target_rva: 0x53760, target_id: Some("?SetAlignment@CTypeInfo2@@UEAAJG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetAlignment(unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 13, byte_offset: 104, target_rva: 0x1A090, target_id: Some("?SetSchema@CTypeInfo2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetSchema(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 14, byte_offset: 112, target_rva: 0x515C0, target_id: Some("?AddVarDesc@CTypeInfo2@@UEAAJIPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddVarDesc(unsigned int, struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 15, byte_offset: 120, target_rva: 0x1FAD0, target_id: Some("?SetFuncAndParamNames@CTypeInfo2@@UEAAJIPEAPEAGI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncAndParamNames(unsigned int, unsigned short * *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 16, byte_offset: 128, target_rva: 0x545B0, target_id: Some("?SetVarName@CTypeInfo2@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarName(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 17, byte_offset: 136, target_rva: 0x54170, target_id: Some("?SetTypeDescAlias@CTypeInfo2@@UEAAJPEAUtagTYPEDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetTypeDescAlias(struct tagTYPEDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 18, byte_offset: 144, target_rva: 0x52430, target_id: Some("?DefineFuncAsDllEntry@CTypeInfo2@@UEAAJIPEAG0@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DefineFuncAsDllEntry(unsigned int, unsigned short *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 19, byte_offset: 152, target_rva: 0x539D0, target_id: Some("?SetFuncDocString@CTypeInfo2@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncDocString(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 20, byte_offset: 160, target_rva: 0x54320, target_id: Some("?SetVarDocString@CTypeInfo2@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarDocString(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 21, byte_offset: 168, target_rva: 0x53AF0, target_id: Some("?SetFuncHelpContext@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncHelpContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 22, byte_offset: 176, target_rva: 0x54410, target_id: Some("?SetVarHelpContext@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarHelpContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 23, byte_offset: 184, target_rva: 0x1A070, target_id: Some("?SetMops@CTypeInfo2@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetMops(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 24, byte_offset: 192, target_rva: 0x1A0D0, target_id: Some("?SetTypeIdldesc@CTypeInfo2@@UEAAJPEAUtagIDLDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetTypeIdldesc(struct tagIDLDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 25, byte_offset: 200, target_rva: 0x21750, target_id: Some("?LayOut@CTypeInfo2@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CTypeInfo2::LayOut(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 26, byte_offset: 208, target_rva: 0x52630, target_id: Some("?DeleteFuncDesc@CTypeInfo2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteFuncDesc(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 27, byte_offset: 216, target_rva: 0x526C0, target_id: Some("?DeleteFuncDescByMemId@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteFuncDescByMemId(long, enum tagINVOKEKIND)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 28, byte_offset: 224, target_rva: 0x52860, target_id: Some("?DeleteVarDesc@CTypeInfo2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteVarDesc(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 29, byte_offset: 232, target_rva: 0x528F0, target_id: Some("?DeleteVarDescByMemId@CTypeInfo2@@UEAAJJ@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteVarDescByMemId(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 30, byte_offset: 240, target_rva: 0x52750, target_id: Some("?DeleteImplType@CTypeInfo2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteImplType(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 31, byte_offset: 248, target_rva: 0x1CA90, target_id: Some("?SetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 32, byte_offset: 256, target_rva: 0x538B0, target_id: Some("?SetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 33, byte_offset: 264, target_rva: 0x54030, target_id: Some("?SetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetParamCustData(unsigned int, unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 34, byte_offset: 272, target_rva: 0x54240, target_id: Some("?SetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 35, byte_offset: 280, target_rva: 0x53E10, target_id: Some("?SetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetImplTypeCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 36, byte_offset: 288, target_rva: 0x53D90, target_id: Some("?SetHelpStringContext@CTypeInfo2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetHelpStringContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 37, byte_offset: 296, target_rva: 0x53C00, target_id: Some("?SetFuncHelpStringContext@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncHelpStringContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 38, byte_offset: 304, target_rva: 0x544E0, target_id: Some("?SetVarHelpStringContext@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarHelpStringContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 39, byte_offset: 312, target_rva: 0x53540, target_id: Some("?Invalidate@CTypeInfo2@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CTypeInfo2::Invalidate(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4460, slot: 40, byte_offset: 320, target_rva: 0x53F00, target_id: Some("?SetName@CTypeInfo2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA45A8, slot: 0, byte_offset: 0, target_rva: 0x23F20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA45A8, slot: 1, byte_offset: 8, target_rva: 0x23F00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA45A8, slot: 2, byte_offset: 16, target_rva: 0x23F40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA45A8, slot: 3, byte_offset: 24, target_rva: 0x34950, target_id: Some("?CreateTypeInfo@GenericTypeLibOLE@@UEAAJPEAGW4tagTYPEKIND@@PEAPEAUICreateTypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::CreateTypeInfo(unsigned short *, enum tagTYPEKIND, struct ICreateTypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA45A8, slot: 4, byte_offset: 32, target_rva: 0x37910, target_id: Some("?SetName@GenericTypeLibOLE@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA45A8, slot: 5, byte_offset: 40, target_rva: 0x19AC0, target_id: Some("?SetVersion@GenericTypeLibOLE@@UEAAJGG@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetVersion(unsigned short, unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA45A8, slot: 6, byte_offset: 48, target_rva: 0x19A80, target_id: Some("?SetGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetGuid(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA45A8, slot: 7, byte_offset: 56, target_rva: 0x376F0, target_id: Some("?SetDocString@GenericTypeLibOLE@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetDocString(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA45A8, slot: 8, byte_offset: 64, target_rva: 0x37720, target_id: Some("?SetHelpFileName@GenericTypeLibOLE@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetHelpFileName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA45A8, slot: 9, byte_offset: 72, target_rva: 0x19AA0, target_id: Some("?SetHelpContext@GenericTypeLibOLE@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetHelpContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA45A8, slot: 10, byte_offset: 80, target_rva: 0x37810, target_id: Some("?SetLcid@GenericTypeLibOLE@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetLcid(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA45A8, slot: 11, byte_offset: 88, target_rva: 0x378A0, target_id: Some("?SetLibFlags@GenericTypeLibOLE@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetLibFlags(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA45A8, slot: 12, byte_offset: 96, target_rva: 0x37350, target_id: Some("?SaveAllChanges@GenericTypeLibOLE@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SaveAllChanges(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 0, byte_offset: 0, target_rva: 0x36760, target_id: Some("?QueryInterface@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 1, byte_offset: 8, target_rva: 0x19A40, target_id: Some("?AddRef@GenericTypeLibOLE@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GenericTypeLibOLE::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 2, byte_offset: 16, target_rva: 0x37200, target_id: Some("?Release@GenericTypeLibOLE@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GenericTypeLibOLE::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 3, byte_offset: 24, target_rva: 0x19A60, target_id: Some("?GetTypeInfoCount@GenericTypeLibOLE@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl GenericTypeLibOLE::GetTypeInfoCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 4, byte_offset: 32, target_rva: 0x35D80, target_id: Some("?GetTypeInfo@GenericTypeLibOLE@@UEAAJIPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetTypeInfo(unsigned int, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 5, byte_offset: 40, target_rva: 0x35F70, target_id: Some("?GetTypeInfoType@GenericTypeLibOLE@@UEAAJIPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetTypeInfoType(unsigned int, enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 6, byte_offset: 48, target_rva: 0x35F00, target_id: Some("?GetTypeInfoOfGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetTypeInfoOfGuid(struct _GUID const &, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 7, byte_offset: 56, target_rva: 0x35790, target_id: Some("?GetLibAttr@GenericTypeLibOLE@@UEAAJPEAPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetLibAttr(struct tagTLIBATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 8, byte_offset: 64, target_rva: 0x35CE0, target_id: Some("?GetTypeComp@GenericTypeLibOLE@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 9, byte_offset: 72, target_rva: 0x35310, target_id: Some("?GetDocumentation@GenericTypeLibOLE@@UEAAJHPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 10, byte_offset: 80, target_rva: 0x361D0, target_id: Some("?IsName@GenericTypeLibOLE@@UEAAJPEAGKPEAH@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::IsName(unsigned short *, unsigned long, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 11, byte_offset: 88, target_rva: 0x34E10, target_id: Some("?FindName@GenericTypeLibOLE@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::FindName(unsigned short *, unsigned long, struct ITypeInfo * *, long *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 12, byte_offset: 96, target_rva: 0x372C0, target_id: Some("?ReleaseTLibAttr@GenericTypeLibOLE@@UEAAXPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual void __cdecl GenericTypeLibOLE::ReleaseTLibAttr(struct tagTLIBATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 13, byte_offset: 104, target_rva: 0x35FB0, target_id: Some("?Init@GenericTypeLibOLE@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::Init(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 14, byte_offset: 112, target_rva: 0x37340, target_id: Some("?SaveAllChanges@GenericTypeLibOLE@@UEAAJPEAUIStorage@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SaveAllChanges(struct IStorage *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4610, slot: 15, byte_offset: 120, target_rva: 0x343D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4690, slot: 0, byte_offset: 0, target_rva: 0x3CC40, target_id: Some("?QueryInterface@GTLibStream@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4690, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: Some("?AddRef@GTLibStream@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GTLibStream::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4690, slot: 2, byte_offset: 16, target_rva: 0x3CD30, target_id: Some("?Release@GTLibStream@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GTLibStream::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4690, slot: 3, byte_offset: 24, target_rva: 0x3CC80, target_id: Some("?Read@GTLibStream@@UEAAJPEAXKPEAK@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::Read(void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4690, slot: 4, byte_offset: 32, target_rva: 0x3CFB0, target_id: Some("?Write@GTLibStream@@UEAAJPEBXKPEAK@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::Write(void const *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4690, slot: 5, byte_offset: 40, target_rva: 0x3CD70, target_id: Some("?Seek@GTLibStream@@UEAAJT_LARGE_INTEGER@@KPEAT_ULARGE_INTEGER@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::Seek(union _LARGE_INTEGER, unsigned long, union _ULARGE_INTEGER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4690, slot: 6, byte_offset: 48, target_rva: 0x19C30, target_id: Some("?SetSize@GTLibStream@@UEAAJT_ULARGE_INTEGER@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::SetSize(union _ULARGE_INTEGER)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4690, slot: 7, byte_offset: 56, target_rva: 0x19B60, target_id: Some("?CopyTo@GTLibStream@@UEAAJPEAUIStream@@T_ULARGE_INTEGER@@PEAT3@2@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::CopyTo(struct IStream *, union _ULARGE_INTEGER, union _ULARGE_INTEGER *, union _ULARGE_INTEGER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4690, slot: 8, byte_offset: 64, target_rva: 0x19B40, target_id: Some("?Commit@GTLibStream@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::Commit(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4690, slot: 9, byte_offset: 72, target_rva: 0x19BF0, target_id: Some("?Revert@GTLibStream@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GTLibStream::Revert(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4690, slot: 10, byte_offset: 80, target_rva: 0x19BA0, target_id: Some("?LockRegion@GTLibStream@@UEAAJT_ULARGE_INTEGER@@0K@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::LockRegion(union _ULARGE_INTEGER, union _ULARGE_INTEGER, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4690, slot: 11, byte_offset: 88, target_rva: 0x19CA0, target_id: Some("?UnlockRegion@GTLibStream@@UEAAJT_ULARGE_INTEGER@@0K@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::UnlockRegion(union _ULARGE_INTEGER, union _ULARGE_INTEGER, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4690, slot: 12, byte_offset: 96, target_rva: 0x19C90, target_id: Some("?Stat@GTLibStream@@UEAAJPEAUtagSTATSTG@@K@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::Stat(struct tagSTATSTG *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4690, slot: 13, byte_offset: 104, target_rva: 0x19B30, target_id: Some("?Clone@GTLibStream@@UEAAJPEAPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::Clone(struct IStream * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 0, byte_offset: 0, target_rva: 0x3CBE0, target_id: Some("?QueryInterface@GTLibStorage@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: Some("?AddRef@GTLibStorage@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GTLibStorage::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 2, byte_offset: 16, target_rva: 0x3CCF0, target_id: Some("?Release@GTLibStorage@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GTLibStorage::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 3, byte_offset: 24, target_rva: 0x3C5D0, target_id: Some("?CreateStream@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::CreateStream(unsigned short const *, unsigned long, unsigned long, unsigned long, struct IStream * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 4, byte_offset: 32, target_rva: 0x3CB10, target_id: Some("?OpenStream@GTLibStorage@@UEAAJPEBGPEAXKKPEAPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::OpenStream(unsigned short const *, void *, unsigned long, unsigned long, struct IStream * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 5, byte_offset: 40, target_rva: 0x19B70, target_id: Some("?CreateStorage@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStorage@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::CreateStorage(unsigned short const *, unsigned long, unsigned long, unsigned long, struct IStorage * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 6, byte_offset: 48, target_rva: 0x19BC0, target_id: Some("?OpenStorage@GTLibStorage@@UEAAJPEBGPEAUIStorage@@KPEAPEAGKPEAPEAU2@@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::OpenStorage(unsigned short const *, struct IStorage *, unsigned long, unsigned short * *, unsigned long, struct IStorage * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 7, byte_offset: 56, target_rva: 0x19B50, target_id: Some("?CopyTo@GTLibStorage@@UEAAJKPEBU_GUID@@PEAPEAGPEAUIStorage@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::CopyTo(unsigned long, struct _GUID const *, unsigned short * *, struct IStorage *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 8, byte_offset: 64, target_rva: 0x19BB0, target_id: Some("?MoveElementTo@GTLibStorage@@UEAAJPEBGPEAUIStorage@@0K@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::MoveElementTo(unsigned short const *, struct IStorage *, unsigned short const *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 9, byte_offset: 72, target_rva: 0x3C1B0, target_id: Some("?Commit@GTLibStorage@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::Commit(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 10, byte_offset: 80, target_rva: 0x19BE0, target_id: Some("?Revert@GTLibStorage@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GTLibStorage::Revert(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 11, byte_offset: 88, target_rva: 0x19B90, target_id: Some("?EnumElements@GTLibStorage@@UEAAJKPEAXKPEAPEAUIEnumSTATSTG@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::EnumElements(unsigned long, void *, unsigned long, struct IEnumSTATSTG * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 12, byte_offset: 96, target_rva: 0x19B80, target_id: Some("?DestroyElement@GTLibStorage@@UEAAJPEBG@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::DestroyElement(unsigned short const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 13, byte_offset: 104, target_rva: 0x19BD0, target_id: Some("?RenameElement@GTLibStorage@@UEAAJPEBG0@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::RenameElement(unsigned short const *, unsigned short const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 14, byte_offset: 112, target_rva: 0x19C20, target_id: Some("?SetElementTimes@GTLibStorage@@UEAAJPEBGPEBU_FILETIME@@11@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::SetElementTimes(unsigned short const *, struct _FILETIME const *, struct _FILETIME const *, struct _FILETIME const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 15, byte_offset: 120, target_rva: 0x19C00, target_id: Some("?SetClass@GTLibStorage@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::SetClass(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 16, byte_offset: 128, target_rva: 0x19C40, target_id: Some("?SetStateBits@GTLibStorage@@UEAAJKK@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::SetStateBits(unsigned long, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4700, slot: 17, byte_offset: 136, target_rva: 0x19C50, target_id: Some("?Stat@GTLibStorage@@UEAAJPEAUtagSTATSTG@@K@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::Stat(struct tagSTATSTG *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 0, byte_offset: 0, target_rva: 0x3E580, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 1, byte_offset: 8, target_rva: 0x3F350, target_id: Some("?Release@GENPROJ_TYPEBIND@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GENPROJ_TYPEBIND::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 2, byte_offset: 16, target_rva: 0x19D10, target_id: Some("?AddRef@GENPROJ_TYPEBIND@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GENPROJ_TYPEBIND::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 3, byte_offset: 24, target_rva: 0x19D50, target_id: Some("?GetTypeInfo@GENPROJ_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::GetTypeInfo(class TYPEINFO * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 4, byte_offset: 32, target_rva: 0x19D60, target_id: Some("?GetTypeKind@GENPROJ_TYPEBIND@@UEAA?AW4tagTYPEKIND@@XZ"), target_name: Some("public: virtual enum tagTYPEKIND __cdecl GENPROJ_TYPEBIND::GetTypeKind(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 5, byte_offset: 40, target_rva: 0x19D40, target_id: Some("?GetCbSize@GENPROJ_TYPEBIND@@UEAAGXZ"), target_name: Some("public: virtual unsigned short __cdecl GENPROJ_TYPEBIND::GetCbSize(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 6, byte_offset: 48, target_rva: 0x19D30, target_id: Some("?GetAlignment@GENPROJ_TYPEBIND@@UEAAGXZ"), target_name: Some("public: virtual unsigned short __cdecl GENPROJ_TYPEBIND::GetAlignment(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 7, byte_offset: 56, target_rva: 0x3F290, target_id: Some("?QueryProtocol@GENPROJ_TYPEBIND@@UEAAPEAXPEBG@Z"), target_name: Some("public: virtual void * __cdecl GENPROJ_TYPEBIND::QueryProtocol(unsigned short const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 8, byte_offset: 64, target_rva: 0x1A1F0, target_id: Some("?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DEFN_TYPEBIND::GetOPvft(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 9, byte_offset: 72, target_rva: 0x1A1E0, target_id: Some("?GetCbSizeVft@DEFN_TYPEBIND@@UEAAGXZ"), target_name: Some("public: virtual unsigned short __cdecl DEFN_TYPEBIND::GetCbSizeVft(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 10, byte_offset: 80, target_rva: 0x1A1D0, target_id: Some("?BindType@DEFN_TYPEBIND@@UEAAJKPEADI@Z"), target_name: Some("public: virtual long __cdecl DEFN_TYPEBIND::BindType(unsigned long, char *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 11, byte_offset: 88, target_rva: 0x3E750, target_id: Some("?BindDefnStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::BindDefnStr(char *, unsigned int, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 12, byte_offset: 96, target_rva: 0x3F1A0, target_id: Some("?BindTypeDefnStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::BindTypeDefnStr(char *, unsigned int, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 13, byte_offset: 104, target_rva: 0x3E680, target_id: Some("?BindDefnProjLevelStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@1PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::BindDefnProjLevelStr(char *, unsigned int, enum ACCESS, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 14, byte_offset: 112, target_rva: 0x3F0E0, target_id: Some("?BindTypeDefnProjLevelStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@1PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::BindTypeDefnProjLevelStr(char *, unsigned int, enum ACCESS, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4790, slot: 15, byte_offset: 120, target_rva: 0x19D70, target_id: Some("?IsProtocol@GENPROJ_TYPEBIND@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl GENPROJ_TYPEBIND::IsProtocol(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4810, slot: 0, byte_offset: 0, target_rva: 0x426C0, target_id: Some("?GetDtmbrs@DYN_TYPEROOT@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z"), target_name: Some("public: virtual long __cdecl DYN_TYPEROOT::GetDtmbrs(class DYN_TYPEMEMBERS * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4810, slot: 1, byte_offset: 8, target_rva: 0x448B0, target_id: Some("?Read@DYN_TYPEROOT@@MEAAJXZ"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::Read(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4810, slot: 2, byte_offset: 16, target_rva: 0x45350, target_id: Some("?Write@DYN_TYPEROOT@@MEAAJXZ"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::Write(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4810, slot: 3, byte_offset: 24, target_rva: 0x45690, target_id: Some("?WriteToStream@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::WriteToStream(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4810, slot: 4, byte_offset: 32, target_rva: 0x45560, target_id: Some("?WriteParts@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::WriteParts(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4810, slot: 5, byte_offset: 40, target_rva: 0x44A00, target_id: Some("?ReadFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::ReadFixed(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4810, slot: 6, byte_offset: 48, target_rva: 0x420E0, target_id: Some("?EnsurePartsRead@DYN_TYPEROOT@@MEAAJXZ"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::EnsurePartsRead(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4810, slot: 7, byte_offset: 56, target_rva: 0x45440, target_id: Some("?WriteFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::WriteFixed(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 0, byte_offset: 0, target_rva: 0x23F80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 1, byte_offset: 8, target_rva: 0x23F60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 2, byte_offset: 16, target_rva: 0x23FC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 3, byte_offset: 24, target_rva: 0x44DF0, target_id: Some("?SetGuid@GEN_DTINFO@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetGuid(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 4, byte_offset: 32, target_rva: 0x44F70, target_id: Some("?SetTypeFlags@GEN_DTINFO@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetTypeFlags(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 5, byte_offset: 40, target_rva: 0x44BF0, target_id: Some("?SetDocString@GEN_DTINFO@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetDocString(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 6, byte_offset: 48, target_rva: 0x44E30, target_id: Some("?SetHelpContext@GEN_DTINFO@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetHelpContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 7, byte_offset: 56, target_rva: 0x452F0, target_id: Some("?SetVersion@GEN_DTINFO@@UEAAJGG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetVersion(unsigned short, unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 8, byte_offset: 64, target_rva: 0x41680, target_id: Some("?AddRefTypeInfo@GEN_DTINFO@@UEAAJPEAUITypeInfo@@PEAK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddRefTypeInfo(struct ITypeInfo *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 9, byte_offset: 72, target_rva: 0x413E0, target_id: Some("?AddFuncDesc@GEN_DTINFO@@UEAAJIPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddFuncDesc(unsigned int, struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 10, byte_offset: 80, target_rva: 0x414A0, target_id: Some("?AddImplType@GEN_DTINFO@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddImplType(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 11, byte_offset: 88, target_rva: 0x44E70, target_id: Some("?SetImplTypeFlags@GEN_DTINFO@@UEAAJIH@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetImplTypeFlags(unsigned int, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 12, byte_offset: 96, target_rva: 0x19FD0, target_id: Some("?SetAlignment@GEN_DTINFO@@UEAAJG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetAlignment(unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 13, byte_offset: 104, target_rva: 0x1A090, target_id: Some("?SetSchema@GEN_DTINFO@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetSchema(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 14, byte_offset: 112, target_rva: 0x41910, target_id: Some("?AddVarDesc@GEN_DTINFO@@UEAAJIPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddVarDesc(unsigned int, struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 15, byte_offset: 120, target_rva: 0x44C30, target_id: Some("?SetFuncAndParamNames@GEN_DTINFO@@UEAAJIPEAPEAGI@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetFuncAndParamNames(unsigned int, unsigned short * *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 16, byte_offset: 128, target_rva: 0x45260, target_id: Some("?SetVarName@GEN_DTINFO@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetVarName(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 17, byte_offset: 136, target_rva: 0x44EF0, target_id: Some("?SetTypeDescAlias@GEN_DTINFO@@UEAAJPEAUtagTYPEDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetTypeDescAlias(struct tagTYPEDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 18, byte_offset: 144, target_rva: 0x41EA0, target_id: Some("?DefineFuncAsDllEntry@GEN_DTINFO@@UEAAJIPEAG0@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::DefineFuncAsDllEntry(unsigned int, unsigned short *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 19, byte_offset: 152, target_rva: 0x44CD0, target_id: Some("?SetFuncDocString@GEN_DTINFO@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetFuncDocString(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 20, byte_offset: 160, target_rva: 0x45160, target_id: Some("?SetVarDocString@GEN_DTINFO@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetVarDocString(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 21, byte_offset: 168, target_rva: 0x44D80, target_id: Some("?SetFuncHelpContext@GEN_DTINFO@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetFuncHelpContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 22, byte_offset: 176, target_rva: 0x451F0, target_id: Some("?SetVarHelpContext@GEN_DTINFO@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetVarHelpContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 23, byte_offset: 184, target_rva: 0x1A070, target_id: Some("?SetMops@GEN_DTINFO@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetMops(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 24, byte_offset: 192, target_rva: 0x1A0D0, target_id: Some("?SetTypeIdldesc@GEN_DTINFO@@UEAAJPEAUtagIDLDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetTypeIdldesc(struct tagIDLDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4850, slot: 25, byte_offset: 200, target_rva: 0x441C0, target_id: Some("?LayOut@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::LayOut(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 0, byte_offset: 0, target_rva: 0x44830, target_id: Some("?QueryInterface@GEN_DTINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 1, byte_offset: 8, target_rva: 0x459D0, target_id: Some("?AddRef@STL_TYPEINFO@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl STL_TYPEINFO::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 2, byte_offset: 16, target_rva: 0x45BA0, target_id: Some("?Release@STL_TYPEINFO@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl STL_TYPEINFO::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 3, byte_offset: 24, target_rva: 0x43710, target_id: Some("?GetTypeAttr@GEN_DTINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetTypeAttr(struct tagTYPEATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 4, byte_offset: 32, target_rva: 0x43A80, target_id: Some("?GetTypeComp@GEN_DTINFO@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 5, byte_offset: 40, target_rva: 0x42AB0, target_id: Some("?GetFuncDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 6, byte_offset: 48, target_rva: 0x43CB0, target_id: Some("?GetVarDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetVarDesc(unsigned int, struct tagVARDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 7, byte_offset: 56, target_rva: 0x42FB0, target_id: Some("?GetNames@GEN_DTINFO@@UEAAJJPEAPEAGIPEAI@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetNames(long, unsigned short * *, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 8, byte_offset: 64, target_rva: 0x43600, target_id: Some("?GetRefTypeOfImplType@GEN_DTINFO@@UEAAJIPEAK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetRefTypeOfImplType(unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 9, byte_offset: 72, target_rva: 0x42EE0, target_id: Some("?GetImplTypeFlags@GEN_DTINFO@@UEAAJIPEAH@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetImplTypeFlags(unsigned int, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 10, byte_offset: 80, target_rva: 0x4F2C0, target_id: Some("?GetIDsOfNames@GEN_DTINFO@@UEAAJPEAPEAGIPEAJ@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetIDsOfNames(unsigned short * *, unsigned int, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 11, byte_offset: 88, target_rva: 0x4FEA0, target_id: Some("?Invoke@GEN_DTINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 12, byte_offset: 96, target_rva: 0x42490, target_id: Some("?GetDocumentation@GEN_DTINFO@@UEAAJJPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 13, byte_offset: 104, target_rva: 0x421F0, target_id: Some("?GetDllEntry@GEN_DTINFO@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetDllEntry(long, enum tagINVOKEKIND, unsigned short * *, unsigned short * *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 14, byte_offset: 112, target_rva: 0x432E0, target_id: Some("?GetRefTypeInfo@GEN_DTINFO@@UEAAJKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 15, byte_offset: 120, target_rva: 0x419E0, target_id: Some("?AddressOfMember@GEN_DTINFO@@UEAAJJW4tagINVOKEKIND@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddressOfMember(long, enum tagINVOKEKIND, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 16, byte_offset: 128, target_rva: 0x41D60, target_id: Some("?CreateInstance@GEN_DTINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 17, byte_offset: 136, target_rva: 0x42F90, target_id: Some("?GetMops@GEN_DTINFO@@UEAAJJPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetMops(long, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 18, byte_offset: 144, target_rva: 0x45A10, target_id: Some("?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 19, byte_offset: 152, target_rva: 0x44B60, target_id: Some("?ReleaseTypeAttr@GEN_DTINFO@@UEAAXPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::ReleaseTypeAttr(struct tagTYPEATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 20, byte_offset: 160, target_rva: 0x44B00, target_id: Some("?ReleaseFuncDesc@GEN_DTINFO@@UEAAXPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::ReleaseFuncDesc(struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 21, byte_offset: 168, target_rva: 0x44BB0, target_id: Some("?ReleaseVarDesc@GEN_DTINFO@@UEAAXPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::ReleaseVarDesc(struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 22, byte_offset: 176, target_rva: 0x42830, target_id: Some("?GetDynTypeMembers@GEN_DTINFO@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetDynTypeMembers(class DYN_TYPEMEMBERS * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 23, byte_offset: 184, target_rva: 0x42180, target_id: Some("?GetDefnTypeBind@GEN_DTINFO@@UEAAJPEAPEAVDEFN_TYPEBIND@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetDefnTypeBind(class DEFN_TYPEBIND * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 24, byte_offset: 192, target_rva: 0x19F10, target_id: Some("?GetTypeFixups@GEN_DTINFO@@UEAAJPEAPEAVTYPEFIXUPS@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetTypeFixups(class TYPEFIXUPS * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 25, byte_offset: 200, target_rva: 0x449E0, target_id: Some("?Read@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::Read(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 26, byte_offset: 208, target_rva: 0x45420, target_id: Some("?Write@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::Write(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 27, byte_offset: 216, target_rva: 0x19DF0, target_id: Some("?BeginDepIteration@GEN_DTINFO@@UEAAJPEAPEAUTINODE@@PEAPEAPEAU2@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::BeginDepIteration(struct TINODE * *, struct TINODE * * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 28, byte_offset: 224, target_rva: 0x19E20, target_id: Some("?EndDepIteration@GEN_DTINFO@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::EndDepIteration(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 29, byte_offset: 232, target_rva: 0x43250, target_id: Some("?GetNextDepTypeInfo@GEN_DTINFO@@UEAAJPEAPEAVDYNTYPEINFO@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetNextDepTypeInfo(class DYNTYPEINFO * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 30, byte_offset: 240, target_rva: 0x44180, target_id: Some("?IsReady@GEN_DTINFO@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl GEN_DTINFO::IsReady(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 31, byte_offset: 248, target_rva: 0x19DE0, target_id: Some("?AllDepReady@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AllDepReady(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 32, byte_offset: 256, target_rva: 0x19F60, target_id: Some("?NotReady@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::NotReady(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 33, byte_offset: 264, target_rva: 0x1A010, target_id: Some("?SetFuncAndParamNames@STL_TYPEINFO@@UEAAJIPEAPEADI@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetFuncAndParamNames(unsigned int, char * *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 34, byte_offset: 272, target_rva: 0x1A110, target_id: Some("?SetVarName@STL_TYPEINFO@@UEAAJIPEAD@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::SetVarName(unsigned int, char *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 35, byte_offset: 280, target_rva: 0x44BC0, target_id: Some("?RemoveInternalRefs@GEN_DTINFO@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::RemoveInternalRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 36, byte_offset: 288, target_rva: 0x45790, target_id: Some("?WriteToStream@GEN_DTINFO@@UEAAJPEAVSTREAM@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::WriteToStream(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 37, byte_offset: 296, target_rva: 0x42160, target_id: Some("?EnsurePartsRead@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::EnsurePartsRead(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 38, byte_offset: 304, target_rva: 0x19E70, target_id: Some("?GetEmbeddedTypeInfo@GEN_DTINFO@@UEAAJPEAGPEAPEAVTYPEINFO@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetEmbeddedTypeInfo(unsigned short *, class TYPEINFO * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 39, byte_offset: 312, target_rva: 0x44B10, target_id: Some("?ReleasePublicResources@GEN_DTINFO@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::ReleasePublicResources(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 40, byte_offset: 320, target_rva: 0x19F90, target_id: Some("?PrepareForDestruction@GEN_DTINFO@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::PrepareForDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 41, byte_offset: 328, target_rva: 0x41360, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 42, byte_offset: 336, target_rva: 0x441A0, target_id: Some("?IterationNotInProgress@GEN_DTINFO@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl GEN_DTINFO::IterationNotInProgress(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4920, slot: 43, byte_offset: 344, target_rva: 0x19F30, target_id: Some("?InitializeIteration@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::InitializeIteration(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A80, slot: 0, byte_offset: 0, target_rva: 0x4D000, target_id: Some("?Release@DYN_TYPEMEMBERS@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl DYN_TYPEMEMBERS::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A80, slot: 1, byte_offset: 8, target_rva: 0x4BB00, target_id: Some("?AddRef@DYN_TYPEMEMBERS@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl DYN_TYPEMEMBERS::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A80, slot: 2, byte_offset: 16, target_rva: 0x1A200, target_id: Some("?GetTypeKind@DYN_TYPEMEMBERS@@UEAA?AW4tagTYPEKIND@@XZ"), target_name: Some("public: virtual enum tagTYPEKIND __cdecl DYN_TYPEMEMBERS::GetTypeKind(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A80, slot: 3, byte_offset: 24, target_rva: 0x4CF00, target_id: Some("?MakeLaidOut@DYN_TYPEMEMBERS@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DYN_TYPEMEMBERS::MakeLaidOut(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A80, slot: 4, byte_offset: 32, target_rva: 0x1A220, target_id: Some("?IsLaidOut@DYN_TYPEMEMBERS@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl DYN_TYPEMEMBERS::IsLaidOut(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4A80, slot: 5, byte_offset: 40, target_rva: 0x4C310, target_id: Some("?GetSize@DYN_TYPEMEMBERS@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl DYN_TYPEMEMBERS::GetSize(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 0, byte_offset: 0, target_rva: 0x64AC0, target_id: Some("?QueryInterface@CDispTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: Some("?AddRef@CDispTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDispTypeInfo::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 2, byte_offset: 16, target_rva: 0x64B20, target_id: Some("?Release@CDispTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDispTypeInfo::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 3, byte_offset: 24, target_rva: 0x64730, target_id: Some("?GetTypeAttr@CDispTypeInfo@@UEAAJPEAPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetTypeAttr(struct tagTYPEATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 4, byte_offset: 32, target_rva: 0x1A320, target_id: Some("?GetTypeComp@CDispTypeInfo@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 5, byte_offset: 40, target_rva: 0x640A0, target_id: Some("?GetFuncDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 6, byte_offset: 48, target_rva: 0x1A330, target_id: Some("?GetVarDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetVarDesc(unsigned int, struct tagVARDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 7, byte_offset: 56, target_rva: 0x645C0, target_id: Some("?GetNames@CDispTypeInfo@@UEAAJJPEAPEAGIPEAI@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetNames(long, unsigned short * *, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 8, byte_offset: 64, target_rva: 0x64710, target_id: Some("?GetRefTypeOfImplType@CDispTypeInfo@@UEAAJIPEAK@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetRefTypeOfImplType(unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 9, byte_offset: 72, target_rva: 0x1A300, target_id: Some("?GetImplTypeFlags@CDispTypeInfo@@UEAAJIPEAH@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetImplTypeFlags(unsigned int, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 10, byte_offset: 80, target_rva: 0x64240, target_id: Some("?GetIDsOfNames@CDispTypeInfo@@UEAAJPEAPEAGIPEAJ@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetIDsOfNames(unsigned short * *, unsigned int, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 11, byte_offset: 88, target_rva: 0x64800, target_id: Some("?Invoke@CDispTypeInfo@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 12, byte_offset: 96, target_rva: 0x64030, target_id: Some("?GetDocumentation@CDispTypeInfo@@UEAAJJPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 13, byte_offset: 104, target_rva: 0x1A2F0, target_id: Some("?GetDllEntry@CDispTypeInfo@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetDllEntry(long, enum tagINVOKEKIND, unsigned short * *, unsigned short * *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 14, byte_offset: 112, target_rva: 0x646C0, target_id: Some("?GetRefTypeInfo@CDispTypeInfo@@UEAAJKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 15, byte_offset: 120, target_rva: 0x1A2C0, target_id: Some("?AddressOfMember@CDispTypeInfo@@UEAAJJW4tagINVOKEKIND@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::AddressOfMember(long, enum tagINVOKEKIND, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 16, byte_offset: 128, target_rva: 0x1A2D0, target_id: Some("?CreateInstance@CDispTypeInfo@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 17, byte_offset: 136, target_rva: 0x1A310, target_id: Some("?GetMops@CDispTypeInfo@@UEAAJJPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetMops(long, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 18, byte_offset: 144, target_rva: 0x1A2E0, target_id: Some("?GetContainingTypeLib@CDispTypeInfo@@UEAAJPEAPEAUITypeLib@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 19, byte_offset: 152, target_rva: 0x64C10, target_id: Some("?ReleaseTypeAttr@CDispTypeInfo@@UEAAXPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual void __cdecl CDispTypeInfo::ReleaseTypeAttr(struct tagTYPEATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 20, byte_offset: 160, target_rva: 0x64B50, target_id: Some("?ReleaseFuncDesc@CDispTypeInfo@@UEAAXPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual void __cdecl CDispTypeInfo::ReleaseFuncDesc(struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4AB0, slot: 21, byte_offset: 168, target_rva: 0x19FC0, target_id: Some("?ReleaseVarDesc@CDispTypeInfo@@UEAAXPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual void __cdecl CDispTypeInfo::ReleaseVarDesc(struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4B60, slot: 0, byte_offset: 0, target_rva: 0x64F80, target_id: Some("?QueryInterface@CStdDispUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStdDispUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4B60, slot: 1, byte_offset: 8, target_rva: 0x1A340, target_id: Some("?AddRef@CStdDispUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStdDispUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4B60, slot: 2, byte_offset: 16, target_rva: 0x65040, target_id: Some("?Release@CStdDispUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStdDispUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4B78, slot: 0, byte_offset: 0, target_rva: 0x64F50, target_id: Some("?QueryInterface@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4B78, slot: 1, byte_offset: 8, target_rva: 0x64D00, target_id: Some("?AddRef@CStdDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStdDisp::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4B78, slot: 2, byte_offset: 16, target_rva: 0x65010, target_id: Some("?Release@CStdDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStdDisp::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4B78, slot: 3, byte_offset: 24, target_rva: 0x64EB0, target_id: Some("?GetTypeInfoCount@CStdDisp@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::GetTypeInfoCount(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4B78, slot: 4, byte_offset: 32, target_rva: 0x64E60, target_id: Some("?GetTypeInfo@CStdDisp@@UEAAJIKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::GetTypeInfo(unsigned int, unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4B78, slot: 5, byte_offset: 40, target_rva: 0x64DF0, target_id: Some("?GetIDsOfNames@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::GetIDsOfNames(struct _GUID const &, unsigned short * *, unsigned int, unsigned long, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4B78, slot: 6, byte_offset: 48, target_rva: 0x64ED0, target_id: Some("?Invoke@CStdDisp@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::Invoke(long, struct _GUID const &, unsigned long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4BB0, slot: 0, byte_offset: 0, target_rva: 0x656F0, target_id: Some("?QueryInterface@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl COleAutomationPSFactory::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4BB0, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: Some("?AddRef@COleAutomationPSFactory@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl COleAutomationPSFactory::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4BB0, slot: 2, byte_offset: 16, target_rva: 0x65750, target_id: Some("?Release@COleAutomationPSFactory@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl COleAutomationPSFactory::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4BB0, slot: 3, byte_offset: 24, target_rva: 0x651C0, target_id: Some("?CreateProxy@COleAutomationPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl COleAutomationPSFactory::CreateProxy(struct IUnknown *, struct _GUID const &, struct IRpcProxyBuffer * *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4BB0, slot: 4, byte_offset: 32, target_rva: 0x65490, target_id: Some("?CreateStub@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z"), target_name: Some("public: virtual long __cdecl COleAutomationPSFactory::CreateStub(struct _GUID const &, struct IUnknown *, struct IRpcStubBuffer * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4BD8, slot: 0, byte_offset: 0, target_rva: 0x69260, target_id: Some("?QueryInterface@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4BD8, slot: 1, byte_offset: 8, target_rva: 0x1A360, target_id: Some("?AddRef@CStubRecordInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubRecordInfo::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4BD8, slot: 2, byte_offset: 16, target_rva: 0x1A410, target_id: Some("?Release@CStubRecordInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubRecordInfo::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4BD8, slot: 3, byte_offset: 24, target_rva: 0x1A3E0, target_id: Some("?GetUnmarshalClass@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfo::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4BD8, slot: 4, byte_offset: 32, target_rva: 0x1A3B0, target_id: Some("?GetMarshalSizeMax@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfo::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4BD8, slot: 5, byte_offset: 40, target_rva: 0x1A400, target_id: Some("?MarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfo::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4BD8, slot: 6, byte_offset: 48, target_rva: 0x6AA60, target_id: Some("?UnmarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfo::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4BD8, slot: 7, byte_offset: 56, target_rva: 0x1A430, target_id: Some("?ReleaseMarshalData@CStubRecordInfo@@UEAAJPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfo::ReleaseMarshalData(struct IStream *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4BD8, slot: 8, byte_offset: 64, target_rva: 0x1A380, target_id: Some("?DisconnectObject@CStubRecordInfo@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfo::DisconnectObject(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C20, slot: 0, byte_offset: 0, target_rva: 0x24200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C20, slot: 1, byte_offset: 8, target_rva: 0x241A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C20, slot: 2, byte_offset: 16, target_rva: 0x24260, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C20, slot: 3, byte_offset: 24, target_rva: 0x699E0, target_id: Some("?Size@CRecordInfo@@UEAAJPEAXK0PEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::Size(void *, unsigned long, void *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C20, slot: 4, byte_offset: 32, target_rva: 0x68DF0, target_id: Some("?Marshal@CRecordInfo@@UEAAJPEAXK0KPEAEPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::Marshal(void *, unsigned long, void *, unsigned long, unsigned char *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C20, slot: 5, byte_offset: 40, target_rva: 0x6A980, target_id: Some("?Unmarshal@CRecordInfo@@UEAAJPEAXKKPEAEPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::Unmarshal(void *, unsigned long, unsigned long, unsigned char *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C20, slot: 6, byte_offset: 48, target_rva: 0x677A0, target_id: Some("?Free@CRecordInfo@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::Free(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C58, slot: 0, byte_offset: 0, target_rva: 0x241E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C58, slot: 1, byte_offset: 8, target_rva: 0x24180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C58, slot: 2, byte_offset: 16, target_rva: 0x24240, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C58, slot: 3, byte_offset: 24, target_rva: 0x1A440, target_id: Some("?RequestTypeChange@CRecordInfo@@UEAAJW4tagCHANGEKIND@@PEAUITypeInfo@@PEAGPEAH@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RequestTypeChange(enum tagCHANGEKIND, struct ITypeInfo *, unsigned short *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C58, slot: 4, byte_offset: 32, target_rva: 0x669A0, target_id: Some("?AfterTypeChange@CRecordInfo@@UEAAJW4tagCHANGEKIND@@PEAUITypeInfo@@PEAG@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::AfterTypeChange(enum tagCHANGEKIND, struct ITypeInfo *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C80, slot: 0, byte_offset: 0, target_rva: 0x241C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C80, slot: 1, byte_offset: 8, target_rva: 0x24160, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C80, slot: 2, byte_offset: 16, target_rva: 0x24220, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C80, slot: 3, byte_offset: 24, target_rva: 0x1A3C0, target_id: Some("?GetUnmarshalClass@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C80, slot: 4, byte_offset: 32, target_rva: 0x1A390, target_id: Some("?GetMarshalSizeMax@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C80, slot: 5, byte_offset: 40, target_rva: 0x68EE0, target_id: Some("?MarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C80, slot: 6, byte_offset: 48, target_rva: 0x1A450, target_id: Some("?UnmarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C80, slot: 7, byte_offset: 56, target_rva: 0x1A420, target_id: Some("?ReleaseMarshalData@CRecordInfo@@UEAAJPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::ReleaseMarshalData(struct IStream *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4C80, slot: 8, byte_offset: 64, target_rva: 0x1A370, target_id: Some("?DisconnectObject@CRecordInfo@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::DisconnectObject(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 0, byte_offset: 0, target_rva: 0x69180, target_id: Some("?QueryInterface@CRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 1, byte_offset: 8, target_rva: 0x66950, target_id: Some("?AddRef@CRecordInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CRecordInfo::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 2, byte_offset: 16, target_rva: 0x69560, target_id: Some("?Release@CRecordInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CRecordInfo::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 3, byte_offset: 24, target_rva: 0x69520, target_id: Some("?RecordInit@CRecordInfo@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordInit(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 4, byte_offset: 32, target_rva: 0x692C0, target_id: Some("?RecordClear@CRecordInfo@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordClear(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 5, byte_offset: 40, target_rva: 0x25FF0, target_id: Some("?RecordCopy@CRecordInfo@@UEAAJPEAX0@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordCopy(void *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 6, byte_offset: 48, target_rva: 0x67AB0, target_id: Some("?GetGuid@CRecordInfo@@UEAAJPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetGuid(struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 7, byte_offset: 56, target_rva: 0x67B70, target_id: Some("?GetName@CRecordInfo@@UEAAJPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetName(unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 8, byte_offset: 64, target_rva: 0x25EE0, target_id: Some("?GetSize@CRecordInfo@@UEAAJPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetSize(unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 9, byte_offset: 72, target_rva: 0x67C70, target_id: Some("?GetTypeInfo@CRecordInfo@@UEAAJPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetTypeInfo(struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 10, byte_offset: 80, target_rva: 0x67850, target_id: Some("?GetField@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetField(void *, unsigned short const *, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 11, byte_offset: 88, target_rva: 0x67A00, target_id: Some("?GetFieldNoCopy@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetFieldNoCopy(void *, unsigned short const *, struct tagVARIANT *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 12, byte_offset: 96, target_rva: 0x69020, target_id: Some("?PutField@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::PutField(unsigned long, void *, unsigned short const *, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 13, byte_offset: 104, target_rva: 0x690D0, target_id: Some("?PutFieldNoCopy@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::PutFieldNoCopy(unsigned long, void *, unsigned short const *, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 14, byte_offset: 112, target_rva: 0x678F0, target_id: Some("?GetFieldNames@CRecordInfo@@UEAAJPEAKPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetFieldNames(unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 15, byte_offset: 120, target_rva: 0x68110, target_id: Some("?IsMatchingType@CRecordInfo@@UEAAHPEAUIRecordInfo@@@Z"), target_name: Some("public: virtual int __cdecl CRecordInfo::IsMatchingType(struct IRecordInfo *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 16, byte_offset: 128, target_rva: 0x69350, target_id: Some("?RecordCreate@CRecordInfo@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CRecordInfo::RecordCreate(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 17, byte_offset: 136, target_rva: 0x693A0, target_id: Some("?RecordCreateCopy@CRecordInfo@@UEAAJPEAXPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordCreateCopy(void *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 18, byte_offset: 144, target_rva: 0x694E0, target_id: Some("?RecordDestroy@CRecordInfo@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordDestroy(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 19, byte_offset: 152, target_rva: 0x25E60, target_id: Some("?GetRefRecordInfo@CRecordInfo@@UEAAJKPEAPEAUIRecordInfo@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetRefRecordInfo(unsigned long, struct IRecordInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 20, byte_offset: 160, target_rva: 0x25C40, target_id: Some("?FieldClear@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::FieldClear(struct tagTYPEDESC *, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 21, byte_offset: 168, target_rva: 0x674D0, target_id: Some("?FieldCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK1@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::FieldCopy(struct tagTYPEDESC *, void *, unsigned long, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 22, byte_offset: 176, target_rva: 0x66790, target_id: Some("?ActualSize@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAKPEAG@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::ActualSize(struct tagTYPEDESC *, unsigned long *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 23, byte_offset: 184, target_rva: 0x69760, target_id: Some("?ReleaseTdesc@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::ReleaseTdesc(struct tagTYPEDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 24, byte_offset: 192, target_rva: 0x67B00, target_id: Some("?GetHRefOfRecordInfo@CRecordInfo@@UEAAJPEAUIRecordInfo@@PEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetHRefOfRecordInfo(struct IRecordInfo *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 25, byte_offset: 200, target_rva: 0x682C0, target_id: Some("?MakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::MakeVar(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 26, byte_offset: 208, target_rva: 0x68990, target_id: Some("?MakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAPEAUtagSAFEARRAY@@PEAXKPEAUtagVARIANT@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::MakeVarNoCopy(struct tagTYPEDESC *, struct tagSAFEARRAY * *, void *, unsigned long, struct tagVARIANT *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 27, byte_offset: 216, target_rva: 0x69AB0, target_id: Some("?TakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::TakeVar(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 28, byte_offset: 224, target_rva: 0x6A6E0, target_id: Some("?TakeVarRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::TakeVarRef(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 29, byte_offset: 232, target_rva: 0x6A1C0, target_id: Some("?TakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::TakeVarNoCopy(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 30, byte_offset: 240, target_rva: 0x6A650, target_id: Some("?TakeVarNoCopyRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::TakeVarNoCopyRef(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4CC8, slot: 31, byte_offset: 248, target_rva: 0x67DF0, target_id: Some("?IndexOfField@CRecordInfo@@UEAAJPEBGPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::IndexOfField(unsigned short const *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4DC8, slot: 0, byte_offset: 0, target_rva: 0x242C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4DC8, slot: 1, byte_offset: 8, target_rva: 0x24280, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4DC8, slot: 2, byte_offset: 16, target_rva: 0x24300, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA4DC8, slot: 3, byte_offset: 24, target_rva: 0x76410, target_id: Some("?ReleaseMarshalBuffer@CPriv@CProxUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CProxUniv::CPriv::ReleaseMarshalBuffer(struct tagRPCOLEMESSAGE *, unsigned long, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4DE8, slot: 0, byte_offset: 0, target_rva: 0x76210, target_id: Some("?QueryInterface@CPriv@CProxUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CProxUniv::CPriv::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4DE8, slot: 1, byte_offset: 8, target_rva: 0x1A140, target_id: Some("?AddRef@CPriv@CProxUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CProxUniv::CPriv::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4DE8, slot: 2, byte_offset: 16, target_rva: 0x76370, target_id: Some("?Release@CPriv@CProxUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CProxUniv::CPriv::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4DE8, slot: 3, byte_offset: 24, target_rva: 0x75240, target_id: Some("?Connect@CPriv@CProxUniv@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CProxUniv::CPriv::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4DE8, slot: 4, byte_offset: 32, target_rva: 0x755E0, target_id: Some("?Disconnect@CPriv@CProxUniv@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CProxUniv::CPriv::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E10, slot: 0, byte_offset: 0, target_rva: 0x784D0, target_id: Some("?QueryInterface@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E10, slot: 1, byte_offset: 8, target_rva: 0x775E0, target_id: Some("?AddRef@CPDDispImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDDispImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E10, slot: 2, byte_offset: 16, target_rva: 0x78600, target_id: Some("?Release@CPDDispImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDDispImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E10, slot: 3, byte_offset: 24, target_rva: 0x777E0, target_id: Some("?GetTypeInfoCount@CPDDispImpl@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::GetTypeInfoCount(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E10, slot: 4, byte_offset: 32, target_rva: 0x777A0, target_id: Some("?GetTypeInfo@CPDDispImpl@@UEAAJIKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::GetTypeInfo(unsigned int, unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E10, slot: 5, byte_offset: 40, target_rva: 0x77750, target_id: Some("?GetIDsOfNames@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::GetIDsOfNames(struct _GUID const &, unsigned short * *, unsigned int, unsigned long, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E10, slot: 6, byte_offset: 48, target_rva: 0x77800, target_id: Some("?Invoke@CPDDispImpl@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::Invoke(long, struct _GUID const &, unsigned long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E10, slot: 7, byte_offset: 56, target_rva: 0x786A0, target_id: Some("?SysKind@CPDDispImpl@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CPDDispImpl::SysKind(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E50, slot: 0, byte_offset: 0, target_rva: 0x78500, target_id: Some("?QueryInterface@CPDProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPDProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E50, slot: 1, byte_offset: 8, target_rva: 0x1A490, target_id: Some("?AddRef@CPDProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E50, slot: 2, byte_offset: 16, target_rva: 0x78630, target_id: Some("?Release@CPDProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E50, slot: 3, byte_offset: 24, target_rva: 0x77610, target_id: Some("?Connect@CPDProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPDProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E50, slot: 4, byte_offset: 32, target_rva: 0x77700, target_id: Some("?Disconnect@CPDProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPDProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E78, slot: 0, byte_offset: 0, target_rva: 0x78CC0, target_id: Some("?QueryInterface@CPEVEnumVARIANTImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E78, slot: 1, byte_offset: 8, target_rva: 0x78810, target_id: Some("?AddRef@CPEVEnumVARIANTImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVEnumVARIANTImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E78, slot: 2, byte_offset: 16, target_rva: 0x78DD0, target_id: Some("?Release@CPEVEnumVARIANTImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVEnumVARIANTImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E78, slot: 3, byte_offset: 24, target_rva: 0x78A60, target_id: Some("?Next@CPEVEnumVARIANTImpl@@UEAAJKPEAUtagVARIANT@@PEAK@Z"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::Next(unsigned long, struct tagVARIANT *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E78, slot: 4, byte_offset: 32, target_rva: 0x78F50, target_id: Some("?Skip@CPEVEnumVARIANTImpl@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::Skip(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E78, slot: 5, byte_offset: 40, target_rva: 0x78E70, target_id: Some("?Reset@CPEVEnumVARIANTImpl@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::Reset(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4E78, slot: 6, byte_offset: 48, target_rva: 0x78840, target_id: Some("?Clone@CPEVEnumVARIANTImpl@@UEAAJPEAPEAUIEnumVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::Clone(struct IEnumVARIANT * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EB0, slot: 0, byte_offset: 0, target_rva: 0x78CF0, target_id: Some("?QueryInterface@CPEVProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPEVProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EB0, slot: 1, byte_offset: 8, target_rva: 0x1A4D0, target_id: Some("?AddRef@CPEVProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EB0, slot: 2, byte_offset: 16, target_rva: 0x78E00, target_id: Some("?Release@CPEVProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EB0, slot: 3, byte_offset: 24, target_rva: 0x78950, target_id: Some("?Connect@CPEVProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPEVProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EB0, slot: 4, byte_offset: 32, target_rva: 0x78A10, target_id: Some("?Disconnect@CPEVProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPEVProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4ED8, slot: 0, byte_offset: 0, target_rva: 0x78D10, target_id: Some("?QueryInterface@CPEVUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPEVUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4ED8, slot: 1, byte_offset: 8, target_rva: 0x1A4F0, target_id: Some("?AddRef@CPEVUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4ED8, slot: 2, byte_offset: 16, target_rva: 0x78E20, target_id: Some("?Release@CPEVUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 0, byte_offset: 0, target_rva: 0x78CC0, target_id: Some("?QueryInterface@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 1, byte_offset: 8, target_rva: 0x78810, target_id: Some("?AddRef@CPTITypeInfoImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTITypeInfoImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 2, byte_offset: 16, target_rva: 0x78DD0, target_id: Some("?Release@CPTITypeInfoImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTITypeInfoImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 3, byte_offset: 24, target_rva: 0x7B100, target_id: Some("?GetTypeAttr@CPTITypeInfoImpl@@UEAAJPEAPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetTypeAttr(struct tagTYPEATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 4, byte_offset: 32, target_rva: 0x7B2D0, target_id: Some("?GetTypeComp@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 5, byte_offset: 40, target_rva: 0x7A510, target_id: Some("?GetFuncDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 6, byte_offset: 48, target_rva: 0x7B730, target_id: Some("?GetVarDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetVarDesc(unsigned int, struct tagVARDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 7, byte_offset: 56, target_rva: 0x7AAB0, target_id: Some("?GetNames@CPTITypeInfoImpl@@UEAAJJPEAPEAGIPEAI@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetNames(long, unsigned short * *, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 8, byte_offset: 64, target_rva: 0x7AF70, target_id: Some("?GetRefTypeOfImplType@CPTITypeInfoImpl@@UEAAJIPEAK@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetRefTypeOfImplType(unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 9, byte_offset: 72, target_rva: 0x7A920, target_id: Some("?GetImplTypeFlags@CPTITypeInfoImpl@@UEAAJIPEAH@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetImplTypeFlags(unsigned int, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 10, byte_offset: 80, target_rva: 0x1A510, target_id: Some("?GetIDsOfNames@CPTITypeInfoImpl@@UEAAJPEAPEAGIPEAJ@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetIDsOfNames(unsigned short * *, unsigned int, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 11, byte_offset: 88, target_rva: 0x1A520, target_id: Some("?Invoke@CPTITypeInfoImpl@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 12, byte_offset: 96, target_rva: 0x7A0B0, target_id: Some("?GetDocumentation@CPTITypeInfoImpl@@UEAAJJPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 13, byte_offset: 104, target_rva: 0x79D90, target_id: Some("?GetDllEntry@CPTITypeInfoImpl@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetDllEntry(long, enum tagINVOKEKIND, unsigned short * *, unsigned short * *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 14, byte_offset: 112, target_rva: 0x7AE10, target_id: Some("?GetRefTypeInfo@CPTITypeInfoImpl@@UEAAJKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 15, byte_offset: 120, target_rva: 0x1A2C0, target_id: Some("?AddressOfMember@CPTITypeInfoImpl@@UEAAJJW4tagINVOKEKIND@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::AddressOfMember(long, enum tagINVOKEKIND, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 16, byte_offset: 128, target_rva: 0x79120, target_id: Some("?CreateInstance@CPTITypeInfoImpl@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 17, byte_offset: 136, target_rva: 0x42F90, target_id: Some("?GetMops@CPTITypeInfoImpl@@UEAAJJPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetMops(long, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 18, byte_offset: 144, target_rva: 0x798F0, target_id: Some("?GetContainingTypeLib@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeLib@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 19, byte_offset: 152, target_rva: 0x7C110, target_id: Some("?ReleaseTypeAttr@CPTITypeInfoImpl@@UEAAXPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual void __cdecl CPTITypeInfoImpl::ReleaseTypeAttr(struct tagTYPEATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 20, byte_offset: 160, target_rva: 0x7C100, target_id: Some("?ReleaseFuncDesc@CPTITypeInfoImpl@@UEAAXPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual void __cdecl CPTITypeInfoImpl::ReleaseFuncDesc(struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 21, byte_offset: 168, target_rva: 0x7C120, target_id: Some("?ReleaseVarDesc@CPTITypeInfoImpl@@UEAAXPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual void __cdecl CPTITypeInfoImpl::ReleaseVarDesc(struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 22, byte_offset: 176, target_rva: 0x7B560, target_id: Some("?GetTypeKind@CPTITypeInfoImpl@@UEAAJPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetTypeKind(enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 23, byte_offset: 184, target_rva: 0x7B3F0, target_id: Some("?GetTypeFlags@CPTITypeInfoImpl@@UEAAJPEAK@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetTypeFlags(unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 24, byte_offset: 192, target_rva: 0x7A700, target_id: Some("?GetFuncIndexOfMemId@CPTITypeInfoImpl@@UEAAJJW4tagINVOKEKIND@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetFuncIndexOfMemId(long, enum tagINVOKEKIND, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 25, byte_offset: 200, target_rva: 0x7B920, target_id: Some("?GetVarIndexOfMemId@CPTITypeInfoImpl@@UEAAJJPEAI@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetVarIndexOfMemId(long, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 26, byte_offset: 208, target_rva: 0x79A90, target_id: Some("?GetCustData@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 27, byte_offset: 216, target_rva: 0x7A4B0, target_id: Some("?GetFuncCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetFuncCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 28, byte_offset: 224, target_rva: 0x7ADA0, target_id: Some("?GetParamCustData@CPTITypeInfoImpl@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetParamCustData(unsigned int, unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 29, byte_offset: 232, target_rva: 0x7B6D0, target_id: Some("?GetVarCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetVarCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 30, byte_offset: 240, target_rva: 0x7A8C0, target_id: Some("?GetImplTypeCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetImplTypeCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 31, byte_offset: 248, target_rva: 0x7A070, target_id: Some("?GetDocumentation2@CPTITypeInfoImpl@@UEAAJJKPEAPEAGPEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetDocumentation2(long, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 32, byte_offset: 256, target_rva: 0x79750, target_id: Some("?GetAllCustData@CPTITypeInfoImpl@@UEAAJPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllCustData(struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 33, byte_offset: 264, target_rva: 0x797A0, target_id: Some("?GetAllFuncCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllFuncCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 34, byte_offset: 272, target_rva: 0x79840, target_id: Some("?GetAllParamCustData@CPTITypeInfoImpl@@UEAAJIIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllParamCustData(unsigned int, unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 35, byte_offset: 280, target_rva: 0x798A0, target_id: Some("?GetAllVarCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllVarCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 36, byte_offset: 288, target_rva: 0x797F0, target_id: Some("?GetAllImplTypeCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllImplTypeCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA4EF0, slot: 37, byte_offset: 296, target_rva: 0x7A0F0, target_id: Some("?GetDocumentationX@CPTITypeInfoImpl@@EEAAJJPEAPEAG0PEAK0KK@Z"), target_name: Some("private: virtual long __cdecl CPTITypeInfoImpl::GetDocumentationX(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *, unsigned long, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5020, slot: 0, byte_offset: 0, target_rva: 0x7BF80, target_id: Some("?QueryInterface@CPTIProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTIProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5020, slot: 1, byte_offset: 8, target_rva: 0x1A4D0, target_id: Some("?AddRef@CPTIProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTIProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5020, slot: 2, byte_offset: 16, target_rva: 0x7C090, target_id: Some("?Release@CPTIProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTIProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5020, slot: 3, byte_offset: 24, target_rva: 0x78950, target_id: Some("?Connect@CPTIProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPTIProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5020, slot: 4, byte_offset: 32, target_rva: 0x78A10, target_id: Some("?Disconnect@CPTIProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPTIProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5048, slot: 0, byte_offset: 0, target_rva: 0x7BFA0, target_id: Some("?QueryInterface@CPTIUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTIUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5048, slot: 1, byte_offset: 8, target_rva: 0x1A4F0, target_id: Some("?AddRef@CPTIUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTIUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5048, slot: 2, byte_offset: 16, target_rva: 0x7C0B0, target_id: Some("?Release@CPTIUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTIUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 0, byte_offset: 0, target_rva: 0x7DF00, target_id: Some("?QueryInterface@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 1, byte_offset: 8, target_rva: 0x7C870, target_id: Some("?AddRef@CPTLibTypeLibImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibTypeLibImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 2, byte_offset: 16, target_rva: 0x7E1C0, target_id: Some("?Release@CPTLibTypeLibImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibTypeLibImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 3, byte_offset: 24, target_rva: 0x7D980, target_id: Some("?GetTypeInfoCount@CPTLibTypeLibImpl@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CPTLibTypeLibImpl::GetTypeInfoCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 4, byte_offset: 32, target_rva: 0x7D820, target_id: Some("?GetTypeInfo@CPTLibTypeLibImpl@@UEAAJIPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeInfo(unsigned int, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 5, byte_offset: 40, target_rva: 0x7DB10, target_id: Some("?GetTypeInfoType@CPTLibTypeLibImpl@@UEAAJIPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeInfoType(unsigned int, enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 6, byte_offset: 48, target_rva: 0x7D9B0, target_id: Some("?GetTypeInfoOfGuid@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeInfoOfGuid(struct _GUID const &, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 7, byte_offset: 56, target_rva: 0x7D3E0, target_id: Some("?GetLibAttr@CPTLibTypeLibImpl@@UEAAJPEAPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetLibAttr(struct tagTLIBATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 8, byte_offset: 64, target_rva: 0x7D700, target_id: Some("?GetTypeComp@CPTLibTypeLibImpl@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 9, byte_offset: 72, target_rva: 0x7CF90, target_id: Some("?GetDocumentation@CPTLibTypeLibImpl@@UEAAJHPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 10, byte_offset: 80, target_rva: 0x7DCA0, target_id: Some("?IsName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAH@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::IsName(unsigned short *, unsigned long, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 11, byte_offset: 88, target_rva: 0x7CAF0, target_id: Some("?FindName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::FindName(unsigned short *, unsigned long, struct ITypeInfo * *, long *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 12, byte_offset: 96, target_rva: 0x7E240, target_id: Some("?ReleaseTLibAttr@CPTLibTypeLibImpl@@UEAAXPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual void __cdecl CPTLibTypeLibImpl::ReleaseTLibAttr(struct tagTLIBATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 13, byte_offset: 104, target_rva: 0x7CF00, target_id: Some("?GetCustData@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 14, byte_offset: 112, target_rva: 0x7D540, target_id: Some("?GetLibStatistics@CPTLibTypeLibImpl@@UEAAJPEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetLibStatistics(unsigned long *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 15, byte_offset: 120, target_rva: 0x7CF50, target_id: Some("?GetDocumentation2@CPTLibTypeLibImpl@@UEAAJHKPEAPEAGPEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetDocumentation2(int, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 16, byte_offset: 128, target_rva: 0x7CEB0, target_id: Some("?GetAllCustData@CPTLibTypeLibImpl@@UEAAJPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetAllCustData(struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5060, slot: 17, byte_offset: 136, target_rva: 0x7CFD0, target_id: Some("?GetDocumentationX@CPTLibTypeLibImpl@@EEAAJHPEAPEAG0PEAK0KK@Z"), target_name: Some("private: virtual long __cdecl CPTLibTypeLibImpl::GetDocumentationX(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *, unsigned long, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50F0, slot: 0, byte_offset: 0, target_rva: 0x7DEE0, target_id: Some("?QueryInterface@CPTLibProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTLibProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50F0, slot: 1, byte_offset: 8, target_rva: 0x1A530, target_id: Some("?AddRef@CPTLibProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50F0, slot: 2, byte_offset: 16, target_rva: 0x7E1A0, target_id: Some("?Release@CPTLibProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50F0, slot: 3, byte_offset: 24, target_rva: 0x7C8A0, target_id: Some("?Connect@CPTLibProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA50F0, slot: 4, byte_offset: 32, target_rva: 0x7C980, target_id: Some("?Disconnect@CPTLibProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPTLibProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5118, slot: 0, byte_offset: 0, target_rva: 0x7DF30, target_id: Some("?QueryInterface@CPTLibUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTLibUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5118, slot: 1, byte_offset: 8, target_rva: 0x1A550, target_id: Some("?AddRef@CPTLibUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5118, slot: 2, byte_offset: 16, target_rva: 0x7E1F0, target_id: Some("?Release@CPTLibUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5130, slot: 0, byte_offset: 0, target_rva: 0x7DF00, target_id: Some("?QueryInterface@CPTCompTypeCompImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTCompTypeCompImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5130, slot: 1, byte_offset: 8, target_rva: 0x7C870, target_id: Some("?AddRef@CPTCompTypeCompImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompTypeCompImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5130, slot: 2, byte_offset: 16, target_rva: 0x7E1C0, target_id: Some("?Release@CPTCompTypeCompImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompTypeCompImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5130, slot: 3, byte_offset: 24, target_rva: 0x7E540, target_id: Some("?Bind@CPTCompTypeCompImpl@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z"), target_name: Some("public: virtual long __cdecl CPTCompTypeCompImpl::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5130, slot: 4, byte_offset: 32, target_rva: 0x7E890, target_id: Some("?BindType@CPTCompTypeCompImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CPTCompTypeCompImpl::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5158, slot: 0, byte_offset: 0, target_rva: 0x7EB70, target_id: Some("?QueryInterface@CPTCompProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTCompProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5158, slot: 1, byte_offset: 8, target_rva: 0x1A530, target_id: Some("?AddRef@CPTCompProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5158, slot: 2, byte_offset: 16, target_rva: 0x7EC40, target_id: Some("?Release@CPTCompProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5158, slot: 3, byte_offset: 24, target_rva: 0x7EAA0, target_id: Some("?Connect@CPTCompProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPTCompProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5158, slot: 4, byte_offset: 32, target_rva: 0x7C980, target_id: Some("?Disconnect@CPTCompProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPTCompProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5180, slot: 0, byte_offset: 0, target_rva: 0x7EB90, target_id: Some("?QueryInterface@CPTCompUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTCompUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5180, slot: 1, byte_offset: 8, target_rva: 0x1A550, target_id: Some("?AddRef@CPTCompUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5180, slot: 2, byte_offset: 16, target_rva: 0x7EC60, target_id: Some("?Release@CPTCompUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5198, slot: 0, byte_offset: 0, target_rva: 0x78CC0, target_id: Some("?QueryInterface@CPSupErrSupImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSupErrSupImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5198, slot: 1, byte_offset: 8, target_rva: 0x78810, target_id: Some("?AddRef@CPSupErrSupImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrSupImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5198, slot: 2, byte_offset: 16, target_rva: 0x78DD0, target_id: Some("?Release@CPSupErrSupImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrSupImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5198, slot: 3, byte_offset: 24, target_rva: 0x7EEC0, target_id: Some("?InterfaceSupportsErrorInfo@CPSupErrSupImpl@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl CPSupErrSupImpl::InterfaceSupportsErrorInfo(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA51B8, slot: 0, byte_offset: 0, target_rva: 0x7F010, target_id: Some("?QueryInterface@CPSupErrProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSupErrProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA51B8, slot: 1, byte_offset: 8, target_rva: 0x1A4D0, target_id: Some("?AddRef@CPSupErrProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA51B8, slot: 2, byte_offset: 16, target_rva: 0x7F0F0, target_id: Some("?Release@CPSupErrProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA51B8, slot: 3, byte_offset: 24, target_rva: 0x78950, target_id: Some("?Connect@CPSupErrProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPSupErrProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA51B8, slot: 4, byte_offset: 32, target_rva: 0x78A10, target_id: Some("?Disconnect@CPSupErrProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPSupErrProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA51E0, slot: 0, byte_offset: 0, target_rva: 0x7F030, target_id: Some("?QueryInterface@CPSupErrUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSupErrUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA51E0, slot: 1, byte_offset: 8, target_rva: 0x1A4F0, target_id: Some("?AddRef@CPSupErrUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA51E0, slot: 2, byte_offset: 16, target_rva: 0x7F110, target_id: Some("?Release@CPSupErrUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA51F8, slot: 0, byte_offset: 0, target_rva: 0x17F00, target_id: Some("?QueryInterface@CPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSFactory::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA51F8, slot: 1, byte_offset: 8, target_rva: 0x1A360, target_id: Some("?AddRef@CPSFactory@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSFactory::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA51F8, slot: 2, byte_offset: 16, target_rva: 0x1A410, target_id: Some("?Release@CPSFactory@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSFactory::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA51F8, slot: 3, byte_offset: 24, target_rva: 0x10B10, target_id: Some("?CreateProxy@CPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSFactory::CreateProxy(struct IUnknown *, struct _GUID const &, struct IRpcProxyBuffer * *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA51F8, slot: 4, byte_offset: 32, target_rva: 0x10F20, target_id: Some("?CreateStub@CPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPSFactory::CreateStub(struct _GUID const &, struct IUnknown *, struct IRpcStubBuffer * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5220, slot: 0, byte_offset: 0, target_rva: 0x850D0, target_id: Some("?QueryInterface@CDispWrapper@CDispStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDispStubWrapper::CDispWrapper::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5220, slot: 1, byte_offset: 8, target_rva: 0x1A360, target_id: Some("?AddRef@CDispWrapper@CDispStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDispStubWrapper::CDispWrapper::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA5220, slot: 2, byte_offset: 16, target_rva: 0x85130, target_id: Some("?Release@CDispWrapper@CDispStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDispStubWrapper::CDispWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 0, byte_offset: 0, target_rva: 0x98260, target_id: Some("?QueryInterface@CStreamOnBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 1, byte_offset: 8, target_rva: 0x1A5B0, target_id: Some("?AddRef@CStreamOnBuffer@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStreamOnBuffer::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 2, byte_offset: 16, target_rva: 0x98340, target_id: Some("?Release@CStreamOnBuffer@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStreamOnBuffer::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 3, byte_offset: 24, target_rva: 0x982C0, target_id: Some("?Read@CStreamOnBuffer@@UEAAJPEAXKPEAK@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Read(void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 4, byte_offset: 32, target_rva: 0x98580, target_id: Some("?Write@CStreamOnBuffer@@UEAAJPEBXKPEAK@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Write(void const *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 5, byte_offset: 40, target_rva: 0x984F0, target_id: Some("?Seek@CStreamOnBuffer@@UEAAJT_LARGE_INTEGER@@KPEAT_ULARGE_INTEGER@@@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Seek(union _LARGE_INTEGER, unsigned long, union _ULARGE_INTEGER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 6, byte_offset: 48, target_rva: 0x1A620, target_id: Some("?SetSize@CStreamOnBuffer@@UEAAJT_ULARGE_INTEGER@@@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::SetSize(union _ULARGE_INTEGER)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 7, byte_offset: 56, target_rva: 0x1A5F0, target_id: Some("?CopyTo@CStreamOnBuffer@@UEAAJPEAUIStream@@T_ULARGE_INTEGER@@PEAT3@2@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::CopyTo(struct IStream *, union _ULARGE_INTEGER, union _ULARGE_INTEGER *, union _ULARGE_INTEGER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 8, byte_offset: 64, target_rva: 0x1A5E0, target_id: Some("?Commit@CStreamOnBuffer@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Commit(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 9, byte_offset: 72, target_rva: 0x1A610, target_id: Some("?Revert@CStreamOnBuffer@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Revert(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 10, byte_offset: 80, target_rva: 0x1A600, target_id: Some("?LockRegion@CStreamOnBuffer@@UEAAJT_ULARGE_INTEGER@@0K@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::LockRegion(union _ULARGE_INTEGER, union _ULARGE_INTEGER, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 11, byte_offset: 88, target_rva: 0x1A640, target_id: Some("?UnlockRegion@CStreamOnBuffer@@UEAAJT_ULARGE_INTEGER@@0K@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::UnlockRegion(union _ULARGE_INTEGER, union _ULARGE_INTEGER, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 12, byte_offset: 96, target_rva: 0x1A630, target_id: Some("?Stat@CStreamOnBuffer@@UEAAJPEAUtagSTATSTG@@K@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Stat(struct tagSTATSTG *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 13, byte_offset: 104, target_rva: 0x1A5D0, target_id: Some("?Clone@CStreamOnBuffer@@UEAAJPEAPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Clone(struct IStream * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 14, byte_offset: 112, target_rva: 0x98190, target_id: Some("?Call@CStreamOnBuffer@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Call(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 15, byte_offset: 120, target_rva: 0x983A0, target_id: Some("?ResetBuffer@CStreamOnBuffer@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::ResetBuffer(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 16, byte_offset: 128, target_rva: 0x98420, target_id: Some("?ResizeBuffer@CStreamOnBuffer@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::ResizeBuffer(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9240, slot: 17, byte_offset: 136, target_rva: 0x984C0, target_id: Some("?RewindBuffer@CStreamOnBuffer@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::RewindBuffer(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9318, slot: 0, byte_offset: 0, target_rva: 0x98D70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0xA9318, slot: 1, byte_offset: 8, target_rva: 0x99670, target_id: Some("?what@exception@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9328, slot: 0, byte_offset: 0, target_rva: 0x99AA0, target_id: Some("?QueryInterface@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_CPCONTAINER::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9328, slot: 1, byte_offset: 8, target_rva: 0x19B10, target_id: Some("?AddRef@GEN_CPCONTAINER@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GEN_CPCONTAINER::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9328, slot: 2, byte_offset: 16, target_rva: 0x263F0, target_id: Some("?Release@GEN_CPCONTAINER@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GEN_CPCONTAINER::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9328, slot: 3, byte_offset: 24, target_rva: 0x997E0, target_id: Some("?EnumConnectionPoints@GEN_CPCONTAINER@@UEAAJPEAPEAUIEnumConnectionPoints@@@Z"), target_name: Some("public: virtual long __cdecl GEN_CPCONTAINER::EnumConnectionPoints(struct IEnumConnectionPoints * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0xA9328, slot: 4, byte_offset: 32, target_rva: 0x99820, target_id: Some("?FindConnectionPoint@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAUIConnectionPoint@@@Z"), target_name: Some("public: virtual long __cdecl GEN_CPCONTAINER::FindConnectionPoint(struct _GUID const &, struct IConnectionPoint * *)"), ambiguous: false, this_adjustment: None },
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

/// Slot 5: public: virtual long __cdecl FileLockBytesMemory::Flush(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn FileLockBytesMemory_vslot_5_Flush(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 9: public: virtual long __cdecl FileLockBytesMemory::Stat(struct tagSTATSTG *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn FileLockBytesMemory_vslot_9_Stat(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 5: public: virtual long __cdecl FileLockBytes::Flush(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn FileLockBytes_vslot_5_Flush(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 9: public: virtual long __cdecl FileLockBytes::Stat(struct tagSTATSTG *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn FileLockBytes_vslot_9_Stat(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 9: public: virtual unsigned short __cdecl DEFN_TYPEBIND::GetCbSizeVft(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DEFN_TYPEBIND_vslot_9_GetCbSizeVft(this: *mut c_void) -> u16 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u16 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 10: public: virtual long __cdecl DEFN_TYPEBIND::BindType(unsigned long, char *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DEFN_TYPEBIND_vslot_10_BindType(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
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

/// Slot 0: public: virtual long __cdecl STL_TYPEINFO::QueryInterface(struct _GUID const &, void * *)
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

/// Slot 3: public: virtual long __cdecl STL_TYPEINFO::GetTypeAttr(struct tagTYPEATTR * *)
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

/// Slot 4: public: virtual long __cdecl STL_TYPEINFO::GetTypeComp(struct ITypeComp * *)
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

/// Slot 5: public: virtual long __cdecl STL_TYPEINFO::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)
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

/// Slot 6: public: virtual long __cdecl STL_TYPEINFO::GetVarDesc(unsigned int, struct tagVARDESC * *)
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

/// Slot 7: public: virtual long __cdecl STL_TYPEINFO::GetNames(long, unsigned short * *, unsigned int, unsigned int *)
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

/// Slot 8: public: virtual long __cdecl STL_TYPEINFO::GetRefTypeOfImplType(unsigned int, unsigned long *)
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

/// Slot 9: public: virtual long __cdecl STL_TYPEINFO::GetImplTypeFlags(unsigned int, int *)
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

/// Slot 10: public: virtual long __cdecl STL_TYPEINFO::GetIDsOfNames(unsigned short * *, unsigned int, long *)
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

/// Slot 11: public: virtual long __cdecl STL_TYPEINFO::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)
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

/// Slot 12: public: virtual long __cdecl STL_TYPEINFO::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)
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

/// Slot 14: public: virtual long __cdecl STL_TYPEINFO::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)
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

/// Slot 16: public: virtual long __cdecl STL_TYPEINFO::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)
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

/// Slot 17: public: virtual long __cdecl STL_TYPEINFO::GetMops(long, unsigned short * *)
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

/// Slot 19: public: virtual void __cdecl STL_TYPEINFO::ReleaseTypeAttr(struct tagTYPEATTR *)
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

/// Slot 20: public: virtual void __cdecl STL_TYPEINFO::ReleaseFuncDesc(struct tagFUNCDESC *)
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

/// Slot 21: public: virtual void __cdecl STL_TYPEINFO::ReleaseVarDesc(struct tagVARDESC *)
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

/// Slot 33: public: virtual long __cdecl STL_TYPEINFO::SetFuncAndParamNames(unsigned int, char * *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_33_SetFuncAndParamNames(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 33) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 34: public: virtual long __cdecl STL_TYPEINFO::SetVarName(unsigned int, char *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_34_SetVarName(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 40: public: virtual void __cdecl STL_TYPEINFO::PrepareForDestruction(void)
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

/// Slot 3: public: virtual long __cdecl STL_TYPEINFO::SetGuid(struct _GUID const &)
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

/// Slot 4: public: virtual long __cdecl STL_TYPEINFO::SetTypeFlags(unsigned int)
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

/// Slot 5: public: virtual long __cdecl STL_TYPEINFO::SetDocString(unsigned short *)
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

/// Slot 6: public: virtual long __cdecl STL_TYPEINFO::SetHelpContext(unsigned long)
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

/// Slot 7: public: virtual long __cdecl STL_TYPEINFO::SetVersion(unsigned short, unsigned short)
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

/// Slot 8: public: virtual long __cdecl STL_TYPEINFO::AddRefTypeInfo(struct ITypeInfo *, unsigned long *)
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

/// Slot 9: public: virtual long __cdecl STL_TYPEINFO::AddFuncDesc(unsigned int, struct tagFUNCDESC *)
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

/// Slot 10: public: virtual long __cdecl STL_TYPEINFO::AddImplType(unsigned int, unsigned long)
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

/// Slot 11: public: virtual long __cdecl STL_TYPEINFO::SetImplTypeFlags(unsigned int, int)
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

/// Slot 12: public: virtual long __cdecl STL_TYPEINFO::SetAlignment(unsigned short)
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

/// Slot 13: public: virtual long __cdecl STL_TYPEINFO::SetSchema(unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_13_SetSchema(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 14: public: virtual long __cdecl STL_TYPEINFO::AddVarDesc(unsigned int, struct tagVARDESC *)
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

/// Slot 17: public: virtual long __cdecl STL_TYPEINFO::SetTypeDescAlias(struct tagTYPEDESC *)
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

/// Slot 18: public: virtual long __cdecl STL_TYPEINFO::DefineFuncAsDllEntry(unsigned int, unsigned short *, unsigned short *)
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

/// Slot 19: public: virtual long __cdecl STL_TYPEINFO::SetFuncDocString(unsigned int, unsigned short *)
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

/// Slot 20: public: virtual long __cdecl STL_TYPEINFO::SetVarDocString(unsigned int, unsigned short *)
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

/// Slot 21: public: virtual long __cdecl STL_TYPEINFO::SetFuncHelpContext(unsigned int, unsigned long)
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

/// Slot 22: public: virtual long __cdecl STL_TYPEINFO::SetVarHelpContext(unsigned int, unsigned long)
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

/// Slot 23: public: virtual long __cdecl STL_TYPEINFO::SetMops(unsigned int, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_23_SetMops(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 24: public: virtual long __cdecl STL_TYPEINFO::SetTypeIdldesc(struct tagIDLDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_24_SetTypeIdldesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 25: public: virtual long __cdecl STL_TYPEINFO::LayOut(void)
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

/// Slot 10: public: virtual long __cdecl DEFN_TYPEBIND::BindType(unsigned long, char *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYN_TYPEBIND_vslot_10_BindType(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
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
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 0) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 1: public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::__clone(class wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)> *) const
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_1_clone(this: *const c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 2: public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::__move(class wistd::__function::__base<bool __cdecl (void *, uint64_t, void *, uint64_t, unsigned int)> *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_2_move_(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 3: public: virtual void __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::destroy(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_3_destroy(this: *mut c_void) -> () {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> () = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 4: public: virtual bool __cdecl wistd::__function::__func<class <lambda_8db0ce862824541f40dfb767113f1e28>, bool __cdecl (void *, uint64_t, class <lambda_8db0ce862824541f40dfb767113f1e28>, void *, unsigned int)>::operator()(void * &&, uint64_t &&, void * &&, uint64_t &&, unsigned int &&)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn wistd____function____func_class__lambda_8db0ce862824541f40dfb767113f1e28___bool___cdecl__void____uint64_t__class__lambda_8db0ce862824541f40dfb767113f1e28___void____unsigned_int_vslot_4_operator(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> bool {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> bool = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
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

/// Slot 7: public: virtual long __cdecl GEN_CONNECTIONPOINT::EnumConnections(struct IEnumConnections * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GDTINFO_CP_vslot_7_EnumConnections(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 1: public: virtual unsigned long __cdecl CStubRecordInfoCF::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfoCF_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStubRecordInfoCF::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfoCF_vslot_2_Release(this: *mut c_void) -> u32 {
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

/// Slot 13: public: virtual long __cdecl CTypeInfo2::SetSchema(unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_13_SetSchema(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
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

/// Slot 23: public: virtual long __cdecl CTypeInfo2::SetMops(unsigned int, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_23_SetMops(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 24: public: virtual long __cdecl CTypeInfo2::SetTypeIdldesc(struct tagIDLDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo2_vslot_24_SetTypeIdldesc(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 9: public: virtual long __cdecl GTLibStream::Revert(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStream_vslot_9_Revert(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 12: public: virtual long __cdecl GTLibStream::Stat(struct tagSTATSTG *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStream_vslot_12_Stat(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 13: public: virtual long __cdecl GTLibStream::Clone(struct IStream * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStream_vslot_13_Clone(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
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

/// Slot 5: public: virtual long __cdecl GTLibStorage::CreateStorage(unsigned short const *, unsigned long, unsigned long, unsigned long, struct IStorage * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_5_CreateStorage(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4) }
}

/// Slot 6: public: virtual long __cdecl GTLibStorage::OpenStorage(unsigned short const *, struct IStorage *, unsigned long, unsigned short * *, unsigned long, struct IStorage * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_6_OpenStorage(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 7: public: virtual long __cdecl GTLibStorage::CopyTo(unsigned long, struct _GUID const *, unsigned short * *, struct IStorage *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_7_CopyTo(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 8: public: virtual long __cdecl GTLibStorage::MoveElementTo(unsigned short const *, struct IStorage *, unsigned short const *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_8_MoveElementTo(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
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

/// Slot 10: public: virtual long __cdecl GTLibStorage::Revert(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_10_Revert(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 11: public: virtual long __cdecl GTLibStorage::EnumElements(unsigned long, void *, unsigned long, struct IEnumSTATSTG * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_11_EnumElements(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
}

/// Slot 12: public: virtual long __cdecl GTLibStorage::DestroyElement(unsigned short const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_12_DestroyElement(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 13: public: virtual long __cdecl GTLibStorage::RenameElement(unsigned short const *, unsigned short const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_13_RenameElement(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 14: public: virtual long __cdecl GTLibStorage::SetElementTimes(unsigned short const *, struct _FILETIME const *, struct _FILETIME const *, struct _FILETIME const *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_14_SetElementTimes(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 14) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3) }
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

/// Slot 16: public: virtual long __cdecl GTLibStorage::SetStateBits(unsigned long, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GTLibStorage_vslot_16_SetStateBits(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 5: public: virtual unsigned short __cdecl GENPROJ_TYPEBIND::GetCbSize(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GENPROJ_TYPEBIND_vslot_5_GetCbSize(this: *mut c_void) -> u16 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u16 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 6: public: virtual unsigned short __cdecl GENPROJ_TYPEBIND::GetAlignment(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GENPROJ_TYPEBIND_vslot_6_GetAlignment(this: *mut c_void) -> u16 {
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

/// Slot 9: public: virtual unsigned short __cdecl DEFN_TYPEBIND::GetCbSizeVft(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GENPROJ_TYPEBIND_vslot_9_GetCbSizeVft(this: *mut c_void) -> u16 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u16 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 10: public: virtual long __cdecl DEFN_TYPEBIND::BindType(unsigned long, char *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GENPROJ_TYPEBIND_vslot_10_BindType(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 15: public: virtual int __cdecl GENPROJ_TYPEBIND::IsProtocol(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn GENPROJ_TYPEBIND_vslot_15_IsProtocol(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 15) }.expect("null object or vftable slot");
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
pub unsafe fn ICreateTypeInfo_vslot_3_SetGuid_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_4_SetTypeFlags_2(this: *mut c_void, p0: u32) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_5_SetDocString_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_6_SetHelpContext_2(this: *mut c_void, p0: u32) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_7_SetVersion_2(this: *mut c_void, p0: u16, p1: u16) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_8_AddRefTypeInfo_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_9_AddFuncDesc_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_10_AddImplType_2(this: *mut c_void, p0: u32, p1: u32) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_11_SetImplTypeFlags_2(this: *mut c_void, p0: u32, p1: i32) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_12_SetAlignment_2(this: *mut c_void, p0: u16) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u16) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 13: public: virtual long __cdecl GEN_DTINFO::SetSchema(unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_13_SetSchema_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 14: public: virtual long __cdecl GEN_DTINFO::AddVarDesc(unsigned int, struct tagVARDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_14_AddVarDesc_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_17_SetTypeDescAlias_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_18_DefineFuncAsDllEntry_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_19_SetFuncDocString_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_20_SetVarDocString_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_21_SetFuncHelpContext_2(this: *mut c_void, p0: u32, p1: u32) -> i32 {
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
pub unsafe fn ICreateTypeInfo_vslot_22_SetVarHelpContext_2(this: *mut c_void, p0: u32, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 22) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 23: public: virtual long __cdecl GEN_DTINFO::SetMops(unsigned int, unsigned short *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_23_SetMops_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 23) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 24: public: virtual long __cdecl GEN_DTINFO::SetTypeIdldesc(struct tagIDLDESC *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_24_SetTypeIdldesc_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 25: public: virtual long __cdecl GEN_DTINFO::LayOut(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn ICreateTypeInfo_vslot_25_LayOut_2(this: *mut c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_0_QueryInterface_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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

/// Slot 3: public: virtual long __cdecl GEN_DTINFO::GetTypeAttr(struct tagTYPEATTR * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_3_GetTypeAttr_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_4_GetTypeComp_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_5_GetFuncDesc_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_6_GetVarDesc_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_7_GetNames_2(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_8_GetRefTypeOfImplType_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_9_GetImplTypeFlags_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_10_GetIDsOfNames_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_11_Invoke_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_12_GetDocumentation_2(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_14_GetRefTypeInfo_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_16_CreateInstance_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_17_GetMops_2(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_18_GetContainingTypeLib_2(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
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
pub unsafe fn DYNTYPEINFO_vslot_19_ReleaseTypeAttr_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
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
pub unsafe fn DYNTYPEINFO_vslot_20_ReleaseFuncDesc_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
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
pub unsafe fn DYNTYPEINFO_vslot_21_ReleaseVarDesc_2(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> () {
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

/// Slot 24: public: virtual long __cdecl GEN_DTINFO::GetTypeFixups(class TYPEFIXUPS * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_24_GetTypeFixups(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 24) }.expect("null object or vftable slot");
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

/// Slot 27: public: virtual long __cdecl GEN_DTINFO::BeginDepIteration(struct TINODE * *, struct TINODE * * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_27_BeginDepIteration(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 27) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 31: public: virtual long __cdecl GEN_DTINFO::AllDepReady(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_31_AllDepReady(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 31) }.expect("null object or vftable slot");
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

/// Slot 33: public: virtual long __cdecl STL_TYPEINFO::SetFuncAndParamNames(unsigned int, char * *, unsigned int)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_33_SetFuncAndParamNames_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 33) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 34: public: virtual long __cdecl STL_TYPEINFO::SetVarName(unsigned int, char *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_34_SetVarName_2(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 34) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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

/// Slot 38: public: virtual long __cdecl GEN_DTINFO::GetEmbeddedTypeInfo(unsigned short *, class TYPEINFO * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn DYNTYPEINFO_vslot_38_GetEmbeddedTypeInfo(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 38) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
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
pub unsafe fn DYNTYPEINFO_vslot_40_PrepareForDestruction_2(this: *mut c_void) -> () {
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
pub unsafe fn DYNTYPEINFO_vslot_41_abi_equivalent_2(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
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

/// Slot 4: public: virtual long __cdecl CDispTypeInfo::GetTypeComp(struct ITypeComp * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_4_GetTypeComp(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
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

/// Slot 9: public: virtual long __cdecl CDispTypeInfo::GetImplTypeFlags(unsigned int, int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_9_GetImplTypeFlags(this: *mut c_void, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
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

/// Slot 16: public: virtual long __cdecl CDispTypeInfo::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_16_CreateInstance(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 16) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 17: public: virtual long __cdecl CDispTypeInfo::GetMops(long, unsigned short * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_17_GetMops(this: *mut c_void, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 17) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, i32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 18: public: virtual long __cdecl CDispTypeInfo::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CDispTypeInfo_vslot_18_GetContainingTypeLib(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 18) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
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

/// Slot 1: public: virtual unsigned long __cdecl CStubRecordInfo::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfo_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CStubRecordInfo::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfo_vslot_2_Release(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 2) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 3: public: virtual long __cdecl CStubRecordInfo::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfo_vslot_3_GetUnmarshalClass(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 3) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 4: public: virtual long __cdecl CStubRecordInfo::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfo_vslot_4_GetMarshalSizeMax(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 4) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
}

/// Slot 5: public: virtual long __cdecl CStubRecordInfo::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfo_vslot_5_MarshalInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 5) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5) }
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

/// Slot 7: public: virtual long __cdecl CStubRecordInfo::ReleaseMarshalData(struct IStream *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfo_vslot_7_ReleaseMarshalData(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl CStubRecordInfo::DisconnectObject(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStubRecordInfo_vslot_8_DisconnectObject(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 6: public: virtual long __cdecl CRecordInfo::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IMarshal_vslot_6_UnmarshalInterface(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 6) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 7: public: virtual long __cdecl CRecordInfo::ReleaseMarshalData(struct IStream *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IMarshal_vslot_7_ReleaseMarshalData(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 7) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 8: public: virtual long __cdecl CRecordInfo::DisconnectObject(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn IMarshal_vslot_8_DisconnectObject(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 10: public: virtual long __cdecl CPTITypeInfoImpl::GetIDsOfNames(unsigned short * *, unsigned int, long *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_10_GetIDsOfNames(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 10) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2) }
}

/// Slot 11: public: virtual long __cdecl CPTITypeInfoImpl::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPTITypeInfoImpl_vslot_11_Invoke(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 11) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1, p2, p3, p4, p5, p6) }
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

/// Slot 1: public: virtual unsigned long __cdecl CPSFactory::AddRef(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSFactory_vslot_1_AddRef(this: *mut c_void) -> u32 {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> u32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 2: public: virtual unsigned long __cdecl CPSFactory::Release(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CPSFactory_vslot_2_Release(this: *mut c_void) -> u32 {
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

/// Slot 8: public: virtual long __cdecl CStreamOnBuffer::Commit(unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStreamOnBuffer_vslot_8_Commit(this: *mut c_void, p0: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 8) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
}

/// Slot 9: public: virtual long __cdecl CStreamOnBuffer::Revert(void)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStreamOnBuffer_vslot_9_Revert(this: *mut c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 9) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
}

/// Slot 12: public: virtual long __cdecl CStreamOnBuffer::Stat(struct tagSTATSTG *, unsigned long)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStreamOnBuffer_vslot_12_Stat(this: *mut c_void, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 12) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void, u32) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0, p1) }
}

/// Slot 13: public: virtual long __cdecl CStreamOnBuffer::Clone(struct IStream * *)
/// Identity ambiguity: false; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn CStreamOnBuffer_vslot_13_Clone(this: *mut c_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let target = unsafe { raw_object_slot(this.cast(), 13) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*mut c_void, *mut ::core::ffi::c_void) -> i32 = unsafe { core::mem::transmute(target) };
    unsafe { function(this, p0) }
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

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__bad_array_new_length_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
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
pub unsafe fn std__bad_array_new_length_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
    let target = unsafe { raw_object_slot(this.cast(), 1) }.expect("null object or vftable slot");
    let function: unsafe extern "C" fn(*const c_void) -> *mut ::core::ffi::c_void = unsafe { core::mem::transmute(target) };
    unsafe { function(this) }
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
