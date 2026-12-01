#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 70 member(s).
class GEN_DTINFO {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddFuncDesc@GEN_DTINFO@@UEAAJIPEAUtagFUNCDESC@@@Z
    virtual long AddFuncDesc(unsigned int, tagFUNCDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddImplType@GEN_DTINFO@@UEAAJIK@Z
    virtual long AddImplType(unsigned int, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddRefTypeInfo@GEN_DTINFO@@UEAAJPEAUITypeInfo@@PEAK@Z
    virtual long AddRefTypeInfo(ITypeInfo *, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddVarDesc@GEN_DTINFO@@UEAAJIPEAUtagVARDESC@@@Z
    virtual long AddVarDesc(unsigned int, tagVARDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddressOfMember@GEN_DTINFO@@UEAAJJW4tagINVOKEKIND@@PEAPEAX@Z
    virtual long AddressOfMember(long, int, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllDepReady@GEN_DTINFO@@UEAAJXZ
    virtual long AllDepReady();
    // Category: Method | Source: PDB Internal
    // Symbol: ?BeginDepIteration@GEN_DTINFO@@UEAAJPEAPEAUTINODE@@PEAPEAPEAU2@@Z
    virtual long BeginDepIteration(TINODE * *, TINODE * * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@GEN_DTINFO@@SAJPEAPEAV1@W4tagTYPEKIND@@HW4ACCESS@@W4tagSYSKIND@@@Z
    static long Create(GEN_DTINFO * *, int, int, int, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateInstance@GEN_DTINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
    virtual long CreateInstance(IUnknown *, _GUID const &, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DefineFuncAsDllEntry@GEN_DTINFO@@UEAAJIPEAG0@Z
    virtual long DefineFuncAsDllEntry(unsigned int, unsigned short *, unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?EndDepIteration@GEN_DTINFO@@UEAAXXZ
    virtual void EndDepIteration();
    // Category: Method | Source: PDB Internal
    // Symbol: ?EnsurePartsRead@GEN_DTINFO@@UEAAJXZ
    virtual long EnsurePartsRead();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDefnTypeBind@GEN_DTINFO@@UEAAJPEAPEAVDEFN_TYPEBIND@@@Z
    virtual long GetDefnTypeBind(DEFN_TYPEBIND * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDllEntry@GEN_DTINFO@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z
    virtual long GetDllEntry(long, int, unsigned short * *, unsigned short * *, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation@GEN_DTINFO@@UEAAJJPEAPEAG0PEAK0@Z
    virtual long GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDynTypeMembers@GEN_DTINFO@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z
    virtual long GetDynTypeMembers(DYN_TYPEMEMBERS * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetEmbeddedTypeInfo@GEN_DTINFO@@UEAAJPEAGPEAPEAVTYPEINFO@@@Z
    virtual long GetEmbeddedTypeInfo(unsigned short *, TYPEINFO * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
    virtual long GetFuncDesc(unsigned int, tagFUNCDESC * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetIDsOfNames@GEN_DTINFO@@UEAAJPEAPEAGIPEAJ@Z
    virtual long GetIDsOfNames(unsigned short * *, unsigned int, long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetImplTypeFlags@GEN_DTINFO@@UEAAJIPEAH@Z
    virtual long GetImplTypeFlags(unsigned int, int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetInvokeArgs@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z
    long GetInvokeArgs(unsigned int, TYPE_DATA *, unsigned short, tagDISPPARAMS *, tagVARIANT * *, void *, INVOKEARGS * *, unsigned int *, int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetMops@GEN_DTINFO@@UEAAJJPEAPEAG@Z
    virtual long GetMops(long, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetNames@GEN_DTINFO@@UEAAJJPEAPEAGIPEAI@Z
    virtual long GetNames(long, unsigned short * *, unsigned int, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetNextDepTypeInfo@GEN_DTINFO@@UEAAJPEAPEAVDYNTYPEINFO@@@Z
    virtual long GetNextDepTypeInfo(DYNTYPEINFO * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefTypeInfo@GEN_DTINFO@@UEAAJKPEAPEAUITypeInfo@@@Z
    virtual long GetRefTypeInfo(unsigned long, ITypeInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefTypeOfImplType@GEN_DTINFO@@UEAAJIPEAK@Z
    virtual long GetRefTypeOfImplType(unsigned int, unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeAttr@GEN_DTINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z
    virtual long GetTypeAttr(tagTYPEATTR * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeComp@GEN_DTINFO@@UEAAJPEAPEAUITypeComp@@@Z
    virtual long GetTypeComp(ITypeComp * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeFixups@GEN_DTINFO@@UEAAJPEAPEAVTYPEFIXUPS@@@Z
    virtual long GetTypeFixups(TYPEFIXUPS * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z
    virtual long GetVarDesc(unsigned int, tagVARDESC * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitializeIteration@GEN_DTINFO@@UEAAJXZ
    virtual long InitializeIteration();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Invoke@GEN_DTINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
    virtual long Invoke(void *, long, unsigned short, tagDISPPARAMS *, tagVARIANT *, tagEXCEPINFO *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsDualDispinterface@GEN_DTINFO@@QEAAHXZ
    int IsDualDispinterface();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsReady@GEN_DTINFO@@UEAAHXZ
    virtual int IsReady();
    // Category: Method | Source: PDB Internal
    // Symbol: ?IterationNotInProgress@GEN_DTINFO@@UEAAHXZ
    virtual int IterationNotInProgress();
    // Category: Method | Source: PDB Internal
    // Symbol: ?LayOut@GEN_DTINFO@@UEAAJXZ
    virtual long LayOut();
    // Category: Method | Source: PDB Internal
    // Symbol: ?MakeDual@GEN_DTINFO@@QEAAJXZ
    long MakeDual();
    // Category: Method | Source: PDB Internal
    // Symbol: ?NotReady@GEN_DTINFO@@UEAAJXZ
    virtual long NotReady();
    // Category: Method | Source: PDB Internal
    // Symbol: ?PrepareForDestruction@GEN_DTINFO@@UEAAXXZ
    virtual void PrepareForDestruction();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@GEN_DTINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@GEN_DTINFO@@UEAAJXZ
    virtual long Read();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseFuncDesc@GEN_DTINFO@@UEAAXPEAUtagFUNCDESC@@@Z
    virtual void ReleaseFuncDesc(tagFUNCDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleasePublicResources@GEN_DTINFO@@UEAAXXZ
    virtual void ReleasePublicResources();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseTypeAttr@GEN_DTINFO@@UEAAXPEAUtagTYPEATTR@@@Z
    virtual void ReleaseTypeAttr(tagTYPEATTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseVarDesc@GEN_DTINFO@@UEAAXPEAUtagVARDESC@@@Z
    virtual void ReleaseVarDesc(tagVARDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?RemoveInternalRefs@GEN_DTINFO@@UEAAXXZ
    virtual void RemoveInternalRefs();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetAlignment@GEN_DTINFO@@UEAAJG@Z
    virtual long SetAlignment(unsigned short);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetDocString@GEN_DTINFO@@UEAAJPEAG@Z
    virtual long SetDocString(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetFuncAndParamNames@GEN_DTINFO@@UEAAJIPEAPEAGI@Z
    virtual long SetFuncAndParamNames(unsigned int, unsigned short * *, unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetFuncDocString@GEN_DTINFO@@UEAAJIPEAG@Z
    virtual long SetFuncDocString(unsigned int, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetFuncHelpContext@GEN_DTINFO@@UEAAJIK@Z
    virtual long SetFuncHelpContext(unsigned int, unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetGuid@GEN_DTINFO@@UEAAJAEBU_GUID@@@Z
    virtual long SetGuid(_GUID const &);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetHelpContext@GEN_DTINFO@@UEAAJK@Z
    virtual long SetHelpContext(unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetImplTypeFlags@GEN_DTINFO@@UEAAJIH@Z
    virtual long SetImplTypeFlags(unsigned int, int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetMops@GEN_DTINFO@@UEAAJIPEAG@Z
    virtual long SetMops(unsigned int, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetSchema@GEN_DTINFO@@UEAAJPEAG@Z
    virtual long SetSchema(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetTypeDescAlias@GEN_DTINFO@@UEAAJPEAUtagTYPEDESC@@@Z
    virtual long SetTypeDescAlias(tagTYPEDESC *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetTypeFlags@GEN_DTINFO@@UEAAJI@Z
    virtual long SetTypeFlags(unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetTypeIdldesc@GEN_DTINFO@@UEAAJPEAUtagIDLDESC@@@Z
    virtual long SetTypeIdldesc(tagIDLDESC *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVarDocString@GEN_DTINFO@@UEAAJIPEAG@Z
    virtual long SetVarDocString(unsigned int, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVarHelpContext@GEN_DTINFO@@UEAAJIK@Z
    virtual long SetVarHelpContext(unsigned int, unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVarName@GEN_DTINFO@@UEAAJIPEAG@Z
    virtual long SetVarName(unsigned int, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVersion@GEN_DTINFO@@UEAAJGG@Z
    virtual long SetVersion(unsigned short, unsigned short);
    // Category: Method | Source: PDB Internal
    // Symbol: ?VariantVtOfHtdefn@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@HPEAGPEAU_GUID@@PEAPEAUIRecordInfo@@1@Z
    long VariantVtOfHtdefn(unsigned int, TYPE_DATA *, int, unsigned short *, _GUID *, IRecordInfo * *, unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@GEN_DTINFO@@UEAAJXZ
    virtual long Write();
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteToStream@GEN_DTINFO@@UEAAJPEAVSTREAM@@@Z
    virtual long WriteToStream(STREAM *);
protected:
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1GEN_DTINFO@@MEAA@XZ
    virtual ~GEN_DTINFO();
};
