#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 73 member(s).
class GenericTypeLibOLE {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Add@GenericTypeLibOLE@@QEAAJPEAVGEN_DTINFO@@PEAG@Z
    long Add(GEN_DTINFO *, unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddNameToCache@GenericTypeLibOLE@@QEAAJIK@Z
    long AddNameToCache(unsigned int, unsigned long);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@GenericTypeLibOLE@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@GenericTypeLibOLE@@SAJPEAUIStorage@@PEAPEAV1@@Z
    static long Create(IStorage *, GenericTypeLibOLE * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateTypeInfo@GenericTypeLibOLE@@UEAAJPEAGW4tagTYPEKIND@@PEAPEAUICreateTypeInfo@@@Z
    virtual long CreateTypeInfo(unsigned short *, int, ICreateTypeInfo * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FindMembers@GenericTypeLibOLE@@QEAAJPEADKPEAPEAUITypeInfo@@PEAJPEAG@Z
    long FindMembers(char *, unsigned long, ITypeInfo * *, long *, unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FindName@GenericTypeLibOLE@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
    virtual long FindName(unsigned short *, unsigned long, ITypeInfo * *, long *, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetBinddescOfSzName@GenericTypeLibOLE@@QEAAJPEADPEAUGENPROJ_BIND_DESC@@@Z
    long GetBinddescOfSzName(char *, GENPROJ_BIND_DESC *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAUITypeInfo@@PEAPEAG@Z
    long GetCompressedTypeId(ITypeInfo *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation@GenericTypeLibOLE@@UEAAJHPEAPEAG0PEAK0@Z
    virtual long GetDocumentation(int, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDstrMgr@GenericTypeLibOLE@@QEAAJPEAPEAVDOCSTR_MGR@@@Z
    long GetDstrMgr(DOCSTR_MGR * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetGdtiOfItyp@GenericTypeLibOLE@@QEAAJIPEAPEAVGEN_DTINFO@@@Z
    long GetGdtiOfItyp(unsigned int, GEN_DTINFO * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetLibAttr@GenericTypeLibOLE@@UEAAJPEAPEAUtagTLIBATTR@@@Z
    virtual long GetLibAttr(tagTLIBATTR * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetNamMgr@GenericTypeLibOLE@@QEAAJPEAPEAVNAMMGR@@@Z
    long GetNamMgr(NAMMGR * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetSampleHashVal@GenericTypeLibOLE@@QEAAKXZ
    unsigned long GetSampleHashVal();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetStorage@GenericTypeLibOLE@@QEAAJKPEAPEAUIStorage@@@Z
    long GetStorage(unsigned long, IStorage * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeBind@GenericTypeLibOLE@@QEAAJXZ
    long GetTypeBind();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeComp@GenericTypeLibOLE@@UEAAJPEAPEAUITypeComp@@@Z
    virtual long GetTypeComp(ITypeComp * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfo@GenericTypeLibOLE@@UEAAJIPEAPEAUITypeInfo@@@Z
    virtual long GetTypeInfo(unsigned int, ITypeInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoCount@GenericTypeLibOLE@@UEAAIXZ
    virtual unsigned int GetTypeInfoCount();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoOfGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
    virtual long GetTypeInfoOfGuid(_GUID const &, ITypeInfo * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoType@GenericTypeLibOLE@@UEAAJIPEAW4tagTYPEKIND@@@Z
    virtual long GetTypeInfoType(unsigned int, int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Init@GenericTypeLibOLE@@UEAAJXZ
    virtual long Init();
    // Category: Method | Source: PDB Internal
    // Symbol: ?InvalidateNameCache@GenericTypeLibOLE@@QEAAXI@Z
    void InvalidateNameCache(unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsName@GenericTypeLibOLE@@UEAAJPEAGKPEAH@Z
    virtual long IsName(unsigned short *, unsigned long, int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsNameInCache@GenericTypeLibOLE@@QEBAHIK@Z
    int IsNameInCache(unsigned int, unsigned long) const;
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsValidNameCache@GenericTypeLibOLE@@QEBAHI@Z
    int IsValidNameCache(unsigned int) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?LoadNameCache@GenericTypeLibOLE@@QEAAJXZ
    long LoadNameCache();
    // Category: Method | Source: PDB Internal
    // Symbol: ?OpenTypeStream@GenericTypeLibOLE@@QEAAJIW4STREAM_OPEN_MODE@@PEAPEAVSTREAM@@@Z
    long OpenTypeStream(unsigned int, int, STREAM * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@GenericTypeLibOLE@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseTLibAttr@GenericTypeLibOLE@@UEAAXPEAUtagTLIBATTR@@@Z
    virtual void ReleaseTLibAttr(tagTLIBATTR *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?SaveAllChanges@GenericTypeLibOLE@@UEAAJPEAUIStorage@@@Z
    virtual long SaveAllChanges(IStorage *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?SaveAllChanges@GenericTypeLibOLE@@UEAAJXZ
    virtual long SaveAllChanges();
    // Category: Method | Source: PDB Internal
    // Symbol: ?SaveOrCopyChanges@GenericTypeLibOLE@@QEAAJPEAUIStorage@@H@Z
    long SaveOrCopyChanges(IStorage *, int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetDocString@GenericTypeLibOLE@@UEAAJPEAG@Z
    virtual long SetDocString(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@@Z
    virtual long SetGuid(_GUID const &);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetHelpContext@GenericTypeLibOLE@@UEAAJK@Z
    virtual long SetHelpContext(unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetHelpFileName@GenericTypeLibOLE@@UEAAJPEAG@Z
    virtual long SetHelpFileName(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetLcid@GenericTypeLibOLE@@UEAAJK@Z
    virtual long SetLcid(unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetLibFlags@GenericTypeLibOLE@@UEAAJI@Z
    virtual long SetLibFlags(unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetLibId@GenericTypeLibOLE@@QEAAJPEAG@Z
    long SetLibId(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetModified@GenericTypeLibOLE@@QEAAJH@Z
    long SetModified(int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetName@GenericTypeLibOLE@@UEAAJPEAG@Z
    virtual long SetName(unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetTypeDocString@GenericTypeLibOLE@@QEAAJIPEAG@Z
    long SetTypeDocString(unsigned int, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVersion@GenericTypeLibOLE@@UEAAJGG@Z
    virtual long SetVersion(unsigned short, unsigned short);
    // Category: Method | Source: PDB Internal
    // Symbol: ?TypeInfoFromCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAGPEAPEAUITypeInfo@@@Z
    long TypeInfoFromCompressedTypeId(unsigned short *, ITypeInfo * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UpdateTypeId@GenericTypeLibOLE@@QEAAJI@Z
    long UpdateTypeId(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteTypeId@GenericTypeLibOLE@@QEAAJPEAVSTREAM@@PEAUITypeInfo@@@Z
    long WriteTypeId(STREAM *, ITypeInfo *);
protected:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddTypeEntry@GenericTypeLibOLE@@IEAAJPEADPEAG@Z
    long AddTypeEntry(char *, unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z
    long CreateHsz(unsigned short *, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DeleteHsz@GenericTypeLibOLE@@IEAAXI@Z
    void DeleteHsz(unsigned int);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0GenericTypeLibOLE@@IEAA@XZ
    GenericTypeLibOLE();
    // Category: Method | Source: PDB Internal
    // Symbol: ?MakeLocalTypeId@GenericTypeLibOLE@@IEAAJPEAI@Z
    long MakeLocalTypeId(unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?QHteRef@GenericTypeLibOLE@@IEAAPEAGG@Z
    unsigned short * QHteRef(unsigned short);
    // Category: Method | Source: PDB Internal
    // Symbol: ?QszLibIdOrFile@GenericTypeLibOLE@@IEAAPEAGXZ
    unsigned short * QszLibIdOrFile();
    // Category: Method | Source: PDB Internal
    // Symbol: ?QszOfHsz@GenericTypeLibOLE@@IEAAPEAGI@Z
    unsigned short * QszOfHsz(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z
    long Read(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@GenericTypeLibOLE@@IEAAJXZ
    long Read();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadNameCacheArray@GenericTypeLibOLE@@IEAAJXZ
    long ReadNameCacheArray();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@PEAI@Z
    long ReadString(STREAM *, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ResetHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z
    long ResetHsz(unsigned short *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetDirectory@GenericTypeLibOLE@@IEAAJPEAGH@Z
    long SetDirectory(unsigned short *, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UnAddTypeEntry@GenericTypeLibOLE@@IEAAXI@Z
    void UnAddTypeEntry(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z
    long Write(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@GenericTypeLibOLE@@IEAAJXZ
    long Write();
    // Category: Method | Source: PDB Internal
    // Symbol: ?WriteString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@I@Z
    long WriteString(STREAM *, unsigned int);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1GenericTypeLibOLE@@MEAA@XZ
    virtual ~GenericTypeLibOLE();
};
