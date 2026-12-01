#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 22 member(s).
class DYN_TYPEBIND {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddInternalRef@DYN_TYPEBIND@@QEAAXXZ
    void AddInternalRef();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@DYN_TYPEBIND@@UEAAXXZ
    virtual void AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindDefnCur@DYN_TYPEBIND@@QEAAJHKIW4ACCESS@@PEAVEXBIND@@@Z
    long BindDefnCur(int, unsigned long, unsigned int, int, EXBIND *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindDefnProjLevelStr@DYN_TYPEBIND@@UEAAJPEADIW4ACCESS@@1PEAVEXBIND@@@Z
    virtual long BindDefnProjLevelStr(char *, unsigned int, int, int, EXBIND *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindDefnStr@DYN_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z
    virtual long BindDefnStr(char *, unsigned int, int, EXBIND *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindIdDefn@DYN_TYPEBIND@@QEAAJHKIW4ACCESS@@PEAVEXBIND@@@Z
    long BindIdDefn(int, unsigned long, unsigned int, int, EXBIND *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindTypeDefnProjLevelStr@DYN_TYPEBIND@@UEAAJPEADIW4ACCESS@@1PEAVEXBIND@@@Z
    virtual long BindTypeDefnProjLevelStr(char *, unsigned int, int, int, EXBIND *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindTypeDefnStr@DYN_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z
    virtual long BindTypeDefnStr(char *, unsigned int, int, EXBIND *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BuildBindNameTable@DYN_TYPEBIND@@QEAAJXZ
    long BuildBindNameTable();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAlignment@DYN_TYPEBIND@@UEAAGXZ
    virtual unsigned short GetAlignment();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCbSize@DYN_TYPEBIND@@UEAAGXZ
    virtual unsigned short GetCbSize();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCbSizeVft@DYN_TYPEBIND@@UEAAGXZ
    virtual unsigned short GetCbSizeVft();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetOPvft@DYN_TYPEBIND@@UEAAJXZ
    virtual long GetOPvft();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfo@DYN_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z
    virtual long GetTypeInfo(TYPEINFO * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeKind@DYN_TYPEBIND@@UEAA?AW4tagTYPEKIND@@XZ
    virtual int GetTypeKind();
    // Category: Method | Source: PDB Internal
    // Symbol: ?QueryProtocol@DYN_TYPEBIND@@UEAAPEAXPEBG@Z
    virtual void * QueryProtocol(unsigned short const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
    long Read(STREAM *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@DYN_TYPEBIND@@UEAAXXZ
    virtual void Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
    long Write(STREAM *);
protected:
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindBase@DYN_TYPEBIND@@IEAAJHIIKIW4ACCESS@@PEAVEXBIND@@PEAVGenericTypeLibOLE@@@Z
    long BindBase(int, unsigned int, unsigned int, unsigned long, unsigned int, int, EXBIND *, GenericTypeLibOLE *);
};
