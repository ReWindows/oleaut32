#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 3 member(s).
namespace ATL {
class CCritSecLock {
public:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CCritSecLock@ATL@@QEAA@AEAU_RTL_CRITICAL_SECTION@@_N@Z
    CCritSecLock(_RTL_CRITICAL_SECTION &, bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Lock@CCritSecLock@ATL@@QEAAXXZ
    void Lock();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CCritSecLock@ATL@@QEAA@XZ
    ~CCritSecLock();
};
} // namespace ATL
