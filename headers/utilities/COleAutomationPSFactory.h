#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 7 member(s).
class COleAutomationPSFactory {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@COleAutomationPSFactory@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0COleAutomationPSFactory@@QEAA@XZ
    COleAutomationPSFactory();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@COleAutomationPSFactory@@SAPEAUIPSFactoryBuffer@@XZ
    static IPSFactoryBuffer * Create();
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateProxy@COleAutomationPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z
    virtual long CreateProxy(IUnknown *, _GUID const &, IRpcProxyBuffer * *, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateStub@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
    virtual long CreateStub(_GUID const &, IUnknown *, IRpcStubBuffer * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@COleAutomationPSFactory@@UEAAKXZ
    virtual unsigned long Release();
};
