#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 29 member(s).
class CDispTypeInfo {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CDispTypeInfo@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddressOfMember@CDispTypeInfo@@UEAAJJW4tagINVOKEKIND@@PEAPEAX@Z
    virtual long AddressOfMember(long, int, void * *);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CDispTypeInfo@@QEAA@XZ
    CDispTypeInfo();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@CDispTypeInfo@@SAJW4tagTYPEKIND@@PEAUtagINTERFACEDATA@@KPEAPEAUITypeInfo@@@Z
    static long Create(int, tagINTERFACEDATA *, unsigned long, ITypeInfo * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateInstance@CDispTypeInfo@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
    virtual long CreateInstance(IUnknown *, _GUID const &, void * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetContainingTypeLib@CDispTypeInfo@@UEAAJPEAPEAUITypeLib@@PEAI@Z
    virtual long GetContainingTypeLib(ITypeLib * *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDllEntry@CDispTypeInfo@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z
    virtual long GetDllEntry(long, int, unsigned short * *, unsigned short * *, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation@CDispTypeInfo@@UEAAJJPEAPEAG0PEAK0@Z
    virtual long GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
    virtual long GetFuncDesc(unsigned int, tagFUNCDESC * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetIDsOfNames@CDispTypeInfo@@UEAAJPEAPEAGIPEAJ@Z
    virtual long GetIDsOfNames(unsigned short * *, unsigned int, long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetImplTypeFlags@CDispTypeInfo@@UEAAJIPEAH@Z
    virtual long GetImplTypeFlags(unsigned int, int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetMops@CDispTypeInfo@@UEAAJJPEAPEAG@Z
    virtual long GetMops(long, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetNames@CDispTypeInfo@@UEAAJJPEAPEAGIPEAI@Z
    virtual long GetNames(long, unsigned short * *, unsigned int, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefTypeInfo@CDispTypeInfo@@UEAAJKPEAPEAUITypeInfo@@@Z
    virtual long GetRefTypeInfo(unsigned long, ITypeInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefTypeOfImplType@CDispTypeInfo@@UEAAJIPEAK@Z
    virtual long GetRefTypeOfImplType(unsigned int, unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeAttr@CDispTypeInfo@@UEAAJPEAPEAUtagTYPEATTR@@@Z
    virtual long GetTypeAttr(tagTYPEATTR * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeComp@CDispTypeInfo@@UEAAJPEAPEAUITypeComp@@@Z
    virtual long GetTypeComp(ITypeComp * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagVARDESC@@@Z
    virtual long GetVarDesc(unsigned int, tagVARDESC * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Invoke@CDispTypeInfo@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
    virtual long Invoke(void *, long, unsigned short, tagDISPPARAMS *, tagVARIANT *, tagEXCEPINFO *, unsigned int *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CDispTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CDispTypeInfo@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseFuncDesc@CDispTypeInfo@@UEAAXPEAUtagFUNCDESC@@@Z
    virtual void ReleaseFuncDesc(tagFUNCDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseTypeAttr@CDispTypeInfo@@UEAAXPEAUtagTYPEATTR@@@Z
    virtual void ReleaseTypeAttr(tagTYPEATTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseVarDesc@CDispTypeInfo@@UEAAXPEAUtagVARDESC@@@Z
    virtual void ReleaseVarDesc(tagVARDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?StrICmp@CDispTypeInfo@@QEAAHPEAGH0H@Z
    int StrICmp(unsigned short *, int, unsigned short *, int);
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocInvokeArgs@CDispTypeInfo@@AEAAJIPEAPEAUtagINVOKEARGS@@@Z
    long AllocInvokeArgs(unsigned int, tagINVOKEARGS * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetInvokeArgs@CDispTypeInfo@@AEAAJPEAUtagMETHODDATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagINVOKEARGS@@PEAI@Z
    long GetInvokeArgs(tagMETHODDATA *, unsigned short, tagDISPPARAMS *, tagINVOKEARGS * *, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?PmdataOfDispid@CDispTypeInfo@@AEAAJJGPEAPEAUtagMETHODDATA@@@Z
    long PmdataOfDispid(long, unsigned short, tagMETHODDATA * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseInvokeArgs@CDispTypeInfo@@AEAAXPEAUtagINVOKEARGS@@@Z
    void ReleaseInvokeArgs(tagINVOKEARGS *);
};
