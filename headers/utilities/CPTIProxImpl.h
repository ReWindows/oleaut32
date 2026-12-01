#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 7 member(s).
class CPTIProxImpl {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CPTIProxImpl@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CPTIProxImpl@@QEAA@PEAVCProxTypeInfo@@@Z
    CPTIProxImpl(CProxTypeInfo *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Connect@CPTIProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
    virtual long Connect(IRpcChannelBuffer *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Disconnect@CPTIProxImpl@@UEAAXXZ
    virtual void Disconnect();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CPTIProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CPTIProxImpl@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CPTIProxImpl@@QEAA@XZ
    ~CPTIProxImpl();
};
