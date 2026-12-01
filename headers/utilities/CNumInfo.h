#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 4 member(s).
class CNumInfo {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@CNumInfo@@SAJKKPEAPEAV1@PEAPEAD@Z
    static long Create(unsigned long, unsigned long, CNumInfo * *, char * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CNumInfo@@QEAAKXZ
    unsigned long Release();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CNumInfo@@QEAA@XZ
    ~CNumInfo();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Init@CNumInfo@@AEAAJKKPEAPEAD@Z
    long Init(unsigned long, unsigned long, char * *);
};
