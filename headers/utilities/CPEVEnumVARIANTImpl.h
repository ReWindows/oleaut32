#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 8 member(s).
class CPEVEnumVARIANTImpl {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CPEVEnumVARIANTImpl@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CPEVEnumVARIANTImpl@@QEAA@PEAVCProxEnumVARIANT@@@Z
    CPEVEnumVARIANTImpl(CProxEnumVARIANT *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Clone@CPEVEnumVARIANTImpl@@UEAAJPEAPEAUIEnumVARIANT@@@Z
    virtual long Clone(IEnumVARIANT * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Next@CPEVEnumVARIANTImpl@@UEAAJKPEAUtagVARIANT@@PEAK@Z
    virtual long Next(unsigned long, tagVARIANT *, unsigned long *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CPEVEnumVARIANTImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CPEVEnumVARIANTImpl@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Reset@CPEVEnumVARIANTImpl@@UEAAJXZ
    virtual long Reset();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Skip@CPEVEnumVARIANTImpl@@UEAAJK@Z
    virtual long Skip(unsigned long);
};
