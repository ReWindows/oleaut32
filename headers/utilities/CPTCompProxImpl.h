#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 7 member(s).
class CPTCompProxImpl {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CPTCompProxImpl@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CPTCompProxImpl@@QEAA@PEAVCProxTypeComp@@@Z
    CPTCompProxImpl(CProxTypeComp *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Connect@CPTCompProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
    virtual long Connect(IRpcChannelBuffer *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Disconnect@CPTCompProxImpl@@UEAAXXZ
    virtual void Disconnect();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CPTCompProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CPTCompProxImpl@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CPTCompProxImpl@@QEAA@XZ
    ~CPTCompProxImpl();
};
