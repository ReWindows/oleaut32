#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 6 member(s).
class CPSFactory {
public:
    // Category: Refcount | Source: PE Export
    // Symbol: ?AddRef@CPSFactory@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CPSFactory@@QEAA@XZ
    CPSFactory();
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateProxy@CPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z
    virtual long CreateProxy(IUnknown *, _GUID const &, IRpcProxyBuffer * *, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateStub@CPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
    virtual long CreateStub(_GUID const &, IUnknown *, IRpcStubBuffer * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PE Export
    // Symbol: ?Release@CPSFactory@@UEAAKXZ
    virtual unsigned long Release();
};
