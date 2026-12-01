#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 16 member(s).
class IMPMGR {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?CheckRemainingDep@IMPMGR@@QEAAJPEAW4DEPEND_KIND@@@Z
    long CheckRemainingDep(int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetHimptype@IMPMGR@@QEAAJPEAUITypeInfo@@W4DEPEND_KIND@@PEAG@Z
    long GetHimptype(ITypeInfo *, int, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetHimptypeIfExists@IMPMGR@@QEAAIPEAUITypeInfo@@@Z
    unsigned int GetHimptypeIfExists(ITypeInfo *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfo@IMPMGR@@QEAAJIW4DEPEND_KIND@@PEAPEAUITypeInfo@@@Z
    long GetTypeInfo(unsigned int, int, ITypeInfo * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HimptypeNext@IMPMGR@@QEBAII@Z
    unsigned int HimptypeNext(unsigned int) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?Init@IMPMGR@@QEAAJPEAVSHEAP_MGR@@PEAVBLK_DESC@@1PEAVDYN_TYPEROOT@@@Z
    long Init(SHEAP_MGR *, BLK_DESC *, BLK_DESC *, DYN_TYPEROOT *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@IMPMGR@@QEAAJPEAVSTREAM@@@Z
    long Read(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?RegisterDeclRefDep@IMPMGR@@QEAAJPEAUITypeInfo@@@Z
    long RegisterDeclRefDep(ITypeInfo *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?RemoveInternalRefs@IMPMGR@@QEAAXXZ
    void RemoveInternalRefs();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@IMPMGR@@QEAAJPEAVSTREAM@@@Z
    long Write(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteLayoutEntries@IMPMGR@@QEAAJPEAVSTREAM@@H@Z
    long WriteLayoutEntries(STREAM *, int);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1IMPMGR@@QEAA@XZ
    ~IMPMGR();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?HimptypeAlloc@IMPMGR@@AEAAJPEAG@Z
    long HimptypeAlloc(unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?NewEntry@IMPMGR@@AEAAJPEAPEAVUB_IMPTYPE@@PEAG@Z
    long NewEntry(UB_IMPTYPE * *, unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleasePtinfo@IMPMGR@@AEAAXI@Z
    void ReleasePtinfo(unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetPtinfo@IMPMGR@@AEAAJIPEAUITypeInfo@@H@Z
    long SetPtinfo(unsigned int, ITypeInfo *, int);
};
