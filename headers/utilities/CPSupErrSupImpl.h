#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 4 member(s).
class CPSupErrSupImpl {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CPSupErrSupImpl@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?InterfaceSupportsErrorInfo@CPSupErrSupImpl@@UEAAJAEBU_GUID@@@Z
    virtual long InterfaceSupportsErrorInfo(_GUID const &);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CPSupErrSupImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CPSupErrSupImpl@@UEAAKXZ
    virtual unsigned long Release();
};
