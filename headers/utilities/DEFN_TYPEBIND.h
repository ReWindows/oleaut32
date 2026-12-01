#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 4 member(s).
class DEFN_TYPEBIND {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindType@DEFN_TYPEBIND@@UEAAJKPEADI@Z
    virtual long BindType(unsigned long, char *, unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCbSizeVft@DEFN_TYPEBIND@@UEAAGXZ
    virtual unsigned short GetCbSizeVft();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ
    virtual long GetOPvft();
    // Category: Method | Source: PDB Internal
    // Symbol: ?QueryProtocol@DEFN_TYPEBIND@@UEAAPEAXPEBG@Z
    virtual void * QueryProtocol(unsigned short const *);
};
