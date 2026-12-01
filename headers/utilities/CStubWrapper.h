#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 13 member(s).
class CStubWrapper {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CStubWrapper@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z
    virtual long Connect(IUnknown *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CountRefs@CStubWrapper@@UEAAKXZ
    virtual unsigned long CountRefs();
    // Category: Method | Source: PDB Internal
    // Symbol: ?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z
    virtual long DebugServerQueryInterface(void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z
    virtual void DebugServerRelease(void *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Disconnect@CStubWrapper@@UEAAXXZ
    virtual void Disconnect();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Invoke@CStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
    virtual long Invoke(tagRPCOLEMESSAGE *, IRpcChannelBuffer *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
    virtual IRpcStubBuffer * IsIIDSupported(_GUID const &);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CStubWrapper@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CStubWrapper@@UEAA@XZ
    virtual ~CStubWrapper();
};
