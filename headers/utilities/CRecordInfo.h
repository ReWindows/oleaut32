#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 57 member(s).
class CRecordInfo {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?ActualSize@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAKPEAG@Z
    virtual long ActualSize(tagTYPEDESC *, unsigned long *, unsigned short *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CRecordInfo@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?AfterTypeChange@CRecordInfo@@UEAAJW4tagCHANGEKIND@@PEAUITypeInfo@@PEAG@Z
    virtual long AfterTypeChange(int, ITypeInfo *, unsigned short *);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CRecordInfo@@QEAA@XZ
    CRecordInfo();
    // Category: Method | Source: PDB Internal
    // Symbol: ?DisconnectObject@CRecordInfo@@UEAAJK@Z
    virtual long DisconnectObject(unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FieldClear@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK@Z
    virtual long FieldClear(tagTYPEDESC *, void *, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FieldCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK1@Z
    virtual long FieldCopy(tagTYPEDESC *, void *, unsigned long, void *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Free@CRecordInfo@@UEAAJPEAX@Z
    virtual long Free(void *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetField@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@@Z
    virtual long GetField(void *, unsigned short const *, tagVARIANT *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFieldNames@CRecordInfo@@UEAAJPEAKPEAPEAG@Z
    virtual long GetFieldNames(unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFieldNoCopy@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@PEAPEAX@Z
    virtual long GetFieldNoCopy(void *, unsigned short const *, tagVARIANT *, void * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetGuid@CRecordInfo@@UEAAJPEAU_GUID@@@Z
    virtual long GetGuid(_GUID *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetHRefOfRecordInfo@CRecordInfo@@UEAAJPEAUIRecordInfo@@PEAK@Z
    virtual long GetHRefOfRecordInfo(IRecordInfo *, unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetMarshalSizeMax@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z
    virtual long GetMarshalSizeMax(_GUID const &, void *, unsigned long, void *, unsigned long, unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetName@CRecordInfo@@UEAAJPEAPEAG@Z
    virtual long GetName(unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefRecordInfo@CRecordInfo@@UEAAJKPEAPEAUIRecordInfo@@@Z
    virtual long GetRefRecordInfo(unsigned long, IRecordInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetSize@CRecordInfo@@UEAAJPEAK@Z
    virtual long GetSize(unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfo@CRecordInfo@@UEAAJPEAPEAUITypeInfo@@@Z
    virtual long GetTypeInfo(ITypeInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetUnmarshalClass@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z
    virtual long GetUnmarshalClass(_GUID const &, void *, unsigned long, void *, unsigned long, _GUID *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?IndexOfField@CRecordInfo@@UEAAJPEBGPEAK@Z
    virtual long IndexOfField(unsigned short const *, unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsMatchingType@CRecordInfo@@UEAAHPEAUIRecordInfo@@@Z
    virtual int IsMatchingType(IRecordInfo *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsTrusted@CRecordInfo@@SAHPEAUIRecordInfo@@@Z
    static int IsTrusted(IRecordInfo *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?MakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
    virtual long MakeVar(tagTYPEDESC *, void *, unsigned long, tagVARIANT *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?MakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAPEAUtagSAFEARRAY@@PEAXKPEAUtagVARIANT@@PEAPEAX@Z
    virtual long MakeVarNoCopy(tagTYPEDESC *, tagSAFEARRAY * *, void *, unsigned long, tagVARIANT *, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Marshal@CRecordInfo@@UEAAJPEAXK0KPEAEPEAK@Z
    virtual long Marshal(void *, unsigned long, void *, unsigned long, unsigned char *, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?MarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z
    virtual long MarshalInterface(IStream *, _GUID const &, void *, unsigned long, void *, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?PutField@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z
    virtual long PutField(unsigned long, void *, unsigned short const *, tagVARIANT *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?PutFieldNoCopy@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z
    virtual long PutFieldNoCopy(unsigned long, void *, unsigned short const *, tagVARIANT *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?RecordClear@CRecordInfo@@UEAAJPEAX@Z
    virtual long RecordClear(void *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?RecordCopy@CRecordInfo@@UEAAJPEAX0@Z
    virtual long RecordCopy(void *, void *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?RecordCreate@CRecordInfo@@UEAAPEAXXZ
    virtual void * RecordCreate();
    // Category: Method | Source: PDB Internal
    // Symbol: ?RecordCreateCopy@CRecordInfo@@UEAAJPEAXPEAPEAX@Z
    virtual long RecordCreateCopy(void *, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?RecordDestroy@CRecordInfo@@UEAAJPEAX@Z
    virtual long RecordDestroy(void *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?RecordInit@CRecordInfo@@UEAAJPEAX@Z
    virtual long RecordInit(void *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CRecordInfo@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseMarshalData@CRecordInfo@@UEAAJPEAUIStream@@@Z
    virtual long ReleaseMarshalData(IStream *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseTdesc@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@@Z
    virtual long ReleaseTdesc(tagTYPEDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?RequestTypeChange@CRecordInfo@@UEAAJW4tagCHANGEKIND@@PEAUITypeInfo@@PEAGPEAH@Z
    virtual long RequestTypeChange(int, ITypeInfo *, unsigned short *, int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Size@CRecordInfo@@UEAAJPEAXK0PEAK@Z
    virtual long Size(void *, unsigned long, void *, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?TakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
    virtual long TakeVar(tagTYPEDESC *, void *, unsigned long, tagVARIANT *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?TakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
    virtual long TakeVarNoCopy(tagTYPEDESC *, void *, unsigned long, tagVARIANT *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?TakeVarNoCopyRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
    virtual long TakeVarNoCopyRef(tagTYPEDESC *, void *, unsigned long, tagVARIANT *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?TakeVarRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
    virtual long TakeVarRef(tagTYPEDESC *, void *, unsigned long, tagVARIANT *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Unmarshal@CRecordInfo@@UEAAJPEAXKKPEAEPEAK@Z
    virtual long Unmarshal(void *, unsigned long, unsigned long, unsigned char *, unsigned long *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UnmarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z
    virtual long UnmarshalInterface(IStream *, _GUID const &, void * *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CRecordInfo@@QEAA@XZ
    ~CRecordInfo();
};
