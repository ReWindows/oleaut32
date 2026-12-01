#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 55 member(s).
class STL_TYPEINFO {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddFuncDesc@STL_TYPEINFO@@UEAAJIPEAUtagFUNCDESC@@@Z
    virtual long AddFuncDesc(unsigned int, tagFUNCDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddImplType@STL_TYPEINFO@@UEAAJIK@Z
    virtual long AddImplType(unsigned int, unsigned long);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@STL_TYPEINFO@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddRefTypeInfo@STL_TYPEINFO@@UEAAJPEAUITypeInfo@@PEAK@Z
    virtual long AddRefTypeInfo(ITypeInfo *, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddVarDesc@STL_TYPEINFO@@UEAAJIPEAUtagVARDESC@@@Z
    virtual long AddVarDesc(unsigned int, tagVARDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddressOfMember@STL_TYPEINFO@@UEAAJJW4tagINVOKEKIND@@PEAPEAX@Z
    virtual long AddressOfMember(long, int, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateInstance@STL_TYPEINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
    virtual long CreateInstance(IUnknown *, _GUID const &, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DefineFuncAsDllEntry@STL_TYPEINFO@@UEAAJIPEAG0@Z
    virtual long DefineFuncAsDllEntry(unsigned int, unsigned short *, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z
    virtual long GetContainingTypeLib(ITypeLib * *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDllEntry@STL_TYPEINFO@@UEAAJJW4tagINVOKEKIND@@PEAPEAG1PEAG@Z
    virtual long GetDllEntry(long, int, unsigned short * *, unsigned short * *, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation@STL_TYPEINFO@@UEAAJJPEAPEAG0PEAK0@Z
    virtual long GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
    virtual long GetFuncDesc(unsigned int, tagFUNCDESC * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetIDsOfNames@STL_TYPEINFO@@UEAAJPEAPEAGIPEAJ@Z
    virtual long GetIDsOfNames(unsigned short * *, unsigned int, long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetImplTypeFlags@STL_TYPEINFO@@UEAAJIPEAH@Z
    virtual long GetImplTypeFlags(unsigned int, int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetMops@STL_TYPEINFO@@UEAAJJPEAPEAG@Z
    virtual long GetMops(long, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetNames@STL_TYPEINFO@@UEAAJJPEAPEAGIPEAI@Z
    virtual long GetNames(long, unsigned short * *, unsigned int, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefTypeInfo@STL_TYPEINFO@@UEAAJKPEAPEAUITypeInfo@@@Z
    virtual long GetRefTypeInfo(unsigned long, ITypeInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefTypeOfImplType@STL_TYPEINFO@@UEAAJIPEAK@Z
    virtual long GetRefTypeOfImplType(unsigned int, unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeAttr@STL_TYPEINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z
    virtual long GetTypeAttr(tagTYPEATTR * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeComp@STL_TYPEINFO@@UEAAJPEAPEAUITypeComp@@@Z
    virtual long GetTypeComp(ITypeComp * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z
    virtual long GetVarDesc(unsigned int, tagVARDESC * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Invoke@STL_TYPEINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
    virtual long Invoke(void *, long, unsigned short, tagDISPPARAMS *, tagVARIANT *, tagEXCEPINFO *, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LayOut@STL_TYPEINFO@@UEAAJXZ
    virtual long LayOut();
    // Category: Method | Source: PDB Internal
    // Symbol: ?PrepareForDestruction@STL_TYPEINFO@@UEAAXXZ
    virtual void PrepareForDestruction();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@STL_TYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?RelInternalRef@STL_TYPEINFO@@QEAAXXZ
    void RelInternalRef();
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@STL_TYPEINFO@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseFuncDesc@STL_TYPEINFO@@UEAAXPEAUtagFUNCDESC@@@Z
    virtual void ReleaseFuncDesc(tagFUNCDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleasePartner@STL_TYPEINFO@@QEAAXXZ
    void ReleasePartner();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseTypeAttr@STL_TYPEINFO@@UEAAXPEAUtagTYPEATTR@@@Z
    virtual void ReleaseTypeAttr(tagTYPEATTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseVarDesc@STL_TYPEINFO@@UEAAXPEAUtagVARDESC@@@Z
    virtual void ReleaseVarDesc(tagVARDESC *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetAlignment@STL_TYPEINFO@@UEAAJG@Z
    virtual long SetAlignment(unsigned short);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetDocString@STL_TYPEINFO@@UEAAJPEAG@Z
    virtual long SetDocString(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetFuncAndParamNames@STL_TYPEINFO@@UEAAJIPEAPEADI@Z
    virtual long SetFuncAndParamNames(unsigned int, char * *, unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetFuncDocString@STL_TYPEINFO@@UEAAJIPEAG@Z
    virtual long SetFuncDocString(unsigned int, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetFuncHelpContext@STL_TYPEINFO@@UEAAJIK@Z
    virtual long SetFuncHelpContext(unsigned int, unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetGuid@STL_TYPEINFO@@UEAAJAEBU_GUID@@@Z
    virtual long SetGuid(_GUID const &);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetHelpContext@STL_TYPEINFO@@UEAAJK@Z
    virtual long SetHelpContext(unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetImplTypeFlags@STL_TYPEINFO@@UEAAJIH@Z
    virtual long SetImplTypeFlags(unsigned int, int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetModified@STL_TYPEINFO@@QEAAJH@Z
    long SetModified(int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetMops@STL_TYPEINFO@@UEAAJIPEAG@Z
    virtual long SetMops(unsigned int, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetSchema@STL_TYPEINFO@@UEAAJPEAG@Z
    virtual long SetSchema(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetTypeDescAlias@STL_TYPEINFO@@UEAAJPEAUtagTYPEDESC@@@Z
    virtual long SetTypeDescAlias(tagTYPEDESC *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetTypeFlags@STL_TYPEINFO@@UEAAJI@Z
    virtual long SetTypeFlags(unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetTypeIdldesc@STL_TYPEINFO@@UEAAJPEAUtagIDLDESC@@@Z
    virtual long SetTypeIdldesc(tagIDLDESC *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVarDocString@STL_TYPEINFO@@UEAAJIPEAG@Z
    virtual long SetVarDocString(unsigned int, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVarHelpContext@STL_TYPEINFO@@UEAAJIK@Z
    virtual long SetVarHelpContext(unsigned int, unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVarName@STL_TYPEINFO@@UEAAJIPEAD@Z
    virtual long SetVarName(unsigned int, char *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVersion@STL_TYPEINFO@@UEAAJGG@Z
    virtual long SetVersion(unsigned short, unsigned short);
protected:
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetContainingTypeLib@STL_TYPEINFO@@IEAAXPEAVGenericTypeLibOLE@@@Z
    void SetContainingTypeLib(GenericTypeLibOLE *);
};
