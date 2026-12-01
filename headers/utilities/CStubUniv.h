#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 17 member(s).
class CStubUniv {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CStubUniv@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Connect@CStubUniv@@UEAAJPEAUIUnknown@@@Z
    virtual long Connect(IUnknown *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CountRefs@CStubUniv@@UEAAKXZ
    virtual unsigned long CountRefs();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@CStubUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z
    static long Create(IUnknown *, _GUID const &, IRpcStubBuffer * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DebugServerQueryInterface@CStubUniv@@UEAAJPEAPEAX@Z
    virtual long DebugServerQueryInterface(void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DebugServerRelease@CStubUniv@@UEAAXPEAX@Z
    virtual void DebugServerRelease(void *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Disconnect@CStubUniv@@UEAAXXZ
    virtual void Disconnect();
    // Category: Method | Source: PDB Internal
    // Symbol: ?DispatchMethod@CStubUniv@@QEAAJH@Z
    long DispatchMethod(int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Invoke@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
    virtual long Invoke(tagRPCOLEMESSAGE *, IRpcChannelBuffer *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsIIDSupported@CStubUniv@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
    virtual IRpcStubBuffer * IsIIDSupported(_GUID const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?PSInit@CStubUniv@@QEAAJXZ
    long PSInit();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CStubUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CStubUniv@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseMarshalBuffer@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z
    virtual long ReleaseMarshalBuffer(tagRPCOLEMESSAGE *, unsigned long, IUnknown *);
};
