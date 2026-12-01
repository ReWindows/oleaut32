#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 13 member(s).
class GENPROJ_BINDNAME_TABLE {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddNameToTable@GENPROJ_BINDNAME_TABLE@@QEAAJIIHH@Z
    long AddNameToTable(unsigned int, unsigned int, int, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?IndexOfHlnam@GENPROJ_BINDNAME_TABLE@@QEBAII@Z
    unsigned int IndexOfHlnam(unsigned int) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?Init@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSHEAP_MGR@@PEAVNAMMGR@@@Z
    long Init(SHEAP_MGR *, NAMMGR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
    long Read(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseResources@GENPROJ_BINDNAME_TABLE@@QEAAXXZ
    void ReleaseResources();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
    long Write(STREAM *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1GENPROJ_BINDNAME_TABLE@@QEAA@XZ
    ~GENPROJ_BINDNAME_TABLE();
protected:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddQgpbinddesc@GENPROJ_BINDNAME_TABLE@@IEAAXPEAUGENPROJ_BIND_DESC@@@Z
    void AddQgpbinddesc(GENPROJ_BIND_DESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocCaches@GENPROJ_BINDNAME_TABLE@@IEAAJII@Z
    long AllocCaches(unsigned int, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FreeCaches@GENPROJ_BINDNAME_TABLE@@IEAAXXZ
    void FreeCaches();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetBucketOfHlnam@GENPROJ_BINDNAME_TABLE@@IEBAII@Z
    unsigned int GetBucketOfHlnam(unsigned int) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?RemoveNameFromTableOfIbucket@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z
    long RemoveNameFromTableOfIbucket(unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetTableSize@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z
    long SetTableSize(unsigned int);
};
