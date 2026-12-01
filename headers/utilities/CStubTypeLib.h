#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 24 member(s).
class CStubTypeLib {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CStubTypeLib@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Connect@CStubTypeLib@@UEAAJPEAUIUnknown@@@Z
    virtual long Connect(IUnknown *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CountRefs@CStubTypeLib@@UEAAKXZ
    virtual unsigned long CountRefs();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@CStubTypeLib@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z
    static long Create(IUnknown *, IRpcStubBuffer * *, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DebugServerQueryInterface@CStubTypeLib@@UEAAJPEAPEAX@Z
    virtual long DebugServerQueryInterface(void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DebugServerRelease@CStubTypeLib@@UEAAXPEAX@Z
    virtual void DebugServerRelease(void *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Disconnect@CStubTypeLib@@UEAAXXZ
    virtual void Disconnect();
    // Category: Method | Source: PDB Internal
    // Symbol: ?FindName@CStubTypeLib@@QEAAJXZ
    long FindName();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAllCustData@CStubTypeLib@@QEAAJXZ
    long GetAllCustData();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCustData@CStubTypeLib@@QEAAJXZ
    long GetCustData();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation@CStubTypeLib@@QEAAJK@Z
    long GetDocumentation(unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetLibAttr@CStubTypeLib@@QEAAJXZ
    long GetLibAttr();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetLibStatistics@CStubTypeLib@@QEAAJXZ
    long GetLibStatistics();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeComp@CStubTypeLib@@QEAAJXZ
    long GetTypeComp();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfo@CStubTypeLib@@QEAAJXZ
    long GetTypeInfo();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoCount@CStubTypeLib@@QEAAJXZ
    long GetTypeInfoCount();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoOfGuid@CStubTypeLib@@QEAAJXZ
    long GetTypeInfoOfGuid();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoType@CStubTypeLib@@QEAAJXZ
    long GetTypeInfoType();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Invoke@CStubTypeLib@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
    virtual long Invoke(tagRPCOLEMESSAGE *, IRpcChannelBuffer *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsIIDSupported@CStubTypeLib@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
    virtual IRpcStubBuffer * IsIIDSupported(_GUID const &);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsName@CStubTypeLib@@QEAAJXZ
    long IsName();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CStubTypeLib@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CStubTypeLib@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?SysKind@CStubTypeLib@@QEAAJXZ
    long SysKind();
};
