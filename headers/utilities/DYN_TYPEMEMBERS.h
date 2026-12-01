#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 28 member(s).
class DYN_TYPEMEMBERS {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@DYN_TYPEMEMBERS@@UEAAXXZ
    virtual void AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?AlignmentTdesckind@DYN_TYPEMEMBERS@@QEAAGW4TYPEDESCKIND@@@Z
    unsigned short AlignmentTdesckind(int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BuildBindNameTable@DYN_TYPEMEMBERS@@QEAAJXZ
    long BuildBindNameTable();
    // Category: Method | Source: PDB Internal
    // Symbol: ?BuildNameCache@DYN_TYPEMEMBERS@@QEAAJI@Z
    long BuildNameCache(unsigned int);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0DYN_TYPEMEMBERS@@QEAA@XZ
    DYN_TYPEMEMBERS();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetSize@DYN_TYPEMEMBERS@@UEAAIXZ
    virtual unsigned int GetSize();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetSizeAlignmentOfArray@DYN_TYPEMEMBERS@@QEAAJW4tagTYPEKIND@@IPEAI1@Z
    long GetSizeAlignmentOfArray(int, unsigned int, unsigned int *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetSizeAlignmentOfHtdefn@DYN_TYPEMEMBERS@@QEAAJW4tagTYPEKIND@@HIPEAI1@Z
    long GetSizeAlignmentOfHtdefn(int, int, unsigned int, unsigned int *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetSizeAlignmentOfHtdefnNonUdt@DYN_TYPEMEMBERS@@QEAAJW4tagTYPEKIND@@HIPEAI1@Z
    long GetSizeAlignmentOfHtdefnNonUdt(int, int, unsigned int, unsigned int *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetSizeAlignmentOfHtdefnUdt@DYN_TYPEMEMBERS@@QEAAJIPEAI0@Z
    long GetSizeAlignmentOfHtdefnUdt(unsigned int, unsigned int *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeKind@DYN_TYPEMEMBERS@@UEAA?AW4tagTYPEKIND@@XZ
    virtual int GetTypeKind();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Init@DYN_TYPEMEMBERS@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
    long Init(SHEAP_MGR *, DYN_TYPEROOT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsLaidOut@DYN_TYPEMEMBERS@@UEAAHXZ
    virtual int IsLaidOut();
    // Category: Method | Source: PDB Internal
    // Symbol: ?LayoutVarOfHvdefn@DYN_TYPEMEMBERS@@QEAAJW4tagTYPEKIND@@IPEAGPEAIHIH@Z
    long LayoutVarOfHvdefn(int, unsigned int, unsigned short *, unsigned int *, int, unsigned int, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?MakeLaidOut@DYN_TYPEMEMBERS@@UEAAJXZ
    virtual long MakeLaidOut();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z
    long Read(STREAM *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@DYN_TYPEMEMBERS@@UEAAXXZ
    virtual void Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z
    long Write(STREAM *);
protected:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocHmembers@DYN_TYPEMEMBERS@@IEAAJXZ
    long AllocHmembers();
    // Category: Method | Source: PDB Internal
    // Symbol: ?GenerateOverrides@DYN_TYPEMEMBERS@@IEAAJXZ
    long GenerateOverrides();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Layout@DYN_TYPEMEMBERS@@IEAAJXZ
    long Layout();
    // Category: Method | Source: PDB Internal
    // Symbol: ?LayoutBases@DYN_TYPEMEMBERS@@IEAAJW4tagTYPEKIND@@PEAI1@Z
    long LayoutBases(int, unsigned int *, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LayoutDataMembers@DYN_TYPEMEMBERS@@IEAAJW4tagTYPEKIND@@PEAI1I@Z
    long LayoutDataMembers(int, unsigned int *, unsigned int *, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LayoutMembers@DYN_TYPEMEMBERS@@IEAAJXZ
    long LayoutMembers();
    // Category: Method | Source: PDB Internal
    // Symbol: ?UpdateBinderOptimization@DYN_TYPEMEMBERS@@IEAAJIIH@Z
    long UpdateBinderOptimization(unsigned int, unsigned int, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UpdateNameCacheOfBaseClass@DYN_TYPEMEMBERS@@IEAAJPEAUITypeInfo@@I@Z
    long UpdateNameCacheOfBaseClass(ITypeInfo *, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UpdateNameCacheOfHdefnList@DYN_TYPEMEMBERS@@IEAAJIW4INFOKIND@@I@Z
    long UpdateNameCacheOfHdefnList(unsigned int, int, unsigned int);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1DYN_TYPEMEMBERS@@IEAA@XZ
    ~DYN_TYPEMEMBERS();
};
