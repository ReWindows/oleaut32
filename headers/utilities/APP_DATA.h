#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 3 member(s).
class APP_DATA {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocCachedMem@APP_DATA@@QEAAPEAXK@Z
    void * AllocCachedMem(unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FlushMemCache@APP_DATA@@QEAAXXZ
    void FlushMemCache();
    // Category: Method | Source: PDB Internal
    // Symbol: ?FreeCachedMem@APP_DATA@@QEAAXPEAXK@Z
    void FreeCachedMem(void *, unsigned long);
};
