#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 33 member(s).
class CStubTypeInfo {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CStubTypeInfo@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Connect@CStubTypeInfo@@UEAAJPEAUIUnknown@@@Z
    virtual long Connect(IUnknown *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CountRefs@CStubTypeInfo@@UEAAKXZ
    virtual unsigned long CountRefs();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@CStubTypeInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z
    static long Create(IUnknown *, IRpcStubBuffer * *, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateInstance@CStubTypeInfo@@QEAAJXZ
    long CreateInstance();
    // Category: Method | Source: PDB Internal
    // Symbol: ?DebugServerQueryInterface@CStubTypeInfo@@UEAAJPEAPEAX@Z
    virtual long DebugServerQueryInterface(void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DebugServerRelease@CStubTypeInfo@@UEAAXPEAX@Z
    virtual void DebugServerRelease(void *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Disconnect@CStubTypeInfo@@UEAAXXZ
    virtual void Disconnect();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetContainingTypeLib@CStubTypeInfo@@QEAAJXZ
    long GetContainingTypeLib();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCustData@CStubTypeInfo@@QEAAJXZ
    long GetCustData();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCustDataStub@CStubTypeInfo@@QEAAJK@Z
    long GetCustDataStub(unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDllEntry@CStubTypeInfo@@QEAAJXZ
    long GetDllEntry();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation@CStubTypeInfo@@QEAAJK@Z
    long GetDocumentation(unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncCustData@CStubTypeInfo@@QEAAJXZ
    long GetFuncCustData();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncDesc@CStubTypeInfo@@QEAAJXZ
    long GetFuncDesc();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncIndexOfMemId@CStubTypeInfo@@QEAAJXZ
    long GetFuncIndexOfMemId();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetImplTypeCustData@CStubTypeInfo@@QEAAJXZ
    long GetImplTypeCustData();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetImplTypeFlags@CStubTypeInfo@@QEAAJXZ
    long GetImplTypeFlags();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetNames@CStubTypeInfo@@QEAAJXZ
    long GetNames();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetParamCustData@CStubTypeInfo@@QEAAJXZ
    long GetParamCustData();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefTypeInfo@CStubTypeInfo@@QEAAJXZ
    long GetRefTypeInfo();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefTypeOfImplType@CStubTypeInfo@@QEAAJXZ
    long GetRefTypeOfImplType();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeAttr@CStubTypeInfo@@QEAAJXZ
    long GetTypeAttr();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeComp@CStubTypeInfo@@QEAAJXZ
    long GetTypeComp();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeFlags@CStubTypeInfo@@QEAAJXZ
    long GetTypeFlags();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeKind@CStubTypeInfo@@QEAAJXZ
    long GetTypeKind();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarCustData@CStubTypeInfo@@QEAAJXZ
    long GetVarCustData();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarDesc@CStubTypeInfo@@QEAAJXZ
    long GetVarDesc();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarIndexOfMemId@CStubTypeInfo@@QEAAJXZ
    long GetVarIndexOfMemId();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Invoke@CStubTypeInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
    virtual long Invoke(tagRPCOLEMESSAGE *, IRpcChannelBuffer *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsIIDSupported@CStubTypeInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
    virtual IRpcStubBuffer * IsIIDSupported(_GUID const &);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CStubTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CStubTypeInfo@@UEAAKXZ
    virtual unsigned long Release();
};
