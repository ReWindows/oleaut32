#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 19 member(s).
class DYN_TYPEROOT {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?EnsureInDeclaredState@DYN_TYPEROOT@@QEAAJXZ
    long EnsureInDeclaredState();
    // Category: Method | Source: PDB Internal
    // Symbol: ?EnsureInSemiDeclaredState@DYN_TYPEROOT@@QEAAJXZ
    long EnsureInSemiDeclaredState();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDtmbrs@DYN_TYPEROOT@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z
    virtual long GetDtmbrs(DYN_TYPEMEMBERS * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetEntMgr@DYN_TYPEROOT@@QEAAJPEAPEAVENTRYMGR@@@Z
    long GetEntMgr(ENTRYMGR * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetImpMgr@DYN_TYPEROOT@@QEAAJPEAPEAVIMPMGR@@@Z
    long GetImpMgr(IMPMGR * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetNamMgr@DYN_TYPEROOT@@QEAAJPEAPEAVNAMMGR@@@Z
    long GetNamMgr(NAMMGR * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Init@DYN_TYPEROOT@@QEAAJPEAVGEN_DTINFO@@IIHW4ACCESS@@W4tagTYPEKIND@@W4tagSYSKIND@@@Z
    long Init(GEN_DTINFO *, unsigned int, unsigned int, int, int, int, int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsIdMungable@DYN_TYPEROOT@@QEAAHKPEAG@Z
    int IsIdMungable(unsigned long, unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?MakeHimptypeLevels@DYN_TYPEROOT@@QEAAJXZ
    long MakeHimptypeLevels();
    // Category: Method | Source: PDB Internal
    // Symbol: ?PdfntbindSemiDeclared@DYN_TYPEROOT@@QEAAJPEAPEAVDEFN_TYPEBIND@@@Z
    long PdfntbindSemiDeclared(DEFN_TYPEBIND * *);
protected:
    // Category: Method | Source: PDB Internal
    // Symbol: ?EnsurePartsRead@DYN_TYPEROOT@@MEAAJXZ
    virtual long EnsurePartsRead();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@DYN_TYPEROOT@@MEAAJXZ
    virtual long Read();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
    virtual long ReadFixed(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@DYN_TYPEROOT@@MEAAJXZ
    virtual long Write();
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
    virtual long WriteFixed(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteParts@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
    virtual long WriteParts(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteToStream@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
    virtual long WriteToStream(STREAM *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1DYN_TYPEROOT@@IEAA@XZ
    ~DYN_TYPEROOT();
};
