//! FFI bindings for `utilities`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "oleaut32", kind = "raw-dylib"))]
unsafe extern "C" {
    /// Refcount | PE Export | ABI __cdecl | ?AddRef@CDispWrapper@CDispStubWrapper@@UEAAKXZ
    #[link_name = "?AddRef@CDispWrapper@CDispStubWrapper@@UEAAKXZ"]
    pub fn CDispStubWrapper_CDispWrapper_AddRef(this: *mut CDispStubWrapper_CDispWrapper) -> u32;

    /// Refcount | PE Export | ABI __cdecl | ?AddRef@CPSFactory@@UEAAKXZ
    #[link_name = "?AddRef@CPSFactory@@UEAAKXZ"]
    pub fn CPSFactory_AddRef(this: *mut CPSFactory) -> u32;

    /// Refcount | PE Export | ABI __cdecl | ?AddRef@CStubRecordInfo@@UEAAKXZ
    #[link_name = "?AddRef@CStubRecordInfo@@UEAAKXZ"]
    pub fn CStubRecordInfo_AddRef(this: *mut CStubRecordInfo) -> u32;

    /// Refcount | PE Export | ABI __cdecl | ?AddRef@CStubRecordInfoCF@@UEAAKXZ
    #[link_name = "?AddRef@CStubRecordInfoCF@@UEAAKXZ"]
    pub fn CStubRecordInfoCF_AddRef(this: *mut CStubRecordInfoCF) -> u32;

    /// Refcount | PE Export | ABI __cdecl | ?Release@CPSFactory@@UEAAKXZ
    #[link_name = "?Release@CPSFactory@@UEAAKXZ"]
    pub fn CPSFactory_Release(this: *mut CPSFactory) -> u32;

    /// Refcount | PE Export | ABI __cdecl | ?Release@CStubRecordInfo@@UEAAKXZ
    #[link_name = "?Release@CStubRecordInfo@@UEAAKXZ"]
    pub fn CStubRecordInfo_Release(this: *mut CStubRecordInfo) -> u32;

    /// Refcount | PE Export | ABI __cdecl | ?Release@CStubRecordInfoCF@@UEAAKXZ
    #[link_name = "?Release@CStubRecordInfoCF@@UEAAKXZ"]
    pub fn CStubRecordInfoCF_Release(this: *mut CStubRecordInfoCF) -> u32;

}

/// CFunc | PDB Internal | ABI __cdecl | ?Div96By32@@YAKPEAKK@Z
pub unsafe fn Div96By32(p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x1980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@?$RefCountMap@PEAG@@QEAAJPEAG@Z
pub unsafe fn RefCountMap_unsigned_short_Increment(this: *mut RefCountMap_unsigned_short, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Lock@CCritSecLock@ATL@@QEAAXXZ
pub unsafe fn ATL_CCritSecLock_Lock(this: *mut ATL_CCritSecLock) -> () {
    let address = crate::resolve(0x1c78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CCritSecLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1InitOnceHolder@@QEAA@XZ
pub unsafe fn InitOnceHolder_InitOnceHolder(this: *mut InitOnceHolder) -> () {
    let address = crate::resolve(0x1ca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InitOnceHolder) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BeginInitialize@InitOnceHolder@@QEAA_NPEAT_RTL_RUN_ONCE@@@Z
pub unsafe fn InitOnceHolder_BeginInitialize(this: *mut InitOnceHolder, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1cb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InitOnceHolder, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SplitResID@@YAJPEAGPEAPEAG@Z
pub unsafe fn SplitResID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2028);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Get@?$RefCountMap@PEAG@@QEAAHPEAG@Z
pub unsafe fn RefCountMap_unsigned_short_Get(this: *mut RefCountMap_unsigned_short, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2094);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?TiperrOfOFErr@@YAJI@Z
pub unsafe fn TiperrOfOFErr(p0: u32) -> i32 {
    let address = crate::resolve(0x233c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DecFixInt@@YAKPEAUtagDEC@@0@Z
pub unsafe fn DecFixInt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x26f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubWrapper_Invoke(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNumInfo@@YAJKKPEAPEAUtagNUMINFO@@@Z
pub unsafe fn GetNumInfo(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?fnDblPower10@@YANH@Z
pub unsafe fn fnDblPower10(p0: i32) -> f64 {
    let address = crate::resolve(0x44fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> f64 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DpMul@@YAXAEAUDBLPREC@@0@Z
pub unsafe fn DpMul(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4c18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_ValidateVt@@YAXAEAVSafeBuffer@@GG@Z
pub unsafe fn SafeArray_ValidateVt(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16) -> () {
    let address = crate::resolve(0x4f0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ShieldActivated@@YAHXZ
pub unsafe fn ShieldActivated() -> i32 {
    let address = crate::resolve(0x4f84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CTypeInfo2@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn CTypeInfo2_GetTypeAttr(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ??$Read@G@SafeBuffer@@QEAAGXZ
pub unsafe fn SafeBuffer_Read_unsigned_short(this: *mut SafeBuffer) -> u16 {
    let address = crate::resolve(0x5290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Mul@SafeBuffer@@QEAAIII@Z
pub unsafe fn SafeBuffer_Mul(this: *mut SafeBuffer, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x52c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CNumInfo@@AEAAJKKPEAPEAD@Z
pub unsafe fn CNumInfo_Init(this: *mut CNumInfo, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CNumInfo, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@CTypeInfo2@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_ReleaseVarDesc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?GETOADIGIT@@YAHKG@Z
pub unsafe fn GETOADIGIT(p0: u32, p1: u16) -> i32 {
    let address = crate::resolve(0x587c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u16) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_ValidateBuffer@@YAXPEAKPEAEPEBUtagSAFEARRAY@@H@Z
pub unsafe fn SafeArray_ValidateBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x58ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ??$Read@I@SafeBuffer@@QEAAIXZ
pub unsafe fn SafeBuffer_Read_unsigned_int(this: *mut SafeBuffer) -> u32 {
    let address = crate::resolve(0x5c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupVarDescr@ElemInfoTable@@QEAAJIPEAK@Z
pub unsafe fn ElemInfoTable_LookupVarDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CTypeInfo2@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_GetVarDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CNumInfo@@SAJKKPEAPEAV1@PEAPEAD@Z
pub unsafe fn CNumInfo_Create(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5f94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ISOADIGIT@@YAHKG@Z
pub unsafe fn ISOADIGIT(p0: u32, p1: u16) -> i32 {
    let address = crate::resolve(0x6130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u16) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@CTypeInfo2@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn CTypeInfo2_ReleaseTypeAttr(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MulPower10@@YAJPEANNH@Z
pub unsafe fn MulPower10(p0: *mut ::core::ffi::c_void, p1: f64, p2: i32) -> i32 {
    let address = crate::resolve(0x645c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, f64, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayDestroy@@YAJPEAUtagSAFEARRAY@@H@Z
pub unsafe fn SafeArrayDestroy(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x6f84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TypeLibUnloaded@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@@Z
pub unsafe fn OLE_TYPEMGR_TypeLibUnloaded(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7b88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SafeBuffer@@QEAA@PEAKPEAE@Z
pub unsafe fn SafeBuffer_SafeBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7dcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Variant_ValidateBuffer@@YAXPEAKPEAEH@Z
pub unsafe fn Variant_ValidateBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x7e3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CTypeInfo2@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn CTypeInfo2_GetFuncDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDescInternal@CTypeInfo2@@QEAAJIPEAPEAUtagFUNCDESC@@K@Z
pub unsafe fn CTypeInfo2_GetFuncDescInternal(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x82b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@CTypeInfo2@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn CTypeInfo2_ReleaseFuncDesc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x87b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CTypeInfo2@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CTypeInfo2_Invoke(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8cd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetInvokeArgs@CTypeInfo2@@QEAAJPEAUtagFuncDescr@@PEAVInfoDef@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z
pub unsafe fn CTypeInfo2_GetInvokeArgs(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: i32) -> i32 {
    let address = crate::resolve(0x9850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SysFreeStringImpl@@YAXPEAG@Z
pub unsafe fn SysFreeStringImpl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xa0a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayDestroyData@@YAJPEAUtagSAFEARRAY@@H@Z
pub unsafe fn SafeArrayDestroyData(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0xa470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayReleaseDescriptor@@YAXPEAUtagSAFEARRAY@@_NK@Z
pub unsafe fn SafeArrayReleaseDescriptor(p0: *mut ::core::ffi::c_void, p1: bool, p2: u32) -> () {
    let address = crate::resolve(0xa6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseResources@@YAXPEAUtagSAFEARRAY@@PEAXKGK@Z
pub unsafe fn ReleaseResources(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u16, p4: u32) -> () {
    let address = crate::resolve(0xa760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u16, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocCachedMem@APP_DATA@@QEAAPEAXK@Z
pub unsafe fn APP_DATA_AllocCachedMem(this: *mut APP_DATA, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xb950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut APP_DATA, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeCachedMem@APP_DATA@@QEAAXPEAXK@Z
pub unsafe fn APP_DATA_FreeCachedMem(this: *mut APP_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0xba80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut APP_DATA, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsLegalVartype@@YAJG@Z
pub unsafe fn IsLegalVartype(p0: u16) -> i32 {
    let address = crate::resolve(0xc368);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RequiredDcomProtocolVersion@@YAHPEAKKK@Z
pub unsafe fn RequiredDcomProtocolVersion(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> i32 {
    let address = crate::resolve(0xcab8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTLibAttr@CTypeLib2@@UEAAXPEAUtagTLIBATTR@@@Z
pub unsafe fn CTypeLib2_ReleaseTLibAttr(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xcb90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CStubWrapper_vector_deleting_destructor(this: *mut CStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xcbd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECUnivStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CUnivStubWrapper_vector_deleting_destructor(this: *mut CUnivStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xcbd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUnivStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CStubWrapper_scalar_deleting_destructor(this: *mut CStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xcbd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCUnivStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CUnivStubWrapper_scalar_deleting_destructor(this: *mut CUnivStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xcbd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUnivStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ProxyStubCLSIDOfInterface@@YAJAEBU_GUID@@PEAU1@@Z
pub unsafe fn ProxyStubCLSIDOfInterface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xccb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CStubWrapper@@UEAA@XZ
pub unsafe fn CStubWrapper_CStubWrapper(this: *mut CStubWrapper) -> () {
    let address = crate::resolve(0xce18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxy@CPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z
pub unsafe fn CPSFactory_CreateProxy(this: *mut CPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xce90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStub@CPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CPSFactory_CreateStub(this: *mut CPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsAutomationCLSID@@YAHAEBU_GUID@@@Z
pub unsafe fn IsAutomationCLSID(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xd570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Map32To64@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
pub unsafe fn HEAP_Map32To64(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0xd650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@ElemInfoTable@@QEAAJPEAVCTypeLib2@@H@Z
pub unsafe fn ElemInfoTable_Read(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0xe690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetReadWriteFlags@HEAP@@QEAAXPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_SetReadWriteFlags(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xf3c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadBytes@CTypeLib2@@QEAAJPEAXK@Z
pub unsafe fn CTypeLib2_ReadBytes(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0xf400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_ReadHeap(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xf470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAppData@@YAJPEAPEAUAPP_DATA@@@Z
pub unsafe fn GetAppData(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xf57c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@CTypeLib2@@UEAAJPEAPEAUtagTLIBATTR@@@Z
pub unsafe fn CTypeLib2_GetLibAttr(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xf6a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateFileLockBytesOnHFILE@@YAJHHKKPEAPEAXPEAPEAUILockBytes@@@Z
pub unsafe fn CreateFileLockBytesOnHFILE(p0: i32, p1: i32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xfb58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, i32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FindTypeLib@@YAJPEBGPEAULoadInfo@@H@Z
pub unsafe fn FindTypeLib(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0xfc9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ErrOpen@@YAJPEBGPEAH@Z
pub unsafe fn ErrOpen(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xfd9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VerifyIsExeOrTlb@@YAJPEAULoadInfo@@@Z
pub unsafe fn VerifyIsExeOrTlb(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xfe24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CTypeLib2@@QEAA@XZ
pub unsafe fn CTypeLib2_CTypeLib2(this: *mut CTypeLib2) -> () {
    let address = crate::resolve(0xfee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Destroy@CTypeInfo2@@QEAAXXZ
pub unsafe fn CTypeInfo2_Destroy(this: *mut CTypeInfo2) -> () {
    let address = crate::resolve(0x102a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CTypeLib2@@QEAA@XZ
pub unsafe fn CTypeLib2_CTypeLib2_2() -> () {
    let address = crate::resolve(0x10644);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOffsetOfResource@@YAJHPEADHPEAU_IMAGE_DOS_HEADER@@PEAJ2@Z
pub unsafe fn GetOffsetOfResource(p0: i32, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1074c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRsrcDirEntry@@YAJHKPEAGKPEAU_IMAGE_RESOURCE_DIRECTORY_ENTRY@@@Z
pub unsafe fn GetRsrcDirEntry(p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x109d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@FileLockBytesMemory@@UEAAKXZ
pub unsafe fn FileLockBytesMemory_Release(this: *mut FileLockBytesMemory) -> u32 {
    let address = crate::resolve(0x10ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1FileLockBytesMemory@@IEAA@XZ
pub unsafe fn FileLockBytesMemory_FileLockBytesMemory(this: *mut FileLockBytesMemory) -> () {
    let address = crate::resolve(0x10d1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CTypeInfo2@@UEAAKXZ
pub unsafe fn CTypeInfo2_Release(this: *mut CTypeInfo2) -> u32 {
    let address = crate::resolve(0x10d70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteCTypeInfo2@CTypeLib2@@QEAAXPEAVCTypeInfo2@@@Z
pub unsafe fn CTypeLib2_DeleteCTypeInfo2(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x10e74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfIID@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn GetTypeInfoOfIID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10eac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfIIDFwd@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@H@Z
pub unsafe fn GetTypeInfoOfIIDFwd(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x10f04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SzLibIdOfIID@@YAJAEBU_GUID@@PEAGJ11PEAH@Z
pub unsafe fn SzLibIdOfIID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1142c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MapIIDToFusionTypeInfo@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn MapIIDToFusionTypeInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x115f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SuspendImpersonate@@YAJPEAPEAX@Z
pub unsafe fn SuspendImpersonate(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1192c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FIsLCID@@YAHPEBG@Z
pub unsafe fn FIsLCID(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11988);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CUnivStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CUnivStubWrapper_Invoke(this: *mut CUnivStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUnivStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FExistsRegisteredTypelib@@YAHPEAUHKEY__@@PEBGPEAPEBG@Z
pub unsafe fn FExistsRegisteredTypelib(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11ccc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBestLcidMatch@@YAJPEAUHKEY__@@KPEAKPEAPEBG@Z
pub unsafe fn GetBestLcidMatch(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11d8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeLibPathFromRegistry@@YAJPEBGGGKHKPEAG11@Z
pub unsafe fn GetTypeLibPathFromRegistry(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: u32, p4: i32, p5: u32, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11ea8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16, u32, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1TLIBKEY@@QEAA@XZ
pub unsafe fn TLIBKEY_TLIBKEY(this: *mut TLIBKEY) -> () {
    let address = crate::resolve(0x1206c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TLIBKEY) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenTypeLibKey@@YAJPEBGGGHPEAUTLIBKEY@@PEAG2@Z
pub unsafe fn OpenTypeLibKey(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: i32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x120bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ResumeImpersonate@@YAXPEAX@Z
pub unsafe fn ResumeImpersonate(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x126c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNamesInternal@CTypeInfo2@@QEAAJJPEAPEAGIPEAIH@Z
pub unsafe fn CTypeInfo2_GetNamesInternal(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x12774);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CTypeInfo2@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn CTypeInfo2_GetDocumentation(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfMemid@ElemInfoTable@@QEAAIJI@Z
pub unsafe fn ElemInfoTable_IndexOfMemid(this: *mut ElemInfoTable, p0: i32, p1: u32) -> u32 {
    let address = crate::resolve(0x12b78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, i32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrOfHname@CTypeLib2@@QEAAJKPEAPEAG@Z
pub unsafe fn CTypeLib2_BstrOfHname(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12bac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?BstrFromRgbData@@YAJPEAEKPEAPEAG@Z
pub unsafe fn BstrFromRgbData(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12be8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBaseTypeInfo@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAPEAUITypeInfo@@PEAPEAV1@@Z
pub unsafe fn CTypeInfo2_GetBaseTypeInfo(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12c84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CTypeInfo2@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeInfo2_GetRefTypeInfo(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12d50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeDual@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z
pub unsafe fn CTypeInfo2_MakeDual(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12e98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoOfGuid(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@PEAK@Z
pub unsafe fn CTypeLib2_LookupGuidEntry(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13008);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfInfoDef@CTypeLib2@@QEAAJKPEAPEAVCTypeInfo2@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoOfInfoDef(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x130a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocCTypeInfo2@CTypeLib2@@QEAAJPEAPEAVCTypeInfo2@@@Z
pub unsafe fn CTypeLib2_AllocCTypeInfo2(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x131d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalAddRef@CTypeInfo2@@QEAAXXZ
pub unsafe fn CTypeInfo2_InternalAddRef(this: *mut CTypeInfo2) -> () {
    let address = crate::resolve(0x13228);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfInfoRef@CTypeLib2@@QEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoOfInfoRef(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13258);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CTypeInfo2@@UEAAKXZ
pub unsafe fn CTypeInfo2_AddRef(this: *mut CTypeInfo2) -> u32 {
    let address = crate::resolve(0x135f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupRefdTypeLib@OLE_TYPEMGR@@QEAAPEAUITypeLib@@PEAUREFLIBATTR@@@Z
pub unsafe fn OLE_TYPEMGR_LookupRefdTypeLib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x13634);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseAppData@@YAXXZ
pub unsafe fn ReleaseAppData() -> () {
    let address = crate::resolve(0x136e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?FlushMemCache@APP_DATA@@QEAAXXZ
pub unsafe fn APP_DATA_FlushMemCache(this: *mut APP_DATA) -> () {
    let address = crate::resolve(0x13784);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut APP_DATA) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@OLE_TYPEMGR@@QEAAXXZ
pub unsafe fn OLE_TYPEMGR_Release(this: *mut OLE_TYPEMGR) -> () {
    let address = crate::resolve(0x1381c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CTypeInfo2@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn CTypeInfo2_GetNames(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CTypeInfo2@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CTypeInfo2_QueryInterface(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x138f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNamesHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@KPEAPEAGIPEAJ@Z
pub unsafe fn CTypeInfo2_GetIDsOfNamesHnameBase(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x139d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CTypeInfo2@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn CTypeInfo2_GetIDsOfNames(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNamesHname@CTypeInfo2@@QEAAJKPEAPEAGIPEAJ@Z
pub unsafe fn CTypeInfo2_GetIDsOfNamesHname(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDBCS@@YAHK@Z
pub unsafe fn IsDBCS(p0: u32) -> i32 {
    let address = crate::resolve(0x13f98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Decrement@?$RefCountMap@PEAG@@QEAAHPEAG@Z
pub unsafe fn RefCountMap_unsigned_short_Decrement(this: *mut RefCountMap_unsigned_short, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMalloc@@YAJPEAPEAUIMalloc@@@Z
pub unsafe fn GetMalloc(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x148f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArraySize3@@YAKGKPEAUtagSAFEARRAYBOUND@@@Z
pub unsafe fn SafeArraySize3(p0: u16, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x14950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArrayElementSizeFeatures@@YAJGPEAG0PEAUIRecordInfo@@@Z
pub unsafe fn SafeArrayElementSizeFeatures(p0: u16, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x149b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocChunk2@HEAP@@AEAAJPEAKKK@Z
pub unsafe fn HEAP_AllocChunk2(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> i32 {
    let address = crate::resolve(0x14ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Decrement@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_Decrement(this: *mut RefCountMap_struct_tagSAFEARRAY, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RegOpenOtherKeyEx@@YAJPEAUHKEY__@@PEBGKKPEAPEAU1@PEAG@Z
pub unsafe fn RegOpenOtherKeyEx(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x151b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUIAccessToken@@YAJPEAXPEAH@Z
pub unsafe fn IsUIAccessToken(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1534c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayFreeData@@YAXPEAX@Z
pub unsafe fn SafeArrayFreeData(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x153b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Get@?$RefCountMap@PEAX@@QEAAHPEAX@Z
pub unsafe fn RefCountMap_void_Get(this: *mut RefCountMap_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x154a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Decrement@?$RefCountMap@PEAX@@QEAAHPEAX@Z
pub unsafe fn RefCountMap_void_Decrement(this: *mut RefCountMap_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x154e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Get@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_Get(this: *mut RefCountMap_struct_tagSAFEARRAY, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x155b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Unload@HEAP@@QEAAXXZ
pub unsafe fn HEAP_Unload(this: *mut HEAP) -> () {
    let address = crate::resolve(0x155e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSFactory_QueryInterface(this: *mut CPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitNumInfo@@YAJH@Z
pub unsafe fn InitNumInfo(p0: i32) -> i32 {
    let address = crate::resolve(0x156b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitDateInfo@@YAJH@Z
pub unsafe fn InitDateInfo(p0: i32) -> i32 {
    let address = crate::resolve(0x15714);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitProcessData@@YAJXZ
pub unsafe fn InitProcessData() -> i32 {
    let address = crate::resolve(0x15778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?OaGetEnv@@YAPEADPEBD@Z
pub unsafe fn OaGetEnv(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x15950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseProcessData@@YAXXZ
pub unsafe fn ReleaseProcessData() -> () {
    let address = crate::resolve(0x159d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CNumInfo@@QEAAKXZ
pub unsafe fn CNumInfo_Release(this: *mut CNumInfo) -> u32 {
    let address = crate::resolve(0x15a98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CNumInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??3@YAXPEAX@Z
pub unsafe fn operator_delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x15ba8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CTypeLib2@@UEAAKXZ
pub unsafe fn CTypeLib2_Release(this: *mut CTypeLib2) -> u32 {
    let address = crate::resolve(0x16070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InterlockedDecRefCnt@@YAHPEAK0@Z
pub unsafe fn InterlockedDecRefCnt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1610c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCTypeLib2@@QEAAPEAXI@Z
pub unsafe fn CTypeLib2_scalar_deleting_destructor(this: *mut CTypeLib2, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x16158);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubWrapper@@UEAAXXZ
pub unsafe fn CStubWrapper_Disconnect(this: *mut CStubWrapper) -> () {
    let address = crate::resolve(0x16190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubWrapper@@UEAAKXZ
pub unsafe fn CStubWrapper_Release(this: *mut CStubWrapper) -> u32 {
    let address = crate::resolve(0x161f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$RefCountMap@PEAX@@QEAA@XZ
pub unsafe fn RefCountMap_void_RefCountMap_void() -> () {
    let address = crate::resolve(0x16228);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAA@XZ
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_RefCountMap_struct_tagSAFEARRAY() -> () {
    let address = crate::resolve(0x16264);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$RefCountMap@PEAG@@QEAA@XZ
pub unsafe fn RefCountMap_unsigned_short_RefCountMap_unsigned_short() -> () {
    let address = crate::resolve(0x162a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CCriticalSection@ATL@@QEAA@XZ
pub unsafe fn ATL_CCriticalSection_CCriticalSection() -> () {
    let address = crate::resolve(0x162dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubRecordInfoCF@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfoCF_QueryInterface(this: *mut CStubRecordInfoCF, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x165c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CTypeInfo2@@UEAAJIPEAK@Z
pub unsafe fn CTypeInfo2_GetRefTypeOfImplType(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x16620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?EmptyTheList@InfodefOffsetsPatched@@QEAAXXZ
pub unsafe fn InfodefOffsetsPatched_EmptyTheList(this: *mut InfodefOffsetsPatched) -> () {
    let address = crate::resolve(0x16b6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InfodefOffsetsPatched) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ
pub unsafe fn wil_details_GetNtDllModuleHandle() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x16bec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UITypeInfo@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ITypeInfo_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_ITypeInfo) -> u32 {
    let address = crate::resolve(0x16c1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ITypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UITypeLibCatalogInternal@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ITypeLibCatalogInternal_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_ITypeLibCatalogInternal) -> u32 {
    let address = crate::resolve(0x16c1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ITypeLibCatalogInternal) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubWrapper_QueryInterface(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x16c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$RefCountMap@PEAX@@QEAA@XZ
pub unsafe fn RefCountMap_void_RefCountMap_void_2(this: *mut RefCountMap_void) -> () {
    let address = crate::resolve(0x16d8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAA@XZ
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_RefCountMap_struct_tagSAFEARRAY_2(this: *mut RefCountMap_struct_tagSAFEARRAY) -> () {
    let address = crate::resolve(0x16dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$RefCountMap@PEAG@@QEAA@XZ
pub unsafe fn RefCountMap_unsigned_short_RefCountMap_unsigned_short_2(this: *mut RefCountMap_unsigned_short) -> () {
    let address = crate::resolve(0x16e1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ExtractValueProperty@@YAJPEAUIDispatch@@KPEAUtagVARIANT@@@Z
pub unsafe fn ExtractValueProperty(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x173ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GenericTypeLibOLE@@UEAAKXZ
pub unsafe fn GenericTypeLibOLE_AddRef(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x17640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@GenericTypeLibOLE@@UEAAIXZ
pub unsafe fn GenericTypeLibOLE_GetTypeInfoCount(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x17660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@@Z
pub unsafe fn GenericTypeLibOLE_SetGuid(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@GenericTypeLibOLE@@UEAAJK@Z
pub unsafe fn GenericTypeLibOLE_SetHelpContext(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x17690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@GenericTypeLibOLE@@UEAAJGG@Z
pub unsafe fn GenericTypeLibOLE_SetVersion(this: *mut GenericTypeLibOLE, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x176a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubDisp@@UEAAXPEAX@Z
pub unsafe fn CStubDisp_DebugServerRelease(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x176c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubEnumVARIANT@@UEAAXPEAX@Z
pub unsafe fn CStubEnumVARIANT_DebugServerRelease(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x176c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubSupportErrorInfo@@UEAAXPEAX@Z
pub unsafe fn CStubSupportErrorInfo_DebugServerRelease(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x176c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubTypeComp@@UEAAXPEAX@Z
pub unsafe fn CStubTypeComp_DebugServerRelease(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x176c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubTypeInfo@@UEAAXPEAX@Z
pub unsafe fn CStubTypeInfo_DebugServerRelease(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x176c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubTypeLib@@UEAAXPEAX@Z
pub unsafe fn CStubTypeLib_DebugServerRelease(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x176c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubUniv@@UEAAXPEAX@Z
pub unsafe fn CStubUniv_DebugServerRelease(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x176c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepareForDestruction@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_PrepareForDestruction(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x176c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepareForDestruction@STL_TYPEINFO@@UEAAXXZ
pub unsafe fn STL_TYPEINFO_PrepareForDestruction(this: *mut STL_TYPEINFO) -> () {
    let address = crate::resolve(0x176c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@STL_TYPEINFO@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn STL_TYPEINFO_ReleaseFuncDesc(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x176c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@STL_TYPEINFO@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn STL_TYPEINFO_ReleaseTypeAttr(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x176c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@CDispTypeInfo@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn CDispTypeInfo_ReleaseVarDesc(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x176c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@STL_TYPEINFO@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn STL_TYPEINFO_ReleaseVarDesc(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x176c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CDispTypeInfo@@UEAAKXZ
pub unsafe fn CDispTypeInfo_AddRef(this: *mut CDispTypeInfo) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@COleAutomationPSFactory@@UEAAKXZ
pub unsafe fn COleAutomationPSFactory_AddRef(this: *mut COleAutomationPSFactory) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubDisp@@UEAAKXZ
pub unsafe fn CStubDisp_AddRef(this: *mut CStubDisp) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubEnumVARIANT@@UEAAKXZ
pub unsafe fn CStubEnumVARIANT_AddRef(this: *mut CStubEnumVARIANT) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubSupportErrorInfo@@UEAAKXZ
pub unsafe fn CStubSupportErrorInfo_AddRef(this: *mut CStubSupportErrorInfo) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubTypeComp@@UEAAKXZ
pub unsafe fn CStubTypeComp_AddRef(this: *mut CStubTypeComp) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubTypeInfo@@UEAAKXZ
pub unsafe fn CStubTypeInfo_AddRef(this: *mut CStubTypeInfo) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubTypeLib@@UEAAKXZ
pub unsafe fn CStubTypeLib_AddRef(this: *mut CStubTypeLib) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubWrapper@@UEAAKXZ
pub unsafe fn CStubWrapper_AddRef(this: *mut CStubWrapper) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@FileLockBytes@@UEAAKXZ
pub unsafe fn FileLockBytes_AddRef(this: *mut FileLockBytes) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@FileLockBytesMemory@@UEAAKXZ
pub unsafe fn FileLockBytesMemory_AddRef(this: *mut FileLockBytesMemory) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GEN_CONNECTIONPOINT@@UEAAKXZ
pub unsafe fn GEN_CONNECTIONPOINT_AddRef(this: *mut GEN_CONNECTIONPOINT) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GEN_CPCONTAINER@@UEAAKXZ
pub unsafe fn GEN_CPCONTAINER_AddRef(this: *mut GEN_CPCONTAINER) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GTLibStorage@@UEAAKXZ
pub unsafe fn GTLibStorage_AddRef(this: *mut GTLibStorage) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GTLibStream@@UEAAKXZ
pub unsafe fn GTLibStream_AddRef(this: *mut GTLibStream) -> u32 {
    let address = crate::resolve(0x176f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Clone@GTLibStream@@UEAAJPEAPEAUIStream@@@Z
pub unsafe fn GTLibStream_Clone(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CopyTo@GTLibStorage@@UEAAJKPEBU_GUID@@PEAPEAGPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_CopyTo(this: *mut GTLibStorage, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStorage@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_CreateStorage(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyElement@GTLibStorage@@UEAAJPEBG@Z
pub unsafe fn GTLibStorage_DestroyElement(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumElements@GTLibStorage@@UEAAJKPEAXKPEAPEAUIEnumSTATSTG@@@Z
pub unsafe fn GTLibStorage_EnumElements(this: *mut GTLibStorage, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?MoveElementTo@GTLibStorage@@UEAAJPEBGPEAUIStorage@@0K@Z
pub unsafe fn GTLibStorage_MoveElementTo(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenStorage@GTLibStorage@@UEAAJPEBGPEAUIStorage@@KPEAPEAGKPEAPEAU2@@Z
pub unsafe fn GTLibStorage_OpenStorage(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?RenameElement@GTLibStorage@@UEAAJPEBG0@Z
pub unsafe fn GTLibStorage_RenameElement(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Revert@GTLibStorage@@UEAAJXZ
pub unsafe fn GTLibStorage_Revert(this: *mut GTLibStorage) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Revert@GTLibStream@@UEAAJXZ
pub unsafe fn GTLibStream_Revert(this: *mut GTLibStream) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetElementTimes@GTLibStorage@@UEAAJPEBGPEBU_FILETIME@@11@Z
pub unsafe fn GTLibStorage_SetElementTimes(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetStateBits@GTLibStorage@@UEAAJKK@Z
pub unsafe fn GTLibStorage_SetStateBits(this: *mut GTLibStorage, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@FileLockBytes@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn FileLockBytes_Stat(this: *mut FileLockBytes, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@FileLockBytesMemory@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn FileLockBytesMemory_Stat(this: *mut FileLockBytesMemory, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@GTLibStream@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn GTLibStream_Stat(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x17710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@STL_TYPEINFO@@UEAAJIPEAUtagFUNCDESC@@@Z
pub unsafe fn STL_TYPEINFO_AddFuncDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@STL_TYPEINFO@@UEAAJIK@Z
pub unsafe fn STL_TYPEINFO_AddImplType(this: *mut STL_TYPEINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddRefTypeInfo@STL_TYPEINFO@@UEAAJPEAUITypeInfo@@PEAK@Z
pub unsafe fn STL_TYPEINFO_AddRefTypeInfo(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@STL_TYPEINFO@@UEAAJIPEAUtagVARDESC@@@Z
pub unsafe fn STL_TYPEINFO_AddVarDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllDepReady@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_AllDepReady(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BeginDepIteration@GEN_DTINFO@@UEAAJPEAPEAUTINODE@@PEAPEAPEAU2@@Z
pub unsafe fn GEN_DTINFO_BeginDepIteration(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@DEFN_TYPEBIND@@UEAAJKPEADI@Z
pub unsafe fn DEFN_TYPEBIND_BindType(this: *mut DEFN_TYPEBIND, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Commit@GTLibStream@@UEAAJK@Z
pub unsafe fn GTLibStream_Commit(this: *mut GTLibStream, p0: u32) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@STL_TYPEINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn STL_TYPEINFO_CreateInstance(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DefineFuncAsDllEntry@STL_TYPEINFO@@UEAAJIPEAG0@Z
pub unsafe fn STL_TYPEINFO_DefineFuncAsDllEntry(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DisconnectObject@CStubRecordInfo@@UEAAJK@Z
pub unsafe fn CStubRecordInfo_DisconnectObject(this: *mut CStubRecordInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Flush@FileLockBytes@@UEAAJXZ
pub unsafe fn FileLockBytes_Flush(this: *mut FileLockBytes) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Flush@FileLockBytesMemory@@UEAAJXZ
pub unsafe fn FileLockBytesMemory_Flush(this: *mut FileLockBytesMemory) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSizeVft@DEFN_TYPEBIND@@UEAAGXZ
pub unsafe fn DEFN_TYPEBIND_GetCbSizeVft(this: *mut DEFN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@STL_TYPEINFO@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn STL_TYPEINFO_GetDocumentation(this: *mut STL_TYPEINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn STL_TYPEINFO_GetFuncDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@STL_TYPEINFO@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn STL_TYPEINFO_GetIDsOfNames(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@STL_TYPEINFO@@UEAAJIPEAH@Z
pub unsafe fn STL_TYPEINFO_GetImplTypeFlags(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@STL_TYPEINFO@@UEAAJJPEAPEAG@Z
pub unsafe fn STL_TYPEINFO_GetMops(this: *mut STL_TYPEINFO, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@STL_TYPEINFO@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn STL_TYPEINFO_GetNames(this: *mut STL_TYPEINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@STL_TYPEINFO@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn STL_TYPEINFO_GetRefTypeInfo(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@STL_TYPEINFO@@UEAAJIPEAK@Z
pub unsafe fn STL_TYPEINFO_GetRefTypeOfImplType(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@STL_TYPEINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn STL_TYPEINFO_GetTypeAttr(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@STL_TYPEINFO@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn STL_TYPEINFO_GetTypeComp(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFixups@GEN_DTINFO@@UEAAJPEAPEAVTYPEFIXUPS@@@Z
pub unsafe fn GEN_DTINFO_GetTypeFixups(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn STL_TYPEINFO_GetVarDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@STL_TYPEINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn STL_TYPEINFO_Invoke(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsProtocol@GENPROJ_TYPEBIND@@UEAAHXZ
pub unsafe fn GENPROJ_TYPEBIND_IsProtocol(this: *mut GENPROJ_TYPEBIND) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayOut@STL_TYPEINFO@@UEAAJXZ
pub unsafe fn STL_TYPEINFO_LayOut(this: *mut STL_TYPEINFO) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LockServer@CStubRecordInfoCF@@UEAAJH@Z
pub unsafe fn CStubRecordInfoCF_LockServer(this: *mut CStubRecordInfoCF, p0: i32) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalData@CStubRecordInfo@@UEAAJPEAUIStream@@@Z
pub unsafe fn CStubRecordInfo_ReleaseMarshalData(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAlignment@STL_TYPEINFO@@UEAAJG@Z
pub unsafe fn STL_TYPEINFO_SetAlignment(this: *mut STL_TYPEINFO, p0: u16) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@STL_TYPEINFO@@UEAAJPEAG@Z
pub unsafe fn STL_TYPEINFO_SetDocString(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNames@STL_TYPEINFO@@UEAAJIPEAPEADI@Z
pub unsafe fn STL_TYPEINFO_SetFuncAndParamNames(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@STL_TYPEINFO@@UEAAJIPEAG@Z
pub unsafe fn STL_TYPEINFO_SetFuncDocString(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@STL_TYPEINFO@@UEAAJIK@Z
pub unsafe fn STL_TYPEINFO_SetFuncHelpContext(this: *mut STL_TYPEINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@STL_TYPEINFO@@UEAAJAEBU_GUID@@@Z
pub unsafe fn STL_TYPEINFO_SetGuid(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@STL_TYPEINFO@@UEAAJK@Z
pub unsafe fn STL_TYPEINFO_SetHelpContext(this: *mut STL_TYPEINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeFlags@STL_TYPEINFO@@UEAAJIH@Z
pub unsafe fn STL_TYPEINFO_SetImplTypeFlags(this: *mut STL_TYPEINFO, p0: u32, p1: i32) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMops@STL_TYPEINFO@@UEAAJIPEAG@Z
pub unsafe fn STL_TYPEINFO_SetMops(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSchema@STL_TYPEINFO@@UEAAJPEAG@Z
pub unsafe fn STL_TYPEINFO_SetSchema(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDescAlias@STL_TYPEINFO@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn STL_TYPEINFO_SetTypeDescAlias(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeFlags@STL_TYPEINFO@@UEAAJI@Z
pub unsafe fn STL_TYPEINFO_SetTypeFlags(this: *mut STL_TYPEINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeIdldesc@STL_TYPEINFO@@UEAAJPEAUtagIDLDESC@@@Z
pub unsafe fn STL_TYPEINFO_SetTypeIdldesc(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@STL_TYPEINFO@@UEAAJIPEAG@Z
pub unsafe fn STL_TYPEINFO_SetVarDocString(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@STL_TYPEINFO@@UEAAJIK@Z
pub unsafe fn STL_TYPEINFO_SetVarHelpContext(this: *mut STL_TYPEINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@STL_TYPEINFO@@UEAAJIPEAD@Z
pub unsafe fn STL_TYPEINFO_SetVarName(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@STL_TYPEINFO@@UEAAJGG@Z
pub unsafe fn STL_TYPEINFO_SetVersion(this: *mut STL_TYPEINFO, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x17720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetClass@GTLibStorage@@UEAAJAEBU_GUID@@@Z
pub unsafe fn GTLibStorage_SetClass(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@GTLibStorage@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn GTLibStorage_Stat(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x17750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GENPROJ_TYPEBIND@@UEAAXXZ
pub unsafe fn GENPROJ_TYPEBIND_AddRef(this: *mut GENPROJ_TYPEBIND) -> () {
    let address = crate::resolve(0x17790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAlignment@GENPROJ_TYPEBIND@@UEAAGXZ
pub unsafe fn GENPROJ_TYPEBIND_GetAlignment(this: *mut GENPROJ_TYPEBIND) -> u16 {
    let address = crate::resolve(0x177a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSize@GENPROJ_TYPEBIND@@UEAAGXZ
pub unsafe fn GENPROJ_TYPEBIND_GetCbSize(this: *mut GENPROJ_TYPEBIND) -> u16 {
    let address = crate::resolve(0x177a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@GENPROJ_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z
pub unsafe fn GENPROJ_TYPEBIND_GetTypeInfo(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Clone@CStreamOnBuffer@@UEAAJPEAPEAUIStream@@@Z
pub unsafe fn CStreamOnBuffer_Clone(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Commit@CStreamOnBuffer@@UEAAJK@Z
pub unsafe fn CStreamOnBuffer_Commit(this: *mut CStreamOnBuffer, p0: u32) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CDispTypeInfo@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDispTypeInfo_CreateInstance(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DisconnectObject@CRecordInfo@@UEAAJK@Z
pub unsafe fn CRecordInfo_DisconnectObject(this: *mut CRecordInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CDispTypeInfo@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn CDispTypeInfo_GetContainingTypeLib(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEmbeddedTypeInfo@GEN_DTINFO@@UEAAJPEAGPEAPEAVTYPEINFO@@@Z
pub unsafe fn GEN_DTINFO_GetEmbeddedTypeInfo(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CPTITypeInfoImpl@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn CPTITypeInfoImpl_GetIDsOfNames(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CDispTypeInfo@@UEAAJIPEAH@Z
pub unsafe fn CDispTypeInfo_GetImplTypeFlags(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMarshalSizeMax@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z
pub unsafe fn CStubRecordInfo_GetMarshalSizeMax(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@CDispTypeInfo@@UEAAJJPEAPEAG@Z
pub unsafe fn CDispTypeInfo_GetMops(this: *mut CDispTypeInfo, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CDispTypeInfo@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CDispTypeInfo_GetTypeComp(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnmarshalClass@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z
pub unsafe fn CStubRecordInfo_GetUnmarshalClass(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CPTITypeInfoImpl@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CPTITypeInfoImpl_Invoke(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?MarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z
pub unsafe fn CStubRecordInfo_MarshalInterface(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadTextLine@DOCFILE_STREAM@@UEAAJPEADI@Z
pub unsafe fn DOCFILE_STREAM_ReadTextLine(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalData@CRecordInfo@@UEAAJPEAUIStream@@@Z
pub unsafe fn CRecordInfo_ReleaseMarshalData(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Revert@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_Revert(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMops@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetMops(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMops@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetMops(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSchema@CTypeInfo2@@UEAAJPEAG@Z
pub unsafe fn CTypeInfo2_SetSchema(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSchema@GEN_DTINFO@@UEAAJPEAG@Z
pub unsafe fn GEN_DTINFO_SetSchema(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeIdldesc@CTypeInfo2@@UEAAJPEAUtagIDLDESC@@@Z
pub unsafe fn CTypeInfo2_SetTypeIdldesc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeIdldesc@GEN_DTINFO@@UEAAJPEAUtagIDLDESC@@@Z
pub unsafe fn GEN_DTINFO_SetTypeIdldesc(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@CStreamOnBuffer@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn CStreamOnBuffer_Stat(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UnmarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CRecordInfo_UnmarshalInterface(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x177c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EndDepIteration@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_EndDepIteration(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x177d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSizeVft@DYN_TYPEBIND@@UEAAGXZ
pub unsafe fn DYN_TYPEBIND_GetCbSizeVft(this: *mut DYN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x177f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InitializeIteration@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_InitializeIteration(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x17800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?NotReady@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_NotReady(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x17820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAlignment@GEN_DTINFO@@UEAAJG@Z
pub unsafe fn GEN_DTINFO_SetAlignment(this: *mut GEN_DTINFO, p0: u16) -> i32 {
    let address = crate::resolve(0x17850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CDefnTypeComp@@UEAAKXZ
pub unsafe fn CDefnTypeComp_AddRef(this: *mut CDefnTypeComp) -> u32 {
    let address = crate::resolve(0x17870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPriv@CProxUniv@@UEAAKXZ
pub unsafe fn CProxUniv_CPriv_AddRef(this: *mut CProxUniv_CPriv) -> u32 {
    let address = crate::resolve(0x17870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubUniv@@UEAAKXZ
pub unsafe fn CStubUniv_AddRef(this: *mut CStubUniv) -> u32 {
    let address = crate::resolve(0x17870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAlignment@DYN_TYPEBIND@@UEAAGXZ
pub unsafe fn DYN_TYPEBIND_GetAlignment(this: *mut DYN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x17890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSize@DYN_TYPEBIND@@UEAAGXZ
pub unsafe fn DYN_TYPEBIND_GetCbSize(this: *mut DYN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x178a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOPvft@DYN_TYPEBIND@@UEAAJXZ
pub unsafe fn DYN_TYPEBIND_GetOPvft(this: *mut DYN_TYPEBIND) -> i32 {
    let address = crate::resolve(0x178b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ
pub unsafe fn DEFN_TYPEBIND_GetOPvft(this: *mut DEFN_TYPEBIND) -> i32 {
    let address = crate::resolve(0x178e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsLaidOut@DYN_TYPEMEMBERS@@UEAAHXZ
pub unsafe fn DYN_TYPEMEMBERS_IsLaidOut(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x17910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CTypeLib2@@UEAAKXZ
pub unsafe fn CTypeLib2_AddRef(this: *mut CTypeLib2) -> u32 {
    let address = crate::resolve(0x17930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CTypeLib2@@UEAAIXZ
pub unsafe fn CTypeLib2_GetTypeInfoCount(this: *mut CTypeLib2) -> u32 {
    let address = crate::resolve(0x17950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@CTypeLib2@@UEAAJK@Z
pub unsafe fn CTypeLib2_SetHelpContext(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x17960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpStringContext@CTypeLib2@@UEAAJK@Z
pub unsafe fn CTypeLib2_SetHelpStringContext(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x17970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn CDispTypeInfo_GetVarDesc(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStdDispUnkImpl@@UEAAKXZ
pub unsafe fn CStdDispUnkImpl_AddRef(this: *mut CStdDispUnkImpl) -> u32 {
    let address = crate::resolve(0x179a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDispUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMarshalSizeMax@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z
pub unsafe fn CRecordInfo_GetMarshalSizeMax(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x179c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnmarshalClass@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z
pub unsafe fn CRecordInfo_GetUnmarshalClass(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x179e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubUniv@@UEAAJPEAPEAX@Z
pub unsafe fn CStubUniv_DebugServerQueryInterface(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17a10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPDProxImpl@@UEAAKXZ
pub unsafe fn CPDProxImpl_AddRef(this: *mut CPDProxImpl) -> u32 {
    let address = crate::resolve(0x17a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPDUnkImpl@@UEAAKXZ
pub unsafe fn CPDUnkImpl_AddRef(this: *mut CPDUnkImpl) -> u32 {
    let address = crate::resolve(0x17a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPEVProxImpl@@UEAAKXZ
pub unsafe fn CPEVProxImpl_AddRef(this: *mut CPEVProxImpl) -> u32 {
    let address = crate::resolve(0x17a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSupErrProxImpl@@UEAAKXZ
pub unsafe fn CPSupErrProxImpl_AddRef(this: *mut CPSupErrProxImpl) -> u32 {
    let address = crate::resolve(0x17a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTIProxImpl@@UEAAKXZ
pub unsafe fn CPTIProxImpl_AddRef(this: *mut CPTIProxImpl) -> u32 {
    let address = crate::resolve(0x17a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPEVUnkImpl@@UEAAKXZ
pub unsafe fn CPEVUnkImpl_AddRef(this: *mut CPEVUnkImpl) -> u32 {
    let address = crate::resolve(0x17a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSupErrUnkImpl@@UEAAKXZ
pub unsafe fn CPSupErrUnkImpl_AddRef(this: *mut CPSupErrUnkImpl) -> u32 {
    let address = crate::resolve(0x17a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTIUnkImpl@@UEAAKXZ
pub unsafe fn CPTIUnkImpl_AddRef(this: *mut CPTIUnkImpl) -> u32 {
    let address = crate::resolve(0x17a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTCompProxImpl@@UEAAKXZ
pub unsafe fn CPTCompProxImpl_AddRef(this: *mut CPTCompProxImpl) -> u32 {
    let address = crate::resolve(0x17aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTLibProxImpl@@UEAAKXZ
pub unsafe fn CPTLibProxImpl_AddRef(this: *mut CPTLibProxImpl) -> u32 {
    let address = crate::resolve(0x17aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTCompUnkImpl@@UEAAKXZ
pub unsafe fn CPTCompUnkImpl_AddRef(this: *mut CPTCompUnkImpl) -> u32 {
    let address = crate::resolve(0x17ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTLibUnkImpl@@UEAAKXZ
pub unsafe fn CPTLibUnkImpl_AddRef(this: *mut CPTLibUnkImpl) -> u32 {
    let address = crate::resolve(0x17ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubDisp@@UEAAJPEAPEAX@Z
pub unsafe fn CStubDisp_DebugServerQueryInterface(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubEnumVARIANT@@UEAAJPEAPEAX@Z
pub unsafe fn CStubEnumVARIANT_DebugServerQueryInterface(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubSupportErrorInfo@@UEAAJPEAPEAX@Z
pub unsafe fn CStubSupportErrorInfo_DebugServerQueryInterface(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubTypeComp@@UEAAJPEAPEAX@Z
pub unsafe fn CStubTypeComp_DebugServerQueryInterface(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubTypeInfo@@UEAAJPEAPEAX@Z
pub unsafe fn CStubTypeInfo_DebugServerQueryInterface(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubTypeLib@@UEAAJPEAPEAX@Z
pub unsafe fn CStubTypeLib_DebugServerQueryInterface(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStreamOnBuffer@@UEAAKXZ
pub unsafe fn CStreamOnBuffer_AddRef(this: *mut CStreamOnBuffer) -> u32 {
    let address = crate::resolve(0x17b00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ProcessElemMatch@ElemInfoTable@@QEAAJIIPEAPEAUtagFuncDescr@@@Z
pub unsafe fn ElemInfoTable_ProcessElemMatch(this: *mut ElemInfoTable, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17b38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CDateInfo@@SAJKKPEAPEAV1@PEAPEAD@Z
pub unsafe fn CDateInfo_Create(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17bac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CDateInfo@@AEAAJKKPEAPEAD@Z
pub unsafe fn CDateInfo_Init(this: *mut CDateInfo, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17da4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDateInfo, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeGetLocaleInfoPooled@@YAJPEAUtagDATEINFO@@KPEAPEAGPEAH@Z
pub unsafe fn SafeGetLocaleInfoPooled(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x182c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeGetLocaleInfo@@YAJKKPEAGH@Z
pub unsafe fn SafeGetLocaleInfo(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x18378);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDateWindow@@YAJKPEAUtagDATEINFO@@K@Z
pub unsafe fn GetDateWindow(p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x18c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitializeUserCalendars@@YAXXZ
pub unsafe fn InitializeUserCalendars() -> () {
    let address = crate::resolve(0x18d9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?VerifyPropFuncs@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUtagFuncDescr@@1@Z
pub unsafe fn ElemInfoTable_VerifyPropFuncs(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x18e8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDateInfo@@QEAAKXZ
pub unsafe fn CDateInfo_Release(this: *mut CDateInfo) -> u32 {
    let address = crate::resolve(0x19120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDateInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Layout@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUITypeInfo@@G@Z
pub unsafe fn ElemInfoTable_Layout(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16) -> i32 {
    let address = crate::resolve(0x19534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfName@ElemInfoTable@@QEAAIKI@Z
pub unsafe fn ElemInfoTable_IndexOfName(this: *mut ElemInfoTable, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x197a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?MarkAllForReLayout@CTypeLib2@@AEAAXXZ
pub unsafe fn CTypeLib2_MarkAllForReLayout(this: *mut CTypeLib2) -> () {
    let address = crate::resolve(0x198b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CTypeLib2@@UEAAJIPEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeLib2_GetTypeInfo(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@CTypeLib2@@UEAAJIPEAW4tagTYPEKIND@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoType(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x199e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InfoDefOfIndex@CTypeLib2@@QEAAJIPEAK@Z
pub unsafe fn CTypeLib2_InfoDefOfIndex(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??_V@YAXPEAX@Z
pub unsafe fn operator_delete_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1a2b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Etype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_vector_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1a890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Gtype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_scalar_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1a890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0GenericTypeLibOLE@@IEAA@XZ
pub unsafe fn GenericTypeLibOLE_GenericTypeLibOLE() -> () {
    let address = crate::resolve(0x2aad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GenericTypeLibOLE@@MEAA@XZ
pub unsafe fn GenericTypeLibOLE_GenericTypeLibOLE_2(this: *mut GenericTypeLibOLE) -> () {
    let address = crate::resolve(0x2ad28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EGenericTypeLibOLE@@MEAAPEAXI@Z
pub unsafe fn GenericTypeLibOLE_vector_deleting_destructor(this: *mut GenericTypeLibOLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2af20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GGenericTypeLibOLE@@MEAAPEAXI@Z
pub unsafe fn GenericTypeLibOLE_scalar_deleting_destructor(this: *mut GenericTypeLibOLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2af20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GSHEAP_MGR@@QEAAPEAXI@Z
pub unsafe fn SHEAP_MGR_scalar_deleting_destructor(this: *mut SHEAP_MGR, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2af74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SHEAP_MGR, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Add@GenericTypeLibOLE@@QEAAJPEAVGEN_DTINFO@@PEAG@Z
pub unsafe fn GenericTypeLibOLE_Add(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2afcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNameToCache@GenericTypeLibOLE@@QEAAJIK@Z
pub unsafe fn GenericTypeLibOLE_AddNameToCache(this: *mut GenericTypeLibOLE, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x2b0cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddTypeEntry@GenericTypeLibOLE@@IEAAJPEADPEAG@Z
pub unsafe fn GenericTypeLibOLE_AddTypeEntry(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2b130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GenericTypeLibOLE@@SAJPEAUIStorage@@PEAPEAV1@@Z
pub unsafe fn GenericTypeLibOLE_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2b3b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z
pub unsafe fn GenericTypeLibOLE_CreateHsz(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2b44c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteHsz@GenericTypeLibOLE@@IEAAXI@Z
pub unsafe fn GenericTypeLibOLE_DeleteHsz(this: *mut GenericTypeLibOLE, p0: u32) -> () {
    let address = crate::resolve(0x2b570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindMembers@GenericTypeLibOLE@@QEAAJPEADKPEAPEAUITypeInfo@@PEAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_FindMembers(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2b5b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@GenericTypeLibOLE@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn GenericTypeLibOLE_FindName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2b950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Free@BLK_DESC@@QEAAXXZ
pub unsafe fn BLK_DESC_Free(this: *mut BLK_DESC) -> () {
    let address = crate::resolve(0x2bae4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBinddescOfSzName@GenericTypeLibOLE@@QEAAJPEADPEAUGENPROJ_BIND_DESC@@@Z
pub unsafe fn GenericTypeLibOLE_GetBinddescOfSzName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2bb40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAUITypeInfo@@PEAPEAG@Z
pub unsafe fn GenericTypeLibOLE_GetCompressedTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2bbfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@GenericTypeLibOLE@@UEAAJHPEAPEAG0PEAK0@Z
pub unsafe fn GenericTypeLibOLE_GetDocumentation(this: *mut GenericTypeLibOLE, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2be00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDstrMgr@GenericTypeLibOLE@@QEAAJPEAPEAVDOCSTR_MGR@@@Z
pub unsafe fn GenericTypeLibOLE_GetDstrMgr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2c148);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGdtiOfItyp@GenericTypeLibOLE@@QEAAJIPEAPEAVGEN_DTINFO@@@Z
pub unsafe fn GenericTypeLibOLE_GetGdtiOfItyp(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2c214);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@GenericTypeLibOLE@@UEAAJPEAPEAUtagTLIBATTR@@@Z
pub unsafe fn GenericTypeLibOLE_GetLibAttr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2c250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNamMgr@GenericTypeLibOLE@@QEAAJPEAPEAVNAMMGR@@@Z
pub unsafe fn GenericTypeLibOLE_GetNamMgr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2c2f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSampleHashVal@GenericTypeLibOLE@@QEAAKXZ
pub unsafe fn GenericTypeLibOLE_GetSampleHashVal(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x2c3e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetStorage@GenericTypeLibOLE@@QEAAJKPEAPEAUIStorage@@@Z
pub unsafe fn GenericTypeLibOLE_GetStorage(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2c428);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeBind@GenericTypeLibOLE@@QEAAJXZ
pub unsafe fn GenericTypeLibOLE_GetTypeBind(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x2c5f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@GenericTypeLibOLE@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeComp(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2c6f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@GenericTypeLibOLE@@UEAAJIPEAPEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeInfo(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2c780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeInfoOfGuid(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2c8d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@GenericTypeLibOLE@@UEAAJIPEAW4tagTYPEKIND@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeInfoType(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2c940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GenericTypeLibOLE@@UEAAJXZ
pub unsafe fn GenericTypeLibOLE_Init(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x2c980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InterlockedRestoreRefCnt@@YAHPEAK0@Z
pub unsafe fn InterlockedRestoreRefCnt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2ca98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InvalidateNameCache@GenericTypeLibOLE@@QEAAXI@Z
pub unsafe fn GenericTypeLibOLE_InvalidateNameCache(this: *mut GenericTypeLibOLE, p0: u32) -> () {
    let address = crate::resolve(0x2cac8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDualDispinterface@GEN_DTINFO@@QEAAHXZ
pub unsafe fn GEN_DTINFO_IsDualDispinterface(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x2caf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@GenericTypeLibOLE@@UEAAJPEAGKPEAH@Z
pub unsafe fn GenericTypeLibOLE_IsName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2cb20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsNameInCache@GenericTypeLibOLE@@QEBAHIK@Z
pub unsafe fn GenericTypeLibOLE_IsNameInCache(this: *const GenericTypeLibOLE, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x2cc34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GenericTypeLibOLE, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidNameCache@GenericTypeLibOLE@@QEBAHI@Z
pub unsafe fn GenericTypeLibOLE_IsValidNameCache(this: *const GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x2cc78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LoadNameCache@GenericTypeLibOLE@@QEAAJXZ
pub unsafe fn GenericTypeLibOLE_LoadNameCache(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x2cca8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeLocalTypeId@GenericTypeLibOLE@@IEAAJPEAI@Z
pub unsafe fn GenericTypeLibOLE_MakeLocalTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2cda8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QHteRef@GenericTypeLibOLE@@IEAAPEAGG@Z
pub unsafe fn GenericTypeLibOLE_QHteRef(this: *mut GenericTypeLibOLE, p0: u16) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2cf94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u16) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QszLibIdOrFile@GenericTypeLibOLE@@IEAAPEAGXZ
pub unsafe fn GenericTypeLibOLE_QszLibIdOrFile(this: *mut GenericTypeLibOLE) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2d078);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GenericTypeLibOLE_QueryInterface(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2d0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z
pub unsafe fn GenericTypeLibOLE_Read(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2d178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GenericTypeLibOLE@@IEAAJXZ
pub unsafe fn GenericTypeLibOLE_Read_2(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x2d61c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadNameCacheArray@GenericTypeLibOLE@@IEAAJXZ
pub unsafe fn GenericTypeLibOLE_ReadNameCacheArray(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x2d6a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@PEAI@Z
pub unsafe fn GenericTypeLibOLE_ReadString(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2d7b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RegDeleteEntireKey@@YAJPEAUHKEY__@@PEBG@Z
pub unsafe fn RegDeleteEntireKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2d908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GenericTypeLibOLE@@UEAAKXZ
pub unsafe fn GenericTypeLibOLE_Release(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x2da40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTLibAttr@GenericTypeLibOLE@@UEAAXPEAUtagTLIBATTR@@@Z
pub unsafe fn GenericTypeLibOLE_ReleaseTLibAttr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2daf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ResetHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z
pub unsafe fn GenericTypeLibOLE_ResetHsz(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2db0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveAllChanges@GenericTypeLibOLE@@UEAAJPEAUIStorage@@@Z
pub unsafe fn GenericTypeLibOLE_SaveAllChanges(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2db60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveAllChanges@GenericTypeLibOLE@@UEAAJXZ
pub unsafe fn GenericTypeLibOLE_SaveAllChanges_2(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x2db70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveOrCopyChanges@GenericTypeLibOLE@@QEAAJPEAUIStorage@@H@Z
pub unsafe fn GenericTypeLibOLE_SaveOrCopyChanges(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x2dd50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDirectory@GenericTypeLibOLE@@IEAAJPEAGH@Z
pub unsafe fn GenericTypeLibOLE_SetDirectory(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x2deb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@GenericTypeLibOLE@@UEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetDocString(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2df30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpFileName@GenericTypeLibOLE@@UEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetHelpFileName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2df60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLcid@GenericTypeLibOLE@@UEAAJK@Z
pub unsafe fn GenericTypeLibOLE_SetLcid(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x2e050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLibFlags@GenericTypeLibOLE@@UEAAJI@Z
pub unsafe fn GenericTypeLibOLE_SetLibFlags(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x2e0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLibId@GenericTypeLibOLE@@QEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetLibId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2e108);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetModified@GenericTypeLibOLE@@QEAAJH@Z
pub unsafe fn GenericTypeLibOLE_SetModified(this: *mut GenericTypeLibOLE, p0: i32) -> i32 {
    let address = crate::resolve(0x2e130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetName@GenericTypeLibOLE@@UEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2e150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDocString@GenericTypeLibOLE@@QEAAJIPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetTypeDocString(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2e1ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TypeInfoFromCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAGPEAPEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_TypeInfoFromCompressedTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2e26c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UnAddTypeEntry@GenericTypeLibOLE@@IEAAXI@Z
pub unsafe fn GenericTypeLibOLE_UnAddTypeEntry(this: *mut GenericTypeLibOLE, p0: u32) -> () {
    let address = crate::resolve(0x2e3a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateTypeId@GenericTypeLibOLE@@QEAAJI@Z
pub unsafe fn GenericTypeLibOLE_UpdateTypeId(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x2e42c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z
pub unsafe fn GenericTypeLibOLE_Write(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2e520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@I@Z
pub unsafe fn GenericTypeLibOLE_WriteString(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x2eb2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteTypeId@GenericTypeLibOLE@@QEAAJPEAVSTREAM@@PEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_WriteTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2ec84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertPathToUNC@@YAJPEBGPEAPEAG@Z
pub unsafe fn ConvertPathToUNC(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2fc34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ErrOpenFile@@YAJPEBGPEAHPEAG@Z
pub unsafe fn ErrOpenFile(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2ff00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FFileExists@@YAHPEBG@Z
pub unsafe fn FFileExists(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x30018);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FastRegCreateKey@@YAJPEAUHKEY__@@PEBGPEAPEAU1@K@Z
pub unsafe fn FastRegCreateKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x300a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FastRegCreateSubKey@@YAJPEAUHKEY__@@PEAG1HK@Z
pub unsafe fn FastRegCreateSubKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: u32) -> i32 {
    let address = crate::resolve(0x3011c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FastRegSetValueEx@@YAJPEAUHKEY__@@PEBGK1K@Z
pub unsafe fn FastRegSetValueEx(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32) -> i32 {
    let address = crate::resolve(0x30190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FindTypeLibUnqual@@YAJPEBGPEAULoadInfo@@@Z
pub unsafe fn FindTypeLibUnqual(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3025c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRsrcIdList@@YAJHKPEAK0@Z
pub unsafe fn GetRsrcIdList(p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x30620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeLibResIdList@@YAJPEBGPEAK1@Z
pub unsafe fn GetTypeLibResIdList(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x30730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?HrCurPos@@YAJHPEAK@Z
pub unsafe fn HrCurPos(p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x308f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?UninitLoadInfo@@YAXPEAULoadInfo@@@Z
pub unsafe fn UninitLoadInfo(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x30d2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ClearTypeDesc@@YAXPEAUtagTYPEDESC@@@Z
pub unsafe fn ClearTypeDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x31e08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CompareHimptypes@@YAJQEAVTYPE_DATA@@I0IPEAH@Z
pub unsafe fn CompareHimptypes(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x31e48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FreeFuncDesc@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn FreeFuncDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x31ee4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FreeVarDesc@@YAXPEAUtagVARDESC@@@Z
pub unsafe fn FreeVarDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x31f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibIdOfRegLib@@YAJPEBGGGK00PEAPEAG@Z
pub unsafe fn GetLibIdOfRegLib(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x31fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRegLibOfLibId@@YAJPEAGPEAPEAUITypeLib@@@Z
pub unsafe fn GetRegLibOfLibId(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x321e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTimeStamp@@YAXPEAG@Z
pub unsafe fn GetTimeStamp(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x322a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfTypeId@@YAJPEAGPEAPEAUITypeInfo@@@Z
pub unsafe fn GetTypeInfoOfTypeId(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x322ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUnqualifiable@@YAHPEAVGEN_DTINFO@@@Z
pub unsafe fn IsUnqualifiable(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x32404);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?QuickSortIndex@@YAXPEAKPEAII@Z
pub unsafe fn QuickSortIndex(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> () {
    let address = crate::resolve(0x32434);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SplitGuidLibId@@YAJPEAGPEAPEAG100PEAK11@Z
pub unsafe fn SplitGuidLibId(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x32558);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SwapElementIndex@@YAXPEAKPEAIII@Z
pub unsafe fn SwapElementIndex(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32) -> () {
    let address = crate::resolve(0x3266c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GTLibStream@@IEAA@XZ
pub unsafe fn GTLibStream_GTLibStream(this: *mut GTLibStream) -> () {
    let address = crate::resolve(0x32d4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Commit@GTLibStorage@@UEAAJK@Z
pub unsafe fn GTLibStorage_Commit(this: *mut GTLibStorage, p0: u32) -> i32 {
    let address = crate::resolve(0x32de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GTLibStorage@@SAJPEAUILockBytes@@IPEAPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_Create(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x32fb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GTLibStream@@SAJPEAUILockBytes@@KPEAVGTLibStorage@@PEAPEAUIStream@@@Z
pub unsafe fn GTLibStream_Create(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x330e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStream@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStream@@@Z
pub unsafe fn GTLibStorage_CreateStream(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x331c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupStream@GTLibStorage@@IEAAPEAUStreamInfo@@PEBD@Z
pub unsafe fn GTLibStorage_LookupStream(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x332d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Open@GTLibStream@@SAJPEAUILockBytes@@KKPEAPEAUIStream@@@Z
pub unsafe fn GTLibStream_Open(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3335c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenForReadOnly@GTLibStorage@@SAJPEAUILockBytes@@PEAPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_OpenForReadOnly(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenStream@GTLibStorage@@UEAAJPEBGPEAXKKPEAPEAUIStream@@@Z
pub unsafe fn GTLibStorage_OpenStream(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x336c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GTLibStorage@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GTLibStorage_QueryInterface(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GTLibStream@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GTLibStream_QueryInterface(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x337f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GTLibStream@@UEAAJPEAXKPEAK@Z
pub unsafe fn GTLibStream_Read(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GTLibStorage@@UEAAKXZ
pub unsafe fn GTLibStorage_Release(this: *mut GTLibStorage) -> u32 {
    let address = crate::resolve(0x33890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GTLibStream@@UEAAKXZ
pub unsafe fn GTLibStream_Release(this: *mut GTLibStream) -> u32 {
    let address = crate::resolve(0x338f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SortStreamInfo@GTLibStorage@@IEAAXPEAUStreamInfo@@I@Z
pub unsafe fn GTLibStorage_SortStreamInfo(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x3398c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapStreamInfos@GTLibStorage@@IEAAXPEAUStreamInfo@@0@Z
pub unsafe fn GTLibStorage_SwapStreamInfos(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x33ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GTLibStream@@UEAAJPEBXKPEAK@Z
pub unsafe fn GTLibStream_Write(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33b70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@SHEAP_MGR@@SAJPEAPEAV1@I@Z
pub unsafe fn SHEAP_MGR_Create(p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x33c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@BLK_DESC@@QEAAJPEAVSHEAP_MGR@@I@Z
pub unsafe fn BLK_DESC_Init(this: *mut BLK_DESC, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x33c3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@BLK_DESC@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_DESC_Read(this: *mut BLK_DESC, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Realloc@BLK_DESC@@QEAAJK@Z
pub unsafe fn BLK_DESC_Realloc(this: *mut BLK_DESC, p0: u32) -> i32 {
    let address = crate::resolve(0x33d2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@BLK_DESC@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_DESC_Write(this: *mut BLK_DESC, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33d98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenFileLockBytes@@YAJHPEAGPEAPEAUILockBytes@@@Z
pub unsafe fn OpenFileLockBytes(p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x33f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@FileLockBytes@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn FileLockBytes_QueryInterface(this: *mut FileLockBytes, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x34040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@FileLockBytesMemory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn FileLockBytesMemory_QueryInterface(this: *mut FileLockBytesMemory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x34040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@FileLockBytes@@UEAAKXZ
pub unsafe fn FileLockBytes_Release(this: *mut FileLockBytes) -> u32 {
    let address = crate::resolve(0x34120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddEntry@NAMMGR@@AEAAXI@Z
pub unsafe fn NAMMGR_AddEntry(this: *mut NAMMGR, p0: u32) -> () {
    let address = crate::resolve(0x342d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrOfHlnam@NAMMGR@@QEBAJIPEAPEAD@Z
pub unsafe fn NAMMGR_BstrOfHlnam(this: *const NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3437c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NAMMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrWOfHlnam@NAMMGR@@QEBAJIPEAPEAG@Z
pub unsafe fn NAMMGR_BstrWOfHlnam(this: *const NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x343c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NAMMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FindTextNam@NAMMGR@@AEAAIPEBDIHPEAHH@Z
pub unsafe fn NAMMGR_FindTextNam(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32, p3: *mut ::core::ffi::c_void, p4: i32) -> u32 {
    let address = crate::resolve(0x3447c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, u32, i32, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?GenerateSortKey@NAMMGR@@QEAAJXZ
pub unsafe fn NAMMGR_GenerateSortKey(this: *mut NAMMGR) -> i32 {
    let address = crate::resolve(0x345f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHgnamOfStrLhash@NAMMGR@@QEAAJPEADKPEAK@Z
pub unsafe fn NAMMGR_GetHgnamOfStrLhash(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x34674);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HashOfHlnam@NAMMGR@@QEAAKI@Z
pub unsafe fn NAMMGR_HashOfHlnam(this: *mut NAMMGR, p0: u32) -> u32 {
    let address = crate::resolve(0x34724);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HgnamOfHlnam@NAMMGR@@QEAAJIPEAK@Z
pub unsafe fn NAMMGR_HgnamOfHlnam(this: *mut NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x34758);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HgnamOfStr@NAMMGR@@QEAAJPEADPEAK@Z
pub unsafe fn NAMMGR_HgnamOfStr(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3478c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HlnamOfStr@NAMMGR@@QEAAJPEBDPEAIHPEAHHH@Z
pub unsafe fn NAMMGR_HlnamOfStr(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x347e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?HlnamOfStrIfExist@NAMMGR@@QEAAIPEBD@Z
pub unsafe fn NAMMGR_HlnamOfStrIfExist(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x34924);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HlnamOfStrW@NAMMGR@@QEAAJPEBGPEAIHPEAHHH@Z
pub unsafe fn NAMMGR_HlnamOfStrW(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x3497c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@NAMMGR@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
pub unsafe fn NAMMGR_Init(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x349dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@NAMMGR@@QEAAJPEADKPEAH@Z
pub unsafe fn NAMMGR_IsName(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x34a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@NAMMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn NAMMGR_Read(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x34b28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?StrOfHlnam@NAMMGR@@QEBAJIPEADI@Z
pub unsafe fn NAMMGR_StrOfHlnam(this: *const NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x34b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NAMMGR, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?StriEq@NAMMGR@@QEAAHPEBD0@Z
pub unsafe fn NAMMGR_StriEq(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x34bd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@NAMMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn NAMMGR_Write(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x34cb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddChunkToFreeList@BLK_MGR@@AEAAXII@Z
pub unsafe fn BLK_MGR_AddChunkToFreeList(this: *mut BLK_MGR, p0: u32, p1: u32) -> () {
    let address = crate::resolve(0x34d14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocChunk2@BLK_MGR@@AEAAJPEAIII@Z
pub unsafe fn BLK_MGR_AllocChunk2(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> i32 {
    let address = crate::resolve(0x34e34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CbSizeChunkTrue@BLK_MGR@@AEBAII@Z
pub unsafe fn BLK_MGR_CbSizeChunkTrue(this: *const BLK_MGR, p0: u32) -> u32 {
    let address = crate::resolve(0x34f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const BLK_MGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStandalone@BLK_MGR@@SAJPEAPEAV1@H@Z
pub unsafe fn BLK_MGR_CreateStandalone(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x34f2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Free@BLK_MGR@@QEAAXXZ
pub unsafe fn BLK_MGR_Free(this: *mut BLK_MGR) -> () {
    let address = crate::resolve(0x34fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeChunk@BLK_MGR@@QEAAXII@Z
pub unsafe fn BLK_MGR_FreeChunk(this: *mut BLK_MGR, p0: u32, p1: u32) -> () {
    let address = crate::resolve(0x35000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HfreechunkOfCbSize@BLK_MGR@@AEAAII@Z
pub unsafe fn BLK_MGR_HfreechunkOfCbSize(this: *mut BLK_MGR, p0: u32) -> u32 {
    let address = crate::resolve(0x35024);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@BLK_MGR@@QEAAJPEAVSHEAP_MGR@@HH@Z
pub unsafe fn BLK_MGR_Init(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x350c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@BLK_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_MGR_Read(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35138);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Trim@BLK_MGR@@AEAAJPEAI@Z
pub unsafe fn BLK_MGR_Trim(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x351b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@BLK_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_MGR_Write(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35294);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GENPROJ_TYPEBIND@@UEAA@XZ
pub unsafe fn GENPROJ_TYPEBIND_GENPROJ_TYPEBIND(this: *mut GENPROJ_TYPEBIND) -> () {
    let address = crate::resolve(0x35334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EGENPROJ_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn GENPROJ_TYPEBIND_vector_deleting_destructor(this: *mut GENPROJ_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x353c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GGENPROJ_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn GENPROJ_TYPEBIND_scalar_deleting_destructor(this: *mut GENPROJ_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x353c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNameToTable@GENPROJ_TYPEBIND@@QEAAJPEADIH@Z
pub unsafe fn GENPROJ_TYPEBIND_AddNameToTable(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x353fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GENPROJ_TYPEBIND@@QEAAJPEAVSHEAP_MGR@@@Z
pub unsafe fn GENPROJ_TYPEBIND_Init(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35ffc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryProtocol@GENPROJ_TYPEBIND@@UEAAPEAXPEBG@Z
pub unsafe fn GENPROJ_TYPEBIND_QueryProtocol(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x36050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_TYPEBIND_Read(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3609c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GENPROJ_TYPEBIND@@UEAAXXZ
pub unsafe fn GENPROJ_TYPEBIND_Release(this: *mut GENPROJ_TYPEBIND) -> () {
    let address = crate::resolve(0x36100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveNameFromTable@GENPROJ_TYPEBIND@@QEAAJPEAG@Z
pub unsafe fn GENPROJ_TYPEBIND_RemoveNameFromTable(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36114);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_TYPEBIND_Write(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x361a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DOCSTR_MGR@@QEAA@XZ
pub unsafe fn DOCSTR_MGR_DOCSTR_MGR(this: *mut DOCSTR_MGR) -> () {
    let address = crate::resolve(0x36208);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNewWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z
pub unsafe fn DOCSTR_MGR_AddNewWord(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3636c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z
pub unsafe fn DOCSTR_MGR_AddWord(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3644c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildCmptHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@@Z
pub unsafe fn DOCSTR_MGR_BuildCmptHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x364e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildHuffmanTree@DOCSTR_MGR@@AEAAJPEAPEAUWORD_ENTRY@@PEAJPEAI@Z
pub unsafe fn DOCSTR_MGR_BuildHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x365b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSubTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@0PEAPEAU2@@Z
pub unsafe fn DOCSTR_MGR_CreateSubTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36788);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDecodedDocStrOfHst@DOCSTR_MGR@@QEAAJPEAEPEAPEAG@Z
pub unsafe fn DOCSTR_MGR_GetDecodedDocStrOfHst(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3682c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEncodedDocStrOfHst@DOCSTR_MGR@@QEAAJIPEAPEADPEAI@Z
pub unsafe fn DOCSTR_MGR_GetEncodedDocStrOfHst(this: *mut DOCSTR_MGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x369e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHstOfHelpString@DOCSTR_MGR@@QEAAJPEBDPEAI@Z
pub unsafe fn DOCSTR_MGR_GetHstOfHelpString(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36abc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetWord@DOCSTR_MGR@@AEAAJPEAXPEAEPEAIPEADH@Z
pub unsafe fn DOCSTR_MGR_GetWord(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x36d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@DOCSTR_MGR@@QEAAJXZ
pub unsafe fn DOCSTR_MGR_Init(this: *mut DOCSTR_MGR) -> i32 {
    let address = crate::resolve(0x36da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ParseString@DOCSTR_MGR@@AEAAJPEBDPEAPEAPEADPEAI@Z
pub unsafe fn DOCSTR_MGR_ParseString(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ProcessDocStrings@DOCSTR_MGR@@QEAAJXZ
pub unsafe fn DOCSTR_MGR_ProcessDocStrings(this: *mut DOCSTR_MGR) -> i32 {
    let address = crate::resolve(0x36f9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DOCSTR_MGR_Read(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3720c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseHuffmanTree@DOCSTR_MGR@@AEAAXPEAUHUFFMAN_TREE_MEM@@@Z
pub unsafe fn DOCSTR_MGR_ReleaseHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3736c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?TraverseHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@PEAEI@Z
pub unsafe fn DOCSTR_MGR_TraverseHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x374bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DOCSTR_MGR_Write(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3757c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPathOfLoadedTypelib@OLE_TYPEMGR@@QEAAPEBGPEAUITypeLib@@H@Z
pub unsafe fn OLE_TYPEMGR_GetPathOfLoadedTypelib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x37650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RefLibAttrOfLoadedTypeLib@OLE_TYPEMGR@@QEAAPEAUREFLIBATTR@@PEAUITypeLib@@@Z
pub unsafe fn OLE_TYPEMGR_RefLibAttrOfLoadedTypeLib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x376f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@AEBU_GUID@@@Z
pub unsafe fn OLE_TYPEMGR_SetGuidOfLoadedTypelib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x37730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLcidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@K@Z
pub unsafe fn OLE_TYPEMGR_SetLcidOfLoadedTypelib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x37790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FlushBuffer@DOCFILE_STREAM@@IEAAJXZ
pub unsafe fn DOCFILE_STREAM_FlushBuffer(this: *mut DOCFILE_STREAM) -> i32 {
    let address = crate::resolve(0x377ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPos@DOCFILE_STREAM@@UEAAJPEAJ@Z
pub unsafe fn DOCFILE_STREAM_GetPos(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DOCFILE_STREAM@@UEAAJPEAXK@Z
pub unsafe fn DOCFILE_STREAM_Read(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x37aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@DOCFILE_STREAM@@UEAAJXZ
pub unsafe fn DOCFILE_STREAM_Release(this: *mut DOCFILE_STREAM) -> i32 {
    let address = crate::resolve(0x37b90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPos@DOCFILE_STREAM@@UEAAJJ@Z
pub unsafe fn DOCFILE_STREAM_SetPos(this: *mut DOCFILE_STREAM, p0: i32) -> i32 {
    let address = crate::resolve(0x37c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DOCFILE_STREAM@@UEAAJPEBXK@Z
pub unsafe fn DOCFILE_STREAM_Write(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x37cf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DYN_TYPEROOT@@IEAA@XZ
pub unsafe fn DYN_TYPEROOT_DYN_TYPEROOT(this: *mut DYN_TYPEROOT) -> () {
    let address = crate::resolve(0x37d7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GEN_DTINFO@@MEAA@XZ
pub unsafe fn GEN_DTINFO_GEN_DTINFO(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x37e84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GDYN_TYPEROOT@@IEAAPEAXI@Z
pub unsafe fn DYN_TYPEROOT_scalar_deleting_destructor(this: *mut DYN_TYPEROOT, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x37ed4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EGEN_DTINFO@@MEAAPEAXI@Z
pub unsafe fn GEN_DTINFO_vector_deleting_destructor(this: *mut GEN_DTINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x37f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GGEN_DTINFO@@MEAAPEAXI@Z
pub unsafe fn GEN_DTINFO_scalar_deleting_destructor(this: *mut GEN_DTINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x37f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ESTL_TYPEINFO@@MEAAPEAXI@Z
pub unsafe fn STL_TYPEINFO_vector_deleting_destructor(this: *mut STL_TYPEINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x37f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GSTL_TYPEINFO@@MEAAPEAXI@Z
pub unsafe fn STL_TYPEINFO_scalar_deleting_destructor(this: *mut STL_TYPEINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x37f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@GEN_DTINFO@@UEAAJIPEAUtagFUNCDESC@@@Z
pub unsafe fn GEN_DTINFO_AddFuncDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@GEN_DTINFO@@UEAAJIK@Z
pub unsafe fn GEN_DTINFO_AddImplType(this: *mut GEN_DTINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x38040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddRefTypeInfo@GEN_DTINFO@@UEAAJPEAUITypeInfo@@PEAK@Z
pub unsafe fn GEN_DTINFO_AddRefTypeInfo(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x381f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@GEN_DTINFO@@UEAAJIPEAUtagVARDESC@@@Z
pub unsafe fn GEN_DTINFO_AddVarDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocDllentrydefnByName@ENTRYMGR@@QEAAJIPEADPEAI@Z
pub unsafe fn ENTRYMGR_AllocDllentrydefnByName(this: *mut ENTRYMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@GEN_DTINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_DTINFO_CreateInstance(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DefineFuncAsDllEntry@GEN_DTINFO@@UEAAJIPEAG0@Z
pub unsafe fn GEN_DTINFO_DefineFuncAsDllEntry(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureInDeclaredState@DYN_TYPEROOT@@QEAAJXZ
pub unsafe fn DYN_TYPEROOT_EnsureInDeclaredState(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x38af4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureInSemiDeclaredState@DYN_TYPEROOT@@QEAAJXZ
pub unsafe fn DYN_TYPEROOT_EnsureInSemiDeclaredState(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x38b70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsurePartsRead@DYN_TYPEROOT@@MEAAJXZ
pub unsafe fn DYN_TYPEROOT_EnsurePartsRead(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x38bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsurePartsRead@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_EnsurePartsRead(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x38c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDefnTypeBind@GEN_DTINFO@@UEAAJPEAPEAVDEFN_TYPEBIND@@@Z
pub unsafe fn GEN_DTINFO_GetDefnTypeBind(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@GEN_DTINFO@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn GEN_DTINFO_GetDocumentation(this: *mut GEN_DTINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDtmbrs@DYN_TYPEROOT@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z
pub unsafe fn DYN_TYPEROOT_GetDtmbrs(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDynTypeMembers@GEN_DTINFO@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z
pub unsafe fn GEN_DTINFO_GetDynTypeMembers(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEntMgr@DYN_TYPEROOT@@QEAAJPEAPEAVENTRYMGR@@@Z
pub unsafe fn DYN_TYPEROOT_GetEntMgr(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39298);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn GEN_DTINFO_GetFuncDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x394b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImpMgr@DYN_TYPEROOT@@QEAAJPEAPEAVIMPMGR@@@Z
pub unsafe fn DYN_TYPEROOT_GetImpMgr(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@GEN_DTINFO@@UEAAJIPEAH@Z
pub unsafe fn GEN_DTINFO_GetImplTypeFlags(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@CPTITypeInfoImpl@@UEAAJJPEAPEAG@Z
pub unsafe fn CPTITypeInfoImpl_GetMops(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@CTypeInfo2@@UEAAJJPEAPEAG@Z
pub unsafe fn CTypeInfo2_GetMops(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@GEN_DTINFO@@UEAAJJPEAPEAG@Z
pub unsafe fn GEN_DTINFO_GetMops(this: *mut GEN_DTINFO, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@GEN_DTINFO@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn GEN_DTINFO_GetNames(this: *mut GEN_DTINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNextDepTypeInfo@GEN_DTINFO@@UEAAJPEAPEAVDYNTYPEINFO@@@Z
pub unsafe fn GEN_DTINFO_GetNextDepTypeInfo(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39b70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@GEN_DTINFO@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn GEN_DTINFO_GetRefTypeInfo(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@GEN_DTINFO@@UEAAJIPEAK@Z
pub unsafe fn GEN_DTINFO_GetRefTypeOfImplType(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39e80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@GEN_DTINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn GEN_DTINFO_GetTypeAttr(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@GEN_DTINFO@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn GEN_DTINFO_GetTypeComp(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a2b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfImplType@@YAJPEAVGEN_DTINFO@@IPEAPEAUITypeInfo@@@Z
pub unsafe fn GetTypeInfoOfImplType(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a34c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn GEN_DTINFO_GetVarDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a4a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Hdllentrydefn@FUNC_DEFN@@QEBAIXZ
pub unsafe fn FUNC_DEFN_Hdllentrydefn(this: *const FUNC_DEFN) -> u32 {
    let address = crate::resolve(0x3a534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_DEFN) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InterfaceFuncdescToDispatch@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn InterfaceFuncdescToDispatch(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a66c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsFunkyDispinterface@@YAJPEAVGEN_DTINFO@@PEAH@Z
pub unsafe fn IsFunkyDispinterface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a72c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIdMungable@DYN_TYPEROOT@@QEAAHKPEAG@Z
pub unsafe fn DYN_TYPEROOT_IsIdMungable(this: *mut DYN_TYPEROOT, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a784);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsInterfaceSupported@@YAJPEAUITypeInfo@@PEAH@Z
pub unsafe fn IsInterfaceSupported(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a894);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsReady@GEN_DTINFO@@UEAAHXZ
pub unsafe fn GEN_DTINFO_IsReady(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x3a950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IterationNotInProgress@GEN_DTINFO@@UEAAHXZ
pub unsafe fn GEN_DTINFO_IterationNotInProgress(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x3a970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayOut@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_LayOut(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x3a980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeDual@GEN_DTINFO@@QEAAJXZ
pub unsafe fn GEN_DTINFO_MakeDual(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x3abe8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeHimptypeLevels@DYN_TYPEROOT@@QEAAJXZ
pub unsafe fn DYN_TYPEROOT_MakeHimptypeLevels(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x3ad98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PdfntbindSemiDeclared@DYN_TYPEROOT@@QEAAJPEAPEAVDEFN_TYPEBIND@@@Z
pub unsafe fn DYN_TYPEROOT_PdfntbindSemiDeclared(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3aec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QtdefnResultOfHfdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z
pub unsafe fn TYPE_DATA_QtdefnResultOfHfdefn(this: *const TYPE_DATA, p0: u32, p1: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3af18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const TYPE_DATA, u32, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GEN_DTINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_DTINFO_QueryInterface(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3af50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_TYPEROOT@@MEAAJXZ
pub unsafe fn DYN_TYPEROOT_Read(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x3afd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_Read(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x3b0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_ReadFixed(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b0f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@GEN_DTINFO@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn GEN_DTINFO_ReleaseFuncDesc(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3b1c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleasePublicResources@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_ReleasePublicResources(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x3b1d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@GEN_DTINFO@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn GEN_DTINFO_ReleaseTypeAttr(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3b210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@GEN_DTINFO@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn GEN_DTINFO_ReleaseVarDesc(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3b260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveInternalRefs@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_RemoveInternalRefs(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x3b270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@GEN_DTINFO@@UEAAJPEAG@Z
pub unsafe fn GEN_DTINFO_SetDocString(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b2a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNames@GEN_DTINFO@@UEAAJIPEAPEAGI@Z
pub unsafe fn GEN_DTINFO_SetFuncAndParamNames(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x3b2e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetFuncDocString(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@GEN_DTINFO@@UEAAJIK@Z
pub unsafe fn GEN_DTINFO_SetFuncHelpContext(this: *mut GEN_DTINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x3b430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@GEN_DTINFO@@UEAAJAEBU_GUID@@@Z
pub unsafe fn GEN_DTINFO_SetGuid(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b4a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@GEN_DTINFO@@UEAAJK@Z
pub unsafe fn GEN_DTINFO_SetHelpContext(this: *mut GEN_DTINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x3b4e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeFlags@GEN_DTINFO@@UEAAJIH@Z
pub unsafe fn GEN_DTINFO_SetImplTypeFlags(this: *mut GEN_DTINFO, p0: u32, p1: i32) -> i32 {
    let address = crate::resolve(0x3b520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDescAlias@GEN_DTINFO@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn GEN_DTINFO_SetTypeDescAlias(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b5a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeFlags@GEN_DTINFO@@UEAAJI@Z
pub unsafe fn GEN_DTINFO_SetTypeFlags(this: *mut GEN_DTINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x3b620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetVarDocString(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@GEN_DTINFO@@UEAAJIK@Z
pub unsafe fn GEN_DTINFO_SetVarHelpContext(this: *mut GEN_DTINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x3b8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetVarName(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@GEN_DTINFO@@UEAAJGG@Z
pub unsafe fn GEN_DTINFO_SetVersion(this: *mut GEN_DTINFO, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x3b9a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_TYPEROOT@@MEAAJXZ
pub unsafe fn DYN_TYPEROOT_Write(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x3ba00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_Write(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x3bac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_WriteFixed(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteParts@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_WriteParts(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bbc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteToStream@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_WriteToStream(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bcd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteToStream@GEN_DTINFO@@UEAAJPEAVSTREAM@@@Z
pub unsafe fn GEN_DTINFO_WriteToStream(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrAlloc@@YAJKPEAPEAG@Z
pub unsafe fn ConvertBstrAlloc(p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bdb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrToA@@YAJPEAGPEAPEAD@Z
pub unsafe fn ConvertBstrToA(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bde0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrToAInPlace@@YAJPEAPEAD@Z
pub unsafe fn ConvertBstrToAInPlace(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3be88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrToWInPlace@@YAJPEAPEAG@Z
pub unsafe fn ConvertBstrToWInPlace(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bed4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringAlloc@@YAJKPEAPEAX@Z
pub unsafe fn ConvertStringAlloc(p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bf64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringFree@@YAXPEAD@Z
pub unsafe fn ConvertStringFree(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3bfbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringToA@@YAJPEBGPEAPEAD@Z
pub unsafe fn ConvertStringToA(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bffc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringToW@@YAJPEBDPEAPEAG@Z
pub unsafe fn ConvertStringToW(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3c0b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@STL_TYPEINFO@@UEAAKXZ
pub unsafe fn STL_TYPEINFO_AddRef(this: *mut STL_TYPEINFO) -> u32 {
    let address = crate::resolve(0x3c1e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn STL_TYPEINFO_GetContainingTypeLib(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3c220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@STL_TYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn STL_TYPEINFO_QueryInterface(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3c260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RelInternalRef@STL_TYPEINFO@@QEAAXXZ
pub unsafe fn STL_TYPEINFO_RelInternalRef(this: *mut STL_TYPEINFO) -> () {
    let address = crate::resolve(0x3c300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@STL_TYPEINFO@@UEAAKXZ
pub unsafe fn STL_TYPEINFO_Release(this: *mut STL_TYPEINFO) -> u32 {
    let address = crate::resolve(0x3c390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleasePartner@STL_TYPEINFO@@QEAAXXZ
pub unsafe fn STL_TYPEINFO_ReleasePartner(this: *mut STL_TYPEINFO) -> () {
    let address = crate::resolve(0x3c434);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetContainingTypeLib@STL_TYPEINFO@@IEAAXPEAVGenericTypeLibOLE@@@Z
pub unsafe fn STL_TYPEINFO_SetContainingTypeLib(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3c45c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetModified@STL_TYPEINFO@@QEAAJH@Z
pub unsafe fn STL_TYPEINFO_SetModified(this: *mut STL_TYPEINFO, p0: i32) -> i32 {
    let address = crate::resolve(0x3c4c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECDefnTypeComp@@UEAAPEAXI@Z
pub unsafe fn CDefnTypeComp_vector_deleting_destructor(this: *mut CDefnTypeComp, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3c520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCDefnTypeComp@@UEAAPEAXI@Z
pub unsafe fn CDefnTypeComp_scalar_deleting_destructor(this: *mut CDefnTypeComp, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3c520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CDefnTypeComp@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CDefnTypeComp_Bind(this: *mut CDefnTypeComp, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3c570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CDefnTypeComp@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CDefnTypeComp_BindType(this: *mut CDefnTypeComp, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3c8c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CDefnTypeComp@@SAJPEAPEAV1@PEAVDEFN_TYPEBIND@@@Z
pub unsafe fn CDefnTypeComp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3cab8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CDefnTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDefnTypeComp_QueryInterface(this: *mut CDefnTypeComp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3cb30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDefnTypeComp@@UEAAKXZ
pub unsafe fn CDefnTypeComp_Release(this: *mut CDefnTypeComp) -> u32 {
    let address = crate::resolve(0x3cc70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNameToTable@GENPROJ_BINDNAME_TABLE@@QEAAJIIHH@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_AddNameToTable(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32, p1: u32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x3ccc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32, u32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?AddQgpbinddesc@GENPROJ_BINDNAME_TABLE@@IEAAXPEAUGENPROJ_BIND_DESC@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_AddQgpbinddesc(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3cd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocCaches@GENPROJ_BINDNAME_TABLE@@IEAAJII@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_AllocCaches(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x3ce2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeCaches@GENPROJ_BINDNAME_TABLE@@IEAAXXZ
pub unsafe fn GENPROJ_BINDNAME_TABLE_FreeCaches(this: *mut GENPROJ_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x3ced4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBucketOfHlnam@GENPROJ_BINDNAME_TABLE@@IEBAII@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_GetBucketOfHlnam(this: *const GENPROJ_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x3cf20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GENPROJ_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Hlnam@GENPROJ_BIND_DESC@@QEAAIXZ
pub unsafe fn GENPROJ_BIND_DESC_Hlnam(this: *mut GENPROJ_BIND_DESC) -> u32 {
    let address = crate::resolve(0x3cf58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BIND_DESC) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfHlnam@GENPROJ_BINDNAME_TABLE@@QEBAII@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_IndexOfHlnam(this: *const GENPROJ_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x3cf7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GENPROJ_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSHEAP_MGR@@PEAVNAMMGR@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_Init(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3cffc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_Read(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3d05c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseResources@GENPROJ_BINDNAME_TABLE@@QEAAXXZ
pub unsafe fn GENPROJ_BINDNAME_TABLE_ReleaseResources(this: *mut GENPROJ_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x3d138);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveNameFromTableOfIbucket@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_RemoveNameFromTableOfIbucket(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x3d1c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTableSize@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_SetTableSize(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x3d280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_Write(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3d408);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EDYN_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn DYN_TYPEBIND_vector_deleting_destructor(this: *mut DYN_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3d500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GDYN_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn DYN_TYPEBIND_scalar_deleting_destructor(this: *mut DYN_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3d500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@DYN_TYPEBIND@@UEAAXXZ
pub unsafe fn DYN_TYPEBIND_AddRef(this: *mut DYN_TYPEBIND) -> () {
    let address = crate::resolve(0x3d570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@VAR_DEFN@@QEBAGXZ
pub unsafe fn VAR_DEFN_GetImplTypeFlags(this: *const VAR_DEFN) -> u16 {
    let address = crate::resolve(0x3dc84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const VAR_DEFN) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@DYN_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z
pub unsafe fn DYN_TYPEBIND_GetTypeInfo(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HdefnOfIndex@DYN_BINDNAME_TABLE@@QEBAII@Z
pub unsafe fn DYN_BINDNAME_TABLE_HdefnOfIndex(this: *const DYN_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x3dcdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexFirstOfHlnam@DYN_BINDNAME_TABLE@@QEBAII@Z
pub unsafe fn DYN_BINDNAME_TABLE_IndexFirstOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x3dd08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexNextOfHlnam@DYN_BINDNAME_TABLE@@QEBAIII@Z
pub unsafe fn DYN_BINDNAME_TABLE_IndexNextOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x3dd3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryProtocol@DYN_TYPEBIND@@UEAAPEAXPEBG@Z
pub unsafe fn DYN_TYPEBIND_QueryProtocol(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3dd70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEBIND_Read(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ddbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@DYN_TYPEBIND@@UEAAXXZ
pub unsafe fn DYN_TYPEBIND_Release(this: *mut DYN_TYPEBIND) -> () {
    let address = crate::resolve(0x3df00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEBIND_Write(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3df14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadSz@STREAM@@QEAAJPEAPEAG@Z
pub unsafe fn STREAM_ReadSz(this: *mut STREAM, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e068);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STREAM, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@TYPE_DATA@@QEAAJIPEAUtagFUNCDESC@@PEAI@Z
pub unsafe fn TYPE_DATA_AddFuncDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e108);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@TYPE_DATA@@QEAAJIK@Z
pub unsafe fn TYPE_DATA_AddImplType(this: *mut TYPE_DATA, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x3e710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@TYPE_DATA@@QEAAJIPEAUtagVARDESC@@PEAI@Z
pub unsafe fn TYPE_DATA_AddVarDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e7fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocConstValOfVariant@TYPE_DATA@@AEAAJPEAUtagVARIANT@@I@Z
pub unsafe fn TYPE_DATA_AllocConstValOfVariant(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x3eb38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocTypeDefnOfTypeDesc@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@IPEAGHPEAH@Z
pub unsafe fn TYPE_DATA_AllocTypeDefnOfTypeDesc(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3edec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocTypeDescOfTypeDefn@TYPE_DATA@@QEAAJIHPEAUtagTYPEDESC@@@Z
pub unsafe fn TYPE_DATA_AllocTypeDescOfTypeDefn(this: *mut TYPE_DATA, p0: u32, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f24c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CArgsOpt@FUNC_TYPE_DEFN@@QEBAHXZ
pub unsafe fn FUNC_TYPE_DEFN_CArgsOpt(this: *const FUNC_TYPE_DEFN) -> i32 {
    let address = crate::resolve(0x3f4fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_TYPE_DEFN) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EquivTypeDefnsIgnoreByRef@@YAJPEAVTYPE_DATA@@HG0HGGPEAHH@Z
pub unsafe fn EquivTypeDefnsIgnoreByRef(p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: i32, p5: u16, p6: u16, p7: *mut ::core::ffi::c_void, p8: i32) -> i32 {
    let address = crate::resolve(0x3f524);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, i32, u16, u16, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@TYPE_DATA@@QEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn TYPE_DATA_GetDocumentation(this: *mut TYPE_DATA, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f6e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDynTypeBindOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAVDYN_TYPEBIND@@PEAI@Z
pub unsafe fn TYPE_DATA_GetDynTypeBindOfHvdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f884);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEncodedHelpContext@TYPE_DATA@@QEAAJKPEAG@Z
pub unsafe fn TYPE_DATA_GetEncodedHelpContext(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f944);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDefnForDoc@TYPE_DATA@@QEAAII@Z
pub unsafe fn TYPE_DATA_GetFuncDefnForDoc(this: *mut TYPE_DATA, p0: u32) -> u32 {
    let address = crate::resolve(0x3f9e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn TYPE_DATA_GetFuncDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fac4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDescOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn TYPE_DATA_GetFuncDescOfHfdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fb28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@TYPE_DATA@@QEAAJJPEAPEAGIPEAI@Z
pub unsafe fn TYPE_DATA_GetNames(this: *mut TYPE_DATA, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fe08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@TYPE_DATA@@QEAAJIPEAK@Z
pub unsafe fn TYPE_DATA_GetRefTypeOfImplType(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40008);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUITypeInfo@@PEAI@Z
pub unsafe fn TYPE_DATA_GetTypeInfoOfHvdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40094);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn TYPE_DATA_GetVarDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x401c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDescOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn TYPE_DATA_GetVarDescOfHvdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40228);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HchunkConstMbrVal@MBR_VAR_DEFN@@QEBAIXZ
pub unsafe fn MBR_VAR_DEFN_HchunkConstMbrVal(this: *const MBR_VAR_DEFN) -> u32 {
    let address = crate::resolve(0x40628);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const MBR_VAR_DEFN) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?HchunkOfString@TYPE_DATA@@AEAAJPEADPEAI@Z
pub unsafe fn TYPE_DATA_HchunkOfString(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4065c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HfdefnNextOfHlnam@TYPE_DATA@@QEAAIIIPEAW4tagINVOKEKIND@@@Z
pub unsafe fn TYPE_DATA_HfdefnNextOfHlnam(this: *mut TYPE_DATA, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x406b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HfdefnOfIndex@TYPE_DATA@@QEAAJIPEAI@Z
pub unsafe fn TYPE_DATA_HfdefnOfIndex(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x406f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HmvdefnOfIndex@TYPE_DATA@@AEAAII@Z
pub unsafe fn TYPE_DATA_HmvdefnOfIndex(this: *mut TYPE_DATA, p0: u32) -> u32 {
    let address = crate::resolve(0x4072c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HvdefnOfHlnam@TYPE_DATA@@QEAAII@Z
pub unsafe fn TYPE_DATA_HvdefnOfHlnam(this: *mut TYPE_DATA, p0: u32) -> u32 {
    let address = crate::resolve(0x4074c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsSub@FUNC_DEFN@@QEBAHXZ
pub unsafe fn FUNC_DEFN_IsSub(this: *const FUNC_DEFN) -> i32 {
    let address = crate::resolve(0x40780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_DEFN) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?PbConstVal@@YAPEAEPEAVTYPE_DATA@@PEAVVAR_DEFN@@@Z
pub unsafe fn PbConstVal(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x407b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QtdefnOfHvdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z
pub unsafe fn TYPE_DATA_QtdefnOfHvdefn(this: *const TYPE_DATA, p0: u32, p1: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x40804);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const TYPE_DATA, u32, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNamesOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAGI@Z
pub unsafe fn TYPE_DATA_SetFuncAndParamNamesOfHfdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x4083c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@TYPE_DATA@@QEAAJIPEAD@Z
pub unsafe fn TYPE_DATA_SetFuncDocString(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x409e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@TYPE_DATA@@QEAAJIK@Z
pub unsafe fn TYPE_DATA_SetFuncHelpContext(this: *mut TYPE_DATA, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x40a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDefnAlias@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn TYPE_DATA_SetTypeDefnAlias(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40ab8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@TYPE_DATA@@QEAAJIPEAD@Z
pub unsafe fn TYPE_DATA_SetVarDocString(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40b10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@TYPE_DATA@@QEAAJIK@Z
pub unsafe fn TYPE_DATA_SetVarHelpContext(this: *mut TYPE_DATA, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x40b7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@TYPE_DATA@@QEAAJIPEAD@Z
pub unsafe fn TYPE_DATA_SetVarName(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40be4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?StringOfHchunk@TYPE_DATA@@QEAAJIPEAPEAD@Z
pub unsafe fn TYPE_DATA_StringOfHchunk(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40c98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UHelpContextOfEncoding@TYPE_DATA@@QEAAKG@Z
pub unsafe fn TYPE_DATA_UHelpContextOfEncoding(this: *mut TYPE_DATA, p0: u16) -> u32 {
    let address = crate::resolve(0x40d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u16) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateADocString@TYPE_DATA@@QEAAJPEAVDOCSTR_MGR@@IPEAI@Z
pub unsafe fn TYPE_DATA_UpdateADocString(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40d4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateDocStrings@TYPE_DATA@@QEAAJXZ
pub unsafe fn TYPE_DATA_UpdateDocStrings(this: *mut TYPE_DATA) -> i32 {
    let address = crate::resolve(0x40de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1IMPMGR@@QEAA@XZ
pub unsafe fn IMPMGR_IMPMGR(this: *mut IMPMGR) -> () {
    let address = crate::resolve(0x411a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckRemainingDep@IMPMGR@@QEAAJPEAW4DEPEND_KIND@@@Z
pub unsafe fn IMPMGR_CheckRemainingDep(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41238);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHimptypeIfExists@IMPMGR@@QEAAIPEAUITypeInfo@@@Z
pub unsafe fn IMPMGR_GetHimptypeIfExists(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x414b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HimptypeAlloc@IMPMGR@@AEAAJPEAG@Z
pub unsafe fn IMPMGR_HimptypeAlloc(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HimptypeNext@IMPMGR@@QEBAII@Z
pub unsafe fn IMPMGR_HimptypeNext(this: *const IMPMGR, p0: u32) -> u32 {
    let address = crate::resolve(0x4166c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const IMPMGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@IMPMGR@@QEAAJPEAVSHEAP_MGR@@PEAVBLK_DESC@@1PEAVDYN_TYPEROOT@@@Z
pub unsafe fn IMPMGR_Init(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4168c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?NewEntry@IMPMGR@@AEAAJPEAPEAVUB_IMPTYPE@@PEAG@Z
pub unsafe fn IMPMGR_NewEntry(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4171c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@IMPMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn IMPMGR_Read(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterDeclRefDep@IMPMGR@@QEAAJPEAUITypeInfo@@@Z
pub unsafe fn IMPMGR_RegisterDeclRefDep(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x418d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleasePtinfo@IMPMGR@@AEAAXI@Z
pub unsafe fn IMPMGR_ReleasePtinfo(this: *mut IMPMGR, p0: u32) -> () {
    let address = crate::resolve(0x41944);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveInternalRefs@IMPMGR@@QEAAXXZ
pub unsafe fn IMPMGR_RemoveInternalRefs(this: *mut IMPMGR) -> () {
    let address = crate::resolve(0x419d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPtinfo@IMPMGR@@AEAAJIPEAUITypeInfo@@H@Z
pub unsafe fn IMPMGR_SetPtinfo(this: *mut IMPMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x41a2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@IMPMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn IMPMGR_Write(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteLayoutEntries@IMPMGR@@QEAAJPEAVSTREAM@@H@Z
pub unsafe fn IMPMGR_WriteLayoutEntries(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x41c54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryProtocol@DEFN_TYPEBIND@@UEAAPEAXPEBG@Z
pub unsafe fn DEFN_TYPEBIND_QueryProtocol(this: *mut DEFN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x41cf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DYN_TYPEMEMBERS@@QEAA@XZ
pub unsafe fn DYN_TYPEMEMBERS_DYN_TYPEMEMBERS() -> () {
    let address = crate::resolve(0x41d44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DYN_TYPEMEMBERS@@IEAA@XZ
pub unsafe fn DYN_TYPEMEMBERS_DYN_TYPEMEMBERS_2(this: *mut DYN_TYPEMEMBERS) -> () {
    let address = crate::resolve(0x41e54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1PROPERTY_NODE@@QEAA@XZ
pub unsafe fn PROPERTY_NODE_PROPERTY_NODE(this: *mut PROPERTY_NODE) -> () {
    let address = crate::resolve(0x41eac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut PROPERTY_NODE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@DYN_TYPEMEMBERS@@UEAAXXZ
pub unsafe fn DYN_TYPEMEMBERS_AddRef(this: *mut DYN_TYPEMEMBERS) -> () {
    let address = crate::resolve(0x41ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocHmembers@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_AllocHmembers(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x41f58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildBindNameTable@DYN_TYPEMEMBERS@@QEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_BuildBindNameTable(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x42280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildNameCache@DYN_TYPEMEMBERS@@QEAAJI@Z
pub unsafe fn DYN_TYPEMEMBERS_BuildNameCache(this: *mut DYN_TYPEMEMBERS, p0: u32) -> i32 {
    let address = crate::resolve(0x42374);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?GenerateOverrides@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_GenerateOverrides(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x425ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSize@DYN_TYPEMEMBERS@@UEAAIXZ
pub unsafe fn DYN_TYPEMEMBERS_GetSize(this: *mut DYN_TYPEMEMBERS) -> u32 {
    let address = crate::resolve(0x426b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSizeAlignmentOfHtdefnUdt@DYN_TYPEMEMBERS@@QEAAJIPEAI0@Z
pub unsafe fn DYN_TYPEMEMBERS_GetSizeAlignmentOfHtdefnUdt(this: *mut DYN_TYPEMEMBERS, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42ad4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@DYN_TYPEMEMBERS@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
pub unsafe fn DYN_TYPEMEMBERS_Init(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42ba4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsHresultSub@FUNC_DEFN@@QEBAHXZ
pub unsafe fn FUNC_DEFN_IsHresultSub(this: *const FUNC_DEFN) -> i32 {
    let address = crate::resolve(0x42ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_DEFN) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Layout@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_Layout(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x42ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayoutMembers@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_LayoutMembers(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x42f98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeLaidOut@DYN_TYPEMEMBERS@@UEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_MakeLaidOut(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x43290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PnodeOfHlnam@PROPERTY_NODE@@QEAAPEAU1@I@Z
pub unsafe fn PROPERTY_NODE_PnodeOfHlnam(this: *mut PROPERTY_NODE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x432e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut PROPERTY_NODE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEMEMBERS_Read(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@DYN_TYPEMEMBERS@@UEAAXXZ
pub unsafe fn DYN_TYPEMEMBERS_Release(this: *mut DYN_TYPEMEMBERS) -> () {
    let address = crate::resolve(0x43380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateBinderOptimization@DYN_TYPEMEMBERS@@IEAAJIIH@Z
pub unsafe fn DYN_TYPEMEMBERS_UpdateBinderOptimization(this: *mut DYN_TYPEMEMBERS, p0: u32, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x43398);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, u32, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateNameCacheOfBaseClass@DYN_TYPEMEMBERS@@IEAAJPEAUITypeInfo@@I@Z
pub unsafe fn DYN_TYPEMEMBERS_UpdateNameCacheOfBaseClass(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x43544);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VerifyProperties@@YAJPEAVDYN_TYPEROOT@@PEAUPROPERTY_NODE@@@Z
pub unsafe fn VerifyProperties(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43958);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEMEMBERS_Write(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43f48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocArrayDescriptor@TYPE_DATA@@AEAAJIPEAG@Z
pub unsafe fn TYPE_DATA_AllocArrayDescriptor(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43fc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z
pub unsafe fn TYPE_DATA_AllocFuncDefn(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x44054);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocMbrVarDefn@TYPE_DATA@@AEAAJPEAGI@Z
pub unsafe fn TYPE_DATA_AllocMbrVarDefn(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x440f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocTypeDefn@TYPE_DATA@@AEAAJIQEAW4TYPEDESCKIND@@PEAG@Z
pub unsafe fn TYPE_DATA_AllocTypeDefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4418c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocVardefnPredeclared@TYPE_DATA@@QEAAJXZ
pub unsafe fn TYPE_DATA_AllocVardefnPredeclared(this: *mut TYPE_DATA) -> i32 {
    let address = crate::resolve(0x44208);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocVirtualFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z
pub unsafe fn TYPE_DATA_AllocVirtualFuncDefn(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x443d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AppendMbrVarDefn@TYPE_DATA@@AEAAXI@Z
pub unsafe fn TYPE_DATA_AppendMbrVarDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x44478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DefnSize@TYPE_DEFN@@QEAAIXZ
pub unsafe fn TYPE_DEFN_DefnSize(this: *mut TYPE_DEFN) -> u32 {
    let address = crate::resolve(0x444f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DEFN) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeArrayDescriptor@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeArrayDescriptor(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x44550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeFuncDefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeFuncDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x4458c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeMbrVarDefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeMbrVarDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x44710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeTypeDefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeTypeDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x447fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeTypeDefnResources@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeTypeDefnResources(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x44844);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HdefnOfHmember@TYPE_DATA@@QEAAIKPEAI@Z
pub unsafe fn TYPE_DATA_HdefnOfHmember(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x448d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HfdefnOfHmember@TYPE_DATA@@QEBAIKI@Z
pub unsafe fn TYPE_DATA_HfdefnOfHmember(this: *const TYPE_DATA, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x44944);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const TYPE_DATA, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@TYPE_DATA@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
pub unsafe fn TYPE_DATA_Init(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x449a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn TYPE_DATA_Read(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44a38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseDllentrydefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_ReleaseDllentrydefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x44c28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SizeofConstVal@TYPE_DATA@@QEAAIPEAVVAR_DEFN@@I@Z
pub unsafe fn TYPE_DATA_SizeofConstVal(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x44cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn TYPE_DATA_Write(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44d28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocDllentrydefn@ENTRYMGR@@AEAAJPEAIIH@Z
pub unsafe fn ENTRYMGR_AllocDllentrydefn(this: *mut ENTRYMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x44f8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, *mut ::core::ffi::c_void, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DllEntryNameOfHchunk@ENTRYMGR@@QEAAJIPEADI@Z
pub unsafe fn ENTRYMGR_DllEntryNameOfHchunk(this: *mut ENTRYMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x45014);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAddressOfDllentry@ENTRYMGR@@QEAAJIPEAPEAX@Z
pub unsafe fn ENTRYMGR_GetAddressOfDllentry(this: *mut ENTRYMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4505c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn ENTRYMGR_Read(this: *mut ENTRYMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45254);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn ENTRYMGR_Write(this: *mut ENTRYMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4530c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@GEN_DTINFO@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn GEN_DTINFO_GetIDsOfNames(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x453b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetInvokeArgs@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z
pub unsafe fn GEN_DTINFO_GetInvokeArgs(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: i32) -> i32 {
    let address = crate::resolve(0x45880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@GEN_DTINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn GEN_DTINFO_Invoke(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?VariantVtOfHtdefn@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@HPEAGPEAU_GUID@@PEAPEAUIRecordInfo@@1@Z
pub unsafe fn GEN_DTINFO_VariantVtOfHtdefn(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4689c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EDYN_BINDNAME_TABLE@@UEAAPEAXI@Z
pub unsafe fn DYN_BINDNAME_TABLE_vector_deleting_destructor(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x46920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GDYN_BINDNAME_TABLE@@UEAAPEAXI@Z
pub unsafe fn DYN_BINDNAME_TABLE_scalar_deleting_destructor(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x46920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddHdefn@DYN_BINDNAME_TABLE@@QEAAXI@Z
pub unsafe fn DYN_BINDNAME_TABLE_AddHdefn(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> () {
    let address = crate::resolve(0x46954);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindIndexOfHlnam@DYN_BINDNAME_TABLE@@IEBAIII@Z
pub unsafe fn DYN_BINDNAME_TABLE_FindIndexOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x469bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBucketOfHlnam@DYN_BINDNAME_TABLE@@IEBAII@Z
pub unsafe fn DYN_BINDNAME_TABLE_GetBucketOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x46a24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_BINDNAME_TABLE_Read(this: *mut DYN_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46a5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTable@DYN_BINDNAME_TABLE@@QEAAXXZ
pub unsafe fn DYN_BINDNAME_TABLE_ReleaseTable(this: *mut DYN_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x46acc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTableSize@DYN_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn DYN_BINDNAME_TABLE_SetTableSize(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x46b04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?TraverseDefnList@DYN_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn DYN_BINDNAME_TABLE_TraverseDefnList(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x46b98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_BINDNAME_TABLE_Write(this: *mut DYN_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46d2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ConstDataFromVariant@CTypeLib2@@QEAAJPEAUtagVARIANT@@PEATHCONST@@@Z
pub unsafe fn CTypeLib2_ConstDataFromVariant(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4716c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetItemCustomData@CTypeLib2@@QEAAJKPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeLib2_GetItemCustomData(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x474b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadTypeDescrs@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadTypeDescrs(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x478c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetItemCustomData@CTypeLib2@@QEAAJAEBU_GUID@@PEAUtagVARIANT@@PEAK@Z
pub unsafe fn CTypeLib2_SetItemCustomData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?TypeDescrFromTYPEDESC@CTypeInfo2@@QEAAJPEAUtagTYPEDESC@@PEATHTYPE@@PEAG@Z
pub unsafe fn CTypeInfo2_TypeDescrFromTYPEDESC(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47a18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeWriteable@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_MakeWriteable(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x4808c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadGuids@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadGuids(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x482ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadInfoRefs@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadInfoRefs(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x482e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unload@ElemInfoTable@@QEAAXXZ
pub unsafe fn ElemInfoTable_Unload(this: *mut ElemInfoTable) -> () {
    let address = crate::resolve(0x48314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteBytes@CTypeLib2@@QEAAJPEAXK@Z
pub unsafe fn CTypeLib2_WriteBytes(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x48374);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteLibHeader@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_WriteLibHeader(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x483d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteSeek@CTypeLib2@@QEAAJK@Z
pub unsafe fn CTypeLib2_WriteSeek(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x48874);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseOutParamResources@@YAJPEAUtagVARIANT@@@Z
pub unsafe fn ReleaseOutParamResources(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x488d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddChunkToFreeList@HEAP@@AEAAXKK@Z
pub unsafe fn HEAP_AddChunkToFreeList(this: *mut HEAP, p0: u32, p1: u32) -> () {
    let address = crate::resolve(0x4899c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Map64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
pub unsafe fn HEAP_Map64To32(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x48ae8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Realloc@HEAP@@QEAAJK@Z
pub unsafe fn HEAP_Realloc(this: *mut HEAP, p0: u32) -> i32 {
    let address = crate::resolve(0x49294);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Trim@HEAP@@AEAAJPEAK@Z
pub unsafe fn HEAP_Trim(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x492d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Trim@HEAP@@AEAAJXZ
pub unsafe fn HEAP_Trim_2(this: *mut HEAP) -> i32 {
    let address = crate::resolve(0x49394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UnMap64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
pub unsafe fn HEAP_UnMap64To32(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x493c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_WriteHeader(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49944);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_WriteHeap(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@CTypeInfo2@@UEAAJIPEAUtagFUNCDESC@@@Z
pub unsafe fn CTypeInfo2_AddFuncDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x499c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_AddImplType(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x49f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddRefTypeInfo@CTypeInfo2@@UEAAJPEAUITypeInfo@@PEAK@Z
pub unsafe fn CTypeInfo2_AddRefTypeInfo(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@CTypeInfo2@@UEAAJIPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_AddVarDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddressOfModuleFunc@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAUtagFuncDescr@@PEAPEAX@Z
pub unsafe fn CTypeInfo2_AddressOfModuleFunc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a6d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocVardescPredeclared@CTypeInfo2@@QEAAJPEAPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_AllocVardescPredeclared(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a9e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CTypeInfo2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeInfo2_Bind(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4aa70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindHname@CTypeInfo2@@QEAAJPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeInfo2_BindHname(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u16, p4: i32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ab00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, u32, u16, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?BindHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@HPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeInfo2_BindHnameBase(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: u32, p4: u32, p5: u16, p6: i32, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ae68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32, u32, u16, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CTypeInfo2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CTypeInfo2_BindType(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CTypeInfo2@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CTypeInfo2_CreateInstance(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DefineFuncAsDllEntry@CTypeInfo2@@UEAAJIPEAG0@Z
pub unsafe fn CTypeInfo2_DefineFuncAsDllEntry(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteFuncDesc@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_DeleteFuncDesc(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x4b380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteImplType@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_DeleteImplType(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x4b4a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteVarDesc@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_DeleteVarDesc(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x4b590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteVarDescByMemId@CTypeInfo2@@UEAAJJ@Z
pub unsafe fn CTypeInfo2_DeleteVarDescByMemId(this: *mut CTypeInfo2, p0: i32) -> i32 {
    let address = crate::resolve(0x4b620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureInfoBasesReadable@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_EnsureInfoBasesReadable(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x4b66c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureStringsReadable@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_EnsureStringsReadable(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x4b688);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CTypeInfo2@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllCustData(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b6b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllFuncCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllFuncCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllImplTypeCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllImplTypeCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllParamCustData@CTypeInfo2@@UEAAJIIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllParamCustData(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllVarCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllVarCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CTypeInfo2@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn CTypeInfo2_GetContainingTypeLib(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetCustData(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CTypeInfo2@@UEAAJJKPEAPEAGPEAK0@Z
pub unsafe fn CTypeInfo2_GetDocumentation2(this: *mut CTypeInfo2, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4baa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetFuncCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4bd10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustDataInternal@CTypeInfo2@@QEAAJIKIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetFuncCustDataInternal(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4bd50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetImplTypeCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4bf70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetImplTypeCustDataInternal(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4bfa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CTypeInfo2@@UEAAJIPEAH@Z
pub unsafe fn CTypeInfo2_GetImplTypeFlags(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetParamCustData(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CTypeInfo2@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CTypeInfo2_GetTypeComp(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFlags@CTypeInfo2@@UEAAJPEAK@Z
pub unsafe fn CTypeInfo2_GetTypeFlags(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c1c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeKind@CTypeInfo2@@UEAAJPEAW4tagTYPEKIND@@@Z
pub unsafe fn CTypeInfo2_GetTypeKind(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c1f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetVarCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetVarCustDataInternal(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemId@CTypeInfo2@@UEAAJJPEAI@Z
pub unsafe fn CTypeInfo2_GetVarIndexOfMemId(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invalidate@CTypeInfo2@@UEAAJXZ
pub unsafe fn CTypeInfo2_Invalidate(this: *mut CTypeInfo2) -> i32 {
    let address = crate::resolve(0x4c380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsNameHname@CTypeInfo2@@QEAAJPEAGKKHPEAPEAUNameEntry@@PEAJ@Z
pub unsafe fn CTypeInfo2_IsNameHname(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: i32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c3c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, u32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?LayOut@CTypeInfo2@@UEAAJXZ
pub unsafe fn CTypeInfo2_LayOut(this: *mut CTypeInfo2) -> i32 {
    let address = crate::resolve(0x4c5b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupFuncDescr@ElemInfoTable@@QEAAJIPEAK@Z
pub unsafe fn ElemInfoTable_LookupFuncDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c5cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAlignment@CTypeInfo2@@UEAAJG@Z
pub unsafe fn CTypeInfo2_SetAlignment(this: *mut CTypeInfo2, p0: u16) -> i32 {
    let address = crate::resolve(0x4c600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetCustData(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c6d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@CTypeInfo2@@UEAAJPEAG@Z
pub unsafe fn CTypeInfo2_SetDocString(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNames@CTypeInfo2@@UEAAJIPEAPEAGI@Z
pub unsafe fn CTypeInfo2_SetFuncAndParamNames(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x4c800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetFuncCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ca40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetFuncDocString(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4cb70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetFuncHelpContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4cc90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpStringContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetFuncHelpStringContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4cda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@CTypeInfo2@@UEAAJAEBU_GUID@@@Z
pub unsafe fn CTypeInfo2_SetGuid(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ceb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@CTypeInfo2@@UEAAJK@Z
pub unsafe fn CTypeInfo2_SetHelpContext(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x4cfc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpStringContext@CTypeInfo2@@UEAAJK@Z
pub unsafe fn CTypeInfo2_SetHelpStringContext(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x4d040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetImplTypeCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d0c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeFlags@CTypeInfo2@@UEAAJIH@Z
pub unsafe fn CTypeInfo2_SetImplTypeFlags(this: *mut CTypeInfo2, p0: u32, p1: i32) -> i32 {
    let address = crate::resolve(0x4d1b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetName@CTypeInfo2@@UEAAJPEAG@Z
pub unsafe fn CTypeInfo2_SetName(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetParamCustData(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDescAlias@CTypeInfo2@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn CTypeInfo2_SetTypeDescAlias(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d4e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeFlags@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_SetTypeFlags(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x4d5b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeInfoName@CTypeInfo2@@QEAAXPEAVInfoDef@@KPEAUNameEntry@@@Z
pub unsafe fn CTypeInfo2_SetTypeInfoName(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4d72c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetVarCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetVarDocString(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetVarHelpContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4d950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpStringContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetVarHelpStringContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4da20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetVarName(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4daf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@CTypeInfo2@@UEAAJGG@Z
pub unsafe fn CTypeInfo2_SetVersion(this: *mut CTypeInfo2, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x4dc10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateInfoDefOfName@CTypeInfo2@@QEAAXK@Z
pub unsafe fn CTypeInfo2_UpdateInfoDefOfName(this: *mut CTypeInfo2, p0: u32) -> () {
    let address = crate::resolve(0x4dcd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CTypeLib2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeLib2_Bind(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4dd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CTypeLib2_BindType(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteTypeInfo@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_DeleteTypeInfo(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e5d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindAllNamesSlowly@CTypeLib2@@QEAAJPEAGKKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn CTypeLib2_FindAllNamesSlowly(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e78c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn CTypeLib2_FindName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CTypeLib2@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeLib2_GetAllCustData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ebd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeLib2_GetCustData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ec10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CTypeLib2@@UEAAJHKPEAPEAGPEAK0@Z
pub unsafe fn CTypeLib2_GetDocumentation2(this: *mut CTypeLib2, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ec50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2Helper@CTypeLib2@@QEAAJKKKKPEAPEAGPEAK0@Z
pub unsafe fn CTypeLib2_GetDocumentation2Helper(this: *mut CTypeLib2, p0: u32, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ed00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CTypeLib2@@UEAAJHPEAPEAG0PEAK0@Z
pub unsafe fn CTypeLib2_GetDocumentation(this: *mut CTypeLib2, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f0b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHelpFile@CTypeLib2@@QEAAJKPEAPEAG@Z
pub unsafe fn CTypeLib2_GetHelpFile(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f2a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibStatistics@CTypeLib2@@UEAAJPEAK0@Z
pub unsafe fn CTypeLib2_GetLibStatistics(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CTypeLib2@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CTypeLib2_GetTypeComp(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@CTypeLib2@@UEAAJPEAGKPEAH@Z
pub unsafe fn CTypeLib2_IsName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CTypeLib2_QueryInterface(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseDesc@@YAXPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn ReleaseDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4f798);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveAllChanges@CTypeLib2@@UEAAJXZ
pub unsafe fn CTypeLib2_SaveAllChanges(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x4f7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAFileName@CTypeLib2@@QEAAJPEAGI@Z
pub unsafe fn CTypeLib2_SetAFileName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x4fd34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeLib2_SetCustData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fe00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetDocString(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fe20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@CTypeLib2@@UEAAJAEBU_GUID@@@Z
pub unsafe fn CTypeLib2_SetGuid(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fe50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpFileName@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetHelpFileName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpStringDll@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetHelpStringDll(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLcid@CTypeLib2@@UEAAJK@Z
pub unsafe fn CTypeLib2_SetLcid(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x4fee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLibFlags@CTypeLib2@@UEAAJI@Z
pub unsafe fn CTypeLib2_SetLibFlags(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x4ff60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetName@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ff80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@CTypeLib2@@UEAAJGG@Z
pub unsafe fn CTypeLib2_SetVersion(this: *mut CTypeLib2, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x4ffc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateNameBindingInfo@CTypeLib2@@QEAAXKPEAUNameEntry@@@Z
pub unsafe fn CTypeLib2_UpdateNameBindingInfo(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x50040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@KPEAK@Z
pub unsafe fn CTypeLib2_AllocGuidEntry(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x500f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrOfHstring@CTypeLib2@@QEAAJKPEAPEAG@Z
pub unsafe fn CTypeLib2_BstrOfHstring(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50228);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInfoRef@CTypeLib2@@QEAAJPEAUITypeLib@@PEAUITypeInfo@@IPEAK@Z
pub unsafe fn CTypeLib2_CreateInfoRef(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteMemberName@CTypeLib2@@QEAAXK@Z
pub unsafe fn CTypeLib2_DeleteMemberName(this: *mut CTypeLib2, p0: u32) -> () {
    let address = crate::resolve(0x506d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPtlibStdole2@CTypeLib2@@QEAAJPEAPEAUITypeLib@@@Z
pub unsafe fn CTypeLib2_GetPtlibStdole2(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50708);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfBucket@CTypeLib2@@AEBAKPEADII@Z
pub unsafe fn CTypeLib2_HnameOfBucket(this: *const CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> u32 {
    let address = crate::resolve(0x5078c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CTypeLib2, *mut ::core::ffi::c_void, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrAIfExists@CTypeLib2@@QEBAKPEADPEAI1@Z
pub unsafe fn CTypeLib2_HnameOfStrAIfExists(this: *const CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x50834);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrAIfExistsWithHashVal@CTypeLib2@@QEAAKPEADKPEAI@Z
pub unsafe fn CTypeLib2_HnameOfStrAIfExistsWithHashVal(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x508d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrW@CTypeLib2@@QEAAJPEAGPEAK@Z
pub unsafe fn CTypeLib2_HnameOfStrW(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrWIfExists@CTypeLib2@@QEAAJPEAGKPEAK@Z
pub unsafe fn CTypeLib2_HnameOfStrWIfExists(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50ae8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HstringOfStr@CTypeLib2@@QEAAJPEAGPEAK@Z
pub unsafe fn CTypeLib2_HstringOfStr(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InitGuidTable@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_InitGuidTable(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x50cf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InitNameTable@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_InitNameTable(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x50d7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadNames@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadNames(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x50e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddElemDescr@ElemInfoTable@@QEAAJIGPEAK@Z
pub unsafe fn ElemInfoTable_AddElemDescr(this: *mut ElemInfoTable, p0: u32, p1: u16, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50ea8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDescr@ElemInfoTable@@QEAAJIGHPEAK@Z
pub unsafe fn ElemInfoTable_AddFuncDescr(this: *mut ElemInfoTable, p0: u32, p1: u16, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50fc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u16, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDescr@ElemInfoTable@@QEAAJIPEAK@Z
pub unsafe fn ElemInfoTable_AddVarDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51124);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AdjustElemDescrs@ElemInfoTable@@QEAAXKIH@Z
pub unsafe fn ElemInfoTable_AdjustElemDescrs(this: *mut ElemInfoTable, p0: u32, p1: u32, p2: i32) -> () {
    let address = crate::resolve(0x511a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteAllNames@ElemInfoTable@@QEAAXPEAVCTypeLib2@@@Z
pub unsafe fn ElemInfoTable_DeleteAllNames(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5144c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteElemDescr@ElemInfoTable@@QEAAXPEAVCTypeLib2@@I@Z
pub unsafe fn ElemInfoTable_DeleteElemDescr(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x514d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteFuncDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z
pub unsafe fn ElemInfoTable_DeleteFuncDescr(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x51574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteVarDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z
pub unsafe fn ElemInfoTable_DeleteVarDescr(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x51600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ExpandFuncDescr@ElemInfoTable@@QEAAJKPEAPEAUtagFuncDescr@@@Z
pub unsafe fn ElemInfoTable_ExpandFuncDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ExpandVarDescr@ElemInfoTable@@QEAAJKPEAPEAUtagVarDescr@@@Z
pub unsafe fn ElemInfoTable_ExpandVarDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x517ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncIndexOfElemInvkind@ElemInfoTable@@QEAAJIIHPEAI@Z
pub unsafe fn ElemInfoTable_GetFuncIndexOfElemInvkind(this: *mut ElemInfoTable, p0: u32, p1: u32, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x518c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncIndexOfMemidInvkind@ElemInfoTable@@QEAAJJIPEAI@Z
pub unsafe fn ElemInfoTable_GetFuncIndexOfMemidInvkind(this: *mut ElemInfoTable, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x519b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, i32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemid@ElemInfoTable@@QEAAJJPEAI@Z
pub unsafe fn ElemInfoTable_GetVarIndexOfMemid(this: *mut ElemInfoTable, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51a0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@ElemInfoTable32Bit@@QEAAJPEAVCTypeLib2@@PEAVElemInfoTable@@@Z
pub unsafe fn ElemInfoTable32Bit_Write(this: *mut ElemInfoTable32Bit, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable32Bit, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBstr@@YAJAEAPEAG0PEAUtagVARIANT@@@Z
pub unsafe fn GetBstr(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Div128By96@@YAKPEAK0@Z
pub unsafe fn Div128By96(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x564f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FullDiv64By32@@YAKPEA_KK@Z
pub unsafe fn FullDiv64By32(p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x566d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScaleResult@@YAHPEAKHH@Z
pub unsafe fn ScaleResult(p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x56750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SearchScale@@YAHKKH@Z
pub unsafe fn SearchScale(p0: u32, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x56964);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?BRECORD_GetCbRec@@YAXPEAKPEAE0@Z
pub unsafe fn BRECORD_GetCbRec(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x57400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?nls_number_to_bstr@@YAJKKPEAGPEAPEAGH@Z
pub unsafe fn nls_number_to_bstr(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x58838);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocInvokeArgs@CDispTypeInfo@@AEAAJIPEAPEAUtagINVOKEARGS@@@Z
pub unsafe fn CDispTypeInfo_AllocInvokeArgs(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a8ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CDispTypeInfo@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn CDispTypeInfo_GetDocumentation(this: *mut CDispTypeInfo, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5aa80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn CDispTypeInfo_GetFuncDesc(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5aaf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CDispTypeInfo@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn CDispTypeInfo_GetIDsOfNames(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ac90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetInvokeArgs@CDispTypeInfo@@AEAAJPEAUtagMETHODDATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagINVOKEARGS@@PEAI@Z
pub unsafe fn CDispTypeInfo_GetInvokeArgs(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5add4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CDispTypeInfo@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn CDispTypeInfo_GetNames(this: *mut CDispTypeInfo, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CDispTypeInfo@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CDispTypeInfo_GetRefTypeInfo(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CDispTypeInfo@@UEAAJIPEAK@Z
pub unsafe fn CDispTypeInfo_GetRefTypeOfImplType(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CDispTypeInfo@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn CDispTypeInfo_GetTypeAttr(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CDispTypeInfo@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CDispTypeInfo_Invoke(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?PmdataOfDispid@CDispTypeInfo@@AEAAJJGPEAPEAUtagMETHODDATA@@@Z
pub unsafe fn CDispTypeInfo_PmdataOfDispid(this: *mut CDispTypeInfo, p0: i32, p1: u16, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b4c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CDispTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDispTypeInfo_QueryInterface(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDispTypeInfo@@UEAAKXZ
pub unsafe fn CDispTypeInfo_Release(this: *mut CDispTypeInfo) -> u32 {
    let address = crate::resolve(0x5b560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@CDispTypeInfo@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn CDispTypeInfo_ReleaseFuncDesc(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5b590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseInvokeArgs@CDispTypeInfo@@AEAAXPEAUtagINVOKEARGS@@@Z
pub unsafe fn CDispTypeInfo_ReleaseInvokeArgs(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5b5c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@CDispTypeInfo@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn CDispTypeInfo_ReleaseTypeAttr(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5b650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?StrICmp@CDispTypeInfo@@QEAAHPEAGH0H@Z
pub unsafe fn CDispTypeInfo_StrICmp(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x5b664);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStdDisp@@UEAAKXZ
pub unsafe fn CStdDisp_AddRef(this: *mut CStdDisp) -> u32 {
    let address = crate::resolve(0x5b740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStdDisp@@SAJPEAUIUnknown@@PEAXPEAUITypeInfo@@PEAPEAU2@@Z
pub unsafe fn CStdDisp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b758);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z
pub unsafe fn CStdDisp_GetIDsOfNames(this: *mut CStdDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CStdDisp@@UEAAJIKPEAPEAUITypeInfo@@@Z
pub unsafe fn CStdDisp_GetTypeInfo(this: *mut CStdDisp, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CStdDisp@@UEAAJPEAI@Z
pub unsafe fn CStdDisp_GetTypeInfoCount(this: *mut CStdDisp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b8d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStdDisp@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CStdDisp_Invoke(this: *mut CStdDisp, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: u16, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b8f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, i32, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStdDisp_QueryInterface(this: *mut CStdDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStdDispUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStdDispUnkImpl_QueryInterface(this: *mut CStdDispUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDispUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStdDisp@@UEAAKXZ
pub unsafe fn CStdDisp_Release(this: *mut CStdDisp) -> u32 {
    let address = crate::resolve(0x5ba10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStdDispUnkImpl@@UEAAKXZ
pub unsafe fn CStdDispUnkImpl_Release(this: *mut CStdDispUnkImpl) -> u32 {
    let address = crate::resolve(0x5ba30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDispUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@COleAutomationPSFactory@@SAPEAUIPSFactoryBuffer@@XZ
pub unsafe fn COleAutomationPSFactory_Create() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5bb60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxy@COleAutomationPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z
pub unsafe fn COleAutomationPSFactory_CreateProxy(this: *mut COleAutomationPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5bba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStub@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn COleAutomationPSFactory_CreateStub(this: *mut COleAutomationPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5be40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn COleAutomationPSFactory_QueryInterface(this: *mut COleAutomationPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5c090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@COleAutomationPSFactory@@UEAAKXZ
pub unsafe fn COleAutomationPSFactory_Release(this: *mut COleAutomationPSFactory) -> u32 {
    let address = crate::resolve(0x5c0f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CRecordInfo@@QEAA@XZ
pub unsafe fn CRecordInfo_CRecordInfo() -> () {
    let address = crate::resolve(0x5cffc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CRecordInfo@@QEAA@XZ
pub unsafe fn CRecordInfo_CRecordInfo_2(this: *mut CRecordInfo) -> () {
    let address = crate::resolve(0x5d0a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCRecordInfo@@QEAAPEAXI@Z
pub unsafe fn CRecordInfo_scalar_deleting_destructor(this: *mut CRecordInfo, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5d148);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ActualSize@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAKPEAG@Z
pub unsafe fn CRecordInfo_ActualSize(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5d180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CRecordInfo@@UEAAKXZ
pub unsafe fn CRecordInfo_AddRef(this: *mut CRecordInfo) -> u32 {
    let address = crate::resolve(0x5d320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CanPack@?$LinearCookieSegManager@$0BN@@@AEAAHAEAK0@Z
pub unsafe fn LinearCookieSegManager_29_CanPack(this: *mut LinearCookieSegManager_29, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5d8b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CopyTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAVCRecordInfo@@1H@Z
pub unsafe fn CopyTypeDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x5d908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CStubRecordInfoCF@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfoCF_CreateInstance(this: *mut CStubRecordInfoCF, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5db70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DispUDT@@YAHPEAUITypeInfo@@@Z
pub unsafe fn DispUDT(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5db9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FieldClear@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK@Z
pub unsafe fn CRecordInfo_FieldClear(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x5dd70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FieldCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK1@Z
pub unsafe fn CRecordInfo_FieldCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5df70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Free@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_Free(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetField@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_GetField(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e2c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFieldNames@CRecordInfo@@UEAAJPEAKPEAPEAG@Z
pub unsafe fn CRecordInfo_GetFieldNames(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFieldNoCopy@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@PEAPEAX@Z
pub unsafe fn CRecordInfo_GetFieldNoCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGuid@CRecordInfo@@UEAAJPEAU_GUID@@@Z
pub unsafe fn CRecordInfo_GetGuid(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHRefOfRecordInfo@CRecordInfo@@UEAAJPEAUIRecordInfo@@PEAK@Z
pub unsafe fn CRecordInfo_GetHRefOfRecordInfo(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetName@CRecordInfo@@UEAAJPEAPEAG@Z
pub unsafe fn CRecordInfo_GetName(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e5d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefRecordInfo@CRecordInfo@@UEAAJKPEAPEAUIRecordInfo@@@Z
pub unsafe fn CRecordInfo_GetRefRecordInfo(this: *mut CRecordInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRpcTypeMarshal@@YAJPEAUITypeInfo@@PEAPEAUITypeMarshal@@@Z
pub unsafe fn GetRpcTypeMarshal(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e694);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSize@CRecordInfo@@UEAAJPEAK@Z
pub unsafe fn CRecordInfo_GetSize(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CRecordInfo@@UEAAJPEAPEAUITypeInfo@@@Z
pub unsafe fn CRecordInfo_GetTypeInfo(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?GrowByChunk@?$LinearCookieSegManager@$0BN@@@AEAAHXZ
pub unsafe fn LinearCookieSegManager_29_GrowByChunk(this: *mut LinearCookieSegManager_29) -> i32 {
    let address = crate::resolve(0x5e780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?GrowByOne@?$LinearCookieSegManager@$0BN@@@AEAAHXZ
pub unsafe fn LinearCookieSegManager_29_GrowByOne(this: *mut LinearCookieSegManager_29) -> i32 {
    let address = crate::resolve(0x5e850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfField@CRecordInfo@@UEAAJPEBGPEAK@Z
pub unsafe fn CRecordInfo_IndexOfField(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5e8c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsEnum@@YAHPEAUITypeInfo@@K@Z
pub unsafe fn IsEnum(p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x5ebb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMatchingType@CRecordInfo@@UEAAHPEAUIRecordInfo@@@Z
pub unsafe fn CRecordInfo_IsMatchingType(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ec50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsTrusted@CRecordInfo@@SAHPEAUIRecordInfo@@@Z
pub unsafe fn CRecordInfo_IsTrusted(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ecb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Lookup@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z
pub unsafe fn HashTable_Lookup(this: *mut HashTable, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5ed38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HashTable, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_MakeVar(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ee20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAPEAUtagSAFEARRAY@@PEAXKPEAUtagVARIANT@@PEAPEAX@Z
pub unsafe fn CRecordInfo_MakeVarNoCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5f4a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?Marshal@CRecordInfo@@UEAAJPEAXK0KPEAEPEAK@Z
pub unsafe fn CRecordInfo_Marshal(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5f8d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?MarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z
pub unsafe fn CRecordInfo_MarshalInterface(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let address = crate::resolve(0x5f9a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?PutField@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_PutField(this: *mut CRecordInfo, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5fac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?PutFieldNoCopy@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_PutFieldNoCopy(this: *mut CRecordInfo, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5fb70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CRecordInfo_QueryInterface(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5fc20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfo_QueryInterface(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5fd00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordClear@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_RecordClear(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5fd50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordCopy@CRecordInfo@@UEAAJPEAX0@Z
pub unsafe fn CRecordInfo_RecordCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5fde0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordCreate@CRecordInfo@@UEAAPEAXXZ
pub unsafe fn CRecordInfo_RecordCreate(this: *mut CRecordInfo) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5ff10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordCreateCopy@CRecordInfo@@UEAAJPEAXPEAPEAX@Z
pub unsafe fn CRecordInfo_RecordCreateCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5ff50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordDestroy@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_RecordDestroy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordInit@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_RecordInit(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x600d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CRecordInfo@@UEAAKXZ
pub unsafe fn CRecordInfo_Release(this: *mut CRecordInfo) -> u32 {
    let address = crate::resolve(0x60100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTdesc@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn CRecordInfo_ReleaseTdesc(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x602c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Remove@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z
pub unsafe fn HashTable_Remove(this: *mut HashTable, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x60360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HashTable, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RemoveInd@@YAXPEAUtagVARIANT@@@Z
pub unsafe fn RemoveInd(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x60418);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Size@CRecordInfo@@UEAAJPEAXK0PEAK@Z
pub unsafe fn CRecordInfo_Size(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVar(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x605e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVarNoCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x60c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVarNoCopyRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVarNoCopyRef(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x610b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVarRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVarRef(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x61110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Unmarshal@CRecordInfo@@UEAAJPEAXKKPEAEPEAK@Z
pub unsafe fn CRecordInfo_Unmarshal(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x61370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?UnmarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfo_UnmarshalInterface(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x61440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VtTdescToVar@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z
pub unsafe fn VtTdescToVar(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x61624);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayReleaseData@@YAXPEAX_NK@Z
pub unsafe fn SafeArrayReleaseData(p0: *mut ::core::ffi::c_void, p1: bool, p2: u32) -> () {
    let address = crate::resolve(0x62994);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCDateInfo@@QEAAPEAXI@Z
pub unsafe fn CDateInfo_scalar_deleting_destructor(this: *mut CDateInfo, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x639b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDateInfo, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUserInfo@@YAXPEAPEAD@Z
pub unsafe fn GetUserInfo(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x64250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?IntOfString@@YAJKPEAGPEAH1@Z
pub unsafe fn IntOfString(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x64380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIntOverflow@@YAHHH@Z
pub unsafe fn IsIntOverflow(p0: i32, p1: i32) -> i32 {
    let address = crate::resolve(0x64e6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsPrefix@@YAIPEBGI0PEBUtagDATEINFO@@@Z
pub unsafe fn IsPrefix(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x64e94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsSameUser@@YAHPEAD0@Z
pub unsafe fn IsSameUser(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x651f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ResizeExtraPool@@YAJPEAUtagDATEINFO@@H@Z
pub unsafe fn ResizeExtraPool(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x65618);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FormatVarToNum@@YAJPEAUtagVARIANT@@0K@Z
pub unsafe fn FormatVarToNum(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x6725c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMediumDateFormat@@YAXAEAPEAEK@Z
pub unsafe fn GetMediumDateFormat(p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x67448);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNlsFormat@@YAXKAEAPEAEK@Z
pub unsafe fn GetNlsFormat(p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> () {
    let address = crate::resolve(0x67534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ParseFormatString@@YAJPEAGHPEAEHHHK@Z
pub unsafe fn ParseFormatString(p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32, p4: i32, p5: i32, p6: u32) -> i32 {
    let address = crate::resolve(0x676f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32, i32, i32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?TokenizeNumericFormat@@YAJPEAEHHHHHHI@Z
pub unsafe fn TokenizeNumericFormat(p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: u32) -> i32 {
    let address = crate::resolve(0x68498);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32, i32, i32, i32, i32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidDate@@YAJN@Z
pub unsafe fn IsValidDate(p0: f64) -> i32 {
    let address = crate::resolve(0x6be58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f64) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_NtQueryWnfStateData@@YAJPEBU__WIL__WNF_STATE_NAME@@PEBU__WIL__WNF_TYPE_ID@@PEBXPEAKPEAX3@Z
pub unsafe fn wil_details_NtQueryWnfStateData(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6dd4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_NtUpdateWnfStateData@@YAJPEBU__WIL__WNF_STATE_NAME@@PEBXKPEBU__WIL__WNF_TYPE_ID@@1KK@Z
pub unsafe fn wil_details_NtUpdateWnfStateData(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let address = crate::resolve(0x6ddcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_StagingConfig_FireNotification@@YAJPEAUwil_details_StagingConfig@@IGH@Z
pub unsafe fn wil_details_StagingConfig_FireNotification(p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: i32) -> i32 {
    let address = crate::resolve(0x6df04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u16, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_StagingConfig_Free@@YAXPEAUwil_details_StagingConfig@@@Z
pub unsafe fn wil_details_StagingConfig_Free(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6e0b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProxUniv@@QEAA@XZ
pub unsafe fn CProxUniv_CProxUniv(this: *mut CProxUniv) -> () {
    let address = crate::resolve(0x6e658);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCProxUniv@@QEAAPEAXI@Z
pub unsafe fn CProxUniv_scalar_deleting_destructor(this: *mut CProxUniv, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCStreamOnBuffer@@QEAAPEAXI@Z
pub unsafe fn CStreamOnBuffer_scalar_deleting_destructor(this: *mut CStreamOnBuffer, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e738);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CacheFuncDescs@CProxUniv@@QEAAJPEAUITypeInfo@@@Z
pub unsafe fn CProxUniv_CacheFuncDescs(this: *mut CProxUniv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e784);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CanWeRemoteIt@@YAJPEAUITypeInfo@@PEAPEAU1@PEAGPEAH@Z
pub unsafe fn CanWeRemoteIt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPriv@CProxUniv@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CProxUniv_CPriv_Connect(this: *mut CProxUniv_CPriv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6eab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubUniv@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubUniv_Connect(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6eb10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubUniv@@UEAAKXZ
pub unsafe fn CStubUniv_CountRefs(this: *mut CStubUniv) -> u32 {
    let address = crate::resolve(0x6eb70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAU2@@Z
pub unsafe fn CProxUniv_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6eb8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubUniv_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6ed44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPriv@CProxUniv@@UEAAXXZ
pub unsafe fn CProxUniv_CPriv_Disconnect(this: *mut CProxUniv_CPriv) -> () {
    let address = crate::resolve(0x6ee20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubUniv@@UEAAXXZ
pub unsafe fn CStubUniv_Disconnect(this: *mut CStubUniv) -> () {
    let address = crate::resolve(0x6ee60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DispatchMethod@CStubUniv@@QEAAJH@Z
pub unsafe fn CStubUniv_DispatchMethod(this: *mut CStubUniv, p0: i32) -> i32 {
    let address = crate::resolve(0x6eeac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVtableSize@CVtableSizeCache@@SAJAEBU_GUID@@PEAK@Z
pub unsafe fn CVtableSizeCache_GetVtableSize(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f31c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubUniv_Invoke(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f4d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubUniv@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubUniv_IsIIDSupported(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6f630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Lookup@CVtableSizeCache@@CAPEAUVtableSize@1@AEBU_GUID@@PEAH@Z
pub unsafe fn CVtableSizeCache_Lookup(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6f65c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?PSInit@CProxUniv@@QEAAJXZ
pub unsafe fn CProxUniv_PSInit(this: *mut CProxUniv) -> i32 {
    let address = crate::resolve(0x6f6e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PSInit@CStubUniv@@QEAAJXZ
pub unsafe fn CStubUniv_PSInit(this: *mut CStubUniv) -> i32 {
    let address = crate::resolve(0x6f860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPriv@CProxUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CProxUniv_CPriv_QueryInterface(this: *mut CProxUniv_CPriv, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubUniv_QueryInterface(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6fa30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPriv@CProxUniv@@UEAAKXZ
pub unsafe fn CProxUniv_CPriv_Release(this: *mut CProxUniv_CPriv) -> u32 {
    let address = crate::resolve(0x6fac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubUniv@@UEAAKXZ
pub unsafe fn CStubUniv_Release(this: *mut CStubUniv) -> u32 {
    let address = crate::resolve(0x6faf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalBuffer@CPriv@CProxUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z
pub unsafe fn CProxUniv_CPriv_ReleaseMarshalBuffer(this: *mut CProxUniv_CPriv, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6fb50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalBuffer@CProxUniv@@QEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z
pub unsafe fn CProxUniv_ReleaseMarshalBuffer(this: *mut CProxUniv, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6fb60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalBuffer@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z
pub unsafe fn CStubUniv_ReleaseMarshalBuffer(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6fcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?TryInvokeCall@@YAJPEAVCProxUniv@@PEAUIStream@@J@Z
pub unsafe fn TryInvokeCall(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x6ff0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VarVtOfIface@@YAJPEAUITypeInfo@@PEAUtagTYPEATTR@@PEAGPEAU_GUID@@@Z
pub unsafe fn VarVtOfIface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6ff60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VarVtOfTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z
pub unsafe fn VarVtOfTypeDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6ffa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VarVtOfUDT@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z
pub unsafe fn VarVtOfUDT(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x70168);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?BRECORD_ValidateBuffer@@YAXPEAKPEAEIH@Z
pub unsafe fn BRECORD_ValidateBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: i32) -> () {
    let address = crate::resolve(0x70860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_RetrieveRecordSize@@YAIPEAKAEAVSafeBuffer@@H@Z
pub unsafe fn SafeArray_RetrieveRecordSize(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> u32 {
    let address = crate::resolve(0x70a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCProxDisp@@AEAAPEAXI@Z
pub unsafe fn CProxDisp_scalar_deleting_destructor(this: *mut CProxDisp, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x70bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxDisp, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPDDispImpl@@UEAAKXZ
pub unsafe fn CPDDispImpl_AddRef(this: *mut CPDDispImpl) -> u32 {
    let address = crate::resolve(0x70c30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPDProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPDProxImpl_Connect(this: *mut CPDProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x70c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxDisp@@SAPEAUIUnknown@@PEAU2@AEBU_GUID@@@Z
pub unsafe fn CProxDisp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x70ca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPDProxImpl@@UEAAXXZ
pub unsafe fn CPDProxImpl_Disconnect(this: *mut CPDProxImpl) -> () {
    let address = crate::resolve(0x70d30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z
pub unsafe fn CPDDispImpl_GetIDsOfNames(this: *mut CPDDispImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x70d70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CPDDispImpl@@UEAAJIKPEAPEAUITypeInfo@@@Z
pub unsafe fn CPDDispImpl_GetTypeInfo(this: *mut CPDDispImpl, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x70db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CPDDispImpl@@UEAAJPEAI@Z
pub unsafe fn CPDDispImpl_GetTypeInfoCount(this: *mut CPDDispImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x70de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CPDDispImpl@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CPDDispImpl_Invoke(this: *mut CPDDispImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: u16, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x70e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, i32, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPDDispImpl_QueryInterface(this: *mut CPDDispImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x71970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPDProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPDProxImpl_QueryInterface(this: *mut CPDProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x71990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPDUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPDUnkImpl_QueryInterface(this: *mut CPDUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x719a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPDDispImpl@@UEAAKXZ
pub unsafe fn CPDDispImpl_Release(this: *mut CPDDispImpl) -> u32 {
    let address = crate::resolve(0x71a70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPDProxImpl@@UEAAKXZ
pub unsafe fn CPDProxImpl_Release(this: *mut CPDProxImpl) -> u32 {
    let address = crate::resolve(0x71a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPDUnkImpl@@UEAAKXZ
pub unsafe fn CPDUnkImpl_Release(this: *mut CPDUnkImpl) -> u32 {
    let address = crate::resolve(0x71aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CPDDispImpl@@UEAAJXZ
pub unsafe fn CPDDispImpl_SysKind(this: *mut CPDDispImpl) -> i32 {
    let address = crate::resolve(0x71ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPEVEnumVARIANTImpl@@UEAAKXZ
pub unsafe fn CPEVEnumVARIANTImpl_AddRef(this: *mut CPEVEnumVARIANTImpl) -> u32 {
    let address = crate::resolve(0x71c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSupErrSupImpl@@UEAAKXZ
pub unsafe fn CPSupErrSupImpl_AddRef(this: *mut CPSupErrSupImpl) -> u32 {
    let address = crate::resolve(0x71c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTITypeInfoImpl@@UEAAKXZ
pub unsafe fn CPTITypeInfoImpl_AddRef(this: *mut CPTITypeInfoImpl) -> u32 {
    let address = crate::resolve(0x71c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Clone@CPEVEnumVARIANTImpl@@UEAAJPEAPEAUIEnumVARIANT@@@Z
pub unsafe fn CPEVEnumVARIANTImpl_Clone(this: *mut CPEVEnumVARIANTImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x71c20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPEVProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPEVProxImpl_Connect(this: *mut CPEVProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x71d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPSupErrProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPSupErrProxImpl_Connect(this: *mut CPSupErrProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x71d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPTIProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPTIProxImpl_Connect(this: *mut CPTIProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x71d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxEnumVARIANT@@SAPEAUIUnknown@@PEAU2@@Z
pub unsafe fn CProxEnumVARIANT_Create(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x71d68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPEVProxImpl@@UEAAXXZ
pub unsafe fn CPEVProxImpl_Disconnect(this: *mut CPEVProxImpl) -> () {
    let address = crate::resolve(0x71de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPSupErrProxImpl@@UEAAXXZ
pub unsafe fn CPSupErrProxImpl_Disconnect(this: *mut CPSupErrProxImpl) -> () {
    let address = crate::resolve(0x71de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPTIProxImpl@@UEAAXXZ
pub unsafe fn CPTIProxImpl_Disconnect(this: *mut CPTIProxImpl) -> () {
    let address = crate::resolve(0x71de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Next@CPEVEnumVARIANTImpl@@UEAAJKPEAUtagVARIANT@@PEAK@Z
pub unsafe fn CPEVEnumVARIANTImpl_Next(this: *mut CPEVEnumVARIANTImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x71e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPEVEnumVARIANTImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPEVEnumVARIANTImpl_QueryInterface(this: *mut CPEVEnumVARIANTImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSupErrSupImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSupErrSupImpl_QueryInterface(this: *mut CPSupErrSupImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTITypeInfoImpl_QueryInterface(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPEVProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPEVProxImpl_QueryInterface(this: *mut CPEVProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPEVUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPEVUnkImpl_QueryInterface(this: *mut CPEVUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPEVEnumVARIANTImpl@@UEAAKXZ
pub unsafe fn CPEVEnumVARIANTImpl_Release(this: *mut CPEVEnumVARIANTImpl) -> u32 {
    let address = crate::resolve(0x72110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSupErrSupImpl@@UEAAKXZ
pub unsafe fn CPSupErrSupImpl_Release(this: *mut CPSupErrSupImpl) -> u32 {
    let address = crate::resolve(0x72110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTITypeInfoImpl@@UEAAKXZ
pub unsafe fn CPTITypeInfoImpl_Release(this: *mut CPTITypeInfoImpl) -> u32 {
    let address = crate::resolve(0x72110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPEVProxImpl@@UEAAKXZ
pub unsafe fn CPEVProxImpl_Release(this: *mut CPEVProxImpl) -> u32 {
    let address = crate::resolve(0x72130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPEVUnkImpl@@UEAAKXZ
pub unsafe fn CPEVUnkImpl_Release(this: *mut CPEVUnkImpl) -> u32 {
    let address = crate::resolve(0x72140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Reset@CPEVEnumVARIANTImpl@@UEAAJXZ
pub unsafe fn CPEVEnumVARIANTImpl_Reset(this: *mut CPEVEnumVARIANTImpl) -> i32 {
    let address = crate::resolve(0x721b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Skip@CPEVEnumVARIANTImpl@@UEAAJK@Z
pub unsafe fn CPEVEnumVARIANTImpl_Skip(this: *mut CPEVEnumVARIANTImpl, p0: u32) -> i32 {
    let address = crate::resolve(0x72280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxTypeInfo@@SAPEAUIUnknown@@PEAU2@H@Z
pub unsafe fn CProxTypeInfo_Create(p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x72374);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CPTITypeInfoImpl@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTITypeInfoImpl_CreateInstance(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseDanglingParamDesc@@YAXPEAUtagPARAMDESC@@@Z
pub unsafe fn DoReleaseDanglingParamDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x72548);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseDanglingTypeDesc@@YAXPEAUtagTYPEDESC@@@Z
pub unsafe fn DoReleaseDanglingTypeDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x72580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseFuncDesc@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn DoReleaseFuncDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x72618);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseTypeAttr@@YAXPEAUtagTYPEATTR@@@Z
pub unsafe fn DoReleaseTypeAttr(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x726ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseVarDesc@@YAXPEAUtagVARDESC@@@Z
pub unsafe fn DoReleaseVarDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x726e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CPTITypeInfoImpl@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllCustData(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllFuncCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllFuncCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllImplTypeCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllImplTypeCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllParamCustData@CPTITypeInfoImpl@@UEAAJIIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllParamCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72af0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllVarCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllVarCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn CPTITypeInfoImpl_GetContainingTypeLib(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72ba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetCustData(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustDataProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@KPEAUtagCUSTDATA@@@Z
pub unsafe fn GetCustDataProxy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x72d6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CPTITypeInfoImpl@@UEAAJJKPEAPEAGPEAK0@Z
pub unsafe fn CPTITypeInfoImpl_GetDocumentation2(this: *mut CPTITypeInfoImpl, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x73280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CPTITypeInfoImpl@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn CPTITypeInfoImpl_GetDocumentation(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x732c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentationX@CPTITypeInfoImpl@@EEAAJJPEAPEAG0PEAK0KK@Z
pub unsafe fn CPTITypeInfoImpl_GetDocumentationX(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let address = crate::resolve(0x73300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetFuncCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x73680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_GetFuncDesc(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x736e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetImplTypeCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x73a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CPTITypeInfoImpl@@UEAAJIPEAH@Z
pub unsafe fn CPTITypeInfoImpl_GetImplTypeFlags(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x73a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CPTITypeInfoImpl@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn CPTITypeInfoImpl_GetNames(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x73c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParamCustData@CPTITypeInfoImpl@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetParamCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x73e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CPTITypeInfoImpl@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CPTITypeInfoImpl_GetRefTypeInfo(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x73f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CPTITypeInfoImpl@@UEAAJIPEAK@Z
pub unsafe fn CPTITypeInfoImpl_GetRefTypeOfImplType(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x74040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CPTITypeInfoImpl@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeAttr(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x741b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeComp(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x74360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFlags@CPTITypeInfoImpl@@UEAAJPEAK@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeFlags(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x74470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeKind@CPTITypeInfoImpl@@UEAAJPEAW4tagTYPEKIND@@@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeKind(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x745c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetVarCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x74710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_GetVarDesc(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x74770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemId@CPTITypeInfoImpl@@UEAAJJPEAI@Z
pub unsafe fn CPTITypeInfoImpl_GetVarIndexOfMemId(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x74930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVariantProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@K1PEAUtagVARIANT@@@Z
pub unsafe fn GetVariantProxy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x74aa4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTIProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTIProxImpl_QueryInterface(this: *mut CPTIProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x74ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTIUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTIUnkImpl_QueryInterface(this: *mut CPTIUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x74f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTIProxImpl@@UEAAKXZ
pub unsafe fn CPTIProxImpl_Release(this: *mut CPTIProxImpl) -> u32 {
    let address = crate::resolve(0x74fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTIUnkImpl@@UEAAKXZ
pub unsafe fn CPTIUnkImpl_Release(this: *mut CPTIUnkImpl) -> u32 {
    let address = crate::resolve(0x74ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@CPTITypeInfoImpl@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_ReleaseFuncDesc(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x75060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@CPTITypeInfoImpl@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn CPTITypeInfoImpl_ReleaseTypeAttr(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x75070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@CPTITypeInfoImpl@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_ReleaseVarDesc(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x75080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTCompTypeCompImpl@@UEAAKXZ
pub unsafe fn CPTCompTypeCompImpl_AddRef(this: *mut CPTCompTypeCompImpl) -> u32 {
    let address = crate::resolve(0x75830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTLibTypeLibImpl@@UEAAKXZ
pub unsafe fn CPTLibTypeLibImpl_AddRef(this: *mut CPTLibTypeLibImpl) -> u32 {
    let address = crate::resolve(0x75830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPTLibProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPTLibProxImpl_Connect(this: *mut CPTLibProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x75850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxTypeLib@@SAPEAUIUnknown@@PEAU2@H@Z
pub unsafe fn CProxTypeLib_Create(p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x758a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPTCompProxImpl@@UEAAXXZ
pub unsafe fn CPTCompProxImpl_Disconnect(this: *mut CPTCompProxImpl) -> () {
    let address = crate::resolve(0x75930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPTLibProxImpl@@UEAAXXZ
pub unsafe fn CPTLibProxImpl_Disconnect(this: *mut CPTLibProxImpl) -> () {
    let address = crate::resolve(0x75930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DoGetTypeInfoCount@CPTLibTypeLibImpl@@QEAAJPEAI@Z
pub unsafe fn CPTLibTypeLibImpl_DoGetTypeInfoCount(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x75968);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn CPTLibTypeLibImpl_FindName(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x75a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CPTLibTypeLibImpl@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetAllCustData(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x75dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetCustData(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x75e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CPTLibTypeLibImpl@@UEAAJHKPEAPEAGPEAK0@Z
pub unsafe fn CPTLibTypeLibImpl_GetDocumentation2(this: *mut CPTLibTypeLibImpl, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x75e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CPTLibTypeLibImpl@@UEAAJHPEAPEAG0PEAK0@Z
pub unsafe fn CPTLibTypeLibImpl_GetDocumentation(this: *mut CPTLibTypeLibImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x75eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentationX@CPTLibTypeLibImpl@@EEAAJHPEAPEAG0PEAK0KK@Z
pub unsafe fn CPTLibTypeLibImpl_GetDocumentationX(this: *mut CPTLibTypeLibImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let address = crate::resolve(0x75ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@CPTLibTypeLibImpl@@UEAAJPEAPEAUtagTLIBATTR@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetLibAttr(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x762a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibStatistics@CPTLibTypeLibImpl@@UEAAJPEAK0@Z
pub unsafe fn CPTLibTypeLibImpl_GetLibStatistics(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x763f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CPTLibTypeLibImpl@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeComp(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CPTLibTypeLibImpl@@UEAAJIPEAPEAUITypeInfo@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfo(this: *mut CPTLibTypeLibImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x766a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CPTLibTypeLibImpl@@UEAAIXZ
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfoCount(this: *mut CPTLibTypeLibImpl) -> u32 {
    let address = crate::resolve(0x767e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfoOfGuid(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@CPTLibTypeLibImpl@@UEAAJIPEAW4tagTYPEKIND@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfoType(this: *mut CPTLibTypeLibImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAH@Z
pub unsafe fn CPTLibTypeLibImpl_IsName(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTLibProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTLibProxImpl_QueryInterface(this: *mut CPTLibProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTCompTypeCompImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTCompTypeCompImpl_QueryInterface(this: *mut CPTCompTypeCompImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76cf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTLibTypeLibImpl_QueryInterface(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76cf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTLibUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTLibUnkImpl_QueryInterface(this: *mut CPTLibUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReadLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z
pub unsafe fn ReadLibAttr(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTLibProxImpl@@UEAAKXZ
pub unsafe fn CPTLibProxImpl_Release(this: *mut CPTLibProxImpl) -> u32 {
    let address = crate::resolve(0x76f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTCompTypeCompImpl@@UEAAKXZ
pub unsafe fn CPTCompTypeCompImpl_Release(this: *mut CPTCompTypeCompImpl) -> u32 {
    let address = crate::resolve(0x76f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTLibTypeLibImpl@@UEAAKXZ
pub unsafe fn CPTLibTypeLibImpl_Release(this: *mut CPTLibTypeLibImpl) -> u32 {
    let address = crate::resolve(0x76f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTLibUnkImpl@@UEAAKXZ
pub unsafe fn CPTLibUnkImpl_Release(this: *mut CPTLibUnkImpl) -> u32 {
    let address = crate::resolve(0x76fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTLibAttr@CPTLibTypeLibImpl@@UEAAXPEAUtagTLIBATTR@@@Z
pub unsafe fn CPTLibTypeLibImpl_ReleaseTLibAttr(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x77010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CPTLibTypeLibImpl@@QEAAJXZ
pub unsafe fn CPTLibTypeLibImpl_SysKind(this: *mut CPTLibTypeLibImpl) -> i32 {
    let address = crate::resolve(0x77034);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?WriteLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z
pub unsafe fn WriteLibAttr(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7717c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CPTCompTypeCompImpl@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CPTCompTypeCompImpl_Bind(this: *mut CPTCompTypeCompImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CPTCompTypeCompImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CPTCompTypeCompImpl_BindType(this: *mut CPTCompTypeCompImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPTCompProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPTCompProxImpl_Connect(this: *mut CPTCompProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxTypeComp@@SAPEAUIUnknown@@PEAU2@@Z
pub unsafe fn CProxTypeComp_Create(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x77784);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTCompProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTCompProxImpl_QueryInterface(this: *mut CPTCompProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTCompUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTCompUnkImpl_QueryInterface(this: *mut CPTCompUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTCompProxImpl@@UEAAKXZ
pub unsafe fn CPTCompProxImpl_Release(this: *mut CPTCompProxImpl) -> u32 {
    let address = crate::resolve(0x778b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTCompUnkImpl@@UEAAKXZ
pub unsafe fn CPTCompUnkImpl_Release(this: *mut CPTCompUnkImpl) -> u32 {
    let address = crate::resolve(0x778c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CPTCompTypeCompImpl@@QEAAJXZ
pub unsafe fn CPTCompTypeCompImpl_SysKind(this: *mut CPTCompTypeCompImpl) -> i32 {
    let address = crate::resolve(0x7792c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxSupportErrorInfo@@SAPEAUIUnknown@@PEAU2@@Z
pub unsafe fn CProxSupportErrorInfo_Create(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x77a74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InterfaceSupportsErrorInfo@CPSupErrSupImpl@@UEAAJAEBU_GUID@@@Z
pub unsafe fn CPSupErrSupImpl_InterfaceSupportsErrorInfo(this: *mut CPSupErrSupImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSupErrProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSupErrProxImpl_QueryInterface(this: *mut CPSupErrProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77c10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSupErrUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSupErrUnkImpl_QueryInterface(this: *mut CPSupErrUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77c20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSupErrProxImpl@@UEAAKXZ
pub unsafe fn CPSupErrProxImpl_Release(this: *mut CPSupErrProxImpl) -> u32 {
    let address = crate::resolve(0x77cd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSupErrUnkImpl@@UEAAKXZ
pub unsafe fn CPSupErrUnkImpl_Release(this: *mut CPSupErrUnkImpl) -> u32 {
    let address = crate::resolve(0x77ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubDisp@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubDisp_Connect(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77d50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubDisp@@UEAAKXZ
pub unsafe fn CStubDisp_CountRefs(this: *mut CStubDisp) -> u32 {
    let address = crate::resolve(0x77db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubEnumVARIANT@@UEAAKXZ
pub unsafe fn CStubEnumVARIANT_CountRefs(this: *mut CStubEnumVARIANT) -> u32 {
    let address = crate::resolve(0x77db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubSupportErrorInfo@@UEAAKXZ
pub unsafe fn CStubSupportErrorInfo_CountRefs(this: *mut CStubSupportErrorInfo) -> u32 {
    let address = crate::resolve(0x77db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubTypeComp@@UEAAKXZ
pub unsafe fn CStubTypeComp_CountRefs(this: *mut CStubTypeComp) -> u32 {
    let address = crate::resolve(0x77db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubTypeInfo@@UEAAKXZ
pub unsafe fn CStubTypeInfo_CountRefs(this: *mut CStubTypeInfo) -> u32 {
    let address = crate::resolve(0x77db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubTypeLib@@UEAAKXZ
pub unsafe fn CStubTypeLib_CountRefs(this: *mut CStubTypeLib) -> u32 {
    let address = crate::resolve(0x77db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubDisp@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubDisp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77dcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubDisp@@UEAAXXZ
pub unsafe fn CStubDisp_Disconnect(this: *mut CStubDisp) -> () {
    let address = crate::resolve(0x77e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubEnumVARIANT@@UEAAXXZ
pub unsafe fn CStubEnumVARIANT_Disconnect(this: *mut CStubEnumVARIANT) -> () {
    let address = crate::resolve(0x77e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubSupportErrorInfo@@UEAAXXZ
pub unsafe fn CStubSupportErrorInfo_Disconnect(this: *mut CStubSupportErrorInfo) -> () {
    let address = crate::resolve(0x77e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubTypeComp@@UEAAXXZ
pub unsafe fn CStubTypeComp_Disconnect(this: *mut CStubTypeComp) -> () {
    let address = crate::resolve(0x77e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubTypeInfo@@UEAAXXZ
pub unsafe fn CStubTypeInfo_Disconnect(this: *mut CStubTypeInfo) -> () {
    let address = crate::resolve(0x77e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubTypeLib@@UEAAXXZ
pub unsafe fn CStubTypeLib_Disconnect(this: *mut CStubTypeLib) -> () {
    let address = crate::resolve(0x77e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubDisp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubDisp_Invoke(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubDisp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubDisp_IsIIDSupported(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x78000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubDisp_QueryInterface(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubEnumVARIANT@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubEnumVARIANT_QueryInterface(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubSupportErrorInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubSupportErrorInfo_QueryInterface(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubTypeComp_QueryInterface(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubTypeInfo_QueryInterface(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubTypeLib@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubTypeLib_QueryInterface(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubDisp@@UEAAKXZ
pub unsafe fn CStubDisp_Release(this: *mut CStubDisp) -> u32 {
    let address = crate::resolve(0x78090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubGetIDsOfNames@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubGetIDsOfNames(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x780dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubGetTypeInfo@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubGetTypeInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubGetTypeInfoCount@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubGetTypeInfoCount(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7869c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubInvoke@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubInvoke(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7871c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubEnumVARIANT@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubEnumVARIANT_Connect(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubEnumVARIANT@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubEnumVARIANT_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78cc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubEnumVARIANT@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubEnumVARIANT_Invoke(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x790a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubEnumVARIANT@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubEnumVARIANT_IsIIDSupported(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x791b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubEnumVARIANT@@UEAAKXZ
pub unsafe fn CStubEnumVARIANT_Release(this: *mut CStubEnumVARIANT) -> u32 {
    let address = crate::resolve(0x791e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubTypeInfo@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubTypeInfo_Connect(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubTypeInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z
pub unsafe fn CStubTypeInfo_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x79298);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_CreateInstance(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x79328);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetContainingTypeLib(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x79430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x794f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustDataStub@CStubTypeInfo@@QEAAJK@Z
pub unsafe fn CStubTypeInfo_GetCustDataStub(this: *mut CStubTypeInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x7960c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDllEntry@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetDllEntry(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x798b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CStubTypeInfo@@QEAAJK@Z
pub unsafe fn CStubTypeInfo_GetDocumentation(this: *mut CStubTypeInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x79a94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetFuncCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x79d50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetFuncDesc(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x79ea8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncIndexOfMemId@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetFuncIndexOfMemId(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x79fe8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetImplTypeCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x7a0ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetImplTypeFlags(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x7a244);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetNames(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x7a308);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParamCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetParamCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x7a528);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetRefTypeInfo(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x7a6c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetRefTypeOfImplType(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x7a7a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeAttr(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x7a860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeComp(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x7a964);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFlags@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeFlags(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x7a9fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeKind@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeKind(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x7aa74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetVarCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x7aaf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetVarDesc(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x7ac4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemId@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetVarIndexOfMemId(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x7ad8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubTypeInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubTypeInfo_Invoke(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ae60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubTypeInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubTypeInfo_IsIIDSupported(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7b0c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubTypeInfo@@UEAAKXZ
pub unsafe fn CStubTypeInfo_Release(this: *mut CStubTypeInfo) -> u32 {
    let address = crate::resolve(0x7b120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubTypeLib@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubTypeLib_Connect(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubTypeLib@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z
pub unsafe fn CStubTypeLib_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x7b1d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_FindName(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x7b26c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetAllCustData(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x7b504);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetCustData(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x7b608);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CStubTypeLib@@QEAAJK@Z
pub unsafe fn CStubTypeLib_GetDocumentation(this: *mut CStubTypeLib, p0: u32) -> i32 {
    let address = crate::resolve(0x7b724);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetLibAttr(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x7ba28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibStatistics@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetLibStatistics(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x7bac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeComp(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x7bb70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfo(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x7bc0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfoCount(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x7bcdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfoOfGuid(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x7bd2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfoType(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x7be28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubTypeLib@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubTypeLib_Invoke(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7bef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubTypeLib@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubTypeLib_IsIIDSupported(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7c080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_IsName(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x7c0d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubTypeLib@@UEAAKXZ
pub unsafe fn CStubTypeLib_Release(this: *mut CStubTypeLib) -> u32 {
    let address = crate::resolve(0x7c1f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CStubTypeComp@@QEAAJXZ
pub unsafe fn CStubTypeComp_SysKind(this: *mut CStubTypeComp) -> i32 {
    let address = crate::resolve(0x7c23c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_SysKind(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x7c23c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CStubTypeComp@@QEAAJXZ
pub unsafe fn CStubTypeComp_Bind(this: *mut CStubTypeComp) -> i32 {
    let address = crate::resolve(0x7c2d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CStubTypeComp@@QEAAJXZ
pub unsafe fn CStubTypeComp_BindType(this: *mut CStubTypeComp) -> i32 {
    let address = crate::resolve(0x7c520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubTypeComp@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubTypeComp_Connect(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubTypeComp@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubTypeComp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c698);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubTypeComp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubTypeComp_Invoke(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubTypeComp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubTypeComp_IsIIDSupported(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7c7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubTypeComp@@UEAAKXZ
pub unsafe fn CStubTypeComp_Release(this: *mut CStubTypeComp) -> u32 {
    let address = crate::resolve(0x7c820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubSupportErrorInfo@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubSupportErrorInfo_Connect(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubSupportErrorInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubSupportErrorInfo_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c8c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubSupportErrorInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubSupportErrorInfo_Invoke(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ca40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubSupportErrorInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubSupportErrorInfo_IsIIDSupported(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7caf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubSupportErrorInfo@@UEAAKXZ
pub unsafe fn CStubSupportErrorInfo_Release(this: *mut CStubSupportErrorInfo) -> u32 {
    let address = crate::resolve(0x7cb20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECDispStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CDispStubWrapper_vector_deleting_destructor(this: *mut CDispStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7d0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCDispStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CDispStubWrapper_scalar_deleting_destructor(this: *mut CDispStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7d0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubWrapper_Connect(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d1b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubWrapper@@UEAAKXZ
pub unsafe fn CStubWrapper_CountRefs(this: *mut CStubWrapper) -> u32 {
    let address = crate::resolve(0x7d220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z
pub unsafe fn CStubWrapper_DebugServerQueryInterface(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z
pub unsafe fn CStubWrapper_DebugServerRelease(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7d2b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CDispStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CDispStubWrapper_Invoke(this: *mut CDispStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d2e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubWrapper_IsIIDSupported(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7d4b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CDispWrapper@CDispStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDispStubWrapper_CDispWrapper_QueryInterface(this: *mut CDispStubWrapper_CDispWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d4f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper_CDispWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDispWrapper@CDispStubWrapper@@UEAAKXZ
pub unsafe fn CDispStubWrapper_CDispWrapper_Release(this: *mut CDispStubWrapper_CDispWrapper) -> u32 {
    let address = crate::resolve(0x7d540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper_CDispWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DispUnmarshalInterfaceAndRelease@@YAJPEAUIStream@@@Z
pub unsafe fn DispUnmarshalInterfaceAndRelease(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x89a78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Win16ScodeFromWin32Scode@@YAJJ@Z
pub unsafe fn Win16ScodeFromWin32Scode(p0: i32) -> i32 {
    let address = crate::resolve(0x8bf20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Win32ScodeFromWin16Scode@@YAJJ@Z
pub unsafe fn Win32ScodeFromWin16Scode(p0: i32) -> i32 {
    let address = crate::resolve(0x8bfb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CStreamOnBuffer@@QEAA@PEAUIRpcChannelBuffer@@PEAUtagRPCOLEMESSAGE@@AEBU_GUID@@K@Z
pub unsafe fn CStreamOnBuffer_CStreamOnBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> () {
    let address = crate::resolve(0x8c198);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Call@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_Call(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x8c240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStreamOnBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStreamOnBuffer_QueryInterface(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8c2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@CStreamOnBuffer@@UEAAJPEAXKPEAK@Z
pub unsafe fn CStreamOnBuffer_Read(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8c350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStreamOnBuffer@@UEAAKXZ
pub unsafe fn CStreamOnBuffer_Release(this: *mut CStreamOnBuffer) -> u32 {
    let address = crate::resolve(0x8c3d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ResetBuffer@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_ResetBuffer(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x8c420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ResizeBuffer@CStreamOnBuffer@@UEAAJK@Z
pub unsafe fn CStreamOnBuffer_ResizeBuffer(this: *mut CStreamOnBuffer, p0: u32) -> i32 {
    let address = crate::resolve(0x8c4a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RewindBuffer@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_RewindBuffer(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x8c530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@CStreamOnBuffer@@UEAAJPEBXKPEAK@Z
pub unsafe fn CStreamOnBuffer_Write(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8c5d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrimaryInterface@@YAJPEAUITypeInfo@@PEAPEAU1@@Z
pub unsafe fn GetPrimaryInterface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8c68c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CCritSecLock@ATL@@QEAA@XZ
pub unsafe fn ATL_CCritSecLock_CCritSecLock(this: *mut ATL_CCritSecLock) -> () {
    let address = crate::resolve(0x8d0bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CCritSecLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlThrowImpl@ATL@@YAXJ@Z
pub unsafe fn ATL_AtlThrowImpl(this: *mut ATL, p0: i32) -> () {
    let address = crate::resolve(0x8d148);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAJPEAUtagSAFEARRAY@@@Z
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_Increment(this: *mut RefCountMap_struct_tagSAFEARRAY, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8d170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@?$RefCountMap@PEAX@@QEAAJPEAX@Z
pub unsafe fn RefCountMap_void_Increment(this: *mut RefCountMap_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8d2dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTokenElevationType@@YAJPEAXPEAW4_TOKEN_ELEVATION_TYPE@@@Z
pub unsafe fn GetTokenElevationType(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8db38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUserHiveOK@@YAJPEAH@Z
pub unsafe fn IsUserHiveOK(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8db8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUserHiveOK@@YAJPEAXPEAH@Z
pub unsafe fn IsUserHiveOK_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8dc14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenLongFileA@@YAHPEBDPEAU_OFLONGSTRUCTA@@I@Z
pub unsafe fn OpenLongFileA(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x8dccc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenLongFileW@@YAHPEBGPEAU_OFLONGSTRUCTW@@I@Z
pub unsafe fn OpenLongFileW(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x8deec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Advise@GEN_CONNECTIONPOINT@@UEAAJPEAUIUnknown@@PEAK@Z
pub unsafe fn GEN_CONNECTIONPOINT_Advise(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8e030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GDTINFO_CP@@SAPEAV1@XZ
pub unsafe fn GDTINFO_CP_Create() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x8e114);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?EnumConnectionPoints@GEN_CPCONTAINER@@UEAAJPEAPEAUIEnumConnectionPoints@@@Z
pub unsafe fn GEN_CPCONTAINER_EnumConnectionPoints(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8e160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumConnections@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIEnumConnections@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_EnumConnections(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8e160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindConnectionPoint@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAUIConnectionPoint@@@Z
pub unsafe fn GEN_CPCONTAINER_FindConnectionPoint(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8e180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetConnectionInterface@GEN_CONNECTIONPOINT@@UEAAJPEAU_GUID@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_GetConnectionInterface(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8e1f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetConnectionPointContainer@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIConnectionPointContainer@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_GetConnectionPointContainer(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8e210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GEN_CONNECTIONPOINT@@QEAAJPEAVGEN_CPCONTAINER@@AEBU_GUID@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_Init(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8e244);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GEN_CONNECTIONPOINT@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_CONNECTIONPOINT_QueryInterface(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8e330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_CPCONTAINER_QueryInterface(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8e3c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GEN_CONNECTIONPOINT@@UEAAKXZ
pub unsafe fn GEN_CONNECTIONPOINT_Release(this: *mut GEN_CONNECTIONPOINT) -> u32 {
    let address = crate::resolve(0x8e440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GEN_CPCONTAINER@@UEAAKXZ
pub unsafe fn GEN_CPCONTAINER_Release(this: *mut GEN_CPCONTAINER) -> u32 {
    let address = crate::resolve(0x8e520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveConnectionPoint@GEN_CPCONTAINER@@QEAAJPEAVGEN_CONNECTIONPOINT@@@Z
pub unsafe fn GEN_CPCONTAINER_RemoveConnectionPoint(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8e548);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Unadvise@GEN_CONNECTIONPOINT@@UEAAJK@Z
pub unsafe fn GEN_CONNECTIONPOINT_Unadvise(this: *mut GEN_CONNECTIONPOINT, p0: u32) -> i32 {
    let address = crate::resolve(0x8e600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeProxyPreCheck@@YAJPEAKPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAIPEAPEAIPEAPEAU2@5@Z
pub unsafe fn InvokeProxyPreCheck(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8f070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeStubPostCheck@@YAJJPEAUtagDISPPARAMS@@PEAUtagEXCEPINFO@@PEAGIPEAIPEAUtagVARIANT@@@Z
pub unsafe fn InvokeStubPostCheck(p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8f1e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeStubPreCheck@@YAJPEAUtagDISPPARAMS@@PEAPEAGKPEAPEAUtagVARIANT@@PEAPEAUtagEXCEPINFO@@PEAPEAIIPEAIPEAU2@@Z
pub unsafe fn InvokeStubPreCheck(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: u32, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8f2cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SecureFuncDesc@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn SecureFuncDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x8f40c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

