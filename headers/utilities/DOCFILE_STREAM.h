#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 10 member(s).
class DOCFILE_STREAM {
public:
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetPos@DOCFILE_STREAM@@UEAAJPEAJ@Z
    virtual long GetPos(long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Open@DOCFILE_STREAM@@SAJPEAPEAUIStorage@@0HPEAGW4STREAM_OPEN_MODE@@PEAPEAVSTREAM@@@Z
    static long Open(IStorage * *, IStorage * *, int, unsigned short *, int, STREAM * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Open@DOCFILE_STREAM@@SAJPEAPEAUIStorage@@0PEAVGenericTypeLibOLE@@IHPEAGW4STREAM_OPEN_MODE@@PEAPEAVSTREAM@@@Z
    static long Open(IStorage * *, IStorage * *, GenericTypeLibOLE *, unsigned int, int, unsigned short *, int, STREAM * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@DOCFILE_STREAM@@UEAAJPEAXK@Z
    virtual long Read(void *, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadTextLine@DOCFILE_STREAM@@UEAAJPEADI@Z
    virtual long ReadTextLine(char *, unsigned int);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@DOCFILE_STREAM@@UEAAJXZ
    virtual long Release();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetPos@DOCFILE_STREAM@@UEAAJJ@Z
    virtual long SetPos(long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@DOCFILE_STREAM@@UEAAJPEBXK@Z
    virtual long Write(void const *, unsigned long);
protected:
    // Category: Method | Source: PDB Internal
    // Symbol: ?FillBuffer@DOCFILE_STREAM@@IEAAJXZ
    long FillBuffer();
    // Category: Method | Source: PDB Internal
    // Symbol: ?FlushBuffer@DOCFILE_STREAM@@IEAAJXZ
    long FlushBuffer();
};
