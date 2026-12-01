#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 8 member(s).
class SafeBuffer {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Increment@SafeBuffer@@QEAAXI@Z
    void Increment(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Mul@SafeBuffer@@QEAAIII@Z
    unsigned int Mul(unsigned int, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?RaiseShieldException@SafeBuffer@@QEAAXKPEBDZZ
    void RaiseShieldException(unsigned long, char const *, ...);
    // Category: Method | Source: PDB Internal
    // Symbol: ?RaiseShieldException@SafeBuffer@@QEAAXPEBDZZ
    void RaiseShieldException(char const *, ...);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0SafeBuffer@@QEAA@PEAKPEAE@Z
    SafeBuffer(unsigned long *, unsigned char *);
};
