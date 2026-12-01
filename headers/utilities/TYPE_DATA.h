#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 55 member(s).
class TYPE_DATA {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddFuncDesc@TYPE_DATA@@QEAAJIPEAUtagFUNCDESC@@PEAI@Z
    long AddFuncDesc(unsigned int, tagFUNCDESC *, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddImplType@TYPE_DATA@@QEAAJIK@Z
    long AddImplType(unsigned int, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddVarDesc@TYPE_DATA@@QEAAJIPEAUtagVARDESC@@PEAI@Z
    long AddVarDesc(unsigned int, tagVARDESC *, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocTypeDefnOfTypeDesc@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@IPEAGHPEAH@Z
    long AllocTypeDefnOfTypeDesc(tagTYPEDESC *, unsigned int, unsigned short *, int, int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocTypeDescOfTypeDefn@TYPE_DATA@@QEAAJIHPEAUtagTYPEDESC@@@Z
    long AllocTypeDescOfTypeDefn(unsigned int, int, tagTYPEDESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocVardefnPredeclared@TYPE_DATA@@QEAAJXZ
    long AllocVardefnPredeclared();
    // Category: Method | Source: PDB Internal
    // Symbol: ?FreeArrayDescriptor@TYPE_DATA@@QEAAXI@Z
    void FreeArrayDescriptor(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FreeFuncDefn@TYPE_DATA@@QEAAXI@Z
    void FreeFuncDefn(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FreeMbrVarDefn@TYPE_DATA@@QEAAXI@Z
    void FreeMbrVarDefn(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FreeTypeDefn@TYPE_DATA@@QEAAXI@Z
    void FreeTypeDefn(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FreeTypeDefnResources@TYPE_DATA@@QEAAXI@Z
    void FreeTypeDefnResources(unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDocumentation@TYPE_DATA@@QEAAJJPEAPEAG0PEAK0@Z
    long GetDocumentation(long, unsigned short * *, unsigned short * *, unsigned long *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDynTypeBindOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAVDYN_TYPEBIND@@PEAI@Z
    long GetDynTypeBindOfHvdefn(unsigned int, DYN_TYPEBIND * *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetEncodedHelpContext@TYPE_DATA@@QEAAJKPEAG@Z
    long GetEncodedHelpContext(unsigned long, unsigned short *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncDefnForDoc@TYPE_DATA@@QEAAII@Z
    unsigned int GetFuncDefnForDoc(unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncDesc@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z
    long GetFuncDesc(unsigned int, tagFUNCDESC * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetFuncDescOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z
    long GetFuncDescOfHfdefn(unsigned int, tagFUNCDESC * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetNames@TYPE_DATA@@QEAAJJPEAPEAGIPEAI@Z
    long GetNames(long, unsigned short * *, unsigned int, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRefTypeOfImplType@TYPE_DATA@@QEAAJIPEAK@Z
    long GetRefTypeOfImplType(unsigned int, unsigned long *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetTypeInfoOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUITypeInfo@@PEAI@Z
    long GetTypeInfoOfHvdefn(unsigned int, ITypeInfo * *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarDesc@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z
    long GetVarDesc(unsigned int, tagVARDESC * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetVarDescOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z
    long GetVarDescOfHvdefn(unsigned int, tagVARDESC * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HdefnOfHmember@TYPE_DATA@@QEAAIKPEAI@Z
    unsigned int HdefnOfHmember(unsigned long, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HfdefnNextOfHlnam@TYPE_DATA@@QEAAIIIPEAW4tagINVOKEKIND@@@Z
    unsigned int HfdefnNextOfHlnam(unsigned int, unsigned int, int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HfdefnOfHmember@TYPE_DATA@@QEBAIKI@Z
    unsigned int HfdefnOfHmember(unsigned long, unsigned int) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?HfdefnOfIndex@TYPE_DATA@@QEAAJIPEAI@Z
    long HfdefnOfIndex(unsigned int, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HvdefnOfHlnam@TYPE_DATA@@QEAAII@Z
    unsigned int HvdefnOfHlnam(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Init@TYPE_DATA@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
    long Init(SHEAP_MGR *, DYN_TYPEROOT *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?QtdefnOfHvdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z
    TYPE_DEFN * QtdefnOfHvdefn(unsigned int, unsigned int) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?QtdefnResultOfHfdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z
    TYPE_DEFN * QtdefnResultOfHfdefn(unsigned int, unsigned int) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z
    long Read(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseDllentrydefn@TYPE_DATA@@QEAAXI@Z
    void ReleaseDllentrydefn(unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetFuncAndParamNamesOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAGI@Z
    long SetFuncAndParamNamesOfHfdefn(unsigned int, unsigned short * *, unsigned int);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetFuncDocString@TYPE_DATA@@QEAAJIPEAD@Z
    long SetFuncDocString(unsigned int, char *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetFuncHelpContext@TYPE_DATA@@QEAAJIK@Z
    long SetFuncHelpContext(unsigned int, unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetTypeDefnAlias@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@@Z
    long SetTypeDefnAlias(tagTYPEDESC *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVarDocString@TYPE_DATA@@QEAAJIPEAD@Z
    long SetVarDocString(unsigned int, char *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVarHelpContext@TYPE_DATA@@QEAAJIK@Z
    long SetVarHelpContext(unsigned int, unsigned long);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetVarName@TYPE_DATA@@QEAAJIPEAD@Z
    long SetVarName(unsigned int, char *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?SizeofConstVal@TYPE_DATA@@QEAAIPEAVVAR_DEFN@@I@Z
    unsigned int SizeofConstVal(VAR_DEFN *, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?StringOfHchunk@TYPE_DATA@@QEAAJIPEAPEAD@Z
    long StringOfHchunk(unsigned int, char * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UHelpContextOfEncoding@TYPE_DATA@@QEAAKG@Z
    unsigned long UHelpContextOfEncoding(unsigned short);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UpdateADocString@TYPE_DATA@@QEAAJPEAVDOCSTR_MGR@@IPEAI@Z
    long UpdateADocString(DOCSTR_MGR *, unsigned int, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UpdateDocStrings@TYPE_DATA@@QEAAJXZ
    long UpdateDocStrings();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z
    long Write(STREAM *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1TYPE_DATA@@QEAA@XZ
    ~TYPE_DATA();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocArrayDescriptor@TYPE_DATA@@AEAAJIPEAG@Z
    long AllocArrayDescriptor(unsigned int, unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocConstValOfVariant@TYPE_DATA@@AEAAJPEAUtagVARIANT@@I@Z
    long AllocConstValOfVariant(tagVARIANT *, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z
    long AllocFuncDefn(unsigned short *, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocMbrVarDefn@TYPE_DATA@@AEAAJPEAGI@Z
    long AllocMbrVarDefn(unsigned short *, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocTypeDefn@TYPE_DATA@@AEAAJIQEAW4TYPEDESCKIND@@PEAG@Z
    long AllocTypeDefn(unsigned int, int * const, unsigned short *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AllocVirtualFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z
    long AllocVirtualFuncDefn(unsigned short *, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AppendMbrVarDefn@TYPE_DATA@@AEAAXI@Z
    void AppendMbrVarDefn(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HchunkOfString@TYPE_DATA@@AEAAJPEADPEAI@Z
    long HchunkOfString(char *, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HmvdefnOfIndex@TYPE_DATA@@AEAAII@Z
    unsigned int HmvdefnOfIndex(unsigned int);
};
