#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 3 member(s).
class CPEVUnkImpl {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CPEVUnkImpl@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CPEVUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CPEVUnkImpl@@UEAAKXZ
    virtual unsigned long Release();
};
