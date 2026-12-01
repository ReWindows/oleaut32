#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 3 member(s).
class GDTINFO_CP {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@GDTINFO_CP@@SAPEAV1@XZ
    static GDTINFO_CP * Create();
    // Category: Method | Source: PDB Internal
    // Symbol: ?OkToChangeType@GDTINFO_CP@@QEAAJW4tagCHANGEKIND@@PEAUITypeInfo@@PEAG@Z
    long OkToChangeType(int, ITypeInfo *, unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?TypeHasChanged@GDTINFO_CP@@QEAAJW4tagCHANGEKIND@@PEAUITypeInfo@@PEAG@Z
    long TypeHasChanged(int, ITypeInfo *, unsigned short *);
};
