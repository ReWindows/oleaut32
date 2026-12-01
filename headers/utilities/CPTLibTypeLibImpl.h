#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 21 member(s).
class CPTLibTypeLibImpl {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CPTLibTypeLibImpl@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CPTLibTypeLibImpl@@QEAA@PEAVCProxTypeLib@@@Z
    CPTLibTypeLibImpl(CProxTypeLib *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DoGetTypeInfoCount@CPTLibTypeLibImpl@@QEAAJPEAI@Z
    long DoGetTypeInfoCount(unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FindName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
    virtual long FindName(unsigned short *, unsigned long, ITypeInfo * *, long *, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAllCustData@CPTLibTypeLibImpl@@UEAAJPEAUtagCUSTDATA@@@Z
    virtual long GetAllCustData(tagCUSTDATA *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCustData@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
    virtual long GetCustData(_GUID const &, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation@CPTLibTypeLibImpl@@UEAAJHPEAPEAG0PEAK0@Z
    virtual long GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation2@CPTLibTypeLibImpl@@UEAAJHKPEAPEAGPEAK0@Z
    virtual long GetDocumentation2(int, unsigned long, unsigned short * *, unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetLibAttr@CPTLibTypeLibImpl@@UEAAJPEAPEAUtagTLIBATTR@@@Z
    virtual long GetLibAttr(tagTLIBATTR * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetLibStatistics@CPTLibTypeLibImpl@@UEAAJPEAK0@Z
    virtual long GetLibStatistics(unsigned long *, unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeComp@CPTLibTypeLibImpl@@UEAAJPEAPEAUITypeComp@@@Z
    virtual long GetTypeComp(ITypeComp * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfo@CPTLibTypeLibImpl@@UEAAJIPEAPEAUITypeInfo@@@Z
    virtual long GetTypeInfo(unsigned int, ITypeInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoCount@CPTLibTypeLibImpl@@UEAAIXZ
    virtual unsigned int GetTypeInfoCount();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoOfGuid@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
    virtual long GetTypeInfoOfGuid(_GUID const &, ITypeInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoType@CPTLibTypeLibImpl@@UEAAJIPEAW4tagTYPEKIND@@@Z
    virtual long GetTypeInfoType(unsigned int, int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAH@Z
    virtual long IsName(unsigned short *, unsigned long, int *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CPTLibTypeLibImpl@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseTLibAttr@CPTLibTypeLibImpl@@UEAAXPEAUtagTLIBATTR@@@Z
    virtual void ReleaseTLibAttr(tagTLIBATTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?SysKind@CPTLibTypeLibImpl@@QEAAJXZ
    long SysKind();
private:
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentationX@CPTLibTypeLibImpl@@EEAAJHPEAPEAG0PEAK0KK@Z
    virtual long GetDocumentationX(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *, unsigned long, unsigned long);
};
