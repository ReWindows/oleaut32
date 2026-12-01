#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 6 member(s).
class CProxUniv {
public:
    class CPriv;
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?CacheFuncDescs@CProxUniv@@QEAAJPEAUITypeInfo@@@Z
    long CacheFuncDescs(ITypeInfo *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@CProxUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAU2@@Z
    static long Create(IUnknown *, _GUID const &, IUnknown * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?PSInit@CProxUniv@@QEAAJXZ
    long PSInit();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseMarshalBuffer@CProxUniv@@QEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z
    long ReleaseMarshalBuffer(tagRPCOLEMESSAGE *, unsigned long, IUnknown *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CProxUniv@@QEAA@XZ
    ~CProxUniv();
};
