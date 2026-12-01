#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 18 member(s).
class NAMMGR {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?BstrOfHlnam@NAMMGR@@QEBAJIPEAPEAD@Z
    long BstrOfHlnam(unsigned int, char * *) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?BstrWOfHlnam@NAMMGR@@QEBAJIPEAPEAG@Z
    long BstrWOfHlnam(unsigned int, unsigned short * *) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?GenerateSortKey@NAMMGR@@QEAAJXZ
    long GenerateSortKey();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetHgnamOfStrLhash@NAMMGR@@QEAAJPEADKPEAK@Z
    long GetHgnamOfStrLhash(char *, unsigned long, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HashOfHlnam@NAMMGR@@QEAAKI@Z
    unsigned long HashOfHlnam(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HgnamOfHlnam@NAMMGR@@QEAAJIPEAK@Z
    long HgnamOfHlnam(unsigned int, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HgnamOfStr@NAMMGR@@QEAAJPEADPEAK@Z
    long HgnamOfStr(char *, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HlnamOfStr@NAMMGR@@QEAAJPEBDPEAIHPEAHHH@Z
    long HlnamOfStr(char const *, unsigned int *, int, int *, int, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HlnamOfStrIfExist@NAMMGR@@QEAAIPEBD@Z
    unsigned int HlnamOfStrIfExist(char const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HlnamOfStrW@NAMMGR@@QEAAJPEBGPEAIHPEAHHH@Z
    long HlnamOfStrW(unsigned short const *, unsigned int *, int, int *, int, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Init@NAMMGR@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
    long Init(SHEAP_MGR *, DYN_TYPEROOT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsName@NAMMGR@@QEAAJPEADKPEAH@Z
    long IsName(char *, unsigned long, int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@NAMMGR@@QEAAJPEAVSTREAM@@@Z
    long Read(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?StrOfHlnam@NAMMGR@@QEBAJIPEADI@Z
    long StrOfHlnam(unsigned int, char *, unsigned int) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?StriEq@NAMMGR@@QEAAHPEBD0@Z
    int StriEq(char const *, char const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@NAMMGR@@QEAAJPEAVSTREAM@@@Z
    long Write(STREAM *);
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddEntry@NAMMGR@@AEAAXI@Z
    void AddEntry(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FindTextNam@NAMMGR@@AEAAIPEBDIHPEAHH@Z
    unsigned int FindTextNam(char const *, unsigned int, int, int *, int);
};
