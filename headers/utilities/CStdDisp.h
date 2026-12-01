#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 9 member(s).
class CStdDisp {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CStdDisp@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CStdDisp@@QEAA@XZ
    CStdDisp();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@CStdDisp@@SAJPEAUIUnknown@@PEAXPEAUITypeInfo@@PEAPEAU2@@Z
    static long Create(IUnknown *, void *, ITypeInfo *, IUnknown * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetIDsOfNames@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z
    virtual long GetIDsOfNames(_GUID const &, unsigned short * *, unsigned int, unsigned long, long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfo@CStdDisp@@UEAAJIKPEAPEAUITypeInfo@@@Z
    virtual long GetTypeInfo(unsigned int, unsigned long, ITypeInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoCount@CStdDisp@@UEAAJPEAI@Z
    virtual long GetTypeInfoCount(unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Invoke@CStdDisp@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
    virtual long Invoke(long, _GUID const &, unsigned long, unsigned short, tagDISPPARAMS *, tagVARIANT *, tagEXCEPINFO *, unsigned int *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CStdDisp@@UEAAKXZ
    virtual unsigned long Release();
};
