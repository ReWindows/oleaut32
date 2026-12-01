#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 112 member(s).
class CTypeInfo2 {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddFuncDesc@CTypeInfo2@@UEAAJIPEAUtagFUNCDESC@@@Z
    virtual long AddFuncDesc(unsigned int, tagFUNCDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddImplType@CTypeInfo2@@UEAAJIK@Z
    virtual long AddImplType(unsigned int, unsigned long);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CTypeInfo2@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddRefTypeInfo@CTypeInfo2@@UEAAJPEAUITypeInfo@@PEAK@Z
    virtual long AddRefTypeInfo(ITypeInfo *, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddVarDesc@CTypeInfo2@@UEAAJIPEAUtagVARDESC@@@Z
    virtual long AddVarDesc(unsigned int, tagVARDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddressOfMember@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@PEAPEAX@Z
    virtual long AddressOfMember(long, int, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddressOfModuleFunc@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAUtagFuncDescr@@PEAPEAX@Z
    long AddressOfModuleFunc(InfoDef *, tagFuncDescr *, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocVardescPredeclared@CTypeInfo2@@QEAAJPEAPEAUtagVARDESC@@@Z
    long AllocVardescPredeclared(tagVARDESC * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Bind@CTypeInfo2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
    virtual long Bind(unsigned short *, unsigned long, unsigned short, ITypeInfo * *, int *, tagBINDPTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindHname@CTypeInfo2@@QEAAJPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
    long BindHname(unsigned short *, unsigned long, unsigned long, unsigned short, int, ITypeInfo * *, int *, tagBINDPTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@HPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
    long BindHnameBase(InfoDef *, int, unsigned short *, unsigned long, unsigned long, unsigned short, int, ITypeInfo * *, int *, tagBINDPTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindType@CTypeInfo2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
    virtual long BindType(unsigned short *, unsigned long, ITypeInfo * *, ITypeComp * *);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CTypeInfo2@@QEAA@XZ
    CTypeInfo2();
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateInstance@CTypeInfo2@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
    virtual long CreateInstance(IUnknown *, _GUID const &, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DefineFuncAsDllEntry@CTypeInfo2@@UEAAJIPEAG0@Z
    virtual long DefineFuncAsDllEntry(unsigned int, unsigned short *, unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DeleteFuncDesc@CTypeInfo2@@UEAAJI@Z
    virtual long DeleteFuncDesc(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DeleteFuncDescByMemId@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@@Z
    virtual long DeleteFuncDescByMemId(long, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DeleteImplType@CTypeInfo2@@UEAAJI@Z
    virtual long DeleteImplType(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DeleteVarDesc@CTypeInfo2@@UEAAJI@Z
    virtual long DeleteVarDesc(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DeleteVarDescByMemId@CTypeInfo2@@UEAAJJ@Z
    virtual long DeleteVarDescByMemId(long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Destroy@CTypeInfo2@@QEAAXXZ
    void Destroy();
    // Category: Method | Source: PDB Internal
    // Symbol: ?EnsureLayedOut@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z
    long EnsureLayedOut(InfoDef *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAllCustData@CTypeInfo2@@UEAAJPEAUtagCUSTDATA@@@Z
    virtual long GetAllCustData(tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAllFuncCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
    virtual long GetAllFuncCustData(unsigned int, tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAllImplTypeCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
    virtual long GetAllImplTypeCustData(unsigned int, tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAllParamCustData@CTypeInfo2@@UEAAJIIPEAUtagCUSTDATA@@@Z
    virtual long GetAllParamCustData(unsigned int, unsigned int, tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAllVarCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
    virtual long GetAllVarCustData(unsigned int, tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetBaseTypeInfo@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAPEAUITypeInfo@@PEAPEAV1@@Z
    long GetBaseTypeInfo(InfoDef *, ITypeInfo * *, CTypeInfo2* *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetContainingTypeLib@CTypeInfo2@@UEAAJPEAPEAUITypeLib@@PEAI@Z
    virtual long GetContainingTypeLib(ITypeLib * *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long GetCustData(_GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDllEntry@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z
    virtual long GetDllEntry(long, int, unsigned short * *, unsigned short * *, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation@CTypeInfo2@@UEAAJJPEAPEAG0PEAK0@Z
    virtual long GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation2@CTypeInfo2@@UEAAJJKPEAPEAGPEAK0@Z
    virtual long GetDocumentation2(long, unsigned long, unsigned short * *, unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long GetFuncCustData(unsigned int, _GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncCustDataInternal@CTypeInfo2@@QEAAJIKIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
    long GetFuncCustDataInternal(unsigned int, unsigned long, unsigned int, _GUID const *, tagVARIANT *, tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncDesc@CTypeInfo2@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
    virtual long GetFuncDesc(unsigned int, tagFUNCDESC * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncDescInternal@CTypeInfo2@@QEAAJIPEAPEAUtagFUNCDESC@@K@Z
    long GetFuncDescInternal(unsigned int, tagFUNCDESC * *, unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncIndexOfMemId@CTypeInfo2@@UEAAJJW4tagINVOKEKIND@@PEAI@Z
    virtual long GetFuncIndexOfMemId(long, int, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetIDsOfNames@CTypeInfo2@@UEAAJPEAPEAGIPEAJ@Z
    virtual long GetIDsOfNames(unsigned short * *, unsigned int, long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetIDsOfNamesHname@CTypeInfo2@@QEAAJKPEAPEAGIPEAJ@Z
    long GetIDsOfNamesHname(unsigned long, unsigned short * *, unsigned int, long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetIDsOfNamesHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@KPEAPEAGIPEAJ@Z
    long GetIDsOfNamesHnameBase(InfoDef *, unsigned long, unsigned short * *, unsigned int, long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long GetImplTypeCustData(unsigned int, _GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetImplTypeCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
    long GetImplTypeCustDataInternal(unsigned int, _GUID const *, tagVARIANT *, tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetImplTypeFlags@CTypeInfo2@@UEAAJIPEAH@Z
    virtual long GetImplTypeFlags(unsigned int, int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetInvokeArgs@CTypeInfo2@@QEAAJPEAUtagFuncDescr@@PEAVInfoDef@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z
    long GetInvokeArgs(tagFuncDescr *, InfoDef *, unsigned short, tagDISPPARAMS *, tagVARIANT * *, void *, INVOKEARGS * *, unsigned int *, int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetMops@CTypeInfo2@@UEAAJJPEAPEAG@Z
    virtual long GetMops(long, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetNames@CTypeInfo2@@UEAAJJPEAPEAGIPEAI@Z
    virtual long GetNames(long, unsigned short * *, unsigned int, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetNamesInternal@CTypeInfo2@@QEAAJJPEAPEAGIPEAIH@Z
    long GetNamesInternal(long, unsigned short * *, unsigned int, unsigned int *, int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long GetParamCustData(unsigned int, unsigned int, _GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefCount@CTypeInfo2@@QEAAJXZ
    long GetRefCount();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefTypeInfo@CTypeInfo2@@UEAAJKPEAPEAUITypeInfo@@@Z
    virtual long GetRefTypeInfo(unsigned long, ITypeInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefTypeOfImplType@CTypeInfo2@@UEAAJIPEAK@Z
    virtual long GetRefTypeOfImplType(unsigned int, unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetSysSpecificSizeAlignOfTypedescr@CTypeInfo2@@QEAAJTHTYPE@@PEAK1W4tagSYSKIND@@@Z
    long GetSysSpecificSizeAlignOfTypedescr(HTYPE, unsigned long *, unsigned long *, int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeAttr@CTypeInfo2@@UEAAJPEAPEAUtagTYPEATTR@@@Z
    virtual long GetTypeAttr(tagTYPEATTR * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeComp@CTypeInfo2@@UEAAJPEAPEAUITypeComp@@@Z
    virtual long GetTypeComp(ITypeComp * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeFlags@CTypeInfo2@@UEAAJPEAK@Z
    virtual long GetTypeFlags(unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeKind@CTypeInfo2@@UEAAJPEAW4tagTYPEKIND@@@Z
    virtual long GetTypeKind(int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long GetVarCustData(unsigned int, _GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
    long GetVarCustDataInternal(unsigned int, _GUID const *, tagVARIANT *, tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarDesc@CTypeInfo2@@UEAAJIPEAPEAUtagVARDESC@@@Z
    virtual long GetVarDesc(unsigned int, tagVARDESC * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarIndexOfMemId@CTypeInfo2@@UEAAJJPEAI@Z
    virtual long GetVarIndexOfMemId(long, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?InternalAddRef@CTypeInfo2@@QEAAXXZ
    void InternalAddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Invalidate@CTypeInfo2@@UEAAJXZ
    virtual long Invalidate();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Invoke@CTypeInfo2@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
    virtual long Invoke(void *, long, unsigned short, tagDISPPARAMS *, tagVARIANT *, tagEXCEPINFO *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsNameHname@CTypeInfo2@@QEAAJPEAGKKHPEAPEAUNameEntry@@PEAJ@Z
    long IsNameHname(unsigned short *, unsigned long, unsigned long, int, NameEntry * *, long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LayOut@CTypeInfo2@@UEAAJXZ
    virtual long LayOut();
    // Category: Method | Source: PDB Internal
    // Symbol: ?MakeDual@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z
    long MakeDual(InfoDef *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CTypeInfo2@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CTypeInfo2@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseFuncDesc@CTypeInfo2@@UEAAXPEAUtagFUNCDESC@@@Z
    virtual void ReleaseFuncDesc(tagFUNCDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseTypeAttr@CTypeInfo2@@UEAAXPEAUtagTYPEATTR@@@Z
    virtual void ReleaseTypeAttr(tagTYPEATTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseVarDesc@CTypeInfo2@@UEAAXPEAUtagVARDESC@@@Z
    virtual void ReleaseVarDesc(tagVARDESC *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetAlignment@CTypeInfo2@@UEAAJG@Z
    virtual long SetAlignment(unsigned short);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long SetCustData(_GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetDocString@CTypeInfo2@@UEAAJPEAG@Z
    virtual long SetDocString(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetFuncAndParamNames@CTypeInfo2@@UEAAJIPEAPEAGI@Z
    virtual long SetFuncAndParamNames(unsigned int, unsigned short * *, unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long SetFuncCustData(unsigned int, _GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetFuncDocString@CTypeInfo2@@UEAAJIPEAG@Z
    virtual long SetFuncDocString(unsigned int, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetFuncHelpContext@CTypeInfo2@@UEAAJIK@Z
    virtual long SetFuncHelpContext(unsigned int, unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetFuncHelpStringContext@CTypeInfo2@@UEAAJIK@Z
    virtual long SetFuncHelpStringContext(unsigned int, unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetGuid@CTypeInfo2@@UEAAJAEBU_GUID@@@Z
    virtual long SetGuid(_GUID const &);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetHelpContext@CTypeInfo2@@UEAAJK@Z
    virtual long SetHelpContext(unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetHelpStringContext@CTypeInfo2@@UEAAJK@Z
    virtual long SetHelpStringContext(unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long SetImplTypeCustData(unsigned int, _GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetImplTypeFlags@CTypeInfo2@@UEAAJIH@Z
    virtual long SetImplTypeFlags(unsigned int, int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetMops@CTypeInfo2@@UEAAJIPEAG@Z
    virtual long SetMops(unsigned int, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetName@CTypeInfo2@@UEAAJPEAG@Z
    virtual long SetName(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long SetParamCustData(unsigned int, unsigned int, _GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetSchema@CTypeInfo2@@UEAAJPEAG@Z
    virtual long SetSchema(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetTypeDescAlias@CTypeInfo2@@UEAAJPEAUtagTYPEDESC@@@Z
    virtual long SetTypeDescAlias(tagTYPEDESC *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetTypeFlags@CTypeInfo2@@UEAAJI@Z
    virtual long SetTypeFlags(unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetTypeIdldesc@CTypeInfo2@@UEAAJPEAUtagIDLDESC@@@Z
    virtual long SetTypeIdldesc(tagIDLDESC *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetTypeInfoName@CTypeInfo2@@QEAAXPEAVInfoDef@@KPEAUNameEntry@@@Z
    void SetTypeInfoName(InfoDef *, unsigned long, NameEntry *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long SetVarCustData(unsigned int, _GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVarDocString@CTypeInfo2@@UEAAJIPEAG@Z
    virtual long SetVarDocString(unsigned int, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVarHelpContext@CTypeInfo2@@UEAAJIK@Z
    virtual long SetVarHelpContext(unsigned int, unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVarHelpStringContext@CTypeInfo2@@UEAAJIK@Z
    virtual long SetVarHelpStringContext(unsigned int, unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVarName@CTypeInfo2@@UEAAJIPEAG@Z
    virtual long SetVarName(unsigned int, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVersion@CTypeInfo2@@UEAAJGG@Z
    virtual long SetVersion(unsigned short, unsigned short);
    // Category: Method | Source: PDB Internal
    // Symbol: ?SysSpecificLayOut@CTypeInfo2@@QEAAJW4tagSYSKIND@@@Z
    long SysSpecificLayOut(int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?TypeChangeEpilog@CTypeInfo2@@QEAAJJW4tagCHANGEKIND@@@Z
    long TypeChangeEpilog(long, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?TypeChangeProlog@CTypeInfo2@@QEAAJW4tagCHANGEKIND@@@Z
    long TypeChangeProlog(int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?TypeChangePrologName@CTypeInfo2@@QEAAJW4tagCHANGEKIND@@PEAG@Z
    long TypeChangePrologName(int, unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?TypeDescrFromTYPEDESC@CTypeInfo2@@QEAAJPEAUtagTYPEDESC@@PEATHTYPE@@PEAG@Z
    long TypeDescrFromTYPEDESC(tagTYPEDESC *, HTYPE *, unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UpdateInfoDefOfName@CTypeInfo2@@QEAAXK@Z
    void UpdateInfoDefOfName(unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?VariantVtOfHtype@CTypeInfo2@@QEAAJTHTYPE@@PEAGPEAU_GUID@@PEAPEAUIRecordInfo@@1@Z
    long VariantVtOfHtype(HTYPE, unsigned short *, _GUID *, IRecordInfo * *, unsigned short *);
};
