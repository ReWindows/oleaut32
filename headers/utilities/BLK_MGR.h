#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 11 member(s).
class BLK_MGR {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateStandalone@BLK_MGR@@SAJPEAPEAV1@H@Z
    static long CreateStandalone(BLK_MGR * *, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Free@BLK_MGR@@QEAAXXZ
    void Free();
    // Category: Method | Source: PDB Internal
    // Symbol: ?FreeChunk@BLK_MGR@@QEAAXII@Z
    void FreeChunk(unsigned int, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Init@BLK_MGR@@QEAAJPEAVSHEAP_MGR@@HH@Z
    long Init(SHEAP_MGR *, int, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@BLK_MGR@@QEAAJPEAVSTREAM@@@Z
    long Read(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@BLK_MGR@@QEAAJPEAVSTREAM@@@Z
    long Write(STREAM *);
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddChunkToFreeList@BLK_MGR@@AEAAXII@Z
    void AddChunkToFreeList(unsigned int, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocChunk2@BLK_MGR@@AEAAJPEAIII@Z
    long AllocChunk2(unsigned int *, unsigned int, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CbSizeChunkTrue@BLK_MGR@@AEBAII@Z
    unsigned int CbSizeChunkTrue(unsigned int) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?HfreechunkOfCbSize@BLK_MGR@@AEAAII@Z
    unsigned int HfreechunkOfCbSize(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Trim@BLK_MGR@@AEAAJPEAI@Z
    long Trim(unsigned int *);
};
