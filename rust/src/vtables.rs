//! Evidence-labelled vftable metadata and raw slot access.
//! Slot calls remain the consumer's responsibility until a signature is unique.

use core::ffi::c_void;

#[derive(Clone, Copy, Debug)]
pub struct VTableInfo { pub name: &'static str, pub rva: u32, pub first_slot: usize, pub slot_count: usize, pub confidence: &'static str }

#[derive(Clone, Copy, Debug)]
pub struct VTableSlot { pub table_rva: u32, pub slot: u32, pub byte_offset: u32, pub target_rva: u32, pub target_id: Option<&'static str>, pub target_name: Option<&'static str>, pub ambiguous: bool, pub this_adjustment: Option<i32> }

pub static VTABLES: &[VTableInfo] = &[
    VTableInfo { name: "const FileLockBytesMemory::`vftable'", rva: 0x88098, first_slot: 0, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CTypeLib2::`vftable'{for `ITypeLib2'}", rva: 0x880E8, first_slot: 10, slot_count: 17, confidence: "likely" },
    VTableInfo { name: "const CTypeLib2::`vftable'{for `ICreateTypeLib2'}", rva: 0x88170, first_slot: 27, slot_count: 17, confidence: "likely" },
    VTableInfo { name: "const CTypeLib2::`vftable'{for `ITypeComp'}", rva: 0x881F8, first_slot: 44, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CProxyWrapper::`vftable'", rva: 0x88240, first_slot: 49, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CStubWrapper::`vftable'", rva: 0x88268, first_slot: 54, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const CUnivStubWrapper::`vftable'", rva: 0x882C0, first_slot: 65, slot_count: 11, confidence: "likely" },
    VTableInfo { name: "const type_info::`vftable'", rva: 0x88AB0, first_slot: 76, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const DEFN_TYPEBIND::`vftable'", rva: 0x88AD8, first_slot: 77, slot_count: 15, confidence: "likely" },
    VTableInfo { name: "const DOCFILE_STREAM::`vftable'", rva: 0x88B50, first_slot: 92, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const STL_TYPEINFO::`vftable'{for `DYNTYPEINFO'}", rva: 0x88B80, first_slot: 98, slot_count: 42, confidence: "likely" },
    VTableInfo { name: "const STL_TYPEINFO::`vftable'{for `ICreateTypeInfo'}", rva: 0x88CD0, first_slot: 140, slot_count: 26, confidence: "likely" },
    VTableInfo { name: "const CDefnTypeComp::`vftable'", rva: 0x88DA0, first_slot: 166, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const DYN_TYPEBIND::`vftable'", rva: 0x88DD0, first_slot: 172, slot_count: 15, confidence: "likely" },
    VTableInfo { name: "const DYN_BINDNAME_TABLE::`vftable'", rva: 0x88E48, first_slot: 187, slot_count: 1, confidence: "likely" },
    VTableInfo { name: "const CStubUniv::`vftable'{for `IReleaseMarshalBuffers'}", rva: 0x88E50, first_slot: 188, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CStubUniv::`vftable'{for `IRpcStubBuffer'}", rva: 0x88E70, first_slot: 192, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubDisp::`vftable'", rva: 0x88EC0, first_slot: 202, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubEnumVARIANT::`vftable'", rva: 0x88F10, first_slot: 212, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubTypeInfo::`vftable'", rva: 0x88F60, first_slot: 222, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubTypeLib::`vftable'", rva: 0x88FB0, first_slot: 232, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubTypeComp::`vftable'", rva: 0x89000, first_slot: 242, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const CStubSupportErrorInfo::`vftable'", rva: 0x89050, first_slot: 252, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const std::exception::`vftable'", rva: 0x890A0, first_slot: 262, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const GDTINFO_CP::`vftable'", rva: 0x890B0, first_slot: 264, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CTypeInfo2::`vftable'{for `ICreateTypeInfo2'}", rva: 0x8E1C0, first_slot: 272, slot_count: 41, confidence: "likely" },
    VTableInfo { name: "const CTypeInfo2::`vftable'{for `ITypeInfo2'}", rva: 0x8E308, first_slot: 313, slot_count: 37, confidence: "likely" },
    VTableInfo { name: "const CTypeInfo2::`vftable'{for `ITypeComp'}", rva: 0x8E430, first_slot: 350, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const GenericTypeLibOLE::`vftable'{for `ICreateTypeLib'}", rva: 0x8E458, first_slot: 355, slot_count: 13, confidence: "likely" },
    VTableInfo { name: "const GenericTypeLibOLE::`vftable'{for `ITypeLib'}", rva: 0x8E4C0, first_slot: 368, slot_count: 16, confidence: "likely" },
    VTableInfo { name: "const GTLibStream::`vftable'", rva: 0x8E540, first_slot: 384, slot_count: 14, confidence: "likely" },
    VTableInfo { name: "const GTLibStorage::`vftable'", rva: 0x8E5B0, first_slot: 398, slot_count: 18, confidence: "likely" },
    VTableInfo { name: "const FileLockBytes::`vftable'", rva: 0x8E640, first_slot: 416, slot_count: 10, confidence: "likely" },
    VTableInfo { name: "const GENPROJ_TYPEBIND::`vftable'", rva: 0x8E690, first_slot: 426, slot_count: 16, confidence: "likely" },
    VTableInfo { name: "const STREAM::`vftable'", rva: 0x8E710, first_slot: 442, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const DYN_TYPEROOT::`vftable'", rva: 0x8E740, first_slot: 448, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const GEN_DTINFO::`vftable'{for `ICreateTypeInfo'}", rva: 0x8E780, first_slot: 456, slot_count: 26, confidence: "likely" },
    VTableInfo { name: "const GEN_DTINFO::`vftable'{for `DYNTYPEINFO'}", rva: 0x8E850, first_slot: 482, slot_count: 44, confidence: "likely" },
    VTableInfo { name: "const DYN_TYPEMEMBERS::`vftable'", rva: 0x8E9B0, first_slot: 526, slot_count: 6, confidence: "likely" },
    VTableInfo { name: "const CDispTypeInfo::`vftable'", rva: 0x8E9E0, first_slot: 532, slot_count: 22, confidence: "likely" },
    VTableInfo { name: "const CStdDispUnkImpl::`vftable'", rva: 0x8EA90, first_slot: 554, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CStdDisp::`vftable'", rva: 0x8EAA8, first_slot: 557, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const COleAutomationPSFactory::`vftable'", rva: 0x8EAE0, first_slot: 564, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CStubRecordInfoCF::`vftable'", rva: 0x8EB08, first_slot: 569, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CStubRecordInfo::`vftable'", rva: 0x8EB30, first_slot: 574, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CRecordInfo::`vftable'{for `ITypeMarshal'}", rva: 0x8EB78, first_slot: 583, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const CRecordInfo::`vftable'{for `ITypeChangeEvents'}", rva: 0x8EBB0, first_slot: 590, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CRecordInfo::`vftable'{for `IMarshal'}", rva: 0x8EBD8, first_slot: 595, slot_count: 9, confidence: "likely" },
    VTableInfo { name: "const CRecordInfo::`vftable'{for `IRecordInfo'}", rva: 0x8EC20, first_slot: 604, slot_count: 32, confidence: "likely" },
    VTableInfo { name: "const CProxUniv::CPriv::`vftable'{for `IReleaseMarshalBuffers'}", rva: 0x8ED20, first_slot: 636, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CProxUniv::CPriv::`vftable'{for `IRpcProxyBuffer'}", rva: 0x8ED40, first_slot: 640, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPDDispImpl::`vftable'", rva: 0x8ED68, first_slot: 645, slot_count: 8, confidence: "likely" },
    VTableInfo { name: "const CPDProxImpl::`vftable'", rva: 0x8EDA8, first_slot: 653, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPDUnkImpl::`vftable'", rva: 0x8EDD0, first_slot: 658, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPEVEnumVARIANTImpl::`vftable'", rva: 0x8EDE8, first_slot: 661, slot_count: 7, confidence: "likely" },
    VTableInfo { name: "const CPEVProxImpl::`vftable'", rva: 0x8EE20, first_slot: 668, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPEVUnkImpl::`vftable'", rva: 0x8EE48, first_slot: 673, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPTITypeInfoImpl::`vftable'", rva: 0x8EE60, first_slot: 676, slot_count: 38, confidence: "likely" },
    VTableInfo { name: "const CPTIProxImpl::`vftable'", rva: 0x8EF90, first_slot: 714, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPTIUnkImpl::`vftable'", rva: 0x8EFB8, first_slot: 719, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPTLibTypeLibImpl::`vftable'", rva: 0x8EFD0, first_slot: 722, slot_count: 18, confidence: "likely" },
    VTableInfo { name: "const CPTLibProxImpl::`vftable'", rva: 0x8F060, first_slot: 740, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPTLibUnkImpl::`vftable'", rva: 0x8F088, first_slot: 745, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPTCompTypeCompImpl::`vftable'", rva: 0x8F0A0, first_slot: 748, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPTCompProxImpl::`vftable'", rva: 0x8F0C8, first_slot: 753, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPTCompUnkImpl::`vftable'", rva: 0x8F0F0, first_slot: 758, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPSupErrSupImpl::`vftable'", rva: 0x8F108, first_slot: 761, slot_count: 4, confidence: "likely" },
    VTableInfo { name: "const CPSupErrProxImpl::`vftable'", rva: 0x8F128, first_slot: 765, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CPSupErrUnkImpl::`vftable'", rva: 0x8F150, first_slot: 770, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CPSFactory::`vftable'", rva: 0x8F168, first_slot: 773, slot_count: 5, confidence: "likely" },
    VTableInfo { name: "const CDispStubWrapper::CDispWrapper::`vftable'", rva: 0x8F190, first_slot: 778, slot_count: 3, confidence: "likely" },
    VTableInfo { name: "const CDispStubWrapper::`vftable'", rva: 0x8F1A8, first_slot: 781, slot_count: 512, confidence: "likely" },
    VTableInfo { name: "const CStreamOnBuffer::`vftable'", rva: 0x93200, first_slot: 1293, slot_count: 18, confidence: "likely" },
    VTableInfo { name: "const std::bad_alloc::`vftable'", rva: 0x932D8, first_slot: 1311, slot_count: 2, confidence: "likely" },
    VTableInfo { name: "const GEN_CPCONTAINER::`vftable'", rva: 0x932E8, first_slot: 1313, slot_count: 5, confidence: "likely" },
];

pub static VTABLE_SLOTS: &[VTableSlot] = &[
    VTableSlot { table_rva: 0x88098, slot: 0, byte_offset: 0, target_rva: 0x37CE0, target_id: Some("?QueryInterface@FileLockBytesMemory@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl FileLockBytesMemory::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88098, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: Some("?AddRef@FileLockBytesMemory@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl FileLockBytesMemory::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88098, slot: 2, byte_offset: 16, target_rva: 0x6BE0, target_id: Some("?Release@FileLockBytesMemory@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl FileLockBytesMemory::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88098, slot: 3, byte_offset: 24, target_rva: 0x6B80, target_id: Some("?ReadAt@FileLockBytesMemory@@UEAAJT_ULARGE_INTEGER@@PEAXKPEAK@Z"), target_name: Some("public: virtual long __cdecl FileLockBytesMemory::ReadAt(union _ULARGE_INTEGER, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88098, slot: 4, byte_offset: 32, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88098, slot: 5, byte_offset: 40, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88098, slot: 6, byte_offset: 48, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88098, slot: 7, byte_offset: 56, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88098, slot: 8, byte_offset: 64, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88098, slot: 9, byte_offset: 72, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 0, byte_offset: 0, target_rva: 0x1B570, target_id: Some("?QueryInterface@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 1, byte_offset: 8, target_rva: 0x5210, target_id: Some("?AddRef@CTypeLib2@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CTypeLib2::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 2, byte_offset: 16, target_rva: 0x5160, target_id: Some("?Release@CTypeLib2@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CTypeLib2::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 3, byte_offset: 24, target_rva: 0x17970, target_id: Some("?GetTypeInfoCount@CTypeLib2@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CTypeLib2::GetTypeInfoCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 4, byte_offset: 32, target_rva: 0x5100, target_id: Some("?GetTypeInfo@CTypeLib2@@UEAAJIPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetTypeInfo(unsigned int, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 5, byte_offset: 40, target_rva: 0x50C0, target_id: Some("?GetTypeInfoType@CTypeLib2@@UEAAJIPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetTypeInfoType(unsigned int, enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 6, byte_offset: 48, target_rva: 0x4FE0, target_id: Some("?GetTypeInfoOfGuid@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetTypeInfoOfGuid(struct _GUID const &, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 7, byte_offset: 56, target_rva: 0x4F10, target_id: Some("?GetLibAttr@CTypeLib2@@UEAAJPEAPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetLibAttr(struct tagTLIBATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 8, byte_offset: 64, target_rva: 0x50190, target_id: Some("?GetTypeComp@CTypeLib2@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 9, byte_offset: 72, target_rva: 0x4FF80, target_id: Some("?GetDocumentation@CTypeLib2@@UEAAJHPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 10, byte_offset: 80, target_rva: 0x501C0, target_id: Some("?IsName@CTypeLib2@@UEAAJPEAGKPEAH@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::IsName(unsigned short *, unsigned long, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 11, byte_offset: 88, target_rva: 0x4F8A0, target_id: Some("?FindName@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::FindName(unsigned short *, unsigned long, struct ITypeInfo * *, long *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 12, byte_offset: 96, target_rva: 0x4ED0, target_id: Some("?ReleaseTLibAttr@CTypeLib2@@UEAAXPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual void __cdecl CTypeLib2::ReleaseTLibAttr(struct tagTLIBATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 13, byte_offset: 104, target_rva: 0x4FAF0, target_id: Some("?GetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 14, byte_offset: 112, target_rva: 0x50170, target_id: Some("?GetLibStatistics@CTypeLib2@@UEAAJPEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetLibStatistics(unsigned long *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 15, byte_offset: 120, target_rva: 0x4FB30, target_id: Some("?GetDocumentation2@CTypeLib2@@UEAAJHKPEAPEAGPEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetDocumentation2(int, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x880E8, slot: 16, byte_offset: 128, target_rva: 0x4FAC0, target_id: Some("?GetAllCustData@CTypeLib2@@UEAAJPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::GetAllCustData(struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 0, byte_offset: 0, target_rva: 0x20120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 1, byte_offset: 8, target_rva: 0x20100, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 2, byte_offset: 16, target_rva: 0x20140, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 3, byte_offset: 24, target_rva: 0x1A590, target_id: Some("?CreateTypeInfo@CTypeLib2@@UEAAJPEAGW4tagTYPEKIND@@PEAPEAUICreateTypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::CreateTypeInfo(unsigned short *, enum tagTYPEKIND, struct ICreateTypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 4, byte_offset: 32, target_rva: 0x1A550, target_id: Some("?SetName@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 5, byte_offset: 40, target_rva: 0x1A4D0, target_id: Some("?SetVersion@CTypeLib2@@UEAAJGG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetVersion(unsigned short, unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 6, byte_offset: 48, target_rva: 0x1A480, target_id: Some("?SetGuid@CTypeLib2@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetGuid(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 7, byte_offset: 56, target_rva: 0x1A460, target_id: Some("?SetDocString@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetDocString(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 8, byte_offset: 64, target_rva: 0x509A0, target_id: Some("?SetHelpFileName@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetHelpFileName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 9, byte_offset: 72, target_rva: 0x17990, target_id: Some("?SetHelpContext@CTypeLib2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetHelpContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 10, byte_offset: 80, target_rva: 0x1A3F0, target_id: Some("?SetLcid@CTypeLib2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetLcid(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 11, byte_offset: 88, target_rva: 0x1A3D0, target_id: Some("?SetLibFlags@CTypeLib2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetLibFlags(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 12, byte_offset: 96, target_rva: 0x503A0, target_id: Some("?SaveAllChanges@CTypeLib2@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CTypeLib2::SaveAllChanges(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 13, byte_offset: 104, target_rva: 0x4F540, target_id: Some("?DeleteTypeInfo@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::DeleteTypeInfo(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 14, byte_offset: 112, target_rva: 0x50990, target_id: Some("?SetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 15, byte_offset: 120, target_rva: 0x17980, target_id: Some("?SetHelpStringContext@CTypeLib2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetHelpStringContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88170, slot: 16, byte_offset: 128, target_rva: 0x509B0, target_id: Some("?SetHelpStringDll@CTypeLib2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::SetHelpStringDll(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x881F8, slot: 0, byte_offset: 0, target_rva: 0x20130, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x881F8, slot: 1, byte_offset: 8, target_rva: 0x20110, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x881F8, slot: 2, byte_offset: 16, target_rva: 0x20150, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x881F8, slot: 3, byte_offset: 24, target_rva: 0x4EF60, target_id: Some("?Bind@CTypeLib2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x881F8, slot: 4, byte_offset: 32, target_rva: 0x4F450, target_id: Some("?BindType@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CTypeLib2::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88240, slot: 0, byte_offset: 0, target_rva: 0xFA20, target_id: Some("?QueryInterface@CProxyWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CProxyWrapper::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88240, slot: 1, byte_offset: 8, target_rva: 0x17B90, target_id: Some("?AddRef@CProxyWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CProxyWrapper::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88240, slot: 2, byte_offset: 16, target_rva: 0xF9A0, target_id: Some("?Release@CProxyWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CProxyWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88240, slot: 3, byte_offset: 24, target_rva: 0xF8E0, target_id: Some("?Connect@CProxyWrapper@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CProxyWrapper::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88240, slot: 4, byte_offset: 32, target_rva: 0xF890, target_id: Some("?Disconnect@CProxyWrapper@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CProxyWrapper::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88268, slot: 0, byte_offset: 0, target_rva: 0x107B0, target_id: Some("?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88268, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: Some("?AddRef@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88268, slot: 2, byte_offset: 16, target_rva: 0x106B0, target_id: Some("?Release@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88268, slot: 3, byte_offset: 24, target_rva: 0x10750, target_id: Some("?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88268, slot: 4, byte_offset: 32, target_rva: 0x10700, target_id: Some("?Disconnect@CStubWrapper@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubWrapper::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88268, slot: 5, byte_offset: 40, target_rva: 0x1700, target_id: Some("?Invoke@CStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88268, slot: 6, byte_offset: 48, target_rva: 0x75320, target_id: Some("?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubWrapper::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88268, slot: 7, byte_offset: 56, target_rva: 0x75130, target_id: Some("?CountRefs@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88268, slot: 8, byte_offset: 64, target_rva: 0x75190, target_id: Some("?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88268, slot: 9, byte_offset: 72, target_rva: 0x751C0, target_id: Some("?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubWrapper::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88268, slot: 10, byte_offset: 80, target_rva: 0x10860, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x882C0, slot: 0, byte_offset: 0, target_rva: 0x107B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x882C0, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x882C0, slot: 2, byte_offset: 16, target_rva: 0x106B0, target_id: Some("?Release@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x882C0, slot: 3, byte_offset: 24, target_rva: 0x10750, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x882C0, slot: 4, byte_offset: 32, target_rva: 0x10700, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x882C0, slot: 5, byte_offset: 40, target_rva: 0x110E0, target_id: Some("?Invoke@CUnivStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CUnivStubWrapper::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x882C0, slot: 6, byte_offset: 48, target_rva: 0x75320, target_id: Some("?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubWrapper::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x882C0, slot: 7, byte_offset: 56, target_rva: 0x75130, target_id: Some("?CountRefs@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x882C0, slot: 8, byte_offset: 64, target_rva: 0x75190, target_id: Some("?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x882C0, slot: 9, byte_offset: 72, target_rva: 0x751C0, target_id: Some("?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubWrapper::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x882C0, slot: 10, byte_offset: 80, target_rva: 0x10860, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88AB0, slot: 0, byte_offset: 0, target_rva: 0x1EEC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 0, byte_offset: 0, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 1, byte_offset: 8, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 2, byte_offset: 16, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 3, byte_offset: 24, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 4, byte_offset: 32, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 5, byte_offset: 40, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 6, byte_offset: 48, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 7, byte_offset: 56, target_rva: 0x45290, target_id: Some("?QueryProtocol@DEFN_TYPEBIND@@UEAAPEAXPEBG@Z"), target_name: Some("public: virtual void * __cdecl DEFN_TYPEBIND::QueryProtocol(unsigned short const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 8, byte_offset: 64, target_rva: 0x17CC0, target_id: Some("?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DEFN_TYPEBIND::GetOPvft(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 9, byte_offset: 72, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 10, byte_offset: 80, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 11, byte_offset: 88, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 12, byte_offset: 96, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 13, byte_offset: 104, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88AD8, slot: 14, byte_offset: 112, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B50, slot: 0, byte_offset: 0, target_rva: 0x3B4D0, target_id: Some("?Read@DOCFILE_STREAM@@UEAAJPEAXK@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::Read(void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88B50, slot: 1, byte_offset: 8, target_rva: 0x179A0, target_id: Some("?ReadTextLine@DOCFILE_STREAM@@UEAAJPEADI@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::ReadTextLine(char *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88B50, slot: 2, byte_offset: 16, target_rva: 0x3B720, target_id: Some("?Write@DOCFILE_STREAM@@UEAAJPEBXK@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::Write(void const *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88B50, slot: 3, byte_offset: 24, target_rva: 0x3B290, target_id: Some("?GetPos@DOCFILE_STREAM@@UEAAJPEAJ@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::GetPos(long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88B50, slot: 4, byte_offset: 32, target_rva: 0x3B6A0, target_id: Some("?SetPos@DOCFILE_STREAM@@UEAAJJ@Z"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::SetPos(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88B50, slot: 5, byte_offset: 40, target_rva: 0x3B5C0, target_id: Some("?Release@DOCFILE_STREAM@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DOCFILE_STREAM::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 0, byte_offset: 0, target_rva: 0x3FA00, target_id: Some("?QueryInterface@STL_TYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 1, byte_offset: 8, target_rva: 0x3F960, target_id: Some("?AddRef@STL_TYPEINFO@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl STL_TYPEINFO::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 2, byte_offset: 16, target_rva: 0x3FB20, target_id: Some("?Release@STL_TYPEINFO@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl STL_TYPEINFO::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 3, byte_offset: 24, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 4, byte_offset: 32, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 5, byte_offset: 40, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 6, byte_offset: 48, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 7, byte_offset: 56, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 8, byte_offset: 64, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 9, byte_offset: 72, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 10, byte_offset: 80, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 11, byte_offset: 88, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 12, byte_offset: 96, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 13, byte_offset: 104, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 14, byte_offset: 112, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 15, byte_offset: 120, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 16, byte_offset: 128, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 17, byte_offset: 136, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 18, byte_offset: 144, target_rva: 0x3F9A0, target_id: Some("?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 19, byte_offset: 152, target_rva: 0x179D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 20, byte_offset: 160, target_rva: 0x179D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 21, byte_offset: 168, target_rva: 0x179D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 22, byte_offset: 176, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 23, byte_offset: 184, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 24, byte_offset: 192, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 25, byte_offset: 200, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 26, byte_offset: 208, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 27, byte_offset: 216, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 28, byte_offset: 224, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 29, byte_offset: 232, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 30, byte_offset: 240, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 31, byte_offset: 248, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 32, byte_offset: 256, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 33, byte_offset: 264, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 34, byte_offset: 272, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 35, byte_offset: 280, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 36, byte_offset: 288, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 37, byte_offset: 296, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 38, byte_offset: 304, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 39, byte_offset: 312, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 40, byte_offset: 320, target_rva: 0x179D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88B80, slot: 41, byte_offset: 328, target_rva: 0x3B960, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 0, byte_offset: 0, target_rva: 0x200E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 1, byte_offset: 8, target_rva: 0x200C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 2, byte_offset: 16, target_rva: 0x200F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 3, byte_offset: 24, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 4, byte_offset: 32, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 5, byte_offset: 40, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 6, byte_offset: 48, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 7, byte_offset: 56, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 8, byte_offset: 64, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 9, byte_offset: 72, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 10, byte_offset: 80, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 11, byte_offset: 88, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 12, byte_offset: 96, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 13, byte_offset: 104, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 14, byte_offset: 112, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 15, byte_offset: 120, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 16, byte_offset: 128, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 17, byte_offset: 136, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 18, byte_offset: 144, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 19, byte_offset: 152, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 20, byte_offset: 160, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 21, byte_offset: 168, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 22, byte_offset: 176, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 23, byte_offset: 184, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 24, byte_offset: 192, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88CD0, slot: 25, byte_offset: 200, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88DA0, slot: 0, byte_offset: 0, target_rva: 0x402B0, target_id: Some("?QueryInterface@CDefnTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDefnTypeComp::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DA0, slot: 1, byte_offset: 8, target_rva: 0x17960, target_id: Some("?AddRef@CDefnTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDefnTypeComp::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DA0, slot: 2, byte_offset: 16, target_rva: 0x403E0, target_id: Some("?Release@CDefnTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDefnTypeComp::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DA0, slot: 3, byte_offset: 24, target_rva: 0x3FD00, target_id: Some("?Bind@CDefnTypeComp@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z"), target_name: Some("public: virtual long __cdecl CDefnTypeComp::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DA0, slot: 4, byte_offset: 32, target_rva: 0x40050, target_id: Some("?BindType@CDefnTypeComp@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CDefnTypeComp::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DA0, slot: 5, byte_offset: 40, target_rva: 0x3FCB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 0, byte_offset: 0, target_rva: 0x40C30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 1, byte_offset: 8, target_rva: 0x41600, target_id: Some("?Release@DYN_TYPEBIND@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl DYN_TYPEBIND::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 2, byte_offset: 16, target_rva: 0x40CA0, target_id: Some("?AddRef@DYN_TYPEBIND@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl DYN_TYPEBIND::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 3, byte_offset: 24, target_rva: 0x413E0, target_id: Some("?GetTypeInfo@DYN_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z"), target_name: Some("public: virtual long __cdecl DYN_TYPEBIND::GetTypeInfo(class TYPEINFO * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 4, byte_offset: 32, target_rva: 0x17C80, target_id: Some("?GetTypeKind@DYN_TYPEBIND@@UEAA?AW4tagTYPEKIND@@XZ"), target_name: Some("public: virtual enum tagTYPEKIND __cdecl DYN_TYPEBIND::GetTypeKind(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 5, byte_offset: 40, target_rva: 0x17C60, target_id: Some("?GetCbSize@DYN_TYPEBIND@@UEAAGXZ"), target_name: Some("public: virtual unsigned short __cdecl DYN_TYPEBIND::GetCbSize(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 6, byte_offset: 48, target_rva: 0x17C50, target_id: Some("?GetAlignment@DYN_TYPEBIND@@UEAAGXZ"), target_name: Some("public: virtual unsigned short __cdecl DYN_TYPEBIND::GetAlignment(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 7, byte_offset: 56, target_rva: 0x41480, target_id: Some("?QueryProtocol@DYN_TYPEBIND@@UEAAPEAXPEBG@Z"), target_name: Some("public: virtual void * __cdecl DYN_TYPEBIND::QueryProtocol(unsigned short const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 8, byte_offset: 64, target_rva: 0x17C40, target_id: Some("?GetOPvft@DYN_TYPEBIND@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DYN_TYPEBIND::GetOPvft(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 9, byte_offset: 72, target_rva: 0x17C70, target_id: Some("?GetCbSizeVft@DYN_TYPEBIND@@UEAAGXZ"), target_name: Some("public: virtual unsigned short __cdecl DYN_TYPEBIND::GetCbSizeVft(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 10, byte_offset: 80, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 11, byte_offset: 88, target_rva: 0x41050, target_id: Some("?BindDefnStr@DYN_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl DYN_TYPEBIND::BindDefnStr(char *, unsigned int, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 12, byte_offset: 96, target_rva: 0x41310, target_id: Some("?BindTypeDefnStr@DYN_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl DYN_TYPEBIND::BindTypeDefnStr(char *, unsigned int, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 13, byte_offset: 104, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88DD0, slot: 14, byte_offset: 112, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88E48, slot: 0, byte_offset: 0, target_rva: 0x49DE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88E50, slot: 0, byte_offset: 0, target_rva: 0x20280, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88E50, slot: 1, byte_offset: 8, target_rva: 0x20260, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88E50, slot: 2, byte_offset: 16, target_rva: 0x202A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x88E50, slot: 3, byte_offset: 24, target_rva: 0x68150, target_id: Some("?ReleaseMarshalBuffer@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::ReleaseMarshalBuffer(struct tagRPCOLEMESSAGE *, unsigned long, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88E70, slot: 0, byte_offset: 0, target_rva: 0x67EE0, target_id: Some("?QueryInterface@CStubUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88E70, slot: 1, byte_offset: 8, target_rva: 0x17960, target_id: Some("?AddRef@CStubUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubUniv::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88E70, slot: 2, byte_offset: 16, target_rva: 0x67FA0, target_id: Some("?Release@CStubUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubUniv::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88E70, slot: 3, byte_offset: 24, target_rva: 0x67010, target_id: Some("?Connect@CStubUniv@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88E70, slot: 4, byte_offset: 32, target_rva: 0x67330, target_id: Some("?Disconnect@CStubUniv@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubUniv::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88E70, slot: 5, byte_offset: 40, target_rva: 0x679A0, target_id: Some("?Invoke@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88E70, slot: 6, byte_offset: 48, target_rva: 0x67B00, target_id: Some("?IsIIDSupported@CStubUniv@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubUniv::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88E70, slot: 7, byte_offset: 56, target_rva: 0x67060, target_id: Some("?CountRefs@CStubUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubUniv::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88E70, slot: 8, byte_offset: 64, target_rva: 0x17BA0, target_id: Some("?DebugServerQueryInterface@CStubUniv@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubUniv::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88E70, slot: 9, byte_offset: 72, target_rva: 0x179D0, target_id: Some("?DebugServerRelease@CStubUniv@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubUniv::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88EC0, slot: 0, byte_offset: 0, target_rva: 0x74AF0, target_id: Some("?QueryInterface@CStubDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubDisp::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88EC0, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: Some("?AddRef@CStubDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubDisp::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88EC0, slot: 2, byte_offset: 16, target_rva: 0x701A0, target_id: Some("?Release@CStubDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubDisp::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88EC0, slot: 3, byte_offset: 24, target_rva: 0x6FF50, target_id: Some("?Connect@CStubDisp@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubDisp::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88EC0, slot: 4, byte_offset: 32, target_rva: 0x714F0, target_id: Some("?Disconnect@CStubDisp@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubDisp::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88EC0, slot: 5, byte_offset: 40, target_rva: 0x70080, target_id: Some("?Invoke@CStubDisp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubDisp::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88EC0, slot: 6, byte_offset: 48, target_rva: 0x70170, target_id: Some("?IsIIDSupported@CStubDisp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubDisp::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88EC0, slot: 7, byte_offset: 56, target_rva: 0x71350, target_id: Some("?CountRefs@CStubDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubDisp::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88EC0, slot: 8, byte_offset: 64, target_rva: 0x17BB0, target_id: Some("?DebugServerQueryInterface@CStubDisp@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubDisp::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88EC0, slot: 9, byte_offset: 72, target_rva: 0x179D0, target_id: Some("?DebugServerRelease@CStubDisp@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubDisp::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F10, slot: 0, byte_offset: 0, target_rva: 0x74AF0, target_id: Some("?QueryInterface@CStubEnumVARIANT@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubEnumVARIANT::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F10, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: Some("?AddRef@CStubEnumVARIANT@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubEnumVARIANT::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F10, slot: 2, byte_offset: 16, target_rva: 0x712A0, target_id: Some("?Release@CStubEnumVARIANT@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubEnumVARIANT::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F10, slot: 3, byte_offset: 24, target_rva: 0x70D70, target_id: Some("?Connect@CStubEnumVARIANT@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubEnumVARIANT::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F10, slot: 4, byte_offset: 32, target_rva: 0x714F0, target_id: Some("?Disconnect@CStubEnumVARIANT@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubEnumVARIANT::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F10, slot: 5, byte_offset: 40, target_rva: 0x71160, target_id: Some("?Invoke@CStubEnumVARIANT@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubEnumVARIANT::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F10, slot: 6, byte_offset: 48, target_rva: 0x71270, target_id: Some("?IsIIDSupported@CStubEnumVARIANT@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubEnumVARIANT::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F10, slot: 7, byte_offset: 56, target_rva: 0x71350, target_id: Some("?CountRefs@CStubEnumVARIANT@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubEnumVARIANT::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F10, slot: 8, byte_offset: 64, target_rva: 0x17BB0, target_id: Some("?DebugServerQueryInterface@CStubEnumVARIANT@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubEnumVARIANT::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F10, slot: 9, byte_offset: 72, target_rva: 0x179D0, target_id: Some("?DebugServerRelease@CStubEnumVARIANT@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubEnumVARIANT::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F60, slot: 0, byte_offset: 0, target_rva: 0x74AF0, target_id: Some("?QueryInterface@CStubTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F60, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: Some("?AddRef@CStubTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeInfo::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F60, slot: 2, byte_offset: 16, target_rva: 0x73180, target_id: Some("?Release@CStubTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeInfo::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F60, slot: 3, byte_offset: 24, target_rva: 0x712F0, target_id: Some("?Connect@CStubTypeInfo@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeInfo::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F60, slot: 4, byte_offset: 32, target_rva: 0x714F0, target_id: Some("?Disconnect@CStubTypeInfo@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubTypeInfo::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F60, slot: 5, byte_offset: 40, target_rva: 0x72EE0, target_id: Some("?Invoke@CStubTypeInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeInfo::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F60, slot: 6, byte_offset: 48, target_rva: 0x73130, target_id: Some("?IsIIDSupported@CStubTypeInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubTypeInfo::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F60, slot: 7, byte_offset: 56, target_rva: 0x71350, target_id: Some("?CountRefs@CStubTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeInfo::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F60, slot: 8, byte_offset: 64, target_rva: 0x17BB0, target_id: Some("?DebugServerQueryInterface@CStubTypeInfo@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeInfo::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88F60, slot: 9, byte_offset: 72, target_rva: 0x179D0, target_id: Some("?DebugServerRelease@CStubTypeInfo@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubTypeInfo::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88FB0, slot: 0, byte_offset: 0, target_rva: 0x74AF0, target_id: Some("?QueryInterface@CStubTypeLib@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeLib::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88FB0, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: Some("?AddRef@CStubTypeLib@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeLib::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88FB0, slot: 2, byte_offset: 16, target_rva: 0x74200, target_id: Some("?Release@CStubTypeLib@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeLib::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88FB0, slot: 3, byte_offset: 24, target_rva: 0x731D0, target_id: Some("?Connect@CStubTypeLib@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeLib::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88FB0, slot: 4, byte_offset: 32, target_rva: 0x714F0, target_id: Some("?Disconnect@CStubTypeLib@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubTypeLib::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88FB0, slot: 5, byte_offset: 40, target_rva: 0x73F10, target_id: Some("?Invoke@CStubTypeLib@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeLib::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88FB0, slot: 6, byte_offset: 48, target_rva: 0x740A0, target_id: Some("?IsIIDSupported@CStubTypeLib@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubTypeLib::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88FB0, slot: 7, byte_offset: 56, target_rva: 0x71350, target_id: Some("?CountRefs@CStubTypeLib@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeLib::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88FB0, slot: 8, byte_offset: 64, target_rva: 0x17BB0, target_id: Some("?DebugServerQueryInterface@CStubTypeLib@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeLib::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x88FB0, slot: 9, byte_offset: 72, target_rva: 0x179D0, target_id: Some("?DebugServerRelease@CStubTypeLib@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubTypeLib::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89000, slot: 0, byte_offset: 0, target_rva: 0x74AF0, target_id: Some("?QueryInterface@CStubTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeComp::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89000, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: Some("?AddRef@CStubTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeComp::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89000, slot: 2, byte_offset: 16, target_rva: 0x74810, target_id: Some("?Release@CStubTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeComp::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89000, slot: 3, byte_offset: 24, target_rva: 0x74640, target_id: Some("?Connect@CStubTypeComp@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeComp::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89000, slot: 4, byte_offset: 32, target_rva: 0x714F0, target_id: Some("?Disconnect@CStubTypeComp@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubTypeComp::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89000, slot: 5, byte_offset: 40, target_rva: 0x74710, target_id: Some("?Invoke@CStubTypeComp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubTypeComp::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89000, slot: 6, byte_offset: 48, target_rva: 0x747E0, target_id: Some("?IsIIDSupported@CStubTypeComp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubTypeComp::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89000, slot: 7, byte_offset: 56, target_rva: 0x71350, target_id: Some("?CountRefs@CStubTypeComp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubTypeComp::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89000, slot: 8, byte_offset: 64, target_rva: 0x17BB0, target_id: Some("?DebugServerQueryInterface@CStubTypeComp@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubTypeComp::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89000, slot: 9, byte_offset: 72, target_rva: 0x179D0, target_id: Some("?DebugServerRelease@CStubTypeComp@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubTypeComp::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89050, slot: 0, byte_offset: 0, target_rva: 0x74AF0, target_id: Some("?QueryInterface@CStubSupportErrorInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubSupportErrorInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89050, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: Some("?AddRef@CStubSupportErrorInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubSupportErrorInfo::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89050, slot: 2, byte_offset: 16, target_rva: 0x74B40, target_id: Some("?Release@CStubSupportErrorInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubSupportErrorInfo::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89050, slot: 3, byte_offset: 24, target_rva: 0x74860, target_id: Some("?Connect@CStubSupportErrorInfo@@UEAAJPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CStubSupportErrorInfo::Connect(struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89050, slot: 4, byte_offset: 32, target_rva: 0x714F0, target_id: Some("?Disconnect@CStubSupportErrorInfo@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CStubSupportErrorInfo::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89050, slot: 5, byte_offset: 40, target_rva: 0x74A20, target_id: Some("?Invoke@CStubSupportErrorInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CStubSupportErrorInfo::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89050, slot: 6, byte_offset: 48, target_rva: 0x74AC0, target_id: Some("?IsIIDSupported@CStubSupportErrorInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubSupportErrorInfo::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89050, slot: 7, byte_offset: 56, target_rva: 0x71350, target_id: Some("?CountRefs@CStubSupportErrorInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubSupportErrorInfo::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89050, slot: 8, byte_offset: 64, target_rva: 0x17BB0, target_id: Some("?DebugServerQueryInterface@CStubSupportErrorInfo@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubSupportErrorInfo::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x89050, slot: 9, byte_offset: 72, target_rva: 0x179D0, target_id: Some("?DebugServerRelease@CStubSupportErrorInfo@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubSupportErrorInfo::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x890A0, slot: 0, byte_offset: 0, target_rva: 0x84D30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x890A0, slot: 1, byte_offset: 8, target_rva: 0x856A0, target_id: Some("?what@exception@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x890B0, slot: 0, byte_offset: 0, target_rva: 0x85CD0, target_id: Some("?QueryInterface@GEN_CONNECTIONPOINT@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x890B0, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x890B0, slot: 2, byte_offset: 16, target_rva: 0x85DE0, target_id: Some("?Release@GEN_CONNECTIONPOINT@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GEN_CONNECTIONPOINT::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x890B0, slot: 3, byte_offset: 24, target_rva: 0x85BA0, target_id: Some("?GetConnectionInterface@GEN_CONNECTIONPOINT@@UEAAJPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::GetConnectionInterface(struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x890B0, slot: 4, byte_offset: 32, target_rva: 0x85BC0, target_id: Some("?GetConnectionPointContainer@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIConnectionPointContainer@@@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::GetConnectionPointContainer(struct IConnectionPointContainer * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x890B0, slot: 5, byte_offset: 40, target_rva: 0x85A00, target_id: Some("?Advise@GEN_CONNECTIONPOINT@@UEAAJPEAUIUnknown@@PEAK@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::Advise(struct IUnknown *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x890B0, slot: 6, byte_offset: 48, target_rva: 0x85F80, target_id: Some("?Unadvise@GEN_CONNECTIONPOINT@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GEN_CONNECTIONPOINT::Unadvise(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x890B0, slot: 7, byte_offset: 56, target_rva: 0x85B20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 0, byte_offset: 0, target_rva: 0x88E0, target_id: Some("?QueryInterface@CTypeInfo2@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 1, byte_offset: 8, target_rva: 0x88B0, target_id: Some("?AddRef@CTypeInfo2@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CTypeInfo2::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 2, byte_offset: 16, target_rva: 0x9AA0, target_id: Some("?Release@CTypeInfo2@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CTypeInfo2::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 3, byte_offset: 24, target_rva: 0x19B50, target_id: Some("?SetGuid@CTypeInfo2@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetGuid(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 4, byte_offset: 32, target_rva: 0x4E9A0, target_id: Some("?SetTypeFlags@CTypeInfo2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetTypeFlags(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 5, byte_offset: 40, target_rva: 0x19AE0, target_id: Some("?SetDocString@CTypeInfo2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetDocString(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 6, byte_offset: 48, target_rva: 0x4E440, target_id: Some("?SetHelpContext@CTypeInfo2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetHelpContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 7, byte_offset: 56, target_rva: 0x19170, target_id: Some("?SetVersion@CTypeInfo2@@UEAAJGG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVersion(unsigned short, unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 8, byte_offset: 64, target_rva: 0x199F0, target_id: Some("?AddRefTypeInfo@CTypeInfo2@@UEAAJPEAUITypeInfo@@PEAK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddRefTypeInfo(struct ITypeInfo *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 9, byte_offset: 72, target_rva: 0x19470, target_id: Some("?AddFuncDesc@CTypeInfo2@@UEAAJIPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddFuncDesc(unsigned int, struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 10, byte_offset: 80, target_rva: 0x19810, target_id: Some("?AddImplType@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddImplType(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 11, byte_offset: 88, target_rva: 0x4E5F0, target_id: Some("?SetImplTypeFlags@CTypeInfo2@@UEAAJIH@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetImplTypeFlags(unsigned int, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 12, byte_offset: 96, target_rva: 0x4DF10, target_id: Some("?SetAlignment@CTypeInfo2@@UEAAJG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetAlignment(unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 13, byte_offset: 104, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 14, byte_offset: 112, target_rva: 0x4BFD0, target_id: Some("?AddVarDesc@CTypeInfo2@@UEAAJIPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddVarDesc(unsigned int, struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 15, byte_offset: 120, target_rva: 0x19260, target_id: Some("?SetFuncAndParamNames@CTypeInfo2@@UEAAJIPEAPEAGI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncAndParamNames(unsigned int, unsigned short * *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 16, byte_offset: 128, target_rva: 0x4EE20, target_id: Some("?SetVarName@CTypeInfo2@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarName(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 17, byte_offset: 136, target_rva: 0x4E8E0, target_id: Some("?SetTypeDescAlias@CTypeInfo2@@UEAAJPEAUtagTYPEDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetTypeDescAlias(struct tagTYPEDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 18, byte_offset: 144, target_rva: 0x4CD10, target_id: Some("?DefineFuncAsDllEntry@CTypeInfo2@@UEAAJIPEAG0@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DefineFuncAsDllEntry(unsigned int, unsigned short *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 19, byte_offset: 152, target_rva: 0x4E150, target_id: Some("?SetFuncDocString@CTypeInfo2@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncDocString(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 20, byte_offset: 160, target_rva: 0x4EBE0, target_id: Some("?SetVarDocString@CTypeInfo2@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarDocString(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 21, byte_offset: 168, target_rva: 0x4E260, target_id: Some("?SetFuncHelpContext@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncHelpContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 22, byte_offset: 176, target_rva: 0x4ECB0, target_id: Some("?SetVarHelpContext@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarHelpContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 23, byte_offset: 184, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 24, byte_offset: 192, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 25, byte_offset: 200, target_rva: 0x19C10, target_id: Some("?LayOut@CTypeInfo2@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CTypeInfo2::LayOut(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 26, byte_offset: 208, target_rva: 0x4CF00, target_id: Some("?DeleteFuncDesc@CTypeInfo2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteFuncDesc(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 27, byte_offset: 216, target_rva: 0x4CF80, target_id: Some("?DeleteFuncDescByMemId@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteFuncDescByMemId(long, enum tagINVOKEKIND)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 28, byte_offset: 224, target_rva: 0x4D0E0, target_id: Some("?DeleteVarDesc@CTypeInfo2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteVarDesc(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 29, byte_offset: 232, target_rva: 0x4D160, target_id: Some("?DeleteVarDescByMemId@CTypeInfo2@@UEAAJJ@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteVarDescByMemId(long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 30, byte_offset: 240, target_rva: 0x4D000, target_id: Some("?DeleteImplType@CTypeInfo2@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::DeleteImplType(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 31, byte_offset: 248, target_rva: 0x4DFB0, target_id: Some("?SetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 32, byte_offset: 256, target_rva: 0x4E040, target_id: Some("?SetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 33, byte_offset: 264, target_rva: 0x4E7B0, target_id: Some("?SetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetParamCustData(unsigned int, unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 34, byte_offset: 272, target_rva: 0x4EB10, target_id: Some("?SetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 35, byte_offset: 280, target_rva: 0x4E520, target_id: Some("?SetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetImplTypeCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 36, byte_offset: 288, target_rva: 0x4E4B0, target_id: Some("?SetHelpStringContext@CTypeInfo2@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetHelpStringContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 37, byte_offset: 296, target_rva: 0x4E350, target_id: Some("?SetFuncHelpStringContext@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetFuncHelpStringContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 38, byte_offset: 304, target_rva: 0x4ED60, target_id: Some("?SetVarHelpStringContext@CTypeInfo2@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetVarHelpStringContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 39, byte_offset: 312, target_rva: 0x4DCF0, target_id: Some("?Invalidate@CTypeInfo2@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CTypeInfo2::Invalidate(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E1C0, slot: 40, byte_offset: 320, target_rva: 0x4E6A0, target_id: Some("?SetName@CTypeInfo2@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::SetName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 0, byte_offset: 0, target_rva: 0x20180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 1, byte_offset: 8, target_rva: 0x20160, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 2, byte_offset: 16, target_rva: 0x201A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 3, byte_offset: 24, target_rva: 0x86C0, target_id: Some("?GetTypeAttr@CTypeInfo2@@UEAAJPEAPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetTypeAttr(struct tagTYPEATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 4, byte_offset: 32, target_rva: 0x4DB30, target_id: Some("?GetTypeComp@CTypeInfo2@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 5, byte_offset: 40, target_rva: 0x8630, target_id: Some("?GetFuncDesc@CTypeInfo2@@UEAAJIPEAPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 6, byte_offset: 48, target_rva: 0x8150, target_id: Some("?GetVarDesc@CTypeInfo2@@UEAAJIPEAPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetVarDesc(unsigned int, struct tagVARDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 7, byte_offset: 56, target_rva: 0x80E0, target_id: Some("?GetNames@CTypeInfo2@@UEAAJJPEAPEAGIPEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetNames(long, unsigned short * *, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 8, byte_offset: 64, target_rva: 0x7E80, target_id: Some("?GetRefTypeOfImplType@CTypeInfo2@@UEAAJIPEAK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetRefTypeOfImplType(unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 9, byte_offset: 72, target_rva: 0x4DA10, target_id: Some("?GetImplTypeFlags@CTypeInfo2@@UEAAJIPEAH@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetImplTypeFlags(unsigned int, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 10, byte_offset: 80, target_rva: 0x9640, target_id: Some("?GetIDsOfNames@CTypeInfo2@@UEAAJPEAPEAGIPEAJ@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetIDsOfNames(unsigned short * *, unsigned int, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 11, byte_offset: 88, target_rva: 0x6FE0, target_id: Some("?Invoke@CTypeInfo2@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 12, byte_offset: 96, target_rva: 0x78A0, target_id: Some("?GetDocumentation@CTypeInfo2@@UEAAJJPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 13, byte_offset: 104, target_rva: 0x4D2D0, target_id: Some("?GetDllEntry@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetDllEntry(long, enum tagINVOKEKIND, unsigned short * *, unsigned short * *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 14, byte_offset: 112, target_rva: 0x9970, target_id: Some("?GetRefTypeInfo@CTypeInfo2@@UEAAJKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 15, byte_offset: 120, target_rva: 0x4C1D0, target_id: Some("?AddressOfMember@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::AddressOfMember(long, enum tagINVOKEKIND, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 16, byte_offset: 128, target_rva: 0x4CC00, target_id: Some("?CreateInstance@CTypeInfo2@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 17, byte_offset: 136, target_rva: 0x4DAB0, target_id: Some("?GetMops@CTypeInfo2@@UEAAJJPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetMops(long, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 18, byte_offset: 144, target_rva: 0x191E0, target_id: Some("?GetContainingTypeLib@CTypeInfo2@@UEAAJPEAPEAUITypeLib@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 19, byte_offset: 152, target_rva: 0x7880, target_id: Some("?ReleaseTypeAttr@CTypeInfo2@@UEAAXPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual void __cdecl CTypeInfo2::ReleaseTypeAttr(struct tagTYPEATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 20, byte_offset: 160, target_rva: 0x7810, target_id: Some("?ReleaseFuncDesc@CTypeInfo2@@UEAAXPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual void __cdecl CTypeInfo2::ReleaseFuncDesc(struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 21, byte_offset: 168, target_rva: 0x77E0, target_id: Some("?ReleaseVarDesc@CTypeInfo2@@UEAAXPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual void __cdecl CTypeInfo2::ReleaseVarDesc(struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 22, byte_offset: 176, target_rva: 0x4DB90, target_id: Some("?GetTypeKind@CTypeInfo2@@UEAAJPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetTypeKind(enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 23, byte_offset: 184, target_rva: 0x4DB70, target_id: Some("?GetTypeFlags@CTypeInfo2@@UEAAJPEAK@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetTypeFlags(unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 24, byte_offset: 192, target_rva: 0x4D880, target_id: Some("?GetFuncIndexOfMemId@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetFuncIndexOfMemId(long, enum tagINVOKEKIND, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 25, byte_offset: 200, target_rva: 0x4DC80, target_id: Some("?GetVarIndexOfMemId@CTypeInfo2@@UEAAJJPEAI@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetVarIndexOfMemId(long, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 26, byte_offset: 208, target_rva: 0x18D0, target_id: Some("?GetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 27, byte_offset: 216, target_rva: 0x4D700, target_id: Some("?GetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetFuncCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 28, byte_offset: 224, target_rva: 0x4DAD0, target_id: Some("?GetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetParamCustData(unsigned int, unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 29, byte_offset: 232, target_rva: 0x4DBB0, target_id: Some("?GetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetVarCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 30, byte_offset: 240, target_rva: 0x4D930, target_id: Some("?GetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetImplTypeCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 31, byte_offset: 248, target_rva: 0x4D4A0, target_id: Some("?GetDocumentation2@CTypeInfo2@@UEAAJJKPEAPEAGPEAK0@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetDocumentation2(long, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 32, byte_offset: 256, target_rva: 0x4D1A0, target_id: Some("?GetAllCustData@CTypeInfo2@@UEAAJPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllCustData(struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 33, byte_offset: 264, target_rva: 0x4D1E0, target_id: Some("?GetAllFuncCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllFuncCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 34, byte_offset: 272, target_rva: 0x4D250, target_id: Some("?GetAllParamCustData@CTypeInfo2@@UEAAJIIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllParamCustData(unsigned int, unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 35, byte_offset: 280, target_rva: 0x4D2A0, target_id: Some("?GetAllVarCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllVarCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E308, slot: 36, byte_offset: 288, target_rva: 0x4D220, target_id: Some("?GetAllImplTypeCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::GetAllImplTypeCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E430, slot: 0, byte_offset: 0, target_rva: 0x20190, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E430, slot: 1, byte_offset: 8, target_rva: 0x20170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E430, slot: 2, byte_offset: 16, target_rva: 0x201B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E430, slot: 3, byte_offset: 24, target_rva: 0x4C650, target_id: Some("?Bind@CTypeInfo2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E430, slot: 4, byte_offset: 32, target_rva: 0x4CBD0, target_id: Some("?BindType@CTypeInfo2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CTypeInfo2::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E458, slot: 0, byte_offset: 0, target_rva: 0x200A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E458, slot: 1, byte_offset: 8, target_rva: 0x20090, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E458, slot: 2, byte_offset: 16, target_rva: 0x200B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E458, slot: 3, byte_offset: 24, target_rva: 0x2FE50, target_id: Some("?CreateTypeInfo@GenericTypeLibOLE@@UEAAJPEAGW4tagTYPEKIND@@PEAPEAUICreateTypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::CreateTypeInfo(unsigned short *, enum tagTYPEKIND, struct ICreateTypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E458, slot: 4, byte_offset: 32, target_rva: 0x328F0, target_id: Some("?SetName@GenericTypeLibOLE@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E458, slot: 5, byte_offset: 40, target_rva: 0x17A50, target_id: Some("?SetVersion@GenericTypeLibOLE@@UEAAJGG@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetVersion(unsigned short, unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E458, slot: 6, byte_offset: 48, target_rva: 0x17A40, target_id: Some("?SetGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetGuid(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E458, slot: 7, byte_offset: 56, target_rva: 0x326F0, target_id: Some("?SetDocString@GenericTypeLibOLE@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetDocString(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E458, slot: 8, byte_offset: 64, target_rva: 0x32710, target_id: Some("?SetHelpFileName@GenericTypeLibOLE@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetHelpFileName(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E458, slot: 9, byte_offset: 72, target_rva: 0x17A70, target_id: Some("?SetHelpContext@GenericTypeLibOLE@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetHelpContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E458, slot: 10, byte_offset: 80, target_rva: 0x32800, target_id: Some("?SetLcid@GenericTypeLibOLE@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetLcid(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E458, slot: 11, byte_offset: 88, target_rva: 0x32890, target_id: Some("?SetLibFlags@GenericTypeLibOLE@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SetLibFlags(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E458, slot: 12, byte_offset: 96, target_rva: 0x32340, target_id: Some("?SaveAllChanges@GenericTypeLibOLE@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SaveAllChanges(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 0, byte_offset: 0, target_rva: 0x318C0, target_id: Some("?QueryInterface@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 1, byte_offset: 8, target_rva: 0x2FAB0, target_id: Some("?AddRef@GenericTypeLibOLE@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GenericTypeLibOLE::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 2, byte_offset: 16, target_rva: 0x32240, target_id: Some("?Release@GenericTypeLibOLE@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GenericTypeLibOLE::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 3, byte_offset: 24, target_rva: 0x17A80, target_id: Some("?GetTypeInfoCount@GenericTypeLibOLE@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl GenericTypeLibOLE::GetTypeInfoCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 4, byte_offset: 32, target_rva: 0x31080, target_id: Some("?GetTypeInfo@GenericTypeLibOLE@@UEAAJIPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetTypeInfo(unsigned int, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 5, byte_offset: 40, target_rva: 0x31230, target_id: Some("?GetTypeInfoType@GenericTypeLibOLE@@UEAAJIPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetTypeInfoType(unsigned int, enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 6, byte_offset: 48, target_rva: 0x311D0, target_id: Some("?GetTypeInfoOfGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetTypeInfoOfGuid(struct _GUID const &, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 7, byte_offset: 56, target_rva: 0x30B80, target_id: Some("?GetLibAttr@GenericTypeLibOLE@@UEAAJPEAPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetLibAttr(struct tagTLIBATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 8, byte_offset: 64, target_rva: 0x31000, target_id: Some("?GetTypeComp@GenericTypeLibOLE@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 9, byte_offset: 72, target_rva: 0x30740, target_id: Some("?GetDocumentation@GenericTypeLibOLE@@UEAAJHPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 10, byte_offset: 80, target_rva: 0x313C0, target_id: Some("?IsName@GenericTypeLibOLE@@UEAAJPEAGKPEAH@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::IsName(unsigned short *, unsigned long, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 11, byte_offset: 88, target_rva: 0x302A0, target_id: Some("?FindName@GenericTypeLibOLE@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::FindName(unsigned short *, unsigned long, struct ITypeInfo * *, long *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 12, byte_offset: 96, target_rva: 0x322D0, target_id: Some("?ReleaseTLibAttr@GenericTypeLibOLE@@UEAAXPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual void __cdecl GenericTypeLibOLE::ReleaseTLibAttr(struct tagTLIBATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 13, byte_offset: 104, target_rva: 0x31260, target_id: Some("?Init@GenericTypeLibOLE@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::Init(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 14, byte_offset: 112, target_rva: 0x32330, target_id: Some("?SaveAllChanges@GenericTypeLibOLE@@UEAAJPEAUIStorage@@@Z"), target_name: Some("public: virtual long __cdecl GenericTypeLibOLE::SaveAllChanges(struct IStorage *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E4C0, slot: 15, byte_offset: 120, target_rva: 0x2F8C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E540, slot: 0, byte_offset: 0, target_rva: 0x374E0, target_id: Some("?QueryInterface@GTLibStream@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E540, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: Some("?AddRef@GTLibStream@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GTLibStream::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E540, slot: 2, byte_offset: 16, target_rva: 0x375D0, target_id: Some("?Release@GTLibStream@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GTLibStream::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E540, slot: 3, byte_offset: 24, target_rva: 0x37510, target_id: Some("?Read@GTLibStream@@UEAAJPEAXKPEAK@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::Read(void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E540, slot: 4, byte_offset: 32, target_rva: 0x37840, target_id: Some("?Write@GTLibStream@@UEAAJPEBXKPEAK@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::Write(void const *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E540, slot: 5, byte_offset: 40, target_rva: 0x37610, target_id: Some("?Seek@GTLibStream@@UEAAJT_LARGE_INTEGER@@KPEAT_ULARGE_INTEGER@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::Seek(union _LARGE_INTEGER, unsigned long, union _ULARGE_INTEGER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E540, slot: 6, byte_offset: 48, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E540, slot: 7, byte_offset: 56, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E540, slot: 8, byte_offset: 64, target_rva: 0x17A00, target_id: Some("?Commit@GTLibStream@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GTLibStream::Commit(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E540, slot: 9, byte_offset: 72, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E540, slot: 10, byte_offset: 80, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E540, slot: 11, byte_offset: 88, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E540, slot: 12, byte_offset: 96, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E540, slot: 13, byte_offset: 104, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 0, byte_offset: 0, target_rva: 0x37490, target_id: Some("?QueryInterface@GTLibStorage@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: Some("?AddRef@GTLibStorage@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GTLibStorage::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 2, byte_offset: 16, target_rva: 0x37570, target_id: Some("?Release@GTLibStorage@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GTLibStorage::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 3, byte_offset: 24, target_rva: 0x36ED0, target_id: Some("?CreateStream@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::CreateStream(unsigned short const *, unsigned long, unsigned long, unsigned long, struct IStream * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 4, byte_offset: 32, target_rva: 0x373D0, target_id: Some("?OpenStream@GTLibStorage@@UEAAJPEBGPEAXKKPEAPEAUIStream@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::OpenStream(unsigned short const *, void *, unsigned long, unsigned long, struct IStream * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 5, byte_offset: 40, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 6, byte_offset: 48, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 7, byte_offset: 56, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 8, byte_offset: 64, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 9, byte_offset: 72, target_rva: 0x36B00, target_id: Some("?Commit@GTLibStorage@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::Commit(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 10, byte_offset: 80, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 11, byte_offset: 88, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 12, byte_offset: 96, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 13, byte_offset: 104, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 14, byte_offset: 112, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 15, byte_offset: 120, target_rva: 0x17AB0, target_id: Some("?SetClass@GTLibStorage@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::SetClass(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 16, byte_offset: 128, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E5B0, slot: 17, byte_offset: 136, target_rva: 0x17AC0, target_id: Some("?Stat@GTLibStorage@@UEAAJPEAUtagSTATSTG@@K@Z"), target_name: Some("public: virtual long __cdecl GTLibStorage::Stat(struct tagSTATSTG *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E640, slot: 0, byte_offset: 0, target_rva: 0x37CE0, target_id: Some("?QueryInterface@FileLockBytes@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl FileLockBytes::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E640, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: Some("?AddRef@FileLockBytes@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl FileLockBytes::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E640, slot: 2, byte_offset: 16, target_rva: 0x37DB0, target_id: Some("?Release@FileLockBytes@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl FileLockBytes::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E640, slot: 3, byte_offset: 24, target_rva: 0x37D10, target_id: Some("?ReadAt@FileLockBytes@@UEAAJT_ULARGE_INTEGER@@PEAXKPEAK@Z"), target_name: Some("public: virtual long __cdecl FileLockBytes::ReadAt(union _ULARGE_INTEGER, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E640, slot: 4, byte_offset: 32, target_rva: 0x37E00, target_id: Some("?WriteAt@FileLockBytes@@UEAAJT_ULARGE_INTEGER@@PEBXKPEAK@Z"), target_name: Some("public: virtual long __cdecl FileLockBytes::WriteAt(union _ULARGE_INTEGER, void const *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E640, slot: 5, byte_offset: 40, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E640, slot: 6, byte_offset: 48, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E640, slot: 7, byte_offset: 56, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E640, slot: 8, byte_offset: 64, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E640, slot: 9, byte_offset: 72, target_rva: 0x17A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 0, byte_offset: 0, target_rva: 0x39070, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 1, byte_offset: 8, target_rva: 0x39D30, target_id: Some("?Release@GENPROJ_TYPEBIND@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GENPROJ_TYPEBIND::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 2, byte_offset: 16, target_rva: 0x39150, target_id: Some("?AddRef@GENPROJ_TYPEBIND@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GENPROJ_TYPEBIND::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 3, byte_offset: 24, target_rva: 0x17CA0, target_id: Some("?GetTypeInfo@GENPROJ_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::GetTypeInfo(class TYPEINFO * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 4, byte_offset: 32, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 5, byte_offset: 40, target_rva: 0x17CB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 6, byte_offset: 48, target_rva: 0x17CB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 7, byte_offset: 56, target_rva: 0x39C90, target_id: Some("?QueryProtocol@GENPROJ_TYPEBIND@@UEAAPEAXPEBG@Z"), target_name: Some("public: virtual void * __cdecl GENPROJ_TYPEBIND::QueryProtocol(unsigned short const *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 8, byte_offset: 64, target_rva: 0x17CC0, target_id: Some("?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DEFN_TYPEBIND::GetOPvft(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 9, byte_offset: 72, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 10, byte_offset: 80, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 11, byte_offset: 88, target_rva: 0x39220, target_id: Some("?BindDefnStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::BindDefnStr(char *, unsigned int, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 12, byte_offset: 96, target_rva: 0x39BC0, target_id: Some("?BindTypeDefnStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::BindTypeDefnStr(char *, unsigned int, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 13, byte_offset: 104, target_rva: 0x39160, target_id: Some("?BindDefnProjLevelStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@1PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::BindDefnProjLevelStr(char *, unsigned int, enum ACCESS, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 14, byte_offset: 112, target_rva: 0x39B10, target_id: Some("?BindTypeDefnProjLevelStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@1PEAVEXBIND@@@Z"), target_name: Some("public: virtual long __cdecl GENPROJ_TYPEBIND::BindTypeDefnProjLevelStr(char *, unsigned int, enum ACCESS, enum ACCESS, class EXBIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E690, slot: 15, byte_offset: 120, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E710, slot: 0, byte_offset: 0, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E710, slot: 1, byte_offset: 8, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E710, slot: 2, byte_offset: 16, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E710, slot: 3, byte_offset: 24, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E710, slot: 4, byte_offset: 32, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E710, slot: 5, byte_offset: 40, target_rva: 0x1F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E740, slot: 0, byte_offset: 0, target_rva: 0x3CAB0, target_id: Some("?GetDtmbrs@DYN_TYPEROOT@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z"), target_name: Some("public: virtual long __cdecl DYN_TYPEROOT::GetDtmbrs(class DYN_TYPEMEMBERS * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E740, slot: 1, byte_offset: 8, target_rva: 0x3E950, target_id: Some("?Read@DYN_TYPEROOT@@MEAAJXZ"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::Read(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E740, slot: 2, byte_offset: 16, target_rva: 0x3F320, target_id: Some("?Write@DYN_TYPEROOT@@MEAAJXZ"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::Write(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E740, slot: 3, byte_offset: 24, target_rva: 0x3F5D0, target_id: Some("?WriteToStream@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::WriteToStream(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E740, slot: 4, byte_offset: 32, target_rva: 0x3F4D0, target_id: Some("?WriteParts@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::WriteParts(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E740, slot: 5, byte_offset: 40, target_rva: 0x3EA70, target_id: Some("?ReadFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::ReadFixed(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E740, slot: 6, byte_offset: 48, target_rva: 0x3C590, target_id: Some("?EnsurePartsRead@DYN_TYPEROOT@@MEAAJXZ"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::EnsurePartsRead(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E740, slot: 7, byte_offset: 56, target_rva: 0x3F3F0, target_id: Some("?WriteFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z"), target_name: Some("protected: virtual long __cdecl DYN_TYPEROOT::WriteFixed(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 0, byte_offset: 0, target_rva: 0x200D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 1, byte_offset: 8, target_rva: 0x200C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 2, byte_offset: 16, target_rva: 0x200F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 3, byte_offset: 24, target_rva: 0x3EE00, target_id: Some("?SetGuid@GEN_DTINFO@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetGuid(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 4, byte_offset: 32, target_rva: 0x3EF70, target_id: Some("?SetTypeFlags@GEN_DTINFO@@UEAAJI@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetTypeFlags(unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 5, byte_offset: 40, target_rva: 0x3EC20, target_id: Some("?SetDocString@GEN_DTINFO@@UEAAJPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetDocString(unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 6, byte_offset: 48, target_rva: 0x3EE40, target_id: Some("?SetHelpContext@GEN_DTINFO@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetHelpContext(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 7, byte_offset: 56, target_rva: 0x3F2D0, target_id: Some("?SetVersion@GEN_DTINFO@@UEAAJGG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetVersion(unsigned short, unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 8, byte_offset: 64, target_rva: 0x3BBF0, target_id: Some("?AddRefTypeInfo@GEN_DTINFO@@UEAAJPEAUITypeInfo@@PEAK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddRefTypeInfo(struct ITypeInfo *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 9, byte_offset: 72, target_rva: 0x3B9A0, target_id: Some("?AddFuncDesc@GEN_DTINFO@@UEAAJIPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddFuncDesc(unsigned int, struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 10, byte_offset: 80, target_rva: 0x3BA50, target_id: Some("?AddImplType@GEN_DTINFO@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddImplType(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 11, byte_offset: 88, target_rva: 0x3EE80, target_id: Some("?SetImplTypeFlags@GEN_DTINFO@@UEAAJIH@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetImplTypeFlags(unsigned int, int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 12, byte_offset: 96, target_rva: 0x179C0, target_id: Some("?SetAlignment@GEN_DTINFO@@UEAAJG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetAlignment(unsigned short)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 13, byte_offset: 104, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 14, byte_offset: 112, target_rva: 0x3BE20, target_id: Some("?AddVarDesc@GEN_DTINFO@@UEAAJIPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddVarDesc(unsigned int, struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 15, byte_offset: 120, target_rva: 0x3EC50, target_id: Some("?SetFuncAndParamNames@GEN_DTINFO@@UEAAJIPEAPEAGI@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetFuncAndParamNames(unsigned int, unsigned short * *, unsigned int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 16, byte_offset: 128, target_rva: 0x3F250, target_id: Some("?SetVarName@GEN_DTINFO@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetVarName(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 17, byte_offset: 136, target_rva: 0x3EF00, target_id: Some("?SetTypeDescAlias@GEN_DTINFO@@UEAAJPEAUtagTYPEDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetTypeDescAlias(struct tagTYPEDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 18, byte_offset: 144, target_rva: 0x3C360, target_id: Some("?DefineFuncAsDllEntry@GEN_DTINFO@@UEAAJIPEAG0@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::DefineFuncAsDllEntry(unsigned int, unsigned short *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 19, byte_offset: 152, target_rva: 0x3ECF0, target_id: Some("?SetFuncDocString@GEN_DTINFO@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetFuncDocString(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 20, byte_offset: 160, target_rva: 0x3F160, target_id: Some("?SetVarDocString@GEN_DTINFO@@UEAAJIPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetVarDocString(unsigned int, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 21, byte_offset: 168, target_rva: 0x3ED90, target_id: Some("?SetFuncHelpContext@GEN_DTINFO@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetFuncHelpContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 22, byte_offset: 176, target_rva: 0x3F1E0, target_id: Some("?SetVarHelpContext@GEN_DTINFO@@UEAAJIK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::SetVarHelpContext(unsigned int, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 23, byte_offset: 184, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 24, byte_offset: 192, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E780, slot: 25, byte_offset: 200, target_rva: 0x3E320, target_id: Some("?LayOut@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::LayOut(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 0, byte_offset: 0, target_rva: 0x3E8E0, target_id: Some("?QueryInterface@GEN_DTINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 1, byte_offset: 8, target_rva: 0x3F960, target_id: Some("?AddRef@STL_TYPEINFO@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl STL_TYPEINFO::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 2, byte_offset: 16, target_rva: 0x3FB20, target_id: Some("?Release@STL_TYPEINFO@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl STL_TYPEINFO::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 3, byte_offset: 24, target_rva: 0x3D950, target_id: Some("?GetTypeAttr@GEN_DTINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetTypeAttr(struct tagTYPEATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 4, byte_offset: 32, target_rva: 0x3DC80, target_id: Some("?GetTypeComp@GEN_DTINFO@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 5, byte_offset: 40, target_rva: 0x3CE50, target_id: Some("?GetFuncDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 6, byte_offset: 48, target_rva: 0x3DE60, target_id: Some("?GetVarDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetVarDesc(unsigned int, struct tagVARDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 7, byte_offset: 56, target_rva: 0x3D290, target_id: Some("?GetNames@GEN_DTINFO@@UEAAJJPEAPEAGIPEAI@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetNames(long, unsigned short * *, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 8, byte_offset: 64, target_rva: 0x3D850, target_id: Some("?GetRefTypeOfImplType@GEN_DTINFO@@UEAAJIPEAK@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetRefTypeOfImplType(unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 9, byte_offset: 72, target_rva: 0x3D1F0, target_id: Some("?GetImplTypeFlags@GEN_DTINFO@@UEAAJIPEAH@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetImplTypeFlags(unsigned int, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 10, byte_offset: 80, target_rva: 0x48820, target_id: Some("?GetIDsOfNames@GEN_DTINFO@@UEAAJPEAPEAGIPEAJ@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetIDsOfNames(unsigned short * *, unsigned int, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 11, byte_offset: 88, target_rva: 0x493A0, target_id: Some("?Invoke@GEN_DTINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 12, byte_offset: 96, target_rva: 0x3C900, target_id: Some("?GetDocumentation@GEN_DTINFO@@UEAAJJPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 13, byte_offset: 104, target_rva: 0x3C680, target_id: Some("?GetDllEntry@GEN_DTINFO@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetDllEntry(long, enum tagINVOKEKIND, unsigned short * *, unsigned short * *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 14, byte_offset: 112, target_rva: 0x3D570, target_id: Some("?GetRefTypeInfo@GEN_DTINFO@@UEAAJKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 15, byte_offset: 120, target_rva: 0x3BEE0, target_id: Some("?AddressOfMember@GEN_DTINFO@@UEAAJJW4tagINVOKEKIND@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::AddressOfMember(long, enum tagINVOKEKIND, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 16, byte_offset: 128, target_rva: 0x3C240, target_id: Some("?CreateInstance@GEN_DTINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 17, byte_offset: 136, target_rva: 0x4DAB0, target_id: Some("?GetMops@GEN_DTINFO@@UEAAJJPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetMops(long, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 18, byte_offset: 144, target_rva: 0x3F9A0, target_id: Some("?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z"), target_name: Some("public: virtual long __cdecl STL_TYPEINFO::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 19, byte_offset: 152, target_rva: 0x3EB90, target_id: Some("?ReleaseTypeAttr@GEN_DTINFO@@UEAAXPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::ReleaseTypeAttr(struct tagTYPEATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 20, byte_offset: 160, target_rva: 0x3EB40, target_id: Some("?ReleaseFuncDesc@GEN_DTINFO@@UEAAXPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::ReleaseFuncDesc(struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 21, byte_offset: 168, target_rva: 0x3EBE0, target_id: Some("?ReleaseVarDesc@GEN_DTINFO@@UEAAXPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::ReleaseVarDesc(struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 22, byte_offset: 176, target_rva: 0x3CC00, target_id: Some("?GetDynTypeMembers@GEN_DTINFO@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetDynTypeMembers(class DYN_TYPEMEMBERS * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 23, byte_offset: 184, target_rva: 0x3C620, target_id: Some("?GetDefnTypeBind@GEN_DTINFO@@UEAAJPEAPEAVDEFN_TYPEBIND@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetDefnTypeBind(class DEFN_TYPEBIND * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 24, byte_offset: 192, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 25, byte_offset: 200, target_rva: 0x3EA60, target_id: Some("?Read@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::Read(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 26, byte_offset: 208, target_rva: 0x3F3E0, target_id: Some("?Write@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::Write(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 27, byte_offset: 216, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 28, byte_offset: 224, target_rva: 0x179B0, target_id: Some("?EndDepIteration@GEN_DTINFO@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::EndDepIteration(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 29, byte_offset: 232, target_rva: 0x3D4D0, target_id: Some("?GetNextDepTypeInfo@GEN_DTINFO@@UEAAJPEAPEAVDYNTYPEINFO@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::GetNextDepTypeInfo(class DYNTYPEINFO * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 30, byte_offset: 240, target_rva: 0x3E2F0, target_id: Some("?IsReady@GEN_DTINFO@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl GEN_DTINFO::IsReady(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 31, byte_offset: 248, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 32, byte_offset: 256, target_rva: 0x179E0, target_id: Some("?NotReady@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::NotReady(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 33, byte_offset: 264, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 34, byte_offset: 272, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 35, byte_offset: 280, target_rva: 0x3EBF0, target_id: Some("?RemoveInternalRefs@GEN_DTINFO@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::RemoveInternalRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 36, byte_offset: 288, target_rva: 0x3F6A0, target_id: Some("?WriteToStream@GEN_DTINFO@@UEAAJPEAVSTREAM@@@Z"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::WriteToStream(class STREAM *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 37, byte_offset: 296, target_rva: 0x3C610, target_id: Some("?EnsurePartsRead@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::EnsurePartsRead(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 38, byte_offset: 304, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 39, byte_offset: 312, target_rva: 0x3EB50, target_id: Some("?ReleasePublicResources@GEN_DTINFO@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::ReleasePublicResources(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 40, byte_offset: 320, target_rva: 0x179D0, target_id: Some("?PrepareForDestruction@GEN_DTINFO@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl GEN_DTINFO::PrepareForDestruction(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 41, byte_offset: 328, target_rva: 0x3B920, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 42, byte_offset: 336, target_rva: 0x3E310, target_id: Some("?IterationNotInProgress@GEN_DTINFO@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl GEN_DTINFO::IterationNotInProgress(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E850, slot: 43, byte_offset: 344, target_rva: 0x17A10, target_id: Some("?InitializeIteration@GEN_DTINFO@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl GEN_DTINFO::InitializeIteration(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9B0, slot: 0, byte_offset: 0, target_rva: 0x46880, target_id: Some("?Release@DYN_TYPEMEMBERS@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl DYN_TYPEMEMBERS::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9B0, slot: 1, byte_offset: 8, target_rva: 0x45460, target_id: Some("?AddRef@DYN_TYPEMEMBERS@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl DYN_TYPEMEMBERS::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9B0, slot: 2, byte_offset: 16, target_rva: 0x17CE0, target_id: Some("?GetTypeKind@DYN_TYPEMEMBERS@@UEAA?AW4tagTYPEKIND@@XZ"), target_name: Some("public: virtual enum tagTYPEKIND __cdecl DYN_TYPEMEMBERS::GetTypeKind(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9B0, slot: 3, byte_offset: 24, target_rva: 0x467A0, target_id: Some("?MakeLaidOut@DYN_TYPEMEMBERS@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl DYN_TYPEMEMBERS::MakeLaidOut(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9B0, slot: 4, byte_offset: 32, target_rva: 0x17CD0, target_id: Some("?IsLaidOut@DYN_TYPEMEMBERS@@UEAAHXZ"), target_name: Some("public: virtual int __cdecl DYN_TYPEMEMBERS::IsLaidOut(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9B0, slot: 5, byte_offset: 40, target_rva: 0x45C10, target_id: Some("?GetSize@DYN_TYPEMEMBERS@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl DYN_TYPEMEMBERS::GetSize(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 0, byte_offset: 0, target_rva: 0x5A520, target_id: Some("?QueryInterface@CDispTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: Some("?AddRef@CDispTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDispTypeInfo::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 2, byte_offset: 16, target_rva: 0x5A570, target_id: Some("?Release@CDispTypeInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDispTypeInfo::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 3, byte_offset: 24, target_rva: 0x5A1B0, target_id: Some("?GetTypeAttr@CDispTypeInfo@@UEAAJPEAPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetTypeAttr(struct tagTYPEATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 4, byte_offset: 32, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 5, byte_offset: 40, target_rva: 0x59B30, target_id: Some("?GetFuncDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 6, byte_offset: 48, target_rva: 0x17A20, target_id: Some("?GetVarDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetVarDesc(unsigned int, struct tagVARDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 7, byte_offset: 56, target_rva: 0x5A050, target_id: Some("?GetNames@CDispTypeInfo@@UEAAJJPEAPEAGIPEAI@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetNames(long, unsigned short * *, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 8, byte_offset: 64, target_rva: 0x5A190, target_id: Some("?GetRefTypeOfImplType@CDispTypeInfo@@UEAAJIPEAK@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetRefTypeOfImplType(unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 9, byte_offset: 72, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 10, byte_offset: 80, target_rva: 0x59CC0, target_id: Some("?GetIDsOfNames@CDispTypeInfo@@UEAAJPEAPEAGIPEAJ@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetIDsOfNames(unsigned short * *, unsigned int, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 11, byte_offset: 88, target_rva: 0x5A270, target_id: Some("?Invoke@CDispTypeInfo@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::Invoke(void *, long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 12, byte_offset: 96, target_rva: 0x59AC0, target_id: Some("?GetDocumentation@CDispTypeInfo@@UEAAJJPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 13, byte_offset: 104, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 14, byte_offset: 112, target_rva: 0x5A140, target_id: Some("?GetRefTypeInfo@CDispTypeInfo@@UEAAJKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CDispTypeInfo::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 15, byte_offset: 120, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 16, byte_offset: 128, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 17, byte_offset: 136, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 18, byte_offset: 144, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 19, byte_offset: 152, target_rva: 0x5A650, target_id: Some("?ReleaseTypeAttr@CDispTypeInfo@@UEAAXPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual void __cdecl CDispTypeInfo::ReleaseTypeAttr(struct tagTYPEATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 20, byte_offset: 160, target_rva: 0x5A5A0, target_id: Some("?ReleaseFuncDesc@CDispTypeInfo@@UEAAXPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual void __cdecl CDispTypeInfo::ReleaseFuncDesc(struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8E9E0, slot: 21, byte_offset: 168, target_rva: 0x179D0, target_id: Some("?ReleaseVarDesc@CDispTypeInfo@@UEAAXPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual void __cdecl CDispTypeInfo::ReleaseVarDesc(struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EA90, slot: 0, byte_offset: 0, target_rva: 0x5A940, target_id: Some("?QueryInterface@CStdDispUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStdDispUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EA90, slot: 1, byte_offset: 8, target_rva: 0x17BC0, target_id: Some("?AddRef@CStdDispUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStdDispUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EA90, slot: 2, byte_offset: 16, target_rva: 0x5A9E0, target_id: Some("?Release@CStdDispUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStdDispUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EAA8, slot: 0, byte_offset: 0, target_rva: 0x5A920, target_id: Some("?QueryInterface@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EAA8, slot: 1, byte_offset: 8, target_rva: 0x5A730, target_id: Some("?AddRef@CStdDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStdDisp::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EAA8, slot: 2, byte_offset: 16, target_rva: 0x5A9C0, target_id: Some("?Release@CStdDisp@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStdDisp::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EAA8, slot: 3, byte_offset: 24, target_rva: 0x5A890, target_id: Some("?GetTypeInfoCount@CStdDisp@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::GetTypeInfoCount(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EAA8, slot: 4, byte_offset: 32, target_rva: 0x5A860, target_id: Some("?GetTypeInfo@CStdDisp@@UEAAJIKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::GetTypeInfo(unsigned int, unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EAA8, slot: 5, byte_offset: 40, target_rva: 0x5A820, target_id: Some("?GetIDsOfNames@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::GetIDsOfNames(struct _GUID const &, unsigned short * *, unsigned int, unsigned long, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EAA8, slot: 6, byte_offset: 48, target_rva: 0x5A8A0, target_id: Some("?Invoke@CStdDisp@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CStdDisp::Invoke(long, struct _GUID const &, unsigned long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EAE0, slot: 0, byte_offset: 0, target_rva: 0x5B020, target_id: Some("?QueryInterface@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl COleAutomationPSFactory::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EAE0, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: Some("?AddRef@COleAutomationPSFactory@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl COleAutomationPSFactory::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EAE0, slot: 2, byte_offset: 16, target_rva: 0x5B070, target_id: Some("?Release@COleAutomationPSFactory@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl COleAutomationPSFactory::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EAE0, slot: 3, byte_offset: 24, target_rva: 0x5AB40, target_id: Some("?CreateProxy@COleAutomationPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl COleAutomationPSFactory::CreateProxy(struct IUnknown *, struct _GUID const &, struct IRpcProxyBuffer * *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EAE0, slot: 4, byte_offset: 32, target_rva: 0x5ADD0, target_id: Some("?CreateStub@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z"), target_name: Some("public: virtual long __cdecl COleAutomationPSFactory::CreateStub(struct _GUID const &, struct IUnknown *, struct IRpcStubBuffer * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB08, slot: 0, byte_offset: 0, target_rva: 0x110B0, target_id: Some("?QueryInterface@CStubRecordInfoCF@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfoCF::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB08, slot: 1, byte_offset: 8, target_rva: 0x172A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB08, slot: 2, byte_offset: 16, target_rva: 0x172A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB08, slot: 3, byte_offset: 24, target_rva: 0x5CA40, target_id: Some("?CreateInstance@CStubRecordInfoCF@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfoCF::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB08, slot: 4, byte_offset: 32, target_rva: 0x17A00, target_id: Some("?LockServer@CStubRecordInfoCF@@UEAAJH@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfoCF::LockServer(int)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB30, slot: 0, byte_offset: 0, target_rva: 0x5E900, target_id: Some("?QueryInterface@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB30, slot: 1, byte_offset: 8, target_rva: 0x172A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB30, slot: 2, byte_offset: 16, target_rva: 0x172A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB30, slot: 3, byte_offset: 24, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB30, slot: 4, byte_offset: 32, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB30, slot: 5, byte_offset: 40, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB30, slot: 6, byte_offset: 48, target_rva: 0x5FF80, target_id: Some("?UnmarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubRecordInfo::UnmarshalInterface(struct IStream *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB30, slot: 7, byte_offset: 56, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB30, slot: 8, byte_offset: 64, target_rva: 0x17A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB78, slot: 0, byte_offset: 0, target_rva: 0x20210, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB78, slot: 1, byte_offset: 8, target_rva: 0x201E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB78, slot: 2, byte_offset: 16, target_rva: 0x20240, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB78, slot: 3, byte_offset: 24, target_rva: 0x5F080, target_id: Some("?Size@CRecordInfo@@UEAAJPEAXK0PEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::Size(void *, unsigned long, void *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB78, slot: 4, byte_offset: 32, target_rva: 0x5E500, target_id: Some("?Marshal@CRecordInfo@@UEAAJPEAXK0KPEAEPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::Marshal(void *, unsigned long, void *, unsigned long, unsigned char *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB78, slot: 5, byte_offset: 40, target_rva: 0x5FEC0, target_id: Some("?Unmarshal@CRecordInfo@@UEAAJPEAXKKPEAEPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::Unmarshal(void *, unsigned long, unsigned long, unsigned char *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EB78, slot: 6, byte_offset: 48, target_rva: 0x5CEE0, target_id: Some("?Free@CRecordInfo@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::Free(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EBB0, slot: 0, byte_offset: 0, target_rva: 0x20200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EBB0, slot: 1, byte_offset: 8, target_rva: 0x201D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EBB0, slot: 2, byte_offset: 16, target_rva: 0x20230, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EBB0, slot: 3, byte_offset: 24, target_rva: 0x17A00, target_id: Some("?RequestTypeChange@CRecordInfo@@UEAAJW4tagCHANGEKIND@@PEAUITypeInfo@@PEAGPEAH@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RequestTypeChange(enum tagCHANGEKIND, struct ITypeInfo *, unsigned short *, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EBB0, slot: 4, byte_offset: 32, target_rva: 0x5C270, target_id: Some("?AfterTypeChange@CRecordInfo@@UEAAJW4tagCHANGEKIND@@PEAUITypeInfo@@PEAG@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::AfterTypeChange(enum tagCHANGEKIND, struct ITypeInfo *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EBD8, slot: 0, byte_offset: 0, target_rva: 0x201F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EBD8, slot: 1, byte_offset: 8, target_rva: 0x201C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EBD8, slot: 2, byte_offset: 16, target_rva: 0x20220, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EBD8, slot: 3, byte_offset: 24, target_rva: 0x17B10, target_id: Some("?GetUnmarshalClass@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetUnmarshalClass(struct _GUID const &, void *, unsigned long, void *, unsigned long, struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EBD8, slot: 4, byte_offset: 32, target_rva: 0x17B00, target_id: Some("?GetMarshalSizeMax@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetMarshalSizeMax(struct _GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EBD8, slot: 5, byte_offset: 40, target_rva: 0x5E5D0, target_id: Some("?MarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::MarshalInterface(struct IStream *, struct _GUID const &, void *, unsigned long, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EBD8, slot: 6, byte_offset: 48, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EBD8, slot: 7, byte_offset: 56, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EBD8, slot: 8, byte_offset: 64, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 0, byte_offset: 0, target_rva: 0x5E820, target_id: Some("?QueryInterface@CRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 1, byte_offset: 8, target_rva: 0x5C240, target_id: Some("?AddRef@CRecordInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CRecordInfo::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 2, byte_offset: 16, target_rva: 0x5EC60, target_id: Some("?Release@CRecordInfo@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CRecordInfo::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 3, byte_offset: 24, target_rva: 0x5EC30, target_id: Some("?RecordInit@CRecordInfo@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordInit(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 4, byte_offset: 32, target_rva: 0x17640, target_id: Some("?RecordClear@CRecordInfo@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordClear(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 5, byte_offset: 40, target_rva: 0x5E950, target_id: Some("?RecordCopy@CRecordInfo@@UEAAJPEAX0@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordCopy(void *, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 6, byte_offset: 48, target_rva: 0x5D1B0, target_id: Some("?GetGuid@CRecordInfo@@UEAAJPEAU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetGuid(struct _GUID *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 7, byte_offset: 56, target_rva: 0x5D250, target_id: Some("?GetName@CRecordInfo@@UEAAJPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetName(unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 8, byte_offset: 64, target_rva: 0x5D390, target_id: Some("?GetSize@CRecordInfo@@UEAAJPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetSize(unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 9, byte_offset: 72, target_rva: 0x5D3B0, target_id: Some("?GetTypeInfo@CRecordInfo@@UEAAJPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetTypeInfo(struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 10, byte_offset: 80, target_rva: 0x5CF70, target_id: Some("?GetField@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetField(void *, unsigned short const *, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 11, byte_offset: 88, target_rva: 0x5D110, target_id: Some("?GetFieldNoCopy@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetFieldNoCopy(void *, unsigned short const *, struct tagVARIANT *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 12, byte_offset: 96, target_rva: 0x5E6E0, target_id: Some("?PutField@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::PutField(unsigned long, void *, unsigned short const *, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 13, byte_offset: 104, target_rva: 0x5E780, target_id: Some("?PutFieldNoCopy@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::PutFieldNoCopy(unsigned long, void *, unsigned short const *, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 14, byte_offset: 112, target_rva: 0x5D000, target_id: Some("?GetFieldNames@CRecordInfo@@UEAAJPEAKPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetFieldNames(unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 15, byte_offset: 120, target_rva: 0x5D8A0, target_id: Some("?IsMatchingType@CRecordInfo@@UEAAHPEAUIRecordInfo@@@Z"), target_name: Some("public: virtual int __cdecl CRecordInfo::IsMatchingType(struct IRecordInfo *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 16, byte_offset: 128, target_rva: 0x5EA80, target_id: Some("?RecordCreate@CRecordInfo@@UEAAPEAXXZ"), target_name: Some("public: virtual void * __cdecl CRecordInfo::RecordCreate(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 17, byte_offset: 136, target_rva: 0x5EAC0, target_id: Some("?RecordCreateCopy@CRecordInfo@@UEAAJPEAXPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordCreateCopy(void *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 18, byte_offset: 144, target_rva: 0x5EBF0, target_id: Some("?RecordDestroy@CRecordInfo@@UEAAJPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::RecordDestroy(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 19, byte_offset: 152, target_rva: 0x5D2A0, target_id: Some("?GetRefRecordInfo@CRecordInfo@@UEAAJKPEAPEAUIRecordInfo@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetRefRecordInfo(unsigned long, struct IRecordInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 20, byte_offset: 160, target_rva: 0x2EF40, target_id: Some("?FieldClear@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::FieldClear(struct tagTYPEDESC *, void *, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 21, byte_offset: 168, target_rva: 0x5CC30, target_id: Some("?FieldCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK1@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::FieldCopy(struct tagTYPEDESC *, void *, unsigned long, void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 22, byte_offset: 176, target_rva: 0x5C0A0, target_id: Some("?ActualSize@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAKPEAG@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::ActualSize(struct tagTYPEDESC *, unsigned long *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 23, byte_offset: 184, target_rva: 0x5EE20, target_id: Some("?ReleaseTdesc@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::ReleaseTdesc(struct tagTYPEDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 24, byte_offset: 192, target_rva: 0x5D1F0, target_id: Some("?GetHRefOfRecordInfo@CRecordInfo@@UEAAJPEAUIRecordInfo@@PEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::GetHRefOfRecordInfo(struct IRecordInfo *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 25, byte_offset: 200, target_rva: 0x5DA50, target_id: Some("?MakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::MakeVar(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 26, byte_offset: 208, target_rva: 0x5E0D0, target_id: Some("?MakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAPEAUtagSAFEARRAY@@PEAXKPEAUtagVARIANT@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::MakeVarNoCopy(struct tagTYPEDESC *, struct tagSAFEARRAY * *, void *, unsigned long, struct tagVARIANT *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 27, byte_offset: 216, target_rva: 0x5F130, target_id: Some("?TakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::TakeVar(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 28, byte_offset: 224, target_rva: 0x5FC60, target_id: Some("?TakeVarRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::TakeVarRef(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 29, byte_offset: 232, target_rva: 0x5F7C0, target_id: Some("?TakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::TakeVarNoCopy(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 30, byte_offset: 240, target_rva: 0x5FC00, target_id: Some("?TakeVarNoCopyRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::TakeVarNoCopyRef(struct tagTYPEDESC *, void *, unsigned long, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EC20, slot: 31, byte_offset: 248, target_rva: 0x5D530, target_id: Some("?IndexOfField@CRecordInfo@@UEAAJPEBGPEAK@Z"), target_name: Some("public: virtual long __cdecl CRecordInfo::IndexOfField(unsigned short const *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED20, slot: 0, byte_offset: 0, target_rva: 0x20270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED20, slot: 1, byte_offset: 8, target_rva: 0x20250, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED20, slot: 2, byte_offset: 16, target_rva: 0x20290, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED20, slot: 3, byte_offset: 24, target_rva: 0x68000, target_id: Some("?ReleaseMarshalBuffer@CPriv@CProxUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z"), target_name: Some("public: virtual long __cdecl CProxUniv::CPriv::ReleaseMarshalBuffer(struct tagRPCOLEMESSAGE *, unsigned long, struct IUnknown *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED40, slot: 0, byte_offset: 0, target_rva: 0x67E20, target_id: Some("?QueryInterface@CPriv@CProxUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CProxUniv::CPriv::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED40, slot: 1, byte_offset: 8, target_rva: 0x17960, target_id: Some("?AddRef@CPriv@CProxUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CProxUniv::CPriv::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED40, slot: 2, byte_offset: 16, target_rva: 0x67F70, target_id: Some("?Release@CPriv@CProxUniv@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CProxUniv::CPriv::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED40, slot: 3, byte_offset: 24, target_rva: 0x66FB0, target_id: Some("?Connect@CPriv@CProxUniv@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CProxUniv::CPriv::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED40, slot: 4, byte_offset: 32, target_rva: 0x67300, target_id: Some("?Disconnect@CPriv@CProxUniv@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CProxUniv::CPriv::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED68, slot: 0, byte_offset: 0, target_rva: 0x69D70, target_id: Some("?QueryInterface@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED68, slot: 1, byte_offset: 8, target_rva: 0x69070, target_id: Some("?AddRef@CPDDispImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDDispImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED68, slot: 2, byte_offset: 16, target_rva: 0x69E70, target_id: Some("?Release@CPDDispImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDDispImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED68, slot: 3, byte_offset: 24, target_rva: 0x69210, target_id: Some("?GetTypeInfoCount@CPDDispImpl@@UEAAJPEAI@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::GetTypeInfoCount(unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED68, slot: 4, byte_offset: 32, target_rva: 0x691E0, target_id: Some("?GetTypeInfo@CPDDispImpl@@UEAAJIKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::GetTypeInfo(unsigned int, unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED68, slot: 5, byte_offset: 40, target_rva: 0x691A0, target_id: Some("?GetIDsOfNames@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::GetIDsOfNames(struct _GUID const &, unsigned short * *, unsigned int, unsigned long, long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED68, slot: 6, byte_offset: 48, target_rva: 0x69220, target_id: Some("?Invoke@CPDDispImpl@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CPDDispImpl::Invoke(long, struct _GUID const &, unsigned long, unsigned short, struct tagDISPPARAMS *, struct tagVARIANT *, struct tagEXCEPINFO *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8ED68, slot: 7, byte_offset: 56, target_rva: 0x69ED0, target_id: Some("?SysKind@CPDDispImpl@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CPDDispImpl::SysKind(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDA8, slot: 0, byte_offset: 0, target_rva: 0x69D90, target_id: Some("?QueryInterface@CPDProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPDProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDA8, slot: 1, byte_offset: 8, target_rva: 0x17B70, target_id: Some("?AddRef@CPDProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDA8, slot: 2, byte_offset: 16, target_rva: 0x69E90, target_id: Some("?Release@CPDProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDA8, slot: 3, byte_offset: 24, target_rva: 0x69090, target_id: Some("?Connect@CPDProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPDProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDA8, slot: 4, byte_offset: 32, target_rva: 0x69160, target_id: Some("?Disconnect@CPDProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPDProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDD0, slot: 0, byte_offset: 0, target_rva: 0x69DA0, target_id: Some("?QueryInterface@CPDUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPDUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDD0, slot: 1, byte_offset: 8, target_rva: 0x17C20, target_id: Some("?AddRef@CPDUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDD0, slot: 2, byte_offset: 16, target_rva: 0x69EA0, target_id: Some("?Release@CPDUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPDUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDE8, slot: 0, byte_offset: 0, target_rva: 0x6D1B0, target_id: Some("?QueryInterface@CPEVEnumVARIANTImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDE8, slot: 1, byte_offset: 8, target_rva: 0x69FE0, target_id: Some("?AddRef@CPEVEnumVARIANTImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVEnumVARIANTImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDE8, slot: 2, byte_offset: 16, target_rva: 0x6D2B0, target_id: Some("?Release@CPEVEnumVARIANTImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVEnumVARIANTImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDE8, slot: 3, byte_offset: 24, target_rva: 0x6A1B0, target_id: Some("?Next@CPEVEnumVARIANTImpl@@UEAAJKPEAUtagVARIANT@@PEAK@Z"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::Next(unsigned long, struct tagVARIANT *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDE8, slot: 4, byte_offset: 32, target_rva: 0x6A5D0, target_id: Some("?Skip@CPEVEnumVARIANTImpl@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::Skip(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDE8, slot: 5, byte_offset: 40, target_rva: 0x6A500, target_id: Some("?Reset@CPEVEnumVARIANTImpl@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::Reset(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EDE8, slot: 6, byte_offset: 48, target_rva: 0x6A000, target_id: Some("?Clone@CPEVEnumVARIANTImpl@@UEAAJPEAPEAUIEnumVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPEVEnumVARIANTImpl::Clone(struct IEnumVARIANT * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE20, slot: 0, byte_offset: 0, target_rva: 0x6A3C0, target_id: Some("?QueryInterface@CPEVProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPEVProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE20, slot: 1, byte_offset: 8, target_rva: 0x17B30, target_id: Some("?AddRef@CPEVProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE20, slot: 2, byte_offset: 16, target_rva: 0x6A480, target_id: Some("?Release@CPEVProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE20, slot: 3, byte_offset: 24, target_rva: 0x6A100, target_id: Some("?Connect@CPEVProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPEVProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE20, slot: 4, byte_offset: 32, target_rva: 0x6A890, target_id: Some("?Disconnect@CPEVProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPEVProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE48, slot: 0, byte_offset: 0, target_rva: 0x6A3D0, target_id: Some("?QueryInterface@CPEVUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPEVUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE48, slot: 1, byte_offset: 8, target_rva: 0x17BE0, target_id: Some("?AddRef@CPEVUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE48, slot: 2, byte_offset: 16, target_rva: 0x6A490, target_id: Some("?Release@CPEVUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPEVUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 0, byte_offset: 0, target_rva: 0x6D1B0, target_id: Some("?QueryInterface@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 1, byte_offset: 8, target_rva: 0x69FE0, target_id: Some("?AddRef@CPTITypeInfoImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTITypeInfoImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 2, byte_offset: 16, target_rva: 0x6D2B0, target_id: Some("?Release@CPTITypeInfoImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTITypeInfoImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 3, byte_offset: 24, target_rva: 0x6C480, target_id: Some("?GetTypeAttr@CPTITypeInfoImpl@@UEAAJPEAPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetTypeAttr(struct tagTYPEATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 4, byte_offset: 32, target_rva: 0x6C630, target_id: Some("?GetTypeComp@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 5, byte_offset: 40, target_rva: 0x6B9D0, target_id: Some("?GetFuncDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetFuncDesc(unsigned int, struct tagFUNCDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 6, byte_offset: 48, target_rva: 0x6CA30, target_id: Some("?GetVarDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetVarDesc(unsigned int, struct tagVARDESC * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 7, byte_offset: 56, target_rva: 0x6BEE0, target_id: Some("?GetNames@CPTITypeInfoImpl@@UEAAJJPEAPEAGIPEAI@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetNames(long, unsigned short * *, unsigned int, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 8, byte_offset: 64, target_rva: 0x6C310, target_id: Some("?GetRefTypeOfImplType@CPTITypeInfoImpl@@UEAAJIPEAK@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetRefTypeOfImplType(unsigned int, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 9, byte_offset: 72, target_rva: 0x6BD70, target_id: Some("?GetImplTypeFlags@CPTITypeInfoImpl@@UEAAJIPEAH@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetImplTypeFlags(unsigned int, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 10, byte_offset: 80, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 11, byte_offset: 88, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 12, byte_offset: 96, target_rva: 0x6B5E0, target_id: Some("?GetDocumentation@CPTITypeInfoImpl@@UEAAJJPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 13, byte_offset: 104, target_rva: 0x6B2F0, target_id: Some("?GetDllEntry@CPTITypeInfoImpl@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetDllEntry(long, enum tagINVOKEKIND, unsigned short * *, unsigned short * *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 14, byte_offset: 112, target_rva: 0x6C1D0, target_id: Some("?GetRefTypeInfo@CPTITypeInfoImpl@@UEAAJKPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetRefTypeInfo(unsigned long, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 15, byte_offset: 120, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 16, byte_offset: 128, target_rva: 0x6A740, target_id: Some("?CreateInstance@CPTITypeInfoImpl@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::CreateInstance(struct IUnknown *, struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 17, byte_offset: 136, target_rva: 0x4DAB0, target_id: Some("?GetMops@CPTITypeInfoImpl@@UEAAJJPEAPEAG@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetMops(long, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 18, byte_offset: 144, target_rva: 0x6AED0, target_id: Some("?GetContainingTypeLib@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeLib@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetContainingTypeLib(struct ITypeLib * *, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 19, byte_offset: 152, target_rva: 0x6D340, target_id: Some("?ReleaseTypeAttr@CPTITypeInfoImpl@@UEAAXPEAUtagTYPEATTR@@@Z"), target_name: Some("public: virtual void __cdecl CPTITypeInfoImpl::ReleaseTypeAttr(struct tagTYPEATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 20, byte_offset: 160, target_rva: 0x87B60, target_id: Some("?ReleaseFuncDesc@CPTITypeInfoImpl@@UEAAXPEAUtagFUNCDESC@@@Z"), target_name: Some("public: virtual void __cdecl CPTITypeInfoImpl::ReleaseFuncDesc(struct tagFUNCDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 21, byte_offset: 168, target_rva: 0x87B70, target_id: Some("?ReleaseVarDesc@CPTITypeInfoImpl@@UEAAXPEAUtagVARDESC@@@Z"), target_name: Some("public: virtual void __cdecl CPTITypeInfoImpl::ReleaseVarDesc(struct tagVARDESC *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 22, byte_offset: 176, target_rva: 0x6C890, target_id: Some("?GetTypeKind@CPTITypeInfoImpl@@UEAAJPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetTypeKind(enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 23, byte_offset: 184, target_rva: 0x6C740, target_id: Some("?GetTypeFlags@CPTITypeInfoImpl@@UEAAJPEAK@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetTypeFlags(unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 24, byte_offset: 192, target_rva: 0x6BB90, target_id: Some("?GetFuncIndexOfMemId@CPTITypeInfoImpl@@UEAAJJW4tagINVOKEKIND@@PEAI@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetFuncIndexOfMemId(long, enum tagINVOKEKIND, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 25, byte_offset: 200, target_rva: 0x6CBF0, target_id: Some("?GetVarIndexOfMemId@CPTITypeInfoImpl@@UEAAJJPEAI@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetVarIndexOfMemId(long, unsigned int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 26, byte_offset: 208, target_rva: 0x6B040, target_id: Some("?GetCustData@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 27, byte_offset: 216, target_rva: 0x6B980, target_id: Some("?GetFuncCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetFuncCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 28, byte_offset: 224, target_rva: 0x6C170, target_id: Some("?GetParamCustData@CPTITypeInfoImpl@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetParamCustData(unsigned int, unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 29, byte_offset: 232, target_rva: 0x6C9E0, target_id: Some("?GetVarCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetVarCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 30, byte_offset: 240, target_rva: 0x6BD20, target_id: Some("?GetImplTypeCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetImplTypeCustData(unsigned int, struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 31, byte_offset: 248, target_rva: 0x6B5A0, target_id: Some("?GetDocumentation2@CPTITypeInfoImpl@@UEAAJJKPEAPEAGPEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetDocumentation2(long, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 32, byte_offset: 256, target_rva: 0x6AD30, target_id: Some("?GetAllCustData@CPTITypeInfoImpl@@UEAAJPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllCustData(struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 33, byte_offset: 264, target_rva: 0x6AD80, target_id: Some("?GetAllFuncCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllFuncCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 34, byte_offset: 272, target_rva: 0x6AE20, target_id: Some("?GetAllParamCustData@CPTITypeInfoImpl@@UEAAJIIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllParamCustData(unsigned int, unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 35, byte_offset: 280, target_rva: 0x6AE80, target_id: Some("?GetAllVarCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllVarCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 36, byte_offset: 288, target_rva: 0x6ADD0, target_id: Some("?GetAllImplTypeCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTITypeInfoImpl::GetAllImplTypeCustData(unsigned int, struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EE60, slot: 37, byte_offset: 296, target_rva: 0x6B610, target_id: Some("?GetDocumentationX@CPTITypeInfoImpl@@EEAAJJPEAPEAG0PEAK0KK@Z"), target_name: Some("private: virtual long __cdecl CPTITypeInfoImpl::GetDocumentationX(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *, unsigned long, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EF90, slot: 0, byte_offset: 0, target_rva: 0x6D1A0, target_id: Some("?QueryInterface@CPTIProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTIProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EF90, slot: 1, byte_offset: 8, target_rva: 0x17B30, target_id: Some("?AddRef@CPTIProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTIProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EF90, slot: 2, byte_offset: 16, target_rva: 0x6D2A0, target_id: Some("?Release@CPTIProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTIProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EF90, slot: 3, byte_offset: 24, target_rva: 0x6A100, target_id: Some("?Connect@CPTIProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPTIProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EF90, slot: 4, byte_offset: 32, target_rva: 0x6A890, target_id: Some("?Disconnect@CPTIProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPTIProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFB8, slot: 0, byte_offset: 0, target_rva: 0x6D1D0, target_id: Some("?QueryInterface@CPTIUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTIUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFB8, slot: 1, byte_offset: 8, target_rva: 0x17BE0, target_id: Some("?AddRef@CPTIUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTIUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFB8, slot: 2, byte_offset: 16, target_rva: 0x6D2D0, target_id: Some("?Release@CPTIUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTIUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 0, byte_offset: 0, target_rva: 0x6F9E0, target_id: Some("?QueryInterface@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 1, byte_offset: 8, target_rva: 0x6F410, target_id: Some("?AddRef@CPTLibTypeLibImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibTypeLibImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 2, byte_offset: 16, target_rva: 0x6FAB0, target_id: Some("?Release@CPTLibTypeLibImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibTypeLibImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 3, byte_offset: 24, target_rva: 0x6E9F0, target_id: Some("?GetTypeInfoCount@CPTLibTypeLibImpl@@UEAAIXZ"), target_name: Some("public: virtual unsigned int __cdecl CPTLibTypeLibImpl::GetTypeInfoCount(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 4, byte_offset: 32, target_rva: 0x6E8B0, target_id: Some("?GetTypeInfo@CPTLibTypeLibImpl@@UEAAJIPEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeInfo(unsigned int, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 5, byte_offset: 40, target_rva: 0x6EB60, target_id: Some("?GetTypeInfoType@CPTLibTypeLibImpl@@UEAAJIPEAW4tagTYPEKIND@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeInfoType(unsigned int, enum tagTYPEKIND *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 6, byte_offset: 48, target_rva: 0x6EA20, target_id: Some("?GetTypeInfoOfGuid@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeInfoOfGuid(struct _GUID const &, struct ITypeInfo * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 7, byte_offset: 56, target_rva: 0x6E4C0, target_id: Some("?GetLibAttr@CPTLibTypeLibImpl@@UEAAJPEAPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetLibAttr(struct tagTLIBATTR * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 8, byte_offset: 64, target_rva: 0x6E7A0, target_id: Some("?GetTypeComp@CPTLibTypeLibImpl@@UEAAJPEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetTypeComp(struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 9, byte_offset: 72, target_rva: 0x6E0F0, target_id: Some("?GetDocumentation@CPTLibTypeLibImpl@@UEAAJHPEAPEAG0PEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 10, byte_offset: 80, target_rva: 0x6ECD0, target_id: Some("?IsName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAH@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::IsName(unsigned short *, unsigned long, int *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 11, byte_offset: 88, target_rva: 0x6DCD0, target_id: Some("?FindName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::FindName(unsigned short *, unsigned long, struct ITypeInfo * *, long *, unsigned short *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 12, byte_offset: 96, target_rva: 0x6F1C0, target_id: Some("?ReleaseTLibAttr@CPTLibTypeLibImpl@@UEAAXPEAUtagTLIBATTR@@@Z"), target_name: Some("public: virtual void __cdecl CPTLibTypeLibImpl::ReleaseTLibAttr(struct tagTLIBATTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 13, byte_offset: 104, target_rva: 0x6E060, target_id: Some("?GetCustData@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetCustData(struct _GUID const &, struct tagVARIANT *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 14, byte_offset: 112, target_rva: 0x6E600, target_id: Some("?GetLibStatistics@CPTLibTypeLibImpl@@UEAAJPEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetLibStatistics(unsigned long *, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 15, byte_offset: 120, target_rva: 0x6E0B0, target_id: Some("?GetDocumentation2@CPTLibTypeLibImpl@@UEAAJHKPEAPEAGPEAK0@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetDocumentation2(int, unsigned long, unsigned short * *, unsigned long *, unsigned short * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 16, byte_offset: 128, target_rva: 0x6E010, target_id: Some("?GetAllCustData@CPTLibTypeLibImpl@@UEAAJPEAUtagCUSTDATA@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibTypeLibImpl::GetAllCustData(struct tagCUSTDATA *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8EFD0, slot: 17, byte_offset: 136, target_rva: 0x6E120, target_id: Some("?GetDocumentationX@CPTLibTypeLibImpl@@EEAAJHPEAPEAG0PEAK0KK@Z"), target_name: Some("private: virtual long __cdecl CPTLibTypeLibImpl::GetDocumentationX(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *, unsigned long, unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F060, slot: 0, byte_offset: 0, target_rva: 0x6EEF0, target_id: Some("?QueryInterface@CPTLibProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTLibProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F060, slot: 1, byte_offset: 8, target_rva: 0x17B50, target_id: Some("?AddRef@CPTLibProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F060, slot: 2, byte_offset: 16, target_rva: 0x6F140, target_id: Some("?Release@CPTLibProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F060, slot: 3, byte_offset: 24, target_rva: 0x6DAC0, target_id: Some("?Connect@CPTLibProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPTLibProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F060, slot: 4, byte_offset: 32, target_rva: 0x6DB90, target_id: Some("?Disconnect@CPTLibProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPTLibProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F088, slot: 0, byte_offset: 0, target_rva: 0x6EF00, target_id: Some("?QueryInterface@CPTLibUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTLibUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F088, slot: 1, byte_offset: 8, target_rva: 0x17C00, target_id: Some("?AddRef@CPTLibUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F088, slot: 2, byte_offset: 16, target_rva: 0x6F150, target_id: Some("?Release@CPTLibUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTLibUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F0A0, slot: 0, byte_offset: 0, target_rva: 0x6F9E0, target_id: Some("?QueryInterface@CPTCompTypeCompImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTCompTypeCompImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F0A0, slot: 1, byte_offset: 8, target_rva: 0x6F410, target_id: Some("?AddRef@CPTCompTypeCompImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompTypeCompImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F0A0, slot: 2, byte_offset: 16, target_rva: 0x6FAB0, target_id: Some("?Release@CPTCompTypeCompImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompTypeCompImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F0A0, slot: 3, byte_offset: 24, target_rva: 0x6F430, target_id: Some("?Bind@CPTCompTypeCompImpl@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z"), target_name: Some("public: virtual long __cdecl CPTCompTypeCompImpl::Bind(unsigned short *, unsigned long, unsigned short, struct ITypeInfo * *, enum tagDESCKIND *, union tagBINDPTR *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F0A0, slot: 4, byte_offset: 32, target_rva: 0x6F730, target_id: Some("?BindType@CPTCompTypeCompImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z"), target_name: Some("public: virtual long __cdecl CPTCompTypeCompImpl::BindType(unsigned short *, unsigned long, struct ITypeInfo * *, struct ITypeComp * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F0C8, slot: 0, byte_offset: 0, target_rva: 0x6F9D0, target_id: Some("?QueryInterface@CPTCompProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTCompProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F0C8, slot: 1, byte_offset: 8, target_rva: 0x17B50, target_id: Some("?AddRef@CPTCompProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F0C8, slot: 2, byte_offset: 16, target_rva: 0x6FAA0, target_id: Some("?Release@CPTCompProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F0C8, slot: 3, byte_offset: 24, target_rva: 0x6F910, target_id: Some("?Connect@CPTCompProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPTCompProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F0C8, slot: 4, byte_offset: 32, target_rva: 0x6DB90, target_id: Some("?Disconnect@CPTCompProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPTCompProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F0F0, slot: 0, byte_offset: 0, target_rva: 0x6FA00, target_id: Some("?QueryInterface@CPTCompUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPTCompUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F0F0, slot: 1, byte_offset: 8, target_rva: 0x17C00, target_id: Some("?AddRef@CPTCompUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F0F0, slot: 2, byte_offset: 16, target_rva: 0x6FAD0, target_id: Some("?Release@CPTCompUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPTCompUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F108, slot: 0, byte_offset: 0, target_rva: 0x6D1B0, target_id: Some("?QueryInterface@CPSupErrSupImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSupErrSupImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F108, slot: 1, byte_offset: 8, target_rva: 0x69FE0, target_id: Some("?AddRef@CPSupErrSupImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrSupImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F108, slot: 2, byte_offset: 16, target_rva: 0x6D2B0, target_id: Some("?Release@CPSupErrSupImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrSupImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F108, slot: 3, byte_offset: 24, target_rva: 0x6FCE0, target_id: Some("?InterfaceSupportsErrorInfo@CPSupErrSupImpl@@UEAAJAEBU_GUID@@@Z"), target_name: Some("public: virtual long __cdecl CPSupErrSupImpl::InterfaceSupportsErrorInfo(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F128, slot: 0, byte_offset: 0, target_rva: 0x6FE10, target_id: Some("?QueryInterface@CPSupErrProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSupErrProxImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F128, slot: 1, byte_offset: 8, target_rva: 0x17B30, target_id: Some("?AddRef@CPSupErrProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrProxImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F128, slot: 2, byte_offset: 16, target_rva: 0x6FED0, target_id: Some("?Release@CPSupErrProxImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrProxImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F128, slot: 3, byte_offset: 24, target_rva: 0x6A100, target_id: Some("?Connect@CPSupErrProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPSupErrProxImpl::Connect(struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F128, slot: 4, byte_offset: 32, target_rva: 0x6A890, target_id: Some("?Disconnect@CPSupErrProxImpl@@UEAAXXZ"), target_name: Some("public: virtual void __cdecl CPSupErrProxImpl::Disconnect(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F150, slot: 0, byte_offset: 0, target_rva: 0x6FE20, target_id: Some("?QueryInterface@CPSupErrUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSupErrUnkImpl::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F150, slot: 1, byte_offset: 8, target_rva: 0x17BE0, target_id: Some("?AddRef@CPSupErrUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrUnkImpl::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F150, slot: 2, byte_offset: 16, target_rva: 0x6FEE0, target_id: Some("?Release@CPSupErrUnkImpl@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CPSupErrUnkImpl::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F168, slot: 0, byte_offset: 0, target_rva: 0xFCC0, target_id: Some("?QueryInterface@CPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSFactory::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F168, slot: 1, byte_offset: 8, target_rva: 0x172A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F168, slot: 2, byte_offset: 16, target_rva: 0x172A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F168, slot: 3, byte_offset: 24, target_rva: 0xFFA0, target_id: Some("?CreateProxy@CPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CPSFactory::CreateProxy(struct IUnknown *, struct _GUID const &, struct IRpcProxyBuffer * *, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F168, slot: 4, byte_offset: 32, target_rva: 0xFD10, target_id: Some("?CreateStub@CPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CPSFactory::CreateStub(struct _GUID const &, struct IUnknown *, struct IRpcStubBuffer * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F190, slot: 0, byte_offset: 0, target_rva: 0x75360, target_id: Some("?QueryInterface@CDispWrapper@CDispStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CDispStubWrapper::CDispWrapper::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F190, slot: 1, byte_offset: 8, target_rva: 0x172A0, target_id: Some("?AddRef@CDispWrapper@CDispStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDispStubWrapper::CDispWrapper::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F190, slot: 2, byte_offset: 16, target_rva: 0x753B0, target_id: Some("?Release@CDispWrapper@CDispStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CDispStubWrapper::CDispWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 0, byte_offset: 0, target_rva: 0x107B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 2, byte_offset: 16, target_rva: 0x106B0, target_id: Some("?Release@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 3, byte_offset: 24, target_rva: 0x10750, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 4, byte_offset: 32, target_rva: 0x10700, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 5, byte_offset: 40, target_rva: 0x751E0, target_id: Some("?Invoke@CDispStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z"), target_name: Some("public: virtual long __cdecl CDispStubWrapper::Invoke(struct tagRPCOLEMESSAGE *, struct IRpcChannelBuffer *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 6, byte_offset: 48, target_rva: 0x75320, target_id: Some("?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z"), target_name: Some("public: virtual struct IRpcStubBuffer * __cdecl CStubWrapper::IsIIDSupported(struct _GUID const &)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 7, byte_offset: 56, target_rva: 0x75130, target_id: Some("?CountRefs@CStubWrapper@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStubWrapper::CountRefs(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 8, byte_offset: 64, target_rva: 0x75190, target_id: Some("?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStubWrapper::DebugServerQueryInterface(void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 9, byte_offset: 72, target_rva: 0x751C0, target_id: Some("?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z"), target_name: Some("public: virtual void __cdecl CStubWrapper::DebugServerRelease(void *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 10, byte_offset: 80, target_rva: 0x750F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 11, byte_offset: 88, target_rva: 0x81440, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 12, byte_offset: 96, target_rva: 0x81340, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 13, byte_offset: 104, target_rva: 0x81460, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 14, byte_offset: 112, target_rva: 0x79630, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 15, byte_offset: 120, target_rva: 0x7AB00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 16, byte_offset: 128, target_rva: 0x7BFD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 17, byte_offset: 136, target_rva: 0x7D4A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 18, byte_offset: 144, target_rva: 0x7E970, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 19, byte_offset: 152, target_rva: 0x7FE40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 20, byte_offset: 160, target_rva: 0x81310, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 21, byte_offset: 168, target_rva: 0x75A30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 22, byte_offset: 176, target_rva: 0x75C40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 23, byte_offset: 184, target_rva: 0x75E50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 24, byte_offset: 192, target_rva: 0x76060, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 25, byte_offset: 200, target_rva: 0x76270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 26, byte_offset: 208, target_rva: 0x76480, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 27, byte_offset: 216, target_rva: 0x76690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 28, byte_offset: 224, target_rva: 0x768A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 29, byte_offset: 232, target_rva: 0x76AB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 30, byte_offset: 240, target_rva: 0x76CC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 31, byte_offset: 248, target_rva: 0x76ED0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 32, byte_offset: 256, target_rva: 0x770E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 33, byte_offset: 264, target_rva: 0x772F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 34, byte_offset: 272, target_rva: 0x77500, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 35, byte_offset: 280, target_rva: 0x77710, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 36, byte_offset: 288, target_rva: 0x77920, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 37, byte_offset: 296, target_rva: 0x77B30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 38, byte_offset: 304, target_rva: 0x77D40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 39, byte_offset: 312, target_rva: 0x77F50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 40, byte_offset: 320, target_rva: 0x78160, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 41, byte_offset: 328, target_rva: 0x78370, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 42, byte_offset: 336, target_rva: 0x78580, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 43, byte_offset: 344, target_rva: 0x78790, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 44, byte_offset: 352, target_rva: 0x789A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 45, byte_offset: 360, target_rva: 0x78BB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 46, byte_offset: 368, target_rva: 0x78DC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 47, byte_offset: 376, target_rva: 0x78FD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 48, byte_offset: 384, target_rva: 0x791E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 49, byte_offset: 392, target_rva: 0x793F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 50, byte_offset: 400, target_rva: 0x79600, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 51, byte_offset: 408, target_rva: 0x79840, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 52, byte_offset: 416, target_rva: 0x79A50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 53, byte_offset: 424, target_rva: 0x79C60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 54, byte_offset: 432, target_rva: 0x79E70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 55, byte_offset: 440, target_rva: 0x7A080, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 56, byte_offset: 448, target_rva: 0x7A290, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 57, byte_offset: 456, target_rva: 0x7A4A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 58, byte_offset: 464, target_rva: 0x7A6B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 59, byte_offset: 472, target_rva: 0x7A8C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 60, byte_offset: 480, target_rva: 0x7AAD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 61, byte_offset: 488, target_rva: 0x7AD10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 62, byte_offset: 496, target_rva: 0x7AF20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 63, byte_offset: 504, target_rva: 0x7B130, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 64, byte_offset: 512, target_rva: 0x7B340, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 65, byte_offset: 520, target_rva: 0x7B550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 66, byte_offset: 528, target_rva: 0x7B760, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 67, byte_offset: 536, target_rva: 0x7B970, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 68, byte_offset: 544, target_rva: 0x7BB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 69, byte_offset: 552, target_rva: 0x7BD90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 70, byte_offset: 560, target_rva: 0x7BFA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 71, byte_offset: 568, target_rva: 0x7C1E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 72, byte_offset: 576, target_rva: 0x7C3F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 73, byte_offset: 584, target_rva: 0x7C600, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 74, byte_offset: 592, target_rva: 0x7C810, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 75, byte_offset: 600, target_rva: 0x7CA20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 76, byte_offset: 608, target_rva: 0x7CC30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 77, byte_offset: 616, target_rva: 0x7CE40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 78, byte_offset: 624, target_rva: 0x7D050, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 79, byte_offset: 632, target_rva: 0x7D260, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 80, byte_offset: 640, target_rva: 0x7D470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 81, byte_offset: 648, target_rva: 0x7D6B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 82, byte_offset: 656, target_rva: 0x7D8C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 83, byte_offset: 664, target_rva: 0x7DAD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 84, byte_offset: 672, target_rva: 0x7DCE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 85, byte_offset: 680, target_rva: 0x7DEF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 86, byte_offset: 688, target_rva: 0x7E100, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 87, byte_offset: 696, target_rva: 0x7E310, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 88, byte_offset: 704, target_rva: 0x7E520, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 89, byte_offset: 712, target_rva: 0x7E730, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 90, byte_offset: 720, target_rva: 0x7E940, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 91, byte_offset: 728, target_rva: 0x7EB80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 92, byte_offset: 736, target_rva: 0x7ED90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 93, byte_offset: 744, target_rva: 0x7EFA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 94, byte_offset: 752, target_rva: 0x7F1B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 95, byte_offset: 760, target_rva: 0x7F3C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 96, byte_offset: 768, target_rva: 0x7F5D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 97, byte_offset: 776, target_rva: 0x7F7E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 98, byte_offset: 784, target_rva: 0x7F9F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 99, byte_offset: 792, target_rva: 0x7FC00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 100, byte_offset: 800, target_rva: 0x7FE10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 101, byte_offset: 808, target_rva: 0x80050, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 102, byte_offset: 816, target_rva: 0x80260, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 103, byte_offset: 824, target_rva: 0x80470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 104, byte_offset: 832, target_rva: 0x80680, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 105, byte_offset: 840, target_rva: 0x80890, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 106, byte_offset: 848, target_rva: 0x80AA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 107, byte_offset: 856, target_rva: 0x80CB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 108, byte_offset: 864, target_rva: 0x80EC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 109, byte_offset: 872, target_rva: 0x810D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 110, byte_offset: 880, target_rva: 0x812E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 111, byte_offset: 888, target_rva: 0x755B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 112, byte_offset: 896, target_rva: 0x757C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 113, byte_offset: 904, target_rva: 0x758B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 114, byte_offset: 912, target_rva: 0x758E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 115, byte_offset: 920, target_rva: 0x75910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 116, byte_offset: 928, target_rva: 0x75940, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 117, byte_offset: 936, target_rva: 0x75970, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 118, byte_offset: 944, target_rva: 0x759A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 119, byte_offset: 952, target_rva: 0x759D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 120, byte_offset: 960, target_rva: 0x75A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 121, byte_offset: 968, target_rva: 0x75A60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 122, byte_offset: 976, target_rva: 0x75A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 123, byte_offset: 984, target_rva: 0x75AC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 124, byte_offset: 992, target_rva: 0x75AF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 125, byte_offset: 1000, target_rva: 0x75B20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 126, byte_offset: 1008, target_rva: 0x75B50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 127, byte_offset: 1016, target_rva: 0x75B80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 128, byte_offset: 1024, target_rva: 0x75BB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 129, byte_offset: 1032, target_rva: 0x75BE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 130, byte_offset: 1040, target_rva: 0x75C10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 131, byte_offset: 1048, target_rva: 0x75C70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 132, byte_offset: 1056, target_rva: 0x75CA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 133, byte_offset: 1064, target_rva: 0x75CD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 134, byte_offset: 1072, target_rva: 0x75D00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 135, byte_offset: 1080, target_rva: 0x75D30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 136, byte_offset: 1088, target_rva: 0x75D60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 137, byte_offset: 1096, target_rva: 0x75D90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 138, byte_offset: 1104, target_rva: 0x75DC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 139, byte_offset: 1112, target_rva: 0x75DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 140, byte_offset: 1120, target_rva: 0x75E20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 141, byte_offset: 1128, target_rva: 0x75E80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 142, byte_offset: 1136, target_rva: 0x75EB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 143, byte_offset: 1144, target_rva: 0x75EE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 144, byte_offset: 1152, target_rva: 0x75F10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 145, byte_offset: 1160, target_rva: 0x75F40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 146, byte_offset: 1168, target_rva: 0x75F70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 147, byte_offset: 1176, target_rva: 0x75FA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 148, byte_offset: 1184, target_rva: 0x75FD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 149, byte_offset: 1192, target_rva: 0x76000, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 150, byte_offset: 1200, target_rva: 0x76030, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 151, byte_offset: 1208, target_rva: 0x76090, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 152, byte_offset: 1216, target_rva: 0x760C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 153, byte_offset: 1224, target_rva: 0x760F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 154, byte_offset: 1232, target_rva: 0x76120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 155, byte_offset: 1240, target_rva: 0x76150, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 156, byte_offset: 1248, target_rva: 0x76180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 157, byte_offset: 1256, target_rva: 0x761B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 158, byte_offset: 1264, target_rva: 0x761E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 159, byte_offset: 1272, target_rva: 0x76210, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 160, byte_offset: 1280, target_rva: 0x76240, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 161, byte_offset: 1288, target_rva: 0x762A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 162, byte_offset: 1296, target_rva: 0x762D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 163, byte_offset: 1304, target_rva: 0x76300, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 164, byte_offset: 1312, target_rva: 0x76330, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 165, byte_offset: 1320, target_rva: 0x76360, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 166, byte_offset: 1328, target_rva: 0x76390, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 167, byte_offset: 1336, target_rva: 0x763C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 168, byte_offset: 1344, target_rva: 0x763F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 169, byte_offset: 1352, target_rva: 0x76420, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 170, byte_offset: 1360, target_rva: 0x76450, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 171, byte_offset: 1368, target_rva: 0x764B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 172, byte_offset: 1376, target_rva: 0x764E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 173, byte_offset: 1384, target_rva: 0x76510, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 174, byte_offset: 1392, target_rva: 0x76540, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 175, byte_offset: 1400, target_rva: 0x76570, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 176, byte_offset: 1408, target_rva: 0x765A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 177, byte_offset: 1416, target_rva: 0x765D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 178, byte_offset: 1424, target_rva: 0x76600, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 179, byte_offset: 1432, target_rva: 0x76630, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 180, byte_offset: 1440, target_rva: 0x76660, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 181, byte_offset: 1448, target_rva: 0x766C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 182, byte_offset: 1456, target_rva: 0x766F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 183, byte_offset: 1464, target_rva: 0x76720, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 184, byte_offset: 1472, target_rva: 0x76750, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 185, byte_offset: 1480, target_rva: 0x76780, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 186, byte_offset: 1488, target_rva: 0x767B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 187, byte_offset: 1496, target_rva: 0x767E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 188, byte_offset: 1504, target_rva: 0x76810, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 189, byte_offset: 1512, target_rva: 0x76840, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 190, byte_offset: 1520, target_rva: 0x76870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 191, byte_offset: 1528, target_rva: 0x768D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 192, byte_offset: 1536, target_rva: 0x76900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 193, byte_offset: 1544, target_rva: 0x76930, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 194, byte_offset: 1552, target_rva: 0x76960, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 195, byte_offset: 1560, target_rva: 0x76990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 196, byte_offset: 1568, target_rva: 0x769C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 197, byte_offset: 1576, target_rva: 0x769F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 198, byte_offset: 1584, target_rva: 0x76A20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 199, byte_offset: 1592, target_rva: 0x76A50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 200, byte_offset: 1600, target_rva: 0x76A80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 201, byte_offset: 1608, target_rva: 0x76AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 202, byte_offset: 1616, target_rva: 0x76B10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 203, byte_offset: 1624, target_rva: 0x76B40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 204, byte_offset: 1632, target_rva: 0x76B70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 205, byte_offset: 1640, target_rva: 0x76BA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 206, byte_offset: 1648, target_rva: 0x76BD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 207, byte_offset: 1656, target_rva: 0x76C00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 208, byte_offset: 1664, target_rva: 0x76C30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 209, byte_offset: 1672, target_rva: 0x76C60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 210, byte_offset: 1680, target_rva: 0x76C90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 211, byte_offset: 1688, target_rva: 0x76CF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 212, byte_offset: 1696, target_rva: 0x76D20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 213, byte_offset: 1704, target_rva: 0x76D50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 214, byte_offset: 1712, target_rva: 0x76D80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 215, byte_offset: 1720, target_rva: 0x76DB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 216, byte_offset: 1728, target_rva: 0x76DE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 217, byte_offset: 1736, target_rva: 0x76E10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 218, byte_offset: 1744, target_rva: 0x76E40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 219, byte_offset: 1752, target_rva: 0x76E70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 220, byte_offset: 1760, target_rva: 0x76EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 221, byte_offset: 1768, target_rva: 0x76F00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 222, byte_offset: 1776, target_rva: 0x76F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 223, byte_offset: 1784, target_rva: 0x76F60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 224, byte_offset: 1792, target_rva: 0x76F90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 225, byte_offset: 1800, target_rva: 0x76FC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 226, byte_offset: 1808, target_rva: 0x76FF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 227, byte_offset: 1816, target_rva: 0x77020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 228, byte_offset: 1824, target_rva: 0x77050, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 229, byte_offset: 1832, target_rva: 0x77080, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 230, byte_offset: 1840, target_rva: 0x770B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 231, byte_offset: 1848, target_rva: 0x77110, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 232, byte_offset: 1856, target_rva: 0x77140, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 233, byte_offset: 1864, target_rva: 0x77170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 234, byte_offset: 1872, target_rva: 0x771A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 235, byte_offset: 1880, target_rva: 0x771D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 236, byte_offset: 1888, target_rva: 0x77200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 237, byte_offset: 1896, target_rva: 0x77230, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 238, byte_offset: 1904, target_rva: 0x77260, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 239, byte_offset: 1912, target_rva: 0x77290, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 240, byte_offset: 1920, target_rva: 0x772C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 241, byte_offset: 1928, target_rva: 0x77320, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 242, byte_offset: 1936, target_rva: 0x77350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 243, byte_offset: 1944, target_rva: 0x77380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 244, byte_offset: 1952, target_rva: 0x773B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 245, byte_offset: 1960, target_rva: 0x773E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 246, byte_offset: 1968, target_rva: 0x77410, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 247, byte_offset: 1976, target_rva: 0x77440, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 248, byte_offset: 1984, target_rva: 0x77470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 249, byte_offset: 1992, target_rva: 0x774A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 250, byte_offset: 2000, target_rva: 0x774D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 251, byte_offset: 2008, target_rva: 0x77530, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 252, byte_offset: 2016, target_rva: 0x77560, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 253, byte_offset: 2024, target_rva: 0x77590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 254, byte_offset: 2032, target_rva: 0x775C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 255, byte_offset: 2040, target_rva: 0x775F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 256, byte_offset: 2048, target_rva: 0x77620, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 257, byte_offset: 2056, target_rva: 0x77650, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 258, byte_offset: 2064, target_rva: 0x77680, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 259, byte_offset: 2072, target_rva: 0x776B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 260, byte_offset: 2080, target_rva: 0x776E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 261, byte_offset: 2088, target_rva: 0x77740, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 262, byte_offset: 2096, target_rva: 0x77770, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 263, byte_offset: 2104, target_rva: 0x777A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 264, byte_offset: 2112, target_rva: 0x777D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 265, byte_offset: 2120, target_rva: 0x77800, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 266, byte_offset: 2128, target_rva: 0x77830, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 267, byte_offset: 2136, target_rva: 0x77860, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 268, byte_offset: 2144, target_rva: 0x77890, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 269, byte_offset: 2152, target_rva: 0x778C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 270, byte_offset: 2160, target_rva: 0x778F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 271, byte_offset: 2168, target_rva: 0x77950, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 272, byte_offset: 2176, target_rva: 0x77980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 273, byte_offset: 2184, target_rva: 0x779B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 274, byte_offset: 2192, target_rva: 0x779E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 275, byte_offset: 2200, target_rva: 0x77A10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 276, byte_offset: 2208, target_rva: 0x77A40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 277, byte_offset: 2216, target_rva: 0x77A70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 278, byte_offset: 2224, target_rva: 0x77AA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 279, byte_offset: 2232, target_rva: 0x77AD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 280, byte_offset: 2240, target_rva: 0x77B00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 281, byte_offset: 2248, target_rva: 0x77B60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 282, byte_offset: 2256, target_rva: 0x77B90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 283, byte_offset: 2264, target_rva: 0x77BC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 284, byte_offset: 2272, target_rva: 0x77BF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 285, byte_offset: 2280, target_rva: 0x77C20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 286, byte_offset: 2288, target_rva: 0x77C50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 287, byte_offset: 2296, target_rva: 0x77C80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 288, byte_offset: 2304, target_rva: 0x77CB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 289, byte_offset: 2312, target_rva: 0x77CE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 290, byte_offset: 2320, target_rva: 0x77D10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 291, byte_offset: 2328, target_rva: 0x77D70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 292, byte_offset: 2336, target_rva: 0x77DA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 293, byte_offset: 2344, target_rva: 0x77DD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 294, byte_offset: 2352, target_rva: 0x77E00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 295, byte_offset: 2360, target_rva: 0x77E30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 296, byte_offset: 2368, target_rva: 0x77E60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 297, byte_offset: 2376, target_rva: 0x77E90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 298, byte_offset: 2384, target_rva: 0x77EC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 299, byte_offset: 2392, target_rva: 0x77EF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 300, byte_offset: 2400, target_rva: 0x77F20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 301, byte_offset: 2408, target_rva: 0x77F80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 302, byte_offset: 2416, target_rva: 0x77FB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 303, byte_offset: 2424, target_rva: 0x77FE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 304, byte_offset: 2432, target_rva: 0x78010, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 305, byte_offset: 2440, target_rva: 0x78040, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 306, byte_offset: 2448, target_rva: 0x78070, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 307, byte_offset: 2456, target_rva: 0x780A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 308, byte_offset: 2464, target_rva: 0x780D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 309, byte_offset: 2472, target_rva: 0x78100, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 310, byte_offset: 2480, target_rva: 0x78130, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 311, byte_offset: 2488, target_rva: 0x78190, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 312, byte_offset: 2496, target_rva: 0x781C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 313, byte_offset: 2504, target_rva: 0x781F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 314, byte_offset: 2512, target_rva: 0x78220, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 315, byte_offset: 2520, target_rva: 0x78250, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 316, byte_offset: 2528, target_rva: 0x78280, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 317, byte_offset: 2536, target_rva: 0x782B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 318, byte_offset: 2544, target_rva: 0x782E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 319, byte_offset: 2552, target_rva: 0x78310, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 320, byte_offset: 2560, target_rva: 0x78340, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 321, byte_offset: 2568, target_rva: 0x783A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 322, byte_offset: 2576, target_rva: 0x783D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 323, byte_offset: 2584, target_rva: 0x78400, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 324, byte_offset: 2592, target_rva: 0x78430, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 325, byte_offset: 2600, target_rva: 0x78460, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 326, byte_offset: 2608, target_rva: 0x78490, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 327, byte_offset: 2616, target_rva: 0x784C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 328, byte_offset: 2624, target_rva: 0x784F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 329, byte_offset: 2632, target_rva: 0x78520, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 330, byte_offset: 2640, target_rva: 0x78550, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 331, byte_offset: 2648, target_rva: 0x785B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 332, byte_offset: 2656, target_rva: 0x785E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 333, byte_offset: 2664, target_rva: 0x78610, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 334, byte_offset: 2672, target_rva: 0x78640, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 335, byte_offset: 2680, target_rva: 0x78670, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 336, byte_offset: 2688, target_rva: 0x786A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 337, byte_offset: 2696, target_rva: 0x786D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 338, byte_offset: 2704, target_rva: 0x78700, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 339, byte_offset: 2712, target_rva: 0x78730, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 340, byte_offset: 2720, target_rva: 0x78760, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 341, byte_offset: 2728, target_rva: 0x787C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 342, byte_offset: 2736, target_rva: 0x787F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 343, byte_offset: 2744, target_rva: 0x78820, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 344, byte_offset: 2752, target_rva: 0x78850, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 345, byte_offset: 2760, target_rva: 0x78880, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 346, byte_offset: 2768, target_rva: 0x788B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 347, byte_offset: 2776, target_rva: 0x788E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 348, byte_offset: 2784, target_rva: 0x78910, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 349, byte_offset: 2792, target_rva: 0x78940, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 350, byte_offset: 2800, target_rva: 0x78970, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 351, byte_offset: 2808, target_rva: 0x789D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 352, byte_offset: 2816, target_rva: 0x78A00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 353, byte_offset: 2824, target_rva: 0x78A30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 354, byte_offset: 2832, target_rva: 0x78A60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 355, byte_offset: 2840, target_rva: 0x78A90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 356, byte_offset: 2848, target_rva: 0x78AC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 357, byte_offset: 2856, target_rva: 0x78AF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 358, byte_offset: 2864, target_rva: 0x78B20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 359, byte_offset: 2872, target_rva: 0x78B50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 360, byte_offset: 2880, target_rva: 0x78B80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 361, byte_offset: 2888, target_rva: 0x78BE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 362, byte_offset: 2896, target_rva: 0x78C10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 363, byte_offset: 2904, target_rva: 0x78C40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 364, byte_offset: 2912, target_rva: 0x78C70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 365, byte_offset: 2920, target_rva: 0x78CA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 366, byte_offset: 2928, target_rva: 0x78CD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 367, byte_offset: 2936, target_rva: 0x78D00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 368, byte_offset: 2944, target_rva: 0x78D30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 369, byte_offset: 2952, target_rva: 0x78D60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 370, byte_offset: 2960, target_rva: 0x78D90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 371, byte_offset: 2968, target_rva: 0x78DF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 372, byte_offset: 2976, target_rva: 0x78E20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 373, byte_offset: 2984, target_rva: 0x78E50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 374, byte_offset: 2992, target_rva: 0x78E80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 375, byte_offset: 3000, target_rva: 0x78EB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 376, byte_offset: 3008, target_rva: 0x78EE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 377, byte_offset: 3016, target_rva: 0x78F10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 378, byte_offset: 3024, target_rva: 0x78F40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 379, byte_offset: 3032, target_rva: 0x78F70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 380, byte_offset: 3040, target_rva: 0x78FA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 381, byte_offset: 3048, target_rva: 0x79000, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 382, byte_offset: 3056, target_rva: 0x79030, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 383, byte_offset: 3064, target_rva: 0x79060, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 384, byte_offset: 3072, target_rva: 0x79090, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 385, byte_offset: 3080, target_rva: 0x790C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 386, byte_offset: 3088, target_rva: 0x790F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 387, byte_offset: 3096, target_rva: 0x79120, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 388, byte_offset: 3104, target_rva: 0x79150, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 389, byte_offset: 3112, target_rva: 0x79180, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 390, byte_offset: 3120, target_rva: 0x791B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 391, byte_offset: 3128, target_rva: 0x79210, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 392, byte_offset: 3136, target_rva: 0x79240, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 393, byte_offset: 3144, target_rva: 0x79270, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 394, byte_offset: 3152, target_rva: 0x792A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 395, byte_offset: 3160, target_rva: 0x792D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 396, byte_offset: 3168, target_rva: 0x79300, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 397, byte_offset: 3176, target_rva: 0x79330, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 398, byte_offset: 3184, target_rva: 0x79360, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 399, byte_offset: 3192, target_rva: 0x79390, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 400, byte_offset: 3200, target_rva: 0x793C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 401, byte_offset: 3208, target_rva: 0x79420, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 402, byte_offset: 3216, target_rva: 0x79450, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 403, byte_offset: 3224, target_rva: 0x79480, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 404, byte_offset: 3232, target_rva: 0x794B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 405, byte_offset: 3240, target_rva: 0x794E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 406, byte_offset: 3248, target_rva: 0x79510, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 407, byte_offset: 3256, target_rva: 0x79540, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 408, byte_offset: 3264, target_rva: 0x79570, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 409, byte_offset: 3272, target_rva: 0x795A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 410, byte_offset: 3280, target_rva: 0x795D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 411, byte_offset: 3288, target_rva: 0x79660, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 412, byte_offset: 3296, target_rva: 0x79690, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 413, byte_offset: 3304, target_rva: 0x796C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 414, byte_offset: 3312, target_rva: 0x796F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 415, byte_offset: 3320, target_rva: 0x79720, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 416, byte_offset: 3328, target_rva: 0x79750, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 417, byte_offset: 3336, target_rva: 0x79780, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 418, byte_offset: 3344, target_rva: 0x797B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 419, byte_offset: 3352, target_rva: 0x797E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 420, byte_offset: 3360, target_rva: 0x79810, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 421, byte_offset: 3368, target_rva: 0x79870, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 422, byte_offset: 3376, target_rva: 0x798A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 423, byte_offset: 3384, target_rva: 0x798D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 424, byte_offset: 3392, target_rva: 0x79900, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 425, byte_offset: 3400, target_rva: 0x79930, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 426, byte_offset: 3408, target_rva: 0x79960, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 427, byte_offset: 3416, target_rva: 0x79990, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 428, byte_offset: 3424, target_rva: 0x799C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 429, byte_offset: 3432, target_rva: 0x799F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 430, byte_offset: 3440, target_rva: 0x79A20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 431, byte_offset: 3448, target_rva: 0x79A80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 432, byte_offset: 3456, target_rva: 0x79AB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 433, byte_offset: 3464, target_rva: 0x79AE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 434, byte_offset: 3472, target_rva: 0x79B10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 435, byte_offset: 3480, target_rva: 0x79B40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 436, byte_offset: 3488, target_rva: 0x79B70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 437, byte_offset: 3496, target_rva: 0x79BA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 438, byte_offset: 3504, target_rva: 0x79BD0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 439, byte_offset: 3512, target_rva: 0x79C00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 440, byte_offset: 3520, target_rva: 0x79C30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 441, byte_offset: 3528, target_rva: 0x79C90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 442, byte_offset: 3536, target_rva: 0x79CC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 443, byte_offset: 3544, target_rva: 0x79CF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 444, byte_offset: 3552, target_rva: 0x79D20, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 445, byte_offset: 3560, target_rva: 0x79D50, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 446, byte_offset: 3568, target_rva: 0x79D80, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 447, byte_offset: 3576, target_rva: 0x79DB0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 448, byte_offset: 3584, target_rva: 0x79DE0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 449, byte_offset: 3592, target_rva: 0x79E10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 450, byte_offset: 3600, target_rva: 0x79E40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 451, byte_offset: 3608, target_rva: 0x79EA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 452, byte_offset: 3616, target_rva: 0x79ED0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 453, byte_offset: 3624, target_rva: 0x79F00, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 454, byte_offset: 3632, target_rva: 0x79F30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 455, byte_offset: 3640, target_rva: 0x79F60, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 456, byte_offset: 3648, target_rva: 0x79F90, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 457, byte_offset: 3656, target_rva: 0x79FC0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 458, byte_offset: 3664, target_rva: 0x79FF0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 459, byte_offset: 3672, target_rva: 0x7A020, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 460, byte_offset: 3680, target_rva: 0x7A050, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 461, byte_offset: 3688, target_rva: 0x7A0B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 462, byte_offset: 3696, target_rva: 0x7A0E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 463, byte_offset: 3704, target_rva: 0x7A110, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 464, byte_offset: 3712, target_rva: 0x7A140, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 465, byte_offset: 3720, target_rva: 0x7A170, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 466, byte_offset: 3728, target_rva: 0x7A1A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 467, byte_offset: 3736, target_rva: 0x7A1D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 468, byte_offset: 3744, target_rva: 0x7A200, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 469, byte_offset: 3752, target_rva: 0x7A230, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 470, byte_offset: 3760, target_rva: 0x7A260, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 471, byte_offset: 3768, target_rva: 0x7A2C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 472, byte_offset: 3776, target_rva: 0x7A2F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 473, byte_offset: 3784, target_rva: 0x7A320, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 474, byte_offset: 3792, target_rva: 0x7A350, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 475, byte_offset: 3800, target_rva: 0x7A380, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 476, byte_offset: 3808, target_rva: 0x7A3B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 477, byte_offset: 3816, target_rva: 0x7A3E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 478, byte_offset: 3824, target_rva: 0x7A410, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 479, byte_offset: 3832, target_rva: 0x7A440, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 480, byte_offset: 3840, target_rva: 0x7A470, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 481, byte_offset: 3848, target_rva: 0x7A4D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 482, byte_offset: 3856, target_rva: 0x7A500, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 483, byte_offset: 3864, target_rva: 0x7A530, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 484, byte_offset: 3872, target_rva: 0x7A560, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 485, byte_offset: 3880, target_rva: 0x7A590, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 486, byte_offset: 3888, target_rva: 0x7A5C0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 487, byte_offset: 3896, target_rva: 0x7A5F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 488, byte_offset: 3904, target_rva: 0x7A620, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 489, byte_offset: 3912, target_rva: 0x7A650, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 490, byte_offset: 3920, target_rva: 0x7A680, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 491, byte_offset: 3928, target_rva: 0x7A6E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 492, byte_offset: 3936, target_rva: 0x7A710, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 493, byte_offset: 3944, target_rva: 0x7A740, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 494, byte_offset: 3952, target_rva: 0x7A770, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 495, byte_offset: 3960, target_rva: 0x7A7A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 496, byte_offset: 3968, target_rva: 0x7A7D0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 497, byte_offset: 3976, target_rva: 0x7A800, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 498, byte_offset: 3984, target_rva: 0x7A830, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 499, byte_offset: 3992, target_rva: 0x7A860, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 500, byte_offset: 4000, target_rva: 0x7A890, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 501, byte_offset: 4008, target_rva: 0x7A8F0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 502, byte_offset: 4016, target_rva: 0x7A920, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 503, byte_offset: 4024, target_rva: 0x7A950, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 504, byte_offset: 4032, target_rva: 0x7A980, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 505, byte_offset: 4040, target_rva: 0x7A9B0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 506, byte_offset: 4048, target_rva: 0x7A9E0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 507, byte_offset: 4056, target_rva: 0x7AA10, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 508, byte_offset: 4064, target_rva: 0x7AA40, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 509, byte_offset: 4072, target_rva: 0x7AA70, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 510, byte_offset: 4080, target_rva: 0x7AAA0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x8F1A8, slot: 511, byte_offset: 4088, target_rva: 0x7AB30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 0, byte_offset: 0, target_rva: 0x84020, target_id: Some("?QueryInterface@CStreamOnBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 1, byte_offset: 8, target_rva: 0x17AA0, target_id: Some("?AddRef@CStreamOnBuffer@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStreamOnBuffer::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 2, byte_offset: 16, target_rva: 0x840E0, target_id: Some("?Release@CStreamOnBuffer@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl CStreamOnBuffer::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 3, byte_offset: 24, target_rva: 0x84070, target_id: Some("?Read@CStreamOnBuffer@@UEAAJPEAXKPEAK@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Read(void *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 4, byte_offset: 32, target_rva: 0x842D0, target_id: Some("?Write@CStreamOnBuffer@@UEAAJPEBXKPEAK@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Write(void const *, unsigned long, unsigned long *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 5, byte_offset: 40, target_rva: 0x84250, target_id: Some("?Seek@CStreamOnBuffer@@UEAAJT_LARGE_INTEGER@@KPEAT_ULARGE_INTEGER@@@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Seek(union _LARGE_INTEGER, unsigned long, union _ULARGE_INTEGER *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 6, byte_offset: 48, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 7, byte_offset: 56, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 8, byte_offset: 64, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 9, byte_offset: 72, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 10, byte_offset: 80, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 11, byte_offset: 88, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 12, byte_offset: 96, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 13, byte_offset: 104, target_rva: 0x179A0, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 14, byte_offset: 112, target_rva: 0x83F70, target_id: Some("?Call@CStreamOnBuffer@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::Call(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 15, byte_offset: 120, target_rva: 0x84130, target_id: Some("?ResetBuffer@CStreamOnBuffer@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::ResetBuffer(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 16, byte_offset: 128, target_rva: 0x841A0, target_id: Some("?ResizeBuffer@CStreamOnBuffer@@UEAAJK@Z"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::ResizeBuffer(unsigned long)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x93200, slot: 17, byte_offset: 136, target_rva: 0x84230, target_id: Some("?RewindBuffer@CStreamOnBuffer@@UEAAJXZ"), target_name: Some("public: virtual long __cdecl CStreamOnBuffer::RewindBuffer(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x932D8, slot: 0, byte_offset: 0, target_rva: 0x84D30, target_id: None, target_name: None, ambiguous: true, this_adjustment: None },
    VTableSlot { table_rva: 0x932D8, slot: 1, byte_offset: 8, target_rva: 0x856A0, target_id: Some("?what@exception@std@@UEBAPEBDXZ"), target_name: Some("public: virtual char const * __cdecl std::exception::what(void) const"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x932E8, slot: 0, byte_offset: 0, target_rva: 0x85D60, target_id: Some("?QueryInterface@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAX@Z"), target_name: Some("public: virtual long __cdecl GEN_CPCONTAINER::QueryInterface(struct _GUID const &, void * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x932E8, slot: 1, byte_offset: 8, target_rva: 0x17A30, target_id: Some("?AddRef@GEN_CPCONTAINER@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GEN_CPCONTAINER::AddRef(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x932E8, slot: 2, byte_offset: 16, target_rva: 0x85EB0, target_id: Some("?Release@GEN_CPCONTAINER@@UEAAKXZ"), target_name: Some("public: virtual unsigned long __cdecl GEN_CPCONTAINER::Release(void)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x932E8, slot: 3, byte_offset: 24, target_rva: 0x85B20, target_id: Some("?EnumConnectionPoints@GEN_CPCONTAINER@@UEAAJPEAPEAUIEnumConnectionPoints@@@Z"), target_name: Some("public: virtual long __cdecl GEN_CPCONTAINER::EnumConnectionPoints(struct IEnumConnectionPoints * *)"), ambiguous: false, this_adjustment: None },
    VTableSlot { table_rva: 0x932E8, slot: 4, byte_offset: 32, target_rva: 0x85B40, target_id: Some("?FindConnectionPoint@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAUIConnectionPoint@@@Z"), target_name: Some("public: virtual long __cdecl GEN_CPCONTAINER::FindConnectionPoint(struct _GUID const &, struct IConnectionPoint * *)"), ambiguous: false, this_adjustment: None },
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

/// Slot 0: multiple names share this proven ABI signature
/// Identity ambiguity: true; ABI-equivalent candidates: true.
///
/// # Safety
/// `this` must be a live instance using the expected vftable and all arguments must satisfy the private ABI.
#[inline]
pub unsafe fn std__exception_vslot_0_abi_equivalent(this: *mut c_void, p0: u32) -> *mut ::core::ffi::c_void {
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
pub unsafe fn std__exception_vslot_1_what(this: *const c_void) -> *mut ::core::ffi::c_void {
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
