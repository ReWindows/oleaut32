#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 8 member(s).
class CProxyWrapper {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CProxyWrapper@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CProxyWrapper@@QEAA@PEAUIUnknown@@AEBU_GUID@@K@Z
    CProxyWrapper(IUnknown *, _GUID const &, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Connect@CProxyWrapper@@UEAAJPEAUIRpcChannelBuffer@@@Z
    virtual long Connect(IRpcChannelBuffer *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Disconnect@CProxyWrapper@@UEAAXXZ
    virtual void Disconnect();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CProxyWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CProxyWrapper@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CProxyWrapper@@QEAA@XZ
    ~CProxyWrapper();
};
