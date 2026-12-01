#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 8 member(s).
class GEN_CPCONTAINER {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddConnectionPoint@GEN_CPCONTAINER@@QEAAJPEAVGEN_CONNECTIONPOINT@@@Z
    long AddConnectionPoint(GEN_CONNECTIONPOINT *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@GEN_CPCONTAINER@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?EnumConnectionPoints@GEN_CPCONTAINER@@UEAAJPEAPEAUIEnumConnectionPoints@@@Z
    virtual long EnumConnectionPoints(IEnumConnectionPoints * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FindConnectionPoint@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAUIConnectionPoint@@@Z
    virtual long FindConnectionPoint(_GUID const &, IConnectionPoint * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@GEN_CPCONTAINER@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?RemoveConnectionPoint@GEN_CPCONTAINER@@QEAAJPEAVGEN_CONNECTIONPOINT@@@Z
    long RemoveConnectionPoint(GEN_CONNECTIONPOINT *);
private:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0GEN_CPCONTAINER@@AEAA@XZ
    GEN_CPCONTAINER();
};
