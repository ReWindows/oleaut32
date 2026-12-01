#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 2 member(s).
class CVtableSizeCache {
public:
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVtableSize@CVtableSizeCache@@SAJAEBU_GUID@@PEAK@Z
    static long GetVtableSize(_GUID const &, unsigned long *);
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Lookup@CVtableSizeCache@@CAPEAUVtableSize@1@AEBU_GUID@@PEAH@Z
    static WindissectOpaque * Lookup(_GUID const &, int *);
};
