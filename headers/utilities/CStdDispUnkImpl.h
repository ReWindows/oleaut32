#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 3 member(s).
class CStdDispUnkImpl {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CStdDispUnkImpl@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CStdDispUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CStdDispUnkImpl@@UEAAKXZ
    virtual unsigned long Release();
};
