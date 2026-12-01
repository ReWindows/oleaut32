#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 25 member(s).
class ElemInfoTable {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddElemDescr@ElemInfoTable@@QEAAJIGPEAK@Z
    long AddElemDescr(unsigned int, unsigned short, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddFuncDescr@ElemInfoTable@@QEAAJIGHPEAK@Z
    long AddFuncDescr(unsigned int, unsigned short, int, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddVarDescr@ElemInfoTable@@QEAAJIPEAK@Z
    long AddVarDescr(unsigned int, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AdjustElemDescrs@ElemInfoTable@@QEAAXKIH@Z
    void AdjustElemDescrs(unsigned long, unsigned int, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ComputeSysSpecificOinsts@ElemInfoTable@@QEAAJPEAVInfoDef@@PEAK1W4tagSYSKIND@@@Z
    long ComputeSysSpecificOinsts(InfoDef *, unsigned long *, unsigned long *, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ComputeSysSpecificOvfts@ElemInfoTable@@QEAAJPEAKW4tagSYSKIND@@1@Z
    long ComputeSysSpecificOvfts(unsigned long *, int, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DeleteAllNames@ElemInfoTable@@QEAAXPEAVCTypeLib2@@@Z
    void DeleteAllNames(CTypeLib2*);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DeleteElemDescr@ElemInfoTable@@QEAAXPEAVCTypeLib2@@I@Z
    void DeleteElemDescr(CTypeLib2*, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DeleteFuncDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z
    long DeleteFuncDescr(CTypeLib2*, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DeleteVarDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z
    long DeleteVarDescr(CTypeLib2*, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ExpandFuncDescr@ElemInfoTable@@QEAAJKPEAPEAUtagFuncDescr@@@Z
    long ExpandFuncDescr(unsigned long, tagFuncDescr * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ExpandVarDescr@ElemInfoTable@@QEAAJKPEAPEAUtagVarDescr@@@Z
    long ExpandVarDescr(unsigned long, tagVarDescr * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncIndexOfElemInvkind@ElemInfoTable@@QEAAJIIHPEAI@Z
    long GetFuncIndexOfElemInvkind(unsigned int, unsigned int, int, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncIndexOfMemidInvkind@ElemInfoTable@@QEAAJJIPEAI@Z
    long GetFuncIndexOfMemidInvkind(long, unsigned int, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarIndexOfMemid@ElemInfoTable@@QEAAJJPEAI@Z
    long GetVarIndexOfMemid(long, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?IndexOfMemid@ElemInfoTable@@QEAAIJI@Z
    unsigned int IndexOfMemid(long, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?IndexOfName@ElemInfoTable@@QEAAIKI@Z
    unsigned int IndexOfName(unsigned long, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitNew@ElemInfoTable@@QEAAXXZ
    void InitNew();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Layout@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUITypeInfo@@G@Z
    long Layout(CTypeLib2*, ITypeInfo *, unsigned short);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LookupFuncDescr@ElemInfoTable@@QEAAJIPEAK@Z
    long LookupFuncDescr(unsigned int, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LookupVarDescr@ElemInfoTable@@QEAAJIPEAK@Z
    long LookupVarDescr(unsigned int, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ProcessElemMatch@ElemInfoTable@@QEAAJIIPEAPEAUtagFuncDescr@@@Z
    long ProcessElemMatch(unsigned int, unsigned int, tagFuncDescr * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@ElemInfoTable@@QEAAJPEAVCTypeLib2@@H@Z
    long Read(CTypeLib2*, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Unload@ElemInfoTable@@QEAAXXZ
    void Unload();
    // Category: Method | Source: PDB Internal
    // Symbol: ?VerifyPropFuncs@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUtagFuncDescr@@1@Z
    long VerifyPropFuncs(CTypeLib2*, tagFuncDescr *, tagFuncDescr *);
};
