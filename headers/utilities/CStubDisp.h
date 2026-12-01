#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 12 member(s).
class CStubDisp {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CStubDisp@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Connect@CStubDisp@@UEAAJPEAUIUnknown@@@Z
    virtual long Connect(IUnknown *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CountRefs@CStubDisp@@UEAAKXZ
    virtual unsigned long CountRefs();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@CStubDisp@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z
    static long Create(IUnknown *, _GUID const &, IRpcStubBuffer * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DebugServerQueryInterface@CStubDisp@@UEAAJPEAPEAX@Z
    virtual long DebugServerQueryInterface(void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DebugServerRelease@CStubDisp@@UEAAXPEAX@Z
    virtual void DebugServerRelease(void *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Disconnect@CStubDisp@@UEAAXXZ
    virtual void Disconnect();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Invoke@CStubDisp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
    virtual long Invoke(tagRPCOLEMESSAGE *, IRpcChannelBuffer *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsIIDSupported@CStubDisp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
    virtual IRpcStubBuffer * IsIIDSupported(_GUID const &);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CStubDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CStubDisp@@UEAAKXZ
    virtual unsigned long Release();
private:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CStubDisp@@AEAA@XZ
    CStubDisp();
};
