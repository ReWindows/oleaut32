#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 7 member(s).
class ENTRYMGR {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocDllentrydefnByName@ENTRYMGR@@QEAAJIPEADPEAI@Z
    long AllocDllentrydefnByName(unsigned int, char *, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DllEntryNameOfHchunk@ENTRYMGR@@QEAAJIPEADI@Z
    long DllEntryNameOfHchunk(unsigned int, char *, unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAddressOfDllentry@ENTRYMGR@@QEAAJIPEAPEAX@Z
    long GetAddressOfDllentry(unsigned int, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z
    long Read(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z
    long Write(STREAM *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1ENTRYMGR@@QEAA@XZ
    ~ENTRYMGR();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocDllentrydefn@ENTRYMGR@@AEAAJPEAIIH@Z
    long AllocDllentrydefn(unsigned int *, unsigned int, int);
};
