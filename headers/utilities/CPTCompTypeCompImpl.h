#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 7 member(s).
class CPTCompTypeCompImpl {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CPTCompTypeCompImpl@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Bind@CPTCompTypeCompImpl@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
    virtual long Bind(unsigned short *, unsigned long, unsigned short, ITypeInfo * *, int *, tagBINDPTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BindType@CPTCompTypeCompImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
    virtual long BindType(unsigned short *, unsigned long, ITypeInfo * *, ITypeComp * *);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CPTCompTypeCompImpl@@QEAA@PEAVCProxTypeComp@@@Z
    CPTCompTypeCompImpl(CProxTypeComp *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CPTCompTypeCompImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CPTCompTypeCompImpl@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?SysKind@CPTCompTypeCompImpl@@QEAAJXZ
    long SysKind();
};
