#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 4 member(s).
class FUNC_DEFN {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Hdllentrydefn@FUNC_DEFN@@QEBAIXZ
    unsigned int Hdllentrydefn() const;
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsHresultSub@FUNC_DEFN@@QEBAHXZ
    int IsHresultSub() const;
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsSub@FUNC_DEFN@@QEBAHXZ
    int IsSub() const;
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetInvokeKind@FUNC_DEFN@@QEAAXW4tagINVOKEKIND@@@Z
    void SetInvokeKind(int);
};
