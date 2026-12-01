#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 5 member(s).
class CPEVProxImpl {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CPEVProxImpl@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Connect@CPEVProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
    virtual long Connect(IRpcChannelBuffer *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Disconnect@CPEVProxImpl@@UEAAXXZ
    virtual void Disconnect();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CPEVProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CPEVProxImpl@@UEAAKXZ
    virtual unsigned long Release();
};
