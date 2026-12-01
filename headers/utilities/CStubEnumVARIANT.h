#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 11 member(s).
class CStubEnumVARIANT {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CStubEnumVARIANT@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Connect@CStubEnumVARIANT@@UEAAJPEAUIUnknown@@@Z
    virtual long Connect(IUnknown *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CountRefs@CStubEnumVARIANT@@UEAAKXZ
    virtual unsigned long CountRefs();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@CStubEnumVARIANT@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
    static long Create(IUnknown *, IRpcStubBuffer * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DebugServerQueryInterface@CStubEnumVARIANT@@UEAAJPEAPEAX@Z
    virtual long DebugServerQueryInterface(void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DebugServerRelease@CStubEnumVARIANT@@UEAAXPEAX@Z
    virtual void DebugServerRelease(void *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Disconnect@CStubEnumVARIANT@@UEAAXXZ
    virtual void Disconnect();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Invoke@CStubEnumVARIANT@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
    virtual long Invoke(tagRPCOLEMESSAGE *, IRpcChannelBuffer *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsIIDSupported@CStubEnumVARIANT@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
    virtual IRpcStubBuffer * IsIIDSupported(_GUID const &);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CStubEnumVARIANT@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CStubEnumVARIANT@@UEAAKXZ
    virtual unsigned long Release();
};
