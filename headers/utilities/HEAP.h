#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 16 member(s).
class HEAP {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?CheckForInfodefOffset@HEAP@@SAXPEAVCTypeLib2@@THTYPE@@KW4tagSYSKIND@@PEAPEAVInfodefOffsetsPatched@@PEAJ@Z
    static void CheckForInfodefOffset(CTypeLib2*, HTYPE, unsigned long, int, InfodefOffsetsPatched * *, long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FixInfoDef@HEAP@@SAKKKW4tagSYSKIND@@HPEAXPEAPEAVInfodefOffsetsPatched@@PEAJ@Z
    static unsigned long FixInfoDef(unsigned long, unsigned long, int, int, void *, InfodefOffsetsPatched * *, long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FreeChunk@HEAP@@QEAAXKK@Z
    void FreeChunk(unsigned long, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Map32To64@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
    long Map32To64(CTypeLib2*, HEAP *, unsigned long *, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Map64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
    long Map64To32(CTypeLib2*, HEAP *, unsigned long *, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z
    long ReadHeap(CTypeLib2*);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Realloc@HEAP@@QEAAJK@Z
    long Realloc(unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetReadWriteFlags@HEAP@@QEAAXPEAVCTypeLib2@@@Z
    void SetReadWriteFlags(CTypeLib2*);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UnMap64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
    long UnMap64To32(CTypeLib2*, HEAP *, unsigned long *, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Unload@HEAP@@QEAAXXZ
    void Unload();
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z
    long WriteHeader(CTypeLib2*);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z
    long WriteHeap(CTypeLib2*);
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddChunkToFreeList@HEAP@@AEAAXKK@Z
    void AddChunkToFreeList(unsigned long, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocChunk2@HEAP@@AEAAJPEAKKK@Z
    long AllocChunk2(unsigned long *, unsigned long, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Trim@HEAP@@AEAAJPEAK@Z
    long Trim(unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Trim@HEAP@@AEAAJXZ
    long Trim();
};
