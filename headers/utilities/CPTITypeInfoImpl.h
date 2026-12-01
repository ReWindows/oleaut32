#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 39 member(s).
class CPTITypeInfoImpl {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CPTITypeInfoImpl@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddressOfMember@CPTITypeInfoImpl@@UEAAJJW4tagINVOKEKIND@@PEAPEAX@Z
    virtual long AddressOfMember(long, int, void * *);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CPTITypeInfoImpl@@QEAA@PEAVCProxTypeInfo@@@Z
    CPTITypeInfoImpl(CProxTypeInfo *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateInstance@CPTITypeInfoImpl@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
    virtual long CreateInstance(IUnknown *, _GUID const &, void * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAllCustData@CPTITypeInfoImpl@@UEAAJPEAUtagCUSTDATA@@@Z
    virtual long GetAllCustData(tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAllFuncCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
    virtual long GetAllFuncCustData(unsigned int, tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAllImplTypeCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
    virtual long GetAllImplTypeCustData(unsigned int, tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAllParamCustData@CPTITypeInfoImpl@@UEAAJIIPEAUtagCUSTDATA@@@Z
    virtual long GetAllParamCustData(unsigned int, unsigned int, tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAllVarCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
    virtual long GetAllVarCustData(unsigned int, tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetContainingTypeLib@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeLib@@PEAI@Z
    virtual long GetContainingTypeLib(ITypeLib * *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCustData@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long GetCustData(_GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDllEntry@CPTITypeInfoImpl@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z
    virtual long GetDllEntry(long, int, unsigned short * *, unsigned short * *, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation@CPTITypeInfoImpl@@UEAAJJPEAPEAG0PEAK0@Z
    virtual long GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation2@CPTITypeInfoImpl@@UEAAJJKPEAPEAGPEAK0@Z
    virtual long GetDocumentation2(long, unsigned long, unsigned short * *, unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long GetFuncCustData(unsigned int, _GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
    virtual long GetFuncDesc(unsigned int, tagFUNCDESC * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncIndexOfMemId@CPTITypeInfoImpl@@UEAAJJW4tagINVOKEKIND@@PEAI@Z
    virtual long GetFuncIndexOfMemId(long, int, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetIDsOfNames@CPTITypeInfoImpl@@UEAAJPEAPEAGIPEAJ@Z
    virtual long GetIDsOfNames(unsigned short * *, unsigned int, long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetImplTypeCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long GetImplTypeCustData(unsigned int, _GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetImplTypeFlags@CPTITypeInfoImpl@@UEAAJIPEAH@Z
    virtual long GetImplTypeFlags(unsigned int, int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetMops@CPTITypeInfoImpl@@UEAAJJPEAPEAG@Z
    virtual long GetMops(long, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetNames@CPTITypeInfoImpl@@UEAAJJPEAPEAGIPEAI@Z
    virtual long GetNames(long, unsigned short * *, unsigned int, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetParamCustData@CPTITypeInfoImpl@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long GetParamCustData(unsigned int, unsigned int, _GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefTypeInfo@CPTITypeInfoImpl@@UEAAJKPEAPEAUITypeInfo@@@Z
    virtual long GetRefTypeInfo(unsigned long, ITypeInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefTypeOfImplType@CPTITypeInfoImpl@@UEAAJIPEAK@Z
    virtual long GetRefTypeOfImplType(unsigned int, unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeAttr@CPTITypeInfoImpl@@UEAAJPEAPEAUtagTYPEATTR@@@Z
    virtual long GetTypeAttr(tagTYPEATTR * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeComp@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeComp@@@Z
    virtual long GetTypeComp(ITypeComp * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeFlags@CPTITypeInfoImpl@@UEAAJPEAK@Z
    virtual long GetTypeFlags(unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeKind@CPTITypeInfoImpl@@UEAAJPEAW4tagTYPEKIND@@@Z
    virtual long GetTypeKind(int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long GetVarCustData(unsigned int, _GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagVARDESC@@@Z
    virtual long GetVarDesc(unsigned int, tagVARDESC * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarIndexOfMemId@CPTITypeInfoImpl@@UEAAJJPEAI@Z
    virtual long GetVarIndexOfMemId(long, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Invoke@CPTITypeInfoImpl@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
    virtual long Invoke(void *, long, unsigned short, tagDISPPARAMS *, tagVARIANT *, tagEXCEPINFO *, unsigned int *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CPTITypeInfoImpl@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseFuncDesc@CPTITypeInfoImpl@@UEAAXPEAUtagFUNCDESC@@@Z
    virtual void ReleaseFuncDesc(tagFUNCDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseTypeAttr@CPTITypeInfoImpl@@UEAAXPEAUtagTYPEATTR@@@Z
    virtual void ReleaseTypeAttr(tagTYPEATTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseVarDesc@CPTITypeInfoImpl@@UEAAXPEAUtagVARDESC@@@Z
    virtual void ReleaseVarDesc(tagVARDESC *);
private:
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentationX@CPTITypeInfoImpl@@EEAAJJPEAPEAG0PEAK0KK@Z
    virtual long GetDocumentationX(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *, unsigned long, unsigned long);
};
