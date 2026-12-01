#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 7 member(s).
class STREAM {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadByte@STREAM@@QEAAJPEAE@Z
    long ReadByte(unsigned char *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadSz@STREAM@@QEAAJPEAPEAG@Z
    long ReadSz(unsigned short * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadULong@STREAM@@QEAAJPEAK@Z
    long ReadULong(unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadUShort@STREAM@@QEAAJPEAG@Z
    long ReadUShort(unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteByte@STREAM@@QEAAJE@Z
    long WriteByte(unsigned char);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteULong@STREAM@@QEAAJK@Z
    long WriteULong(unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteUShort@STREAM@@QEAAJG@Z
    long WriteUShort(unsigned short);
};
