#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 3 member(s).
class DEFN {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Access@DEFN@@QEAA?AW4ACCESS@@XZ
    int Access();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsFuncDefn@DEFN@@QEBAHXZ
    int IsFuncDefn() const;
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsVarDefn@DEFN@@QEBAHXZ
    int IsVarDefn() const;
};
