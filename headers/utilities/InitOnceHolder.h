#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 2 member(s).
class InitOnceHolder {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?BeginInitialize@InitOnceHolder@@QEAA_NPEAT_RTL_RUN_ONCE@@@Z
    bool BeginInitialize(_RTL_RUN_ONCE *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1InitOnceHolder@@QEAA@XZ
    ~InitOnceHolder();
};
