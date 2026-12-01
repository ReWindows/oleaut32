#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 8 member(s).
class GEN_CONNECTIONPOINT {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@GEN_CONNECTIONPOINT@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Advise@GEN_CONNECTIONPOINT@@UEAAJPEAUIUnknown@@PEAK@Z
    virtual long Advise(IUnknown *, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?EnumConnections@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIEnumConnections@@@Z
    virtual long EnumConnections(IEnumConnections * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetConnectionInterface@GEN_CONNECTIONPOINT@@UEAAJPEAU_GUID@@@Z
    virtual long GetConnectionInterface(_GUID *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetConnectionPointContainer@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIConnectionPointContainer@@@Z
    virtual long GetConnectionPointContainer(IConnectionPointContainer * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@GEN_CONNECTIONPOINT@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@GEN_CONNECTIONPOINT@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Unadvise@GEN_CONNECTIONPOINT@@UEAAJK@Z
    virtual long Unadvise(unsigned long);
};
