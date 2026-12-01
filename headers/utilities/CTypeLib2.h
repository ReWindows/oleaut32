#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 91 member(s).
class CTypeLib2 {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CTypeLib2@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocCTypeInfo2@CTypeLib2@@QEAAJPEAPEAVCTypeInfo2@@@Z
    long AllocCTypeInfo2(CTypeInfo2* *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@KPEAK@Z
    long AllocGuidEntry(_GUID const &, unsigned long, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Bind@CTypeLib2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
    virtual long Bind(unsigned short *, unsigned long, unsigned short, ITypeInfo * *, int *, tagBINDPTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindType@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
    virtual long BindType(unsigned short *, unsigned long, ITypeInfo * *, ITypeComp * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BstrOfHname@CTypeLib2@@QEAAJKPEAPEAG@Z
    long BstrOfHname(unsigned long, unsigned short * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BstrOfHstring@CTypeLib2@@QEAAJKPEAPEAG@Z
    long BstrOfHstring(unsigned long, unsigned short * *);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CTypeLib2@@QEAA@XZ
    CTypeLib2();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ComputeCbFUNCDESC@CTypeLib2@@QEAAJPEAUtagFuncDescr@@W4tagSYSKIND@@PEAK@Z
    long ComputeCbFUNCDESC(tagFuncDescr *, int, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ComputeCbVARDESC@CTypeLib2@@QEAAJPEAUtagVarDescr@@W4tagSYSKIND@@PEAK@Z
    long ComputeCbVARDESC(tagVarDescr *, int, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ConstDataFromVariant@CTypeLib2@@QEAAJPEAUtagVARIANT@@PEATHCONST@@@Z
    long ConstDataFromVariant(tagVARIANT *, HCONST *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@CTypeLib2@@SAJHPEAUILockBytes@@PEAXPEBGHW4tagSYSKIND@@PEAPEAV1@@Z
    static long Create(int, ILockBytes *, void *, unsigned short const *, int, int, CTypeLib2* *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateInfoRef@CTypeLib2@@QEAAJPEAUITypeLib@@PEAUITypeInfo@@IPEAK@Z
    long CreateInfoRef(ITypeLib *, ITypeInfo *, unsigned int, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateTypeInfo@CTypeLib2@@UEAAJPEAGW4tagTYPEKIND@@PEAPEAUICreateTypeInfo@@@Z
    virtual long CreateTypeInfo(unsigned short *, int, ICreateTypeInfo * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DeleteCTypeInfo2@CTypeLib2@@QEAAXPEAVCTypeInfo2@@@Z
    void DeleteCTypeInfo2(CTypeInfo2*);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DeleteMemberName@CTypeLib2@@QEAAXK@Z
    void DeleteMemberName(unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DeleteTypeInfo@CTypeLib2@@UEAAJPEAG@Z
    virtual long DeleteTypeInfo(unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?EnsureInfoBasesReadable@CTypeLib2@@QEAAJXZ
    long EnsureInfoBasesReadable();
    // Category: Method | Source: PDB Internal
    // Symbol: ?EnsureStringsReadable@CTypeLib2@@QEAAJXZ
    long EnsureStringsReadable();
    // Category: Method | Source: PDB Internal
    // Symbol: ?FindAllNamesSlowly@CTypeLib2@@QEAAJPEAGKKPEAPEAUITypeInfo@@PEAJ0@Z
    long FindAllNamesSlowly(unsigned short *, unsigned long, unsigned long, ITypeInfo * *, long *, unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FindName@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
    virtual long FindName(unsigned short *, unsigned long, ITypeInfo * *, long *, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAllCustData@CTypeLib2@@UEAAJPEAUtagCUSTDATA@@@Z
    virtual long GetAllCustData(tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long GetCustData(_GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation@CTypeLib2@@UEAAJHPEAPEAG0PEAK0@Z
    virtual long GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation2@CTypeLib2@@UEAAJHKPEAPEAGPEAK0@Z
    virtual long GetDocumentation2(int, unsigned long, unsigned short * *, unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation2Helper@CTypeLib2@@QEAAJKKKKPEAPEAGPEAK0@Z
    long GetDocumentation2Helper(unsigned long, unsigned long, unsigned long, unsigned long, unsigned short * *, unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetHelpFile@CTypeLib2@@QEAAJKPEAPEAG@Z
    long GetHelpFile(unsigned long, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetItemCustomData@CTypeLib2@@QEAAJKPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
    long GetItemCustomData(unsigned long, _GUID const *, tagVARIANT *, tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetLibAttr@CTypeLib2@@UEAAJPEAPEAUtagTLIBATTR@@@Z
    virtual long GetLibAttr(tagTLIBATTR * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetLibStatistics@CTypeLib2@@UEAAJPEAK0@Z
    virtual long GetLibStatistics(unsigned long *, unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetPtlibStdole2@CTypeLib2@@QEAAJPEAPEAUITypeLib@@@Z
    long GetPtlibStdole2(ITypeLib * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetSizeOfTypeDescrAdditionalBytes@CTypeLib2@@QEAAJTHTYPE@@W4tagSYSKIND@@PEAK@Z
    long GetSizeOfTypeDescrAdditionalBytes(HTYPE, int, unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeComp@CTypeLib2@@UEAAJPEAPEAUITypeComp@@@Z
    virtual long GetTypeComp(ITypeComp * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfo@CTypeLib2@@UEAAJIPEAPEAUITypeInfo@@@Z
    virtual long GetTypeInfo(unsigned int, ITypeInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoCount@CTypeLib2@@UEAAIXZ
    virtual unsigned int GetTypeInfoCount();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoOfGuid@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
    virtual long GetTypeInfoOfGuid(_GUID const &, ITypeInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoOfInfoDef@CTypeLib2@@QEAAJKPEAPEAVCTypeInfo2@@@Z
    long GetTypeInfoOfInfoDef(unsigned long, CTypeInfo2* *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoOfInfoRef@CTypeLib2@@QEAAJKPEAPEAUITypeInfo@@@Z
    long GetTypeInfoOfInfoRef(unsigned long, ITypeInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoType@CTypeLib2@@UEAAJIPEAW4tagTYPEKIND@@@Z
    virtual long GetTypeInfoType(unsigned int, int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HnameOfStrAIfExists@CTypeLib2@@QEBAKPEADPEAI1@Z
    unsigned long HnameOfStrAIfExists(char *, unsigned int *, unsigned int *) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?HnameOfStrAIfExistsWithHashVal@CTypeLib2@@QEAAKPEADKPEAI@Z
    unsigned long HnameOfStrAIfExistsWithHashVal(char *, unsigned long, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HnameOfStrW@CTypeLib2@@QEAAJPEAGPEAK@Z
    long HnameOfStrW(unsigned short *, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HnameOfStrWIfExists@CTypeLib2@@QEAAJPEAGKPEAK@Z
    long HnameOfStrWIfExists(unsigned short *, unsigned long, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HstringOfStr@CTypeLib2@@QEAAJPEAGPEAK@Z
    long HstringOfStr(unsigned short *, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?InfoDefOfIndex@CTypeLib2@@QEAAJIPEAK@Z
    long InfoDefOfIndex(unsigned int, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitGuidTable@CTypeLib2@@QEAAJXZ
    long InitGuidTable();
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitNameTable@CTypeLib2@@QEAAJXZ
    long InitNameTable();
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitNew@CTypeLib2@@QEAAJW4tagSYSKIND@@@Z
    long InitNew(int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitTYPEDESCFromTypeDescr@CTypeLib2@@QEAAJTHTYPE@@PEAUtagTYPEDESC@@IPEAPEAE@Z
    long InitTYPEDESCFromTypeDescr(HTYPE, tagTYPEDESC *, unsigned int, unsigned char * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsName@CTypeLib2@@UEAAJPEAGKPEAH@Z
    virtual long IsName(unsigned short *, unsigned long, int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LookupGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@PEAK@Z
    long LookupGuidEntry(_GUID const &, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?MakeWriteable@CTypeLib2@@QEAAJXZ
    long MakeWriteable();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadBytes@CTypeLib2@@QEAAJPEAXK@Z
    long ReadBytes(void *, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadExisting@CTypeLib2@@QEAAJW4tagSYSKIND@@@Z
    long ReadExisting(int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadGuids@CTypeLib2@@QEAAJXZ
    long ReadGuids();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadInfoRefs@CTypeLib2@@QEAAJXZ
    long ReadInfoRefs();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadNames@CTypeLib2@@QEAAJXZ
    long ReadNames();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadTypeDescrs@CTypeLib2@@QEAAJXZ
    long ReadTypeDescrs();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CTypeLib2@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseTLibAttr@CTypeLib2@@UEAAXPEAUtagTLIBATTR@@@Z
    virtual void ReleaseTLibAttr(tagTLIBATTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?SaveAllChanges@CTypeLib2@@UEAAJXZ
    virtual long SaveAllChanges();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetAFileName@CTypeLib2@@QEAAJPEAGI@Z
    long SetAFileName(unsigned short *, unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long SetCustData(_GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetDocString@CTypeLib2@@UEAAJPEAG@Z
    virtual long SetDocString(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetGuid@CTypeLib2@@UEAAJAEBU_GUID@@@Z
    virtual long SetGuid(_GUID const &);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetHelpContext@CTypeLib2@@UEAAJK@Z
    virtual long SetHelpContext(unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetHelpFileName@CTypeLib2@@UEAAJPEAG@Z
    virtual long SetHelpFileName(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetHelpStringContext@CTypeLib2@@UEAAJK@Z
    virtual long SetHelpStringContext(unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetHelpStringDll@CTypeLib2@@UEAAJPEAG@Z
    virtual long SetHelpStringDll(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetItemCustomData@CTypeLib2@@QEAAJAEBU_GUID@@PEAUtagVARIANT@@PEAK@Z
    long SetItemCustomData(_GUID const &, tagVARIANT *, unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetLcid@CTypeLib2@@UEAAJK@Z
    virtual long SetLcid(unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetLibFlags@CTypeLib2@@UEAAJI@Z
    virtual long SetLibFlags(unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetName@CTypeLib2@@UEAAJPEAG@Z
    virtual long SetName(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVersion@CTypeLib2@@UEAAJGG@Z
    virtual long SetVersion(unsigned short, unsigned short);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UpdateNameBindingInfo@CTypeLib2@@QEAAXKPEAUNameEntry@@@Z
    void UpdateNameBindingInfo(unsigned long, NameEntry *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?VariantFromConstData@CTypeLib2@@QEAAJTHCONST@@PEAUtagVARIANT@@@Z
    long VariantFromConstData(HCONST, tagVARIANT *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteBytes@CTypeLib2@@QEAAJPEAXK@Z
    long WriteBytes(void *, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteLibHeader@CTypeLib2@@QEAAJXZ
    long WriteLibHeader();
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteSeek@CTypeLib2@@QEAAJK@Z
    long WriteSeek(unsigned long);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CTypeLib2@@QEAA@XZ
    ~CTypeLib2();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?CheckForBad64BitLayout@CTypeLib2@@AEAAJW4tagSYSKIND@@@Z
    long CheckForBad64BitLayout(int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HnameOfBucket@CTypeLib2@@AEBAKPEADII@Z
    unsigned long HnameOfBucket(char *, unsigned int, unsigned int) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?MarkAllForReLayout@CTypeLib2@@AEAAXXZ
    void MarkAllForReLayout();
};
