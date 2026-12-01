#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 10 member(s).
class OLE_TYPEMGR {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@OLE_TYPEMGR@@SAJPEAPEAV1@@Z
    static long Create(OLE_TYPEMGR * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetPathOfLoadedTypelib@OLE_TYPEMGR@@QEAAPEBGPEAUITypeLib@@H@Z
    unsigned short const * GetPathOfLoadedTypelib(ITypeLib *, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LookupRefdTypeLib@OLE_TYPEMGR@@QEAAPEAUITypeLib@@PEAUREFLIBATTR@@@Z
    ITypeLib * LookupRefdTypeLib(REFLIBATTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LookupTypeLib@OLE_TYPEMGR@@QEAAPEAUITypeLib@@PEBGW4tagSYSKIND@@@Z
    ITypeLib * LookupTypeLib(unsigned short const *, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?RefLibAttrOfLoadedTypeLib@OLE_TYPEMGR@@QEAAPEAUREFLIBATTR@@PEAUITypeLib@@@Z
    REFLIBATTR * RefLibAttrOfLoadedTypeLib(ITypeLib *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@OLE_TYPEMGR@@QEAAXXZ
    void Release();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetGuidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@AEBU_GUID@@@Z
    void SetGuidOfLoadedTypelib(ITypeLib *, _GUID const &);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetLcidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@K@Z
    void SetLcidOfLoadedTypelib(ITypeLib *, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?TypeLibLoaded@OLE_TYPEMGR@@QEAAJPEBGHPEAUITypeLib@@W4tagSYSKIND@@@Z
    long TypeLibLoaded(unsigned short const *, int, ITypeLib *, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?TypeLibUnloaded@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@@Z
    void TypeLibUnloaded(ITypeLib *);
};
