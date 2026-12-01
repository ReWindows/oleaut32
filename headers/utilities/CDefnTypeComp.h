#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 10 member(s).
class CDefnTypeComp {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CDefnTypeComp@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Bind@CDefnTypeComp@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
    virtual long Bind(unsigned short *, unsigned long, unsigned short, ITypeInfo * *, int *, tagBINDPTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindType@CDefnTypeComp@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
    virtual long BindType(unsigned short *, unsigned long, ITypeInfo * *, ITypeComp * *);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CDefnTypeComp@@QEAA@XZ
    CDefnTypeComp();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@CDefnTypeComp@@SAJPEAPEAV1@PEAVDEFN_TYPEBIND@@@Z
    static long Create(CDefnTypeComp * *, DEFN_TYPEBIND *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CDefnTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CDefnTypeComp@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CDefnTypeComp@@UEAA@XZ
    virtual ~CDefnTypeComp();
};
