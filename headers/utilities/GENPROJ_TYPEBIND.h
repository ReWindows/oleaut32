#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 24 member(s).
class GENPROJ_TYPEBIND {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddNameToTable@GENPROJ_TYPEBIND@@QEAAJPEADIH@Z
    long AddNameToTable(char *, unsigned int, int);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@GENPROJ_TYPEBIND@@UEAAXXZ
    virtual void AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindDefnProjLevelStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@1PEAVEXBIND@@@Z
    virtual long BindDefnProjLevelStr(char *, unsigned int, int, int, EXBIND *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindDefnStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z
    virtual long BindDefnStr(char *, unsigned int, int, EXBIND *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindProjLevel@GENPROJ_TYPEBIND@@QEAAJHKIW4ACCESS@@0W4COMPSTATE@@PEAVEXBIND@@@Z
    long BindProjLevel(int, unsigned long, unsigned int, int, int, int, EXBIND *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindTypeDefnProjLevelStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@1PEAVEXBIND@@@Z
    virtual long BindTypeDefnProjLevelStr(char *, unsigned int, int, int, EXBIND *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindTypeDefnStr@GENPROJ_TYPEBIND@@UEAAJPEADIW4ACCESS@@PEAVEXBIND@@@Z
    virtual long BindTypeDefnStr(char *, unsigned int, int, EXBIND *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAlignment@GENPROJ_TYPEBIND@@UEAAGXZ
    virtual unsigned short GetAlignment();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCbSize@GENPROJ_TYPEBIND@@UEAAGXZ
    virtual unsigned short GetCbSize();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfo@GENPROJ_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z
    virtual long GetTypeInfo(TYPEINFO * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeKind@GENPROJ_TYPEBIND@@UEAA?AW4tagTYPEKIND@@XZ
    virtual int GetTypeKind();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Init@GENPROJ_TYPEBIND@@QEAAJPEAVSHEAP_MGR@@@Z
    long Init(SHEAP_MGR *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsProtocol@GENPROJ_TYPEBIND@@UEAAHXZ
    virtual int IsProtocol();
    // Category: Method | Source: PDB Internal
    // Symbol: ?QueryProtocol@GENPROJ_TYPEBIND@@UEAAPEAXPEBG@Z
    virtual void * QueryProtocol(unsigned short const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
    long Read(STREAM *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@GENPROJ_TYPEBIND@@UEAAXXZ
    virtual void Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?RemoveNameFromTable@GENPROJ_TYPEBIND@@QEAAJPEAG@Z
    long RemoveNameFromTable(unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
    long Write(STREAM *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1GENPROJ_TYPEBIND@@UEAA@XZ
    virtual ~GENPROJ_TYPEBIND();
protected:
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindItyp@GENPROJ_TYPEBIND@@IEAAJIHKIW4ACCESS@@0W4COMPSTATE@@PEAVEXBIND@@@Z
    long BindItyp(unsigned int, int, unsigned long, unsigned int, int, int, int, EXBIND *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindModulesWithCaches@GENPROJ_TYPEBIND@@IEAAJHKIW4ACCESS@@0W4COMPSTATE@@PEAVEXBIND@@@Z
    long BindModulesWithCaches(int, unsigned long, unsigned int, int, int, int, EXBIND *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindModulesWithNammgr@GENPROJ_TYPEBIND@@IEAAJHKIW4ACCESS@@0W4COMPSTATE@@PEAVEXBIND@@@Z
    long BindModulesWithNammgr(int, unsigned long, unsigned int, int, int, int, EXBIND *);
};
