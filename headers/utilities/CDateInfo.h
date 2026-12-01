#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 4 member(s).
class CDateInfo {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@CDateInfo@@SAJKKPEAPEAV1@PEAPEAD@Z
    static long Create(unsigned long, unsigned long, CDateInfo * *, char * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CDateInfo@@QEAAKXZ
    unsigned long Release();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CDateInfo@@QEAA@XZ
    ~CDateInfo();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Init@CDateInfo@@AEAAJKKPEAPEAD@Z
    long Init(unsigned long, unsigned long, char * *);
};
