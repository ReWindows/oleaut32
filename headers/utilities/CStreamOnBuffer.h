#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 21 member(s).
class CStreamOnBuffer {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CStreamOnBuffer@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CStreamOnBuffer@@QEAA@PEAUIRpcChannelBuffer@@PEAUtagRPCOLEMESSAGE@@AEBU_GUID@@K@Z
    CStreamOnBuffer(IRpcChannelBuffer *, tagRPCOLEMESSAGE *, _GUID const &, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Call@CStreamOnBuffer@@UEAAJXZ
    virtual long Call();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Clone@CStreamOnBuffer@@UEAAJPEAPEAUIStream@@@Z
    virtual long Clone(IStream * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Commit@CStreamOnBuffer@@UEAAJK@Z
    virtual long Commit(unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CopyTo@CStreamOnBuffer@@UEAAJPEAUIStream@@T_ULARGE_INTEGER@@PEAT3@2@Z
    virtual long CopyTo(IStream *, _ULARGE_INTEGER, _ULARGE_INTEGER *, _ULARGE_INTEGER *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LockRegion@CStreamOnBuffer@@UEAAJT_ULARGE_INTEGER@@0K@Z
    virtual long LockRegion(_ULARGE_INTEGER, _ULARGE_INTEGER, unsigned long);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CStreamOnBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@CStreamOnBuffer@@UEAAJPEAXKPEAK@Z
    virtual long Read(void *, unsigned long, unsigned long *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CStreamOnBuffer@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ResetBuffer@CStreamOnBuffer@@UEAAJXZ
    virtual long ResetBuffer();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ResizeBuffer@CStreamOnBuffer@@UEAAJK@Z
    virtual long ResizeBuffer(unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Revert@CStreamOnBuffer@@UEAAJXZ
    virtual long Revert();
    // Category: Method | Source: PDB Internal
    // Symbol: ?RewindBuffer@CStreamOnBuffer@@UEAAJXZ
    virtual long RewindBuffer();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Seek@CStreamOnBuffer@@UEAAJT_LARGE_INTEGER@@KPEAT_ULARGE_INTEGER@@@Z
    virtual long Seek(_LARGE_INTEGER, unsigned long, _ULARGE_INTEGER *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetSize@CStreamOnBuffer@@UEAAJT_ULARGE_INTEGER@@@Z
    virtual long SetSize(_ULARGE_INTEGER);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Stat@CStreamOnBuffer@@UEAAJPEAUtagSTATSTG@@K@Z
    virtual long Stat(tagSTATSTG *, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UnlockRegion@CStreamOnBuffer@@UEAAJT_ULARGE_INTEGER@@0K@Z
    virtual long UnlockRegion(_ULARGE_INTEGER, _ULARGE_INTEGER, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@CStreamOnBuffer@@UEAAJPEBXKPEAK@Z
    virtual long Write(void const *, unsigned long, unsigned long *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CStreamOnBuffer@@QEAA@XZ
    ~CStreamOnBuffer();
};
