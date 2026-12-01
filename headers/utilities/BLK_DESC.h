#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 7 member(s).
class BLK_DESC {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Free@BLK_DESC@@QEAAXXZ
    void Free();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Init@BLK_DESC@@QEAAJPEAVSHEAP_MGR@@I@Z
    long Init(SHEAP_MGR *, unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsLocked@BLK_DESC@@QEBAHXZ
    int IsLocked() const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@BLK_DESC@@QEAAJPEAVSTREAM@@@Z
    long Read(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Realloc@BLK_DESC@@QEAAJK@Z
    long Realloc(unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@BLK_DESC@@QEAAJPEAVSTREAM@@@Z
    long Write(STREAM *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1BLK_DESC@@QEAA@XZ
    ~BLK_DESC();
};
