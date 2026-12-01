#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 12 member(s).
class FileLockBytesMemory {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@FileLockBytesMemory@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Flush@FileLockBytesMemory@@UEAAJXZ
    virtual long Flush();
    // Category: Method | Source: PDB Internal
    // Symbol: ?LockRegion@FileLockBytesMemory@@UEAAJT_ULARGE_INTEGER@@0K@Z
    virtual long LockRegion(_ULARGE_INTEGER, _ULARGE_INTEGER, unsigned long);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@FileLockBytesMemory@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadAt@FileLockBytesMemory@@UEAAJT_ULARGE_INTEGER@@PEAXKPEAK@Z
    virtual long ReadAt(_ULARGE_INTEGER, void *, unsigned long, unsigned long *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@FileLockBytesMemory@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetSize@FileLockBytesMemory@@UEAAJT_ULARGE_INTEGER@@@Z
    virtual long SetSize(_ULARGE_INTEGER);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Stat@FileLockBytesMemory@@UEAAJPEAUtagSTATSTG@@K@Z
    virtual long Stat(tagSTATSTG *, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UnlockRegion@FileLockBytesMemory@@UEAAJT_ULARGE_INTEGER@@0K@Z
    virtual long UnlockRegion(_ULARGE_INTEGER, _ULARGE_INTEGER, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteAt@FileLockBytesMemory@@UEAAJT_ULARGE_INTEGER@@PEBXKPEAK@Z
    virtual long WriteAt(_ULARGE_INTEGER, void const *, unsigned long, unsigned long *);
protected:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0FileLockBytesMemory@@IEAA@XZ
    FileLockBytesMemory();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1FileLockBytesMemory@@IEAA@XZ
    ~FileLockBytesMemory();
};
