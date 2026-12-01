#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 4 member(s).
class HashTable {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Lock@HashTable@@QEAAXXZ
    void Lock();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Lookup@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z
    CRecordInfo * Lookup(_GUID const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Remove@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z
    CRecordInfo * Remove(_GUID const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Unlock@HashTable@@QEAAXXZ
    void Unlock();
};
