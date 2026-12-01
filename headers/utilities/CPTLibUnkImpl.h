#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 3 member(s).
class CPTLibUnkImpl {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CPTLibUnkImpl@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CPTLibUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CPTLibUnkImpl@@UEAAKXZ
    virtual unsigned long Release();
};
