#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 13 member(s).
class DYN_BINDNAME_TABLE {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddHdefn@DYN_BINDNAME_TABLE@@QEAAXI@Z
    void AddHdefn(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HdefnOfIndex@DYN_BINDNAME_TABLE@@QEBAII@Z
    unsigned int HdefnOfIndex(unsigned int) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?IndexFirstOfHlnam@DYN_BINDNAME_TABLE@@QEBAII@Z
    unsigned int IndexFirstOfHlnam(unsigned int) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?IndexNextOfHlnam@DYN_BINDNAME_TABLE@@QEBAIII@Z
    unsigned int IndexNextOfHlnam(unsigned int, unsigned int) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
    long Read(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseTable@DYN_BINDNAME_TABLE@@QEAAXXZ
    void ReleaseTable();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
    long Write(STREAM *);
protected:
    // Category: Method | Source: PDB Internal
    // Symbol: ?FindIndexOfHlnam@DYN_BINDNAME_TABLE@@IEBAIII@Z
    unsigned int FindIndexOfHlnam(unsigned int, unsigned int) const;
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetBucketOfHlnam@DYN_BINDNAME_TABLE@@IEBAII@Z
    unsigned int GetBucketOfHlnam(unsigned int) const;
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetTableSize@DYN_BINDNAME_TABLE@@IEAAJI@Z
    long SetTableSize(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?TraverseDefnList@DYN_BINDNAME_TABLE@@IEAAJI@Z
    long TraverseDefnList(unsigned int);
};
