#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 5 member(s).
class CPSFactory {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CPSFactory@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateProxy@CPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z
    virtual long CreateProxy(IUnknown *, _GUID const &, IRpcProxyBuffer * *, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateStub@CPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
    virtual long CreateStub(_GUID const &, IUnknown *, IRpcStubBuffer * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CPSFactory@@UEAAKXZ
    virtual unsigned long Release();
};
