//! FFI bindings for `utilities`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "oleaut32", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// CFunc | PDB Internal | ABI __cdecl | ?Div96By32@@YAKPEAKK@Z
pub unsafe fn Div96By32(p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x1808);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@?$RefCountMap@PEAG@@QEAAJPEAG@Z
pub unsafe fn RefCountMap_unsigned_short_Increment(this: *mut RefCountMap_unsigned_short, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x186c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1InitOnceHolder@@QEAA@XZ
pub unsafe fn InitOnceHolder_InitOnceHolder(this: *mut InitOnceHolder) -> () {
    let address = crate::resolve(0x1970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InitOnceHolder) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Lock@CCritSecLock@ATL@@QEAAXXZ
pub unsafe fn ATL_CCritSecLock_Lock(this: *mut ATL_CCritSecLock) -> () {
    let address = crate::resolve(0x1984);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CCritSecLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BeginInitialize@InitOnceHolder@@QEAA_NPEAT_RTL_RUN_ONCE@@@Z
pub unsafe fn InitOnceHolder_BeginInitialize(this: *mut InitOnceHolder, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x19b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InitOnceHolder, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Get@?$RefCountMap@PEAG@@QEAAHPEAG@Z
pub unsafe fn RefCountMap_unsigned_short_Get(this: *mut RefCountMap_unsigned_short, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SplitResID@@YAJPEAGPEAPEAG@Z
pub unsafe fn SplitResID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?TiperrOfOFErr@@YAJI@Z
pub unsafe fn TiperrOfOFErr(p0: u32) -> i32 {
    let address = crate::resolve(0x1d50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDBCS@@YAHK@Z
pub unsafe fn IsDBCS(p0: u32) -> i32 {
    let address = crate::resolve(0x32bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ULongAdd@@YAJKKPEAK@Z
pub unsafe fn ULongAdd(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x399c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Safe_Length_Align@@YAXAEAKH@Z
pub unsafe fn Safe_Length_Align(p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x3a38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ULongMult_RpcRaiseIfFailed@@YAXKKPEAK@Z
pub unsafe fn ULongMult_RpcRaiseIfFailed(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_ValidateVt@@YAXAEAVSafeBuffer@@GG@Z
pub unsafe fn SafeArray_ValidateVt(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16) -> () {
    let address = crate::resolve(0x4300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_ValidateCbElements@@YAXPEAKAEAVSafeBuffer@@IPEAIGH@Z
pub unsafe fn SafeArray_ValidateCbElements(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u16, p5: i32) -> () {
    let address = crate::resolve(0x4464);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u16, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CTypeInfo2@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn CTypeInfo2_GetIDsOfNames(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNamesHname@CTypeInfo2@@QEAAJKPEAPEAGIPEAJ@Z
pub unsafe fn CTypeInfo2_GetIDsOfNamesHname(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNamesHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@KPEAPEAGIPEAJ@Z
pub unsafe fn CTypeInfo2_GetIDsOfNamesHnameBase(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Mul@SafeBuffer@@QEAAIII@Z
pub unsafe fn SafeBuffer_Mul(this: *mut SafeBuffer, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x4b0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CTypeInfo2@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn CTypeInfo2_GetNames(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupRefdTypeLib@OLE_TYPEMGR@@QEAAPEAUITypeLib@@PEAUREFLIBATTR@@@Z
pub unsafe fn OLE_TYPEMGR_LookupRefdTypeLib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4c48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CTypeInfo2@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CTypeInfo2_QueryInterface(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CTypeInfo2@@UEAAKXZ
pub unsafe fn CTypeInfo2_AddRef(this: *mut CTypeInfo2) -> u32 {
    let address = crate::resolve(0x4e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_ValidateBuffer@@YAXPEAKPEAEPEBUtagSAFEARRAY@@H@Z
pub unsafe fn SafeArray_ValidateBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x4e74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBaseTypeInfo@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAPEAUITypeInfo@@PEAPEAV1@@Z
pub unsafe fn CTypeInfo2_GetBaseTypeInfo(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5138);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CTypeInfo2@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeInfo2_GetRefTypeInfo(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfInfoRef@CTypeLib2@@QEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoOfInfoRef(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5368);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNamesInternal@CTypeInfo2@@QEAAJJPEAPEAGIPEAIH@Z
pub unsafe fn CTypeInfo2_GetNamesInternal(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x574c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrOfHname@CTypeLib2@@QEAAJKPEAPEAG@Z
pub unsafe fn CTypeLib2_BstrOfHname(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x63f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?BstrFromRgbData@@YAJPEAEKPEAPEAG@Z
pub unsafe fn BstrFromRgbData(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6434);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Variant_ValidateBuffer@@YAXPEAKPEAEH@Z
pub unsafe fn Variant_ValidateBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x702c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$Read@G@SafeBuffer@@QEAAGXZ
pub unsafe fn SafeBuffer_Read_unsigned_short(this: *mut SafeBuffer) -> u16 {
    let address = crate::resolve(0x7490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$Read@I@SafeBuffer@@QEAAIXZ
pub unsafe fn SafeBuffer_Read_unsigned_int(this: *mut SafeBuffer) -> u32 {
    let address = crate::resolve(0x74c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@SafeBuffer@@QEAAXI@Z
pub unsafe fn SafeBuffer_Increment(this: *mut SafeBuffer, p0: u32) -> () {
    let address = crate::resolve(0x74f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SafeBuffer@@QEAA@PEAKPEAE@Z
pub unsafe fn SafeBuffer_SafeBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7518);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ShieldActivated@@YAHXZ
pub unsafe fn ShieldActivated() -> i32 {
    let address = crate::resolve(0x7588);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CTypeInfo2@@UEAAKXZ
pub unsafe fn CTypeInfo2_Release(this: *mut CTypeInfo2) -> u32 {
    let address = crate::resolve(0x75b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CTypeLib2@@UEAAKXZ
pub unsafe fn CTypeLib2_Release(this: *mut CTypeLib2) -> u32 {
    let address = crate::resolve(0x7600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TypeLibUnloaded@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@@Z
pub unsafe fn OLE_TYPEMGR_TypeLibUnloaded(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x76e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@CTypeInfo2@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn CTypeInfo2_ReleaseTypeAttr(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CTypeInfo2@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn CTypeInfo2_GetTypeAttr(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Layout@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUITypeInfo@@G@Z
pub unsafe fn ElemInfoTable_Layout(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16) -> i32 {
    let address = crate::resolve(0x7968);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfName@ElemInfoTable@@QEAAIKI@Z
pub unsafe fn ElemInfoTable_IndexOfName(this: *mut ElemInfoTable, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x7bf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfMemid@ElemInfoTable@@QEAAIJI@Z
pub unsafe fn ElemInfoTable_IndexOfMemid(this: *mut ElemInfoTable, p0: i32, p1: u32) -> u32 {
    let address = crate::resolve(0x7c30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, i32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CTypeInfo2@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn CTypeInfo2_GetDocumentation(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@CTypeInfo2@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn CTypeInfo2_ReleaseFuncDesc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x81d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CTypeInfo2@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn CTypeInfo2_GetFuncDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureLayedOut@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z
pub unsafe fn CTypeInfo2_EnsureLayedOut(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupFuncDescr@ElemInfoTable@@QEAAJIPEAK@Z
pub unsafe fn ElemInfoTable_LookupFuncDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDescInternal@CTypeInfo2@@QEAAJIPEAPEAUtagFUNCDESC@@K@Z
pub unsafe fn CTypeInfo2_GetFuncDescInternal(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x830c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CTypeInfo2@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CTypeInfo2_Invoke(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsLegalVartype@@YAJG@Z
pub unsafe fn IsLegalVartype(p0: u16) -> i32 {
    let address = crate::resolve(0x9d9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetInvokeArgs@CTypeInfo2@@QEAAJPEAUtagFuncDescr@@PEAVInfoDef@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z
pub unsafe fn CTypeInfo2_GetInvokeArgs(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: i32) -> i32 {
    let address = crate::resolve(0xa0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SysFreeStringImpl@@YAXPEAG@Z
pub unsafe fn SysFreeStringImpl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xaed8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayDestroyData@@YAJPEAUtagSAFEARRAY@@H@Z
pub unsafe fn SafeArrayDestroyData(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0xb100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocCachedMem@APP_DATA@@QEAAPEAXK@Z
pub unsafe fn APP_DATA_AllocCachedMem(this: *mut APP_DATA, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xd7c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut APP_DATA, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeCachedMem@APP_DATA@@QEAAXPEAXK@Z
pub unsafe fn APP_DATA_FreeCachedMem(this: *mut APP_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0xd920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut APP_DATA, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayDestroy@@YAJPEAUtagSAFEARRAY@@H@Z
pub unsafe fn SafeArrayDestroy(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0xda40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayReleaseDescriptor@@YAXPEAUtagSAFEARRAY@@_NK@Z
pub unsafe fn SafeArrayReleaseDescriptor(p0: *mut ::core::ffi::c_void, p1: bool, p2: u32) -> () {
    let address = crate::resolve(0xdde0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseResources@@YAXPEAUtagSAFEARRAY@@PEAXKGK@Z
pub unsafe fn ReleaseResources(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u16, p4: u32) -> () {
    let address = crate::resolve(0xde70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u16, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@OLE_TYPEMGR@@SAJPEAPEAV1@@Z
pub unsafe fn OLE_TYPEMGR_Create(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xe380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_ReadHeader(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xeb18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Map32To64@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
pub unsafe fn HEAP_Map32To64(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0xebc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@ElemInfoTable@@QEAAJPEAVCTypeLib2@@H@Z
pub unsafe fn ElemInfoTable_Read(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0xfe20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsInfoDef@@YAHK@Z
pub unsafe fn IsInfoDef(p0: u32) -> i32 {
    let address = crate::resolve(0x10364);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoOfGuid(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@PEAK@Z
pub unsafe fn CTypeLib2_LookupGuidEntry(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1073c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfInfoDef@CTypeLib2@@QEAAJKPEAPEAVCTypeInfo2@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoOfInfoDef(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x107dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocCTypeInfo2@CTypeLib2@@QEAAJPEAPEAVCTypeInfo2@@@Z
pub unsafe fn CTypeLib2_AllocCTypeInfo2(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1091c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@CTypeLib2@@UEAAJPEAPEAUtagTLIBATTR@@@Z
pub unsafe fn CTypeLib2_GetLibAttr(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTLibAttr@CTypeLib2@@UEAAXPEAUtagTLIBATTR@@@Z
pub unsafe fn CTypeLib2_ReleaseTLibAttr(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x10a70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMalloc@@YAJPEAPEAUIMalloc@@@Z
pub unsafe fn GetMalloc(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10d28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAppData@@YAJPEAPEAUAPP_DATA@@@Z
pub unsafe fn GetAppData(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10ef8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArraySize3@@YAKGKPEAUtagSAFEARRAYBOUND@@@Z
pub unsafe fn SafeArraySize3(p0: u16, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x10f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArrayElementSizeFeatures@@YAJGPEAG0PEAUIRecordInfo@@@Z
pub unsafe fn SafeArrayElementSizeFeatures(p0: u16, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10fb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateFileLockBytesOnHFILE@@YAJHHKKPEAPEAXPEAPEAUILockBytes@@@Z
pub unsafe fn CreateFileLockBytesOnHFILE(p0: i32, p1: i32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1156c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, i32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CTypeLib2@@QEAA@XZ
pub unsafe fn CTypeLib2_CTypeLib2() -> () {
    let address = crate::resolve(0x1192c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitProcessData@@YAJXZ
pub unsafe fn InitProcessData() -> i32 {
    let address = crate::resolve(0x11a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?OaGetEnv@@YAPEADPEBD@Z
pub unsafe fn OaGetEnv(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x11c14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FindTypeLib@@YAJPEBGPEAULoadInfo@@H@Z
pub unsafe fn FindTypeLib(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x11ca8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ErrOpen@@YAJPEBGPEAH@Z
pub unsafe fn ErrOpen(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11db4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadTypeDescrs@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadTypeDescrs(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x11e54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadNames@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadNames(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x11e8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadGuids@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadGuids(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x11ec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_ReadHeap(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11efc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VerifyIsExeOrTlb@@YAJPEAULoadInfo@@@Z
pub unsafe fn VerifyIsExeOrTlb(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12104);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?UninitLoadInfo@@YAXPEAULoadInfo@@@Z
pub unsafe fn UninitLoadInfo(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1238c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CTypeLib2@@QEAA@XZ
pub unsafe fn CTypeLib2_CTypeLib2_2(this: *mut CTypeLib2) -> () {
    let address = crate::resolve(0x123c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseAppData@@YAXXZ
pub unsafe fn ReleaseAppData() -> () {
    let address = crate::resolve(0x12798);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@OLE_TYPEMGR@@QEAAXXZ
pub unsafe fn OLE_TYPEMGR_Release(this: *mut OLE_TYPEMGR) -> () {
    let address = crate::resolve(0x12860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FlushMemCache@APP_DATA@@QEAAXXZ
pub unsafe fn APP_DATA_FlushMemCache(this: *mut APP_DATA) -> () {
    let address = crate::resolve(0x128d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut APP_DATA) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??3@YAXPEAX@Z
pub unsafe fn operator_delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x12980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Unload@HEAP@@QEAAXXZ
pub unsafe fn HEAP_Unload(this: *mut HEAP) -> () {
    let address = crate::resolve(0x12998);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Destroy@CTypeInfo2@@QEAAXXZ
pub unsafe fn CTypeInfo2_Destroy(this: *mut CTypeInfo2) -> () {
    let address = crate::resolve(0x12a74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteCTypeInfo2@CTypeLib2@@QEAAXPEAVCTypeInfo2@@@Z
pub unsafe fn CTypeLib2_DeleteCTypeInfo2(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x12b04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOffsetOfResource@@YAJHPEADHPEAU_IMAGE_DOS_HEADER@@PEAJ2@Z
pub unsafe fn GetOffsetOfResource(p0: i32, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12b3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRsrcDirEntry@@YAJHKPEAGKPEAU_IMAGE_RESOURCE_DIRECTORY_ENTRY@@@Z
pub unsafe fn GetRsrcDirEntry(p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?HrCurPos@@YAJHPEAK@Z
pub unsafe fn HrCurPos(p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1312c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1FileLockBytesMemory@@IEAA@XZ
pub unsafe fn FileLockBytesMemory_FileLockBytesMemory(this: *mut FileLockBytesMemory) -> () {
    let address = crate::resolve(0x13228);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseProcessData@@YAXXZ
pub unsafe fn ReleaseProcessData() -> () {
    let address = crate::resolve(0x13338);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?ProxyStubCLSIDOfInterface@@YAJAEBU_GUID@@PEAU1@@Z
pub unsafe fn ProxyStubCLSIDOfInterface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x133cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CStubWrapper@@UEAA@XZ
pub unsafe fn CStubWrapper_CStubWrapper(this: *mut CStubWrapper) -> () {
    let address = crate::resolve(0x13520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxy@CPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z
pub unsafe fn CPSFactory_CreateProxy(this: *mut CPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x136e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsAutomationCLSID@@YAHAEBU_GUID@@@Z
pub unsafe fn IsAutomationCLSID(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13a04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStub@CPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CPSFactory_CreateStub(this: *mut CPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13af0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSFactory_QueryInterface(this: *mut CPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13d80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubWrapper_Connect(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@FileLockBytesMemory@@UEAAKXZ
pub unsafe fn FileLockBytesMemory_Release(this: *mut FileLockBytesMemory) -> u32 {
    let address = crate::resolve(0x13fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubRecordInfoCF@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfoCF_QueryInterface(this: *mut CStubRecordInfoCF, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitDateInfo@@YAJH@Z
pub unsafe fn InitDateInfo(p0: i32) -> i32 {
    let address = crate::resolve(0x14050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitNumInfo@@YAJH@Z
pub unsafe fn InitNumInfo(p0: i32) -> i32 {
    let address = crate::resolve(0x140b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CStubWrapper_vector_deleting_destructor(this: *mut CStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x14120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECUnivStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CUnivStubWrapper_vector_deleting_destructor(this: *mut CUnivStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x14120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUnivStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CStubWrapper_scalar_deleting_destructor(this: *mut CStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x14120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCUnivStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CUnivStubWrapper_scalar_deleting_destructor(this: *mut CUnivStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x14120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUnivStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfIIDFwd@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@H@Z
pub unsafe fn GetTypeInfoOfIIDFwd(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x1415c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SzLibIdOfIID@@YAJAEBU_GUID@@PEAGJ11PEAH@Z
pub unsafe fn SzLibIdOfIID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14728);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MapIIDToFusionTypeInfo@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn MapIIDToFusionTypeInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x148e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfIID@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn GetTypeInfoOfIID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x149c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RegOpenOtherKeyExW@@YAJPEAUHKEY__@@PEBGKKPEAPEAU1@PEAG@Z
pub unsafe fn RegOpenOtherKeyExW(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SuspendImpersonate@@YAJPEAPEAX@Z
pub unsafe fn SuspendImpersonate(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15034);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CalculateHklmOnlyClassicCOMCatalogGlobalOptionStatus@@YAJXZ
pub unsafe fn CalculateHklmOnlyClassicCOMCatalogGlobalOptionStatus() -> i32 {
    let address = crate::resolve(0x150a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUserHiveOK@@YAJPEAXPEAH@Z
pub unsafe fn IsUserHiveOK(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15188);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUIAccessToken@@YAJPEAXPEAH@Z
pub unsafe fn IsUIAccessToken(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15278);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ResumeImpersonate@@YAXPEAX@Z
pub unsafe fn ResumeImpersonate(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x152d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FIsLCID@@YAHPEBG@Z
pub unsafe fn FIsLCID(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubWrapper_QueryInterface(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x153d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CUnivStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CUnivStubWrapper_Invoke(this: *mut CUnivStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUnivStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FExistsRegisteredTypelib@@YAHPEAUHKEY__@@PEBGPEAPEBG@Z
pub unsafe fn FExistsRegisteredTypelib(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x156f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBestLcidMatch@@YAJPEAUHKEY__@@KPEAKPEAPEBG@Z
pub unsafe fn GetBestLcidMatch(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x157d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeLibPathFromRegistry@@YAJPEBGGGKHKPEAG11@Z
pub unsafe fn GetTypeLibPathFromRegistry(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: u32, p4: i32, p5: u32, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x158b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16, u32, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenTypeLibKey@@YAJPEBGGGHPEAUTLIBKEY@@PEAG2@Z
pub unsafe fn OpenTypeLibKey(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: i32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x16040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1TLIBKEY@@QEAA@XZ
pub unsafe fn TLIBKEY_TLIBKEY(this: *mut TLIBKEY) -> () {
    let address = crate::resolve(0x16374);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TLIBKEY) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CNumInfo@@QEAAKXZ
pub unsafe fn CNumInfo_Release(this: *mut CNumInfo) -> u32 {
    let address = crate::resolve(0x16a7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CNumInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CNumInfo@@QEAA@XZ
pub unsafe fn CNumInfo_CNumInfo(this: *mut CNumInfo) -> () {
    let address = crate::resolve(0x16ad8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CNumInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CDateInfo@@SAJKKPEAPEAV1@PEAPEAD@Z
pub unsafe fn CDateInfo_Create(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x16ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDateWindow@@YAJKPEAUtagDATEINFO@@K@Z
pub unsafe fn GetDateWindow(p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x16e04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CDateInfo@@AEAAJKKPEAPEAD@Z
pub unsafe fn CDateInfo_Init(this: *mut CDateInfo, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x16fcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDateInfo, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeGetLocaleInfoPooled@@YAJPEAUtagDATEINFO@@KPEAPEAGPEAH@Z
pub unsafe fn SafeGetLocaleInfoPooled(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17e14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeGetLocaleInfo@@YAJKKPEAGH@Z
pub unsafe fn SafeGetLocaleInfo(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x17ec8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MulPower10@@YAJPEANNH@Z
pub unsafe fn MulPower10(p0: *mut ::core::ffi::c_void, p1: f64, p2: i32) -> i32 {
    let address = crate::resolve(0x18d74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, f64, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CNumInfo@@SAJKKPEAPEAV1@PEAPEAD@Z
pub unsafe fn CNumInfo_Create(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CNumInfo@@AEAAJKKPEAPEAD@Z
pub unsafe fn CNumInfo_Init(this: *mut CNumInfo, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19858);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CNumInfo, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ISOADIGIT@@YAHKG@Z
pub unsafe fn ISOADIGIT(p0: u32, p1: u16) -> i32 {
    let address = crate::resolve(0x19dcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u16) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitializeUserCalendars@@YAXXZ
pub unsafe fn InitializeUserCalendars() -> () {
    let address = crate::resolve(0x1a078);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?DpMul@@YAXAEAUDBLPREC@@0@Z
pub unsafe fn DpMul(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1a104);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNumInfo@@YAJKKPEAPEAUtagNUMINFO@@@Z
pub unsafe fn GetNumInfo(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a2a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?fnDblPower10@@YANH@Z
pub unsafe fn fnDblPower10(p0: i32) -> f64 {
    let address = crate::resolve(0x1a4f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> f64 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Decrement@?$RefCountMap@PEAG@@QEAAHPEAG@Z
pub unsafe fn RefCountMap_unsigned_short_Decrement(this: *mut RefCountMap_unsigned_short, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocChunk2@HEAP@@AEAAJPEAKKK@Z
pub unsafe fn HEAP_AllocChunk2(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> i32 {
    let address = crate::resolve(0x1a770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Decrement@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_Decrement(this: *mut RefCountMap_struct_tagSAFEARRAY, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1aa70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayFreeData@@YAXPEAX@Z
pub unsafe fn SafeArrayFreeData(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1aab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Get@?$RefCountMap@PEAX@@QEAAHPEAX@Z
pub unsafe fn RefCountMap_void_Get(this: *mut RefCountMap_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ab20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Decrement@?$RefCountMap@PEAX@@QEAAHPEAX@Z
pub unsafe fn RefCountMap_void_Decrement(this: *mut RefCountMap_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ab60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Get@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_Get(this: *mut RefCountMap_struct_tagSAFEARRAY, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1accc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadBytes@CTypeLib2@@QEAAJPEAXK@Z
pub unsafe fn CTypeLib2_ReadBytes(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1bc10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?MarkAllForReLayout@CTypeLib2@@AEAAXXZ
pub unsafe fn CTypeLib2_MarkAllForReLayout(this: *mut CTypeLib2) -> () {
    let address = crate::resolve(0x1bca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$RefCountMap@PEAX@@QEAA@XZ
pub unsafe fn RefCountMap_void_RefCountMap_void() -> () {
    let address = crate::resolve(0x1bf94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAA@XZ
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_RefCountMap_struct_tagSAFEARRAY() -> () {
    let address = crate::resolve(0x1bfd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$RefCountMap@PEAG@@QEAA@XZ
pub unsafe fn RefCountMap_unsigned_short_RefCountMap_unsigned_short() -> () {
    let address = crate::resolve(0x1c014);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CCriticalSection@ATL@@QEAA@XZ
pub unsafe fn ATL_CCriticalSection_CCriticalSection() -> () {
    let address = crate::resolve(0x1c054);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubWrapper@@UEAAXXZ
pub unsafe fn CStubWrapper_Disconnect(this: *mut CStubWrapper) -> () {
    let address = crate::resolve(0x1c320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ
pub unsafe fn wil_details_GetNtDllModuleHandle() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1c3ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?EmptyTheList@InfodefOffsetsPatched@@QEAAXXZ
pub unsafe fn InfodefOffsetsPatched_EmptyTheList(this: *mut InfodefOffsetsPatched) -> () {
    let address = crate::resolve(0x1c424);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InfodefOffsetsPatched) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubWrapper@@UEAAKXZ
pub unsafe fn CStubWrapper_Release(this: *mut CStubWrapper) -> u32 {
    let address = crate::resolve(0x1c460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CTypeInfo2@@UEAAJIPEAK@Z
pub unsafe fn CTypeInfo2_GetRefTypeOfImplType(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1c590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeDual@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z
pub unsafe fn CTypeInfo2_MakeDual(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1c868);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UITypeInfo@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ITypeInfo_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_ITypeInfo) -> u32 {
    let address = crate::resolve(0x1ceec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ITypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UITypeLibCatalogInternal@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ITypeLibCatalogInternal_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_ITypeLibCatalogInternal) -> u32 {
    let address = crate::resolve(0x1ceec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ITypeLibCatalogInternal) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalAddRef@CTypeInfo2@@QEAAXXZ
pub unsafe fn CTypeInfo2_InternalAddRef(this: *mut CTypeInfo2) -> () {
    let address = crate::resolve(0x1cf24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$RefCountMap@PEAG@@QEAA@XZ
pub unsafe fn RefCountMap_unsigned_short_RefCountMap_unsigned_short_2(this: *mut RefCountMap_unsigned_short) -> () {
    let address = crate::resolve(0x1cf54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$RefCountMap@PEAX@@QEAA@XZ
pub unsafe fn RefCountMap_void_RefCountMap_void_2(this: *mut RefCountMap_void) -> () {
    let address = crate::resolve(0x1cfc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAA@XZ
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_RefCountMap_struct_tagSAFEARRAY_2(this: *mut RefCountMap_struct_tagSAFEARRAY) -> () {
    let address = crate::resolve(0x1d004);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CTypeInfo2@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_GetVarDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1d2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupVarDescr@ElemInfoTable@@QEAAJIPEAK@Z
pub unsafe fn ElemInfoTable_LookupVarDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1d488);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QtrOfHandle@HEAP@@QEBAPEAEK@Z
pub unsafe fn HEAP_QtrOfHandle(this: *const HEAP, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1da48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const HEAP, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ExtractValueProperty@@YAJPEAUIDispatch@@KPEAUtagVARIANT@@@Z
pub unsafe fn ExtractValueProperty(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1da8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@CTypeInfo2@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_ReleaseVarDesc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1db20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDateInfo@@QEAAKXZ
pub unsafe fn CDateInfo_Release(this: *mut CDateInfo) -> u32 {
    let address = crate::resolve(0x1dc5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDateInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GenericTypeLibOLE@@UEAAKXZ
pub unsafe fn GenericTypeLibOLE_AddRef(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x1dd40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@GenericTypeLibOLE@@UEAAIXZ
pub unsafe fn GenericTypeLibOLE_GetTypeInfoCount(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x1dd60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@@Z
pub unsafe fn GenericTypeLibOLE_SetGuid(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1dd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@GenericTypeLibOLE@@UEAAJK@Z
pub unsafe fn GenericTypeLibOLE_SetHelpContext(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x1dda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@GenericTypeLibOLE@@UEAAJGG@Z
pub unsafe fn GenericTypeLibOLE_SetVersion(this: *mut GenericTypeLibOLE, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x1ddc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CDispTypeInfo@@UEAAKXZ
pub unsafe fn CDispTypeInfo_AddRef(this: *mut CDispTypeInfo) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@COleAutomationPSFactory@@UEAAKXZ
pub unsafe fn COleAutomationPSFactory_AddRef(this: *mut COleAutomationPSFactory) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubDisp@@UEAAKXZ
pub unsafe fn CStubDisp_AddRef(this: *mut CStubDisp) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubEnumVARIANT@@UEAAKXZ
pub unsafe fn CStubEnumVARIANT_AddRef(this: *mut CStubEnumVARIANT) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubSupportErrorInfo@@UEAAKXZ
pub unsafe fn CStubSupportErrorInfo_AddRef(this: *mut CStubSupportErrorInfo) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubTypeComp@@UEAAKXZ
pub unsafe fn CStubTypeComp_AddRef(this: *mut CStubTypeComp) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubTypeInfo@@UEAAKXZ
pub unsafe fn CStubTypeInfo_AddRef(this: *mut CStubTypeInfo) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubTypeLib@@UEAAKXZ
pub unsafe fn CStubTypeLib_AddRef(this: *mut CStubTypeLib) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubWrapper@@UEAAKXZ
pub unsafe fn CStubWrapper_AddRef(this: *mut CStubWrapper) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@FileLockBytes@@UEAAKXZ
pub unsafe fn FileLockBytes_AddRef(this: *mut FileLockBytes) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@FileLockBytesMemory@@UEAAKXZ
pub unsafe fn FileLockBytesMemory_AddRef(this: *mut FileLockBytesMemory) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GEN_CONNECTIONPOINT@@UEAAKXZ
pub unsafe fn GEN_CONNECTIONPOINT_AddRef(this: *mut GEN_CONNECTIONPOINT) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GEN_CPCONTAINER@@UEAAKXZ
pub unsafe fn GEN_CPCONTAINER_AddRef(this: *mut GEN_CPCONTAINER) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GTLibStorage@@UEAAKXZ
pub unsafe fn GTLibStorage_AddRef(this: *mut GTLibStorage) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GTLibStream@@UEAAKXZ
pub unsafe fn GTLibStream_AddRef(this: *mut GTLibStream) -> u32 {
    let address = crate::resolve(0x1de10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Clone@GTLibStream@@UEAAJPEAPEAUIStream@@@Z
pub unsafe fn GTLibStream_Clone(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1de30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Commit@GTLibStream@@UEAAJK@Z
pub unsafe fn GTLibStream_Commit(this: *mut GTLibStream, p0: u32) -> i32 {
    let address = crate::resolve(0x1de40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CopyTo@GTLibStorage@@UEAAJKPEBU_GUID@@PEAPEAGPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_CopyTo(this: *mut GTLibStorage, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1de50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStorage@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_CreateStorage(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1de70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyElement@GTLibStorage@@UEAAJPEBG@Z
pub unsafe fn GTLibStorage_DestroyElement(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1de80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumElements@GTLibStorage@@UEAAJKPEAXKPEAPEAUIEnumSTATSTG@@@Z
pub unsafe fn GTLibStorage_EnumElements(this: *mut GTLibStorage, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1de90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?MoveElementTo@GTLibStorage@@UEAAJPEBGPEAUIStorage@@0K@Z
pub unsafe fn GTLibStorage_MoveElementTo(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x1deb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenStorage@GTLibStorage@@UEAAJPEBGPEAUIStorage@@KPEAPEAGKPEAPEAU2@@Z
pub unsafe fn GTLibStorage_OpenStorage(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1dec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?RenameElement@GTLibStorage@@UEAAJPEBG0@Z
pub unsafe fn GTLibStorage_RenameElement(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ded0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Revert@GTLibStorage@@UEAAJXZ
pub unsafe fn GTLibStorage_Revert(this: *mut GTLibStorage) -> i32 {
    let address = crate::resolve(0x1dee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Revert@GTLibStream@@UEAAJXZ
pub unsafe fn GTLibStream_Revert(this: *mut GTLibStream) -> i32 {
    let address = crate::resolve(0x1def0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetClass@GTLibStorage@@UEAAJAEBU_GUID@@@Z
pub unsafe fn GTLibStorage_SetClass(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1df00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetElementTimes@GTLibStorage@@UEAAJPEBGPEBU_FILETIME@@11@Z
pub unsafe fn GTLibStorage_SetElementTimes(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1df20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetStateBits@GTLibStorage@@UEAAJKK@Z
pub unsafe fn GTLibStorage_SetStateBits(this: *mut GTLibStorage, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x1df40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@GTLibStorage@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn GTLibStorage_Stat(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1df50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@GTLibStream@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn GTLibStream_Stat(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1df90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Flush@FileLockBytes@@UEAAJXZ
pub unsafe fn FileLockBytes_Flush(this: *mut FileLockBytes) -> i32 {
    let address = crate::resolve(0x1dfb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Flush@FileLockBytesMemory@@UEAAJXZ
pub unsafe fn FileLockBytesMemory_Flush(this: *mut FileLockBytesMemory) -> i32 {
    let address = crate::resolve(0x1dfb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@FileLockBytes@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn FileLockBytes_Stat(this: *mut FileLockBytes, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1dfe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@FileLockBytesMemory@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn FileLockBytesMemory_Stat(this: *mut FileLockBytesMemory, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1dfe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GENPROJ_TYPEBIND@@UEAAXXZ
pub unsafe fn GENPROJ_TYPEBIND_AddRef(this: *mut GENPROJ_TYPEBIND) -> () {
    let address = crate::resolve(0x1e010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAlignment@GENPROJ_TYPEBIND@@UEAAGXZ
pub unsafe fn GENPROJ_TYPEBIND_GetAlignment(this: *mut GENPROJ_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSize@GENPROJ_TYPEBIND@@UEAAGXZ
pub unsafe fn GENPROJ_TYPEBIND_GetCbSize(this: *mut GENPROJ_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@GENPROJ_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z
pub unsafe fn GENPROJ_TYPEBIND_GetTypeInfo(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsProtocol@GENPROJ_TYPEBIND@@UEAAHXZ
pub unsafe fn GENPROJ_TYPEBIND_IsProtocol(this: *mut GENPROJ_TYPEBIND) -> i32 {
    let address = crate::resolve(0x1e070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadTextLine@DOCFILE_STREAM@@UEAAJPEADI@Z
pub unsafe fn DOCFILE_STREAM_ReadTextLine(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1e080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@STL_TYPEINFO@@UEAAJIPEAUtagFUNCDESC@@@Z
pub unsafe fn STL_TYPEINFO_AddFuncDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@STL_TYPEINFO@@UEAAJIK@Z
pub unsafe fn STL_TYPEINFO_AddImplType(this: *mut STL_TYPEINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x1e0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddRefTypeInfo@STL_TYPEINFO@@UEAAJPEAUITypeInfo@@PEAK@Z
pub unsafe fn STL_TYPEINFO_AddRefTypeInfo(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e0b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@STL_TYPEINFO@@UEAAJIPEAUtagVARDESC@@@Z
pub unsafe fn STL_TYPEINFO_AddVarDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e0c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllDepReady@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_AllDepReady(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x1e0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BeginDepIteration@GEN_DTINFO@@UEAAJPEAPEAUTINODE@@PEAPEAPEAU2@@Z
pub unsafe fn GEN_DTINFO_BeginDepIteration(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e0f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@STL_TYPEINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn STL_TYPEINFO_CreateInstance(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DefineFuncAsDllEntry@STL_TYPEINFO@@UEAAJIPEAG0@Z
pub unsafe fn STL_TYPEINFO_DefineFuncAsDllEntry(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EndDepIteration@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_EndDepIteration(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x1e120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSizeVft@DYN_TYPEBIND@@UEAAGXZ
pub unsafe fn DYN_TYPEBIND_GetCbSizeVft(this: *mut DYN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@STL_TYPEINFO@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn STL_TYPEINFO_GetDocumentation(this: *mut STL_TYPEINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEmbeddedTypeInfo@GEN_DTINFO@@UEAAJPEAGPEAPEAVTYPEINFO@@@Z
pub unsafe fn GEN_DTINFO_GetEmbeddedTypeInfo(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn STL_TYPEINFO_GetFuncDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@STL_TYPEINFO@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn STL_TYPEINFO_GetIDsOfNames(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@STL_TYPEINFO@@UEAAJIPEAH@Z
pub unsafe fn STL_TYPEINFO_GetImplTypeFlags(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e1a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@STL_TYPEINFO@@UEAAJJPEAPEAG@Z
pub unsafe fn STL_TYPEINFO_GetMops(this: *mut STL_TYPEINFO, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e1b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@STL_TYPEINFO@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn STL_TYPEINFO_GetNames(this: *mut STL_TYPEINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e1c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@STL_TYPEINFO@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn STL_TYPEINFO_GetRefTypeInfo(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e1d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@STL_TYPEINFO@@UEAAJIPEAK@Z
pub unsafe fn STL_TYPEINFO_GetRefTypeOfImplType(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e1e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@STL_TYPEINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn STL_TYPEINFO_GetTypeAttr(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e1f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@STL_TYPEINFO@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn STL_TYPEINFO_GetTypeComp(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFixups@GEN_DTINFO@@UEAAJPEAPEAVTYPEFIXUPS@@@Z
pub unsafe fn GEN_DTINFO_GetTypeFixups(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn STL_TYPEINFO_GetVarDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InitializeIteration@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_InitializeIteration(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x1e230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayOut@STL_TYPEINFO@@UEAAJXZ
pub unsafe fn STL_TYPEINFO_LayOut(this: *mut STL_TYPEINFO) -> i32 {
    let address = crate::resolve(0x1e250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?NotReady@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_NotReady(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x1e260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepareForDestruction@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_PrepareForDestruction(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepareForDestruction@STL_TYPEINFO@@UEAAXXZ
pub unsafe fn STL_TYPEINFO_PrepareForDestruction(this: *mut STL_TYPEINFO) -> () {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@STL_TYPEINFO@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn STL_TYPEINFO_ReleaseFuncDesc(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e2a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@STL_TYPEINFO@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn STL_TYPEINFO_ReleaseTypeAttr(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e2b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@CDispTypeInfo@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn CDispTypeInfo_ReleaseVarDesc(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e2c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@STL_TYPEINFO@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn STL_TYPEINFO_ReleaseVarDesc(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e2c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAlignment@GEN_DTINFO@@UEAAJG@Z
pub unsafe fn GEN_DTINFO_SetAlignment(this: *mut GEN_DTINFO, p0: u16) -> i32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAlignment@STL_TYPEINFO@@UEAAJG@Z
pub unsafe fn STL_TYPEINFO_SetAlignment(this: *mut STL_TYPEINFO, p0: u16) -> i32 {
    let address = crate::resolve(0x1e2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@STL_TYPEINFO@@UEAAJPEAG@Z
pub unsafe fn STL_TYPEINFO_SetDocString(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNames@STL_TYPEINFO@@UEAAJIPEAPEADI@Z
pub unsafe fn STL_TYPEINFO_SetFuncAndParamNames(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x1e310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@STL_TYPEINFO@@UEAAJIPEAG@Z
pub unsafe fn STL_TYPEINFO_SetFuncDocString(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@STL_TYPEINFO@@UEAAJIK@Z
pub unsafe fn STL_TYPEINFO_SetFuncHelpContext(this: *mut STL_TYPEINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x1e330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@STL_TYPEINFO@@UEAAJAEBU_GUID@@@Z
pub unsafe fn STL_TYPEINFO_SetGuid(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@STL_TYPEINFO@@UEAAJK@Z
pub unsafe fn STL_TYPEINFO_SetHelpContext(this: *mut STL_TYPEINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x1e350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeFlags@STL_TYPEINFO@@UEAAJIH@Z
pub unsafe fn STL_TYPEINFO_SetImplTypeFlags(this: *mut STL_TYPEINFO, p0: u32, p1: i32) -> i32 {
    let address = crate::resolve(0x1e360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMops@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetMops(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMops@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetMops(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMops@STL_TYPEINFO@@UEAAJIPEAG@Z
pub unsafe fn STL_TYPEINFO_SetMops(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSchema@CTypeInfo2@@UEAAJPEAG@Z
pub unsafe fn CTypeInfo2_SetSchema(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSchema@GEN_DTINFO@@UEAAJPEAG@Z
pub unsafe fn GEN_DTINFO_SetSchema(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSchema@STL_TYPEINFO@@UEAAJPEAG@Z
pub unsafe fn STL_TYPEINFO_SetSchema(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDescAlias@STL_TYPEINFO@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn STL_TYPEINFO_SetTypeDescAlias(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeFlags@STL_TYPEINFO@@UEAAJI@Z
pub unsafe fn STL_TYPEINFO_SetTypeFlags(this: *mut STL_TYPEINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x1e3c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeIdldesc@CTypeInfo2@@UEAAJPEAUtagIDLDESC@@@Z
pub unsafe fn CTypeInfo2_SetTypeIdldesc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e3d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeIdldesc@GEN_DTINFO@@UEAAJPEAUtagIDLDESC@@@Z
pub unsafe fn GEN_DTINFO_SetTypeIdldesc(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e3d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeIdldesc@STL_TYPEINFO@@UEAAJPEAUtagIDLDESC@@@Z
pub unsafe fn STL_TYPEINFO_SetTypeIdldesc(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e3e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@STL_TYPEINFO@@UEAAJIPEAG@Z
pub unsafe fn STL_TYPEINFO_SetVarDocString(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@STL_TYPEINFO@@UEAAJIK@Z
pub unsafe fn STL_TYPEINFO_SetVarHelpContext(this: *mut STL_TYPEINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x1e400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@STL_TYPEINFO@@UEAAJIPEAD@Z
pub unsafe fn STL_TYPEINFO_SetVarName(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@STL_TYPEINFO@@UEAAJGG@Z
pub unsafe fn STL_TYPEINFO_SetVersion(this: *mut STL_TYPEINFO, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x1e420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@STL_TYPEINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn STL_TYPEINFO_Invoke(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CDefnTypeComp@@UEAAKXZ
pub unsafe fn CDefnTypeComp_AddRef(this: *mut CDefnTypeComp) -> u32 {
    let address = crate::resolve(0x1e440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPriv@CProxUniv@@UEAAKXZ
pub unsafe fn CProxUniv_CPriv_AddRef(this: *mut CProxUniv_CPriv) -> u32 {
    let address = crate::resolve(0x1e440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubUniv@@UEAAKXZ
pub unsafe fn CStubUniv_AddRef(this: *mut CStubUniv) -> u32 {
    let address = crate::resolve(0x1e440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAlignment@DYN_TYPEBIND@@UEAAGXZ
pub unsafe fn DYN_TYPEBIND_GetAlignment(this: *mut DYN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e480);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSize@DYN_TYPEBIND@@UEAAGXZ
pub unsafe fn DYN_TYPEBIND_GetCbSize(this: *mut DYN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOPvft@DYN_TYPEBIND@@UEAAJXZ
pub unsafe fn DYN_TYPEBIND_GetOPvft(this: *mut DYN_TYPEBIND) -> i32 {
    let address = crate::resolve(0x1e4a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@DEFN_TYPEBIND@@UEAAJKPEADI@Z
pub unsafe fn DEFN_TYPEBIND_BindType(this: *mut DEFN_TYPEBIND, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x1e4d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSizeVft@DEFN_TYPEBIND@@UEAAGXZ
pub unsafe fn DEFN_TYPEBIND_GetCbSizeVft(this: *mut DEFN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e4e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ
pub unsafe fn DEFN_TYPEBIND_GetOPvft(this: *mut DEFN_TYPEBIND) -> i32 {
    let address = crate::resolve(0x1e4f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsLaidOut@DYN_TYPEMEMBERS@@UEAAHXZ
pub unsafe fn DYN_TYPEMEMBERS_IsLaidOut(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x1e520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CTypeLib2@@UEAAKXZ
pub unsafe fn CTypeLib2_AddRef(this: *mut CTypeLib2) -> u32 {
    let address = crate::resolve(0x1e540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CTypeLib2@@UEAAIXZ
pub unsafe fn CTypeLib2_GetTypeInfoCount(this: *mut CTypeLib2) -> u32 {
    let address = crate::resolve(0x1e560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@CTypeLib2@@UEAAJK@Z
pub unsafe fn CTypeLib2_SetHelpContext(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x1e570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpStringContext@CTypeLib2@@UEAAJK@Z
pub unsafe fn CTypeLib2_SetHelpStringContext(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x1e590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CDispTypeInfo@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDispTypeInfo_CreateInstance(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e5d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CDispTypeInfo@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn CDispTypeInfo_GetContainingTypeLib(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e5e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CDispTypeInfo@@UEAAJIPEAH@Z
pub unsafe fn CDispTypeInfo_GetImplTypeFlags(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@CDispTypeInfo@@UEAAJJPEAPEAG@Z
pub unsafe fn CDispTypeInfo_GetMops(this: *mut CDispTypeInfo, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CDispTypeInfo@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CDispTypeInfo_GetTypeComp(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn CDispTypeInfo_GetVarDesc(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStdDispUnkImpl@@UEAAKXZ
pub unsafe fn CStdDispUnkImpl_AddRef(this: *mut CStdDispUnkImpl) -> u32 {
    let address = crate::resolve(0x1e640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDispUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CDispWrapper@CDispStubWrapper@@UEAAKXZ
pub unsafe fn CDispStubWrapper_CDispWrapper_AddRef(this: *mut CDispStubWrapper_CDispWrapper) -> u32 {
    let address = crate::resolve(0x1e660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper_CDispWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSFactory@@UEAAKXZ
pub unsafe fn CPSFactory_AddRef(this: *mut CPSFactory) -> u32 {
    let address = crate::resolve(0x1e660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubRecordInfo@@UEAAKXZ
pub unsafe fn CStubRecordInfo_AddRef(this: *mut CStubRecordInfo) -> u32 {
    let address = crate::resolve(0x1e660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubRecordInfoCF@@UEAAKXZ
pub unsafe fn CStubRecordInfoCF_AddRef(this: *mut CStubRecordInfoCF) -> u32 {
    let address = crate::resolve(0x1e660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DisconnectObject@CRecordInfo@@UEAAJK@Z
pub unsafe fn CRecordInfo_DisconnectObject(this: *mut CRecordInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x1e670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DisconnectObject@CStubRecordInfo@@UEAAJK@Z
pub unsafe fn CStubRecordInfo_DisconnectObject(this: *mut CStubRecordInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x1e680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMarshalSizeMax@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z
pub unsafe fn CRecordInfo_GetMarshalSizeMax(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMarshalSizeMax@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z
pub unsafe fn CStubRecordInfo_GetMarshalSizeMax(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e6b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnmarshalClass@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z
pub unsafe fn CRecordInfo_GetUnmarshalClass(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e6c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnmarshalClass@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z
pub unsafe fn CStubRecordInfo_GetUnmarshalClass(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?LockServer@CStubRecordInfoCF@@UEAAJH@Z
pub unsafe fn CStubRecordInfoCF_LockServer(this: *mut CStubRecordInfoCF, p0: i32) -> i32 {
    let address = crate::resolve(0x1e6f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z
pub unsafe fn CStubRecordInfo_MarshalInterface(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let address = crate::resolve(0x1e700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSFactory@@UEAAKXZ
pub unsafe fn CPSFactory_Release(this: *mut CPSFactory) -> u32 {
    let address = crate::resolve(0x1e710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubRecordInfo@@UEAAKXZ
pub unsafe fn CStubRecordInfo_Release(this: *mut CStubRecordInfo) -> u32 {
    let address = crate::resolve(0x1e710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubRecordInfoCF@@UEAAKXZ
pub unsafe fn CStubRecordInfoCF_Release(this: *mut CStubRecordInfoCF) -> u32 {
    let address = crate::resolve(0x1e710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalData@CRecordInfo@@UEAAJPEAUIStream@@@Z
pub unsafe fn CRecordInfo_ReleaseMarshalData(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalData@CStubRecordInfo@@UEAAJPEAUIStream@@@Z
pub unsafe fn CStubRecordInfo_ReleaseMarshalData(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnmarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CRecordInfo_UnmarshalInterface(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubUniv@@UEAAJPEAPEAX@Z
pub unsafe fn CStubUniv_DebugServerQueryInterface(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubDisp@@UEAAXPEAX@Z
pub unsafe fn CStubDisp_DebugServerRelease(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubEnumVARIANT@@UEAAXPEAX@Z
pub unsafe fn CStubEnumVARIANT_DebugServerRelease(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubSupportErrorInfo@@UEAAXPEAX@Z
pub unsafe fn CStubSupportErrorInfo_DebugServerRelease(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubTypeComp@@UEAAXPEAX@Z
pub unsafe fn CStubTypeComp_DebugServerRelease(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubTypeInfo@@UEAAXPEAX@Z
pub unsafe fn CStubTypeInfo_DebugServerRelease(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubTypeLib@@UEAAXPEAX@Z
pub unsafe fn CStubTypeLib_DebugServerRelease(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubUniv@@UEAAXPEAX@Z
pub unsafe fn CStubUniv_DebugServerRelease(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPDProxImpl@@UEAAKXZ
pub unsafe fn CPDProxImpl_AddRef(this: *mut CPDProxImpl) -> u32 {
    let address = crate::resolve(0x1e790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPDUnkImpl@@UEAAKXZ
pub unsafe fn CPDUnkImpl_AddRef(this: *mut CPDUnkImpl) -> u32 {
    let address = crate::resolve(0x1e7b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPEVProxImpl@@UEAAKXZ
pub unsafe fn CPEVProxImpl_AddRef(this: *mut CPEVProxImpl) -> u32 {
    let address = crate::resolve(0x1e7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSupErrProxImpl@@UEAAKXZ
pub unsafe fn CPSupErrProxImpl_AddRef(this: *mut CPSupErrProxImpl) -> u32 {
    let address = crate::resolve(0x1e7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTIProxImpl@@UEAAKXZ
pub unsafe fn CPTIProxImpl_AddRef(this: *mut CPTIProxImpl) -> u32 {
    let address = crate::resolve(0x1e7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPEVUnkImpl@@UEAAKXZ
pub unsafe fn CPEVUnkImpl_AddRef(this: *mut CPEVUnkImpl) -> u32 {
    let address = crate::resolve(0x1e7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSupErrUnkImpl@@UEAAKXZ
pub unsafe fn CPSupErrUnkImpl_AddRef(this: *mut CPSupErrUnkImpl) -> u32 {
    let address = crate::resolve(0x1e7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTIUnkImpl@@UEAAKXZ
pub unsafe fn CPTIUnkImpl_AddRef(this: *mut CPTIUnkImpl) -> u32 {
    let address = crate::resolve(0x1e7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CPTITypeInfoImpl@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn CPTITypeInfoImpl_GetIDsOfNames(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CPTITypeInfoImpl@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CPTITypeInfoImpl_Invoke(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTCompProxImpl@@UEAAKXZ
pub unsafe fn CPTCompProxImpl_AddRef(this: *mut CPTCompProxImpl) -> u32 {
    let address = crate::resolve(0x1e830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTLibProxImpl@@UEAAKXZ
pub unsafe fn CPTLibProxImpl_AddRef(this: *mut CPTLibProxImpl) -> u32 {
    let address = crate::resolve(0x1e830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTCompUnkImpl@@UEAAKXZ
pub unsafe fn CPTCompUnkImpl_AddRef(this: *mut CPTCompUnkImpl) -> u32 {
    let address = crate::resolve(0x1e850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTLibUnkImpl@@UEAAKXZ
pub unsafe fn CPTLibUnkImpl_AddRef(this: *mut CPTLibUnkImpl) -> u32 {
    let address = crate::resolve(0x1e850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubDisp@@UEAAJPEAPEAX@Z
pub unsafe fn CStubDisp_DebugServerQueryInterface(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubEnumVARIANT@@UEAAJPEAPEAX@Z
pub unsafe fn CStubEnumVARIANT_DebugServerQueryInterface(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubSupportErrorInfo@@UEAAJPEAPEAX@Z
pub unsafe fn CStubSupportErrorInfo_DebugServerQueryInterface(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubTypeComp@@UEAAJPEAPEAX@Z
pub unsafe fn CStubTypeComp_DebugServerQueryInterface(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubTypeInfo@@UEAAJPEAPEAX@Z
pub unsafe fn CStubTypeInfo_DebugServerQueryInterface(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubTypeLib@@UEAAJPEAPEAX@Z
pub unsafe fn CStubTypeLib_DebugServerQueryInterface(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStreamOnBuffer@@UEAAKXZ
pub unsafe fn CStreamOnBuffer_AddRef(this: *mut CStreamOnBuffer) -> u32 {
    let address = crate::resolve(0x1e8b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Clone@CStreamOnBuffer@@UEAAJPEAPEAUIStream@@@Z
pub unsafe fn CStreamOnBuffer_Clone(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e8d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Commit@CStreamOnBuffer@@UEAAJK@Z
pub unsafe fn CStreamOnBuffer_Commit(this: *mut CStreamOnBuffer, p0: u32) -> i32 {
    let address = crate::resolve(0x1e8e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Revert@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_Revert(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x1e910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@CStreamOnBuffer@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn CStreamOnBuffer_Stat(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1e930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?VerifyPropFuncs@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUtagFuncDescr@@1@Z
pub unsafe fn ElemInfoTable_VerifyPropFuncs(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ProcessElemMatch@ElemInfoTable@@QEAAJIIPEAPEAUtagFuncDescr@@@Z
pub unsafe fn ElemInfoTable_ProcessElemMatch(this: *mut ElemInfoTable, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f818);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?GETOADIGIT@@YAHKG@Z
pub unsafe fn GETOADIGIT(p0: u32, p1: u16) -> i32 {
    let address = crate::resolve(0x2080c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u16) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDateInfo@@QEAA@XZ
pub unsafe fn CDateInfo_CDateInfo(this: *mut CDateInfo) -> () {
    let address = crate::resolve(0x2084c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDateInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@CTypeInfo2@@UEAAJAEBU_GUID@@@Z
pub unsafe fn CTypeInfo2_SetGuid(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CTypeLib2_QueryInterface(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x209d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FastRegSetValueEx@@YAJPEAUHKEY__@@PEBGK1K@Z
pub unsafe fn FastRegSetValueEx(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32) -> i32 {
    let address = crate::resolve(0x20c2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FastRegCreateKey@@YAJPEAUHKEY__@@PEBGPEAPEAU1@K@Z
pub unsafe fn FastRegCreateKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x20cec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FastRegCreateSubKey@@YAJPEAUHKEY__@@PEBGPEAGHK@Z
pub unsafe fn FastRegCreateSubKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: u32) -> i32 {
    let address = crate::resolve(0x20e0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetCustData(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetItemCustomData@CTypeLib2@@QEAAJAEBU_GUID@@PEAUtagVARIANT@@PEAK@Z
pub unsafe fn CTypeLib2_SetItemCustomData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20f14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@KPEAK@Z
pub unsafe fn CTypeLib2_AllocGuidEntry(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20fd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ConstDataFromVariant@CTypeLib2@@QEAAJPEAUtagVARIANT@@PEATHCONST@@@Z
pub unsafe fn CTypeLib2_ConstDataFromVariant(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x210ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrToA@@YAJPEAGPEAPEAD@Z
pub unsafe fn ConvertBstrToA(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x21414);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrAlloc@@YAJKPEAPEAG@Z
pub unsafe fn ConvertBstrAlloc(p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x214c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InitNameTable@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_InitNameTable(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x21e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InitGuidTable@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_InitGuidTable(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x21eb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Map64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
pub unsafe fn HEAP_Map64To32(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x21f3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?UnMap64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
pub unsafe fn HEAP_UnMap64To32(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x226c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@CTypeInfo2@@UEAAJIPEAUtagFUNCDESC@@@Z
pub unsafe fn CTypeInfo2_AddFuncDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x22d30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TypeDescrFromTYPEDESC@CTypeInfo2@@QEAAJPEAUtagTYPEDESC@@PEATHTYPE@@PEAG@Z
pub unsafe fn CTypeInfo2_TypeDescrFromTYPEDESC(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x232e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDescr@ElemInfoTable@@QEAAJIGHPEAK@Z
pub unsafe fn ElemInfoTable_AddFuncDescr(this: *mut ElemInfoTable, p0: u32, p1: u16, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x23678);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u16, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?AddElemDescr@ElemInfoTable@@QEAAJIGPEAK@Z
pub unsafe fn ElemInfoTable_AddElemDescr(this: *mut ElemInfoTable, p0: u32, p1: u16, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x237b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveAllChanges@CTypeLib2@@UEAAJXZ
pub unsafe fn CTypeLib2_SaveAllChanges(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x238c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_WriteHeap(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x23c78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Trim@HEAP@@AEAAJXZ
pub unsafe fn HEAP_Trim(this: *mut HEAP) -> i32 {
    let address = crate::resolve(0x23cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Trim@HEAP@@AEAAJPEAK@Z
pub unsafe fn HEAP_Trim_2(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x23cf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteLibHeader@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_WriteLibHeader(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x23dac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_WriteHeader(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2422c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@ElemInfoTable32Bit@@QEAAJPEAVCTypeLib2@@PEAVElemInfoTable@@@Z
pub unsafe fn ElemInfoTable32Bit_Write(this: *mut ElemInfoTable32Bit, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2425c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable32Bit, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteBytes@CTypeLib2@@QEAAJPEAXK@Z
pub unsafe fn CTypeLib2_WriteBytes(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x24520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Realloc@HEAP@@QEAAJK@Z
pub unsafe fn HEAP_Realloc(this: *mut HEAP, p0: u32) -> i32 {
    let address = crate::resolve(0x24590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteSeek@CTypeLib2@@QEAAJK@Z
pub unsafe fn CTypeLib2_WriteSeek(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x245d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenFileLockBytes@@YAJHPEAGPEAPEAUILockBytes@@@Z
pub unsafe fn OpenFileLockBytes(p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x24638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetName@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x24ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNames@CTypeInfo2@@UEAAJIPEAPEAGI@Z
pub unsafe fn CTypeInfo2_SetFuncAndParamNames(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x24d30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrW@CTypeLib2@@QEAAJPEAGPEAK@Z
pub unsafe fn CTypeLib2_HnameOfStrW(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x24ed8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrAIfExists@CTypeLib2@@QEBAKPEADPEAI1@Z
pub unsafe fn CTypeLib2_HnameOfStrAIfExists(this: *const CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x25048);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfBucket@CTypeLib2@@AEBAKPEADII@Z
pub unsafe fn CTypeLib2_HnameOfBucket(this: *const CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> u32 {
    let address = crate::resolve(0x250e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CTypeLib2, *mut ::core::ffi::c_void, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeInfoName@CTypeInfo2@@QEAAXPEAVInfoDef@@KPEAUNameEntry@@@Z
pub unsafe fn CTypeInfo2_SetTypeInfoName(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x25194);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateInfoDefOfName@CTypeInfo2@@QEAAXK@Z
pub unsafe fn CTypeInfo2_UpdateInfoDefOfName(this: *mut CTypeInfo2, p0: u32) -> () {
    let address = crate::resolve(0x25208);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_AddImplType(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x25340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CTypeLib2@@UEAAJHPEAPEAG0PEAK0@Z
pub unsafe fn CTypeLib2_GetDocumentation(this: *mut CTypeLib2, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CTypeLib2@@UEAAJIPEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeLib2_GetTypeInfo(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x257c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@CTypeLib2@@UEAAJIPEAW4tagTYPEKIND@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoType(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InfoDefOfIndex@CTypeLib2@@QEAAJIPEAK@Z
pub unsafe fn CTypeLib2_InfoDefOfIndex(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrOfHstring@CTypeLib2@@QEAAJKPEAPEAG@Z
pub unsafe fn CTypeLib2_BstrOfHstring(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x258ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddRefTypeInfo@CTypeInfo2@@UEAAJPEAUITypeInfo@@PEAK@Z
pub unsafe fn CTypeInfo2_AddRefTypeInfo(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInfoRef@CTypeLib2@@QEAAJPEAUITypeLib@@PEAUITypeInfo@@IPEAK@Z
pub unsafe fn CTypeLib2_CreateInfoRef(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPathOfLoadedTypelib@OLE_TYPEMGR@@QEAAPEBGPEAUITypeLib@@H@Z
pub unsafe fn OLE_TYPEMGR_GetPathOfLoadedTypelib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x25e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeFlags@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_SetTypeFlags(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x25f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeFlags@CTypeInfo2@@UEAAJIH@Z
pub unsafe fn CTypeInfo2_SetImplTypeFlags(this: *mut CTypeInfo2, p0: u32, p1: i32) -> i32 {
    let address = crate::resolve(0x26460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@CTypeInfo2@@UEAAJGG@Z
pub unsafe fn CTypeInfo2_SetVersion(this: *mut CTypeInfo2, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x26510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CTypeInfo2@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn CTypeInfo2_GetContainingTypeLib(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@CTypeLib2@@UEAAJGG@Z
pub unsafe fn CTypeLib2_SetVersion(this: *mut CTypeLib2, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x265e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@CTypeLib2@@UEAAJAEBU_GUID@@@Z
pub unsafe fn CTypeLib2_SetGuid(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLcid@CTypeLib2@@UEAAJK@Z
pub unsafe fn CTypeLib2_SetLcid(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x266c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@AEBU_GUID@@@Z
pub unsafe fn OLE_TYPEMGR_SetGuidOfLoadedTypelib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x26728);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLcidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@K@Z
pub unsafe fn OLE_TYPEMGR_SetLcidOfLoadedTypelib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x26794);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RefLibAttrOfLoadedTypeLib@OLE_TYPEMGR@@QEAAPEAUREFLIBATTR@@PEAUITypeLib@@@Z
pub unsafe fn OLE_TYPEMGR_RefLibAttrOfLoadedTypeLib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x267fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetDocString(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HstringOfStr@CTypeLib2@@QEAAJPEAGPEAK@Z
pub unsafe fn CTypeLib2_HstringOfStr(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringToA@@YAJPEBGPEAPEAD@Z
pub unsafe fn ConvertStringToA(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringAlloc@@YAJKPEAPEAX@Z
pub unsafe fn ConvertStringAlloc(p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26a4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringFree@@YAXPEAD@Z
pub unsafe fn ConvertStringFree(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x26ab4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeWriteable@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_MakeWriteable(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x26bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayOut@CTypeInfo2@@UEAAJXZ
pub unsafe fn CTypeInfo2_LayOut(this: *mut CTypeInfo2) -> i32 {
    let address = crate::resolve(0x26bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertPathToUNC@@YAJPEBGPEAPEAG@Z
pub unsafe fn ConvertPathToUNC(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26c0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@FileLockBytes@@UEAAKXZ
pub unsafe fn FileLockBytes_Release(this: *mut FileLockBytes) -> u32 {
    let address = crate::resolve(0x270b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1FileLockBytes@@IEAA@XZ
pub unsafe fn FileLockBytes_FileLockBytes(this: *mut FileLockBytes) -> () {
    let address = crate::resolve(0x270ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeLib2_SetCustData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x27280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??_V@YAXPEAX@Z
pub unsafe fn operator_delete_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x27e64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Etype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_vector_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x27fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Gtype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_scalar_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x27fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_GetKernelBaseModuleHandle@@YAPEAUHINSTANCE__@@XZ
pub unsafe fn wil_details_GetKernelBaseModuleHandle() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x29274);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_152aa9d2a3a0648fa2fa7fcef514b376>@@CA@PEAX@Z
pub unsafe fn lambda_152aa9d2a3a0648fa2fa7fcef514b376_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x292b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_1ad7ecfab602a777ecf020873216a663>@@CA@PEAX@Z
pub unsafe fn lambda_1ad7ecfab602a777ecf020873216a663_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x292e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_5035b992506f4af81a770c5842624510>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z
pub unsafe fn lambda_5035b992506f4af81a770c5842624510_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_d51448ba32f8ef42e59400edd4566183>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z
pub unsafe fn lambda_d51448ba32f8ef42e59400edd4566183_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?AlignAndZeroGap@@YAXAEAPEAEE@Z
pub unsafe fn AlignAndZeroGap(p0: *mut ::core::ffi::c_void, p1: u8) -> () {
    let address = crate::resolve(0x293d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u8) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CTypeInfo2@@UEAAJIPEAH@Z
pub unsafe fn CTypeInfo2_GetImplTypeFlags(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2b470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@CTypeLib2@@UEAAJPEAGKPEAH@Z
pub unsafe fn CTypeLib2_IsName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2b540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncIndexOfElemInvkind@ElemInfoTable@@QEAAJIIHPEAI@Z
pub unsafe fn ElemInfoTable_GetFuncIndexOfElemInvkind(this: *mut ElemInfoTable, p0: u32, p1: u32, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2b70c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncIndexOfMemidInvkind@ElemInfoTable@@QEAAJJIPEAI@Z
pub unsafe fn ElemInfoTable_GetFuncIndexOfMemidInvkind(this: *mut ElemInfoTable, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2b7fa);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, i32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DecFixInt@@YAKPEAUtagDEC@@0@Z
pub unsafe fn DecFixInt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x2b854);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScaleResult@@YAHPEAKHH@Z
pub unsafe fn ScaleResult(p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x2b902);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStdDisp_QueryInterface(this: *mut CStdDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2c590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CRecordInfo@@QEAA@XZ
pub unsafe fn CRecordInfo_CRecordInfo() -> () {
    let address = crate::resolve(0x2c606);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$LinearCookieSegManager@$0BN@@@QEAA@XZ
pub unsafe fn LinearCookieSegManager_29_LinearCookieSegManager_29(this: *mut LinearCookieSegManager_29) -> () {
    let address = crate::resolve(0x2c6a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CRecordInfo@@QEAA@XZ
pub unsafe fn CRecordInfo_CRecordInfo_2(this: *mut CRecordInfo) -> () {
    let address = crate::resolve(0x2c70a);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCRecordInfo@@QEAAPEAXI@Z
pub unsafe fn CRecordInfo_scalar_deleting_destructor(this: *mut CRecordInfo, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2c748);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CRecordInfo@@UEAAKXZ
pub unsafe fn CRecordInfo_AddRef(this: *mut CRecordInfo) -> u32 {
    let address = crate::resolve(0x2c780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CanPack@?$LinearCookieSegManager@$0BN@@@AEAAHAEAK0@Z
pub unsafe fn LinearCookieSegManager_29_CanPack(this: *mut LinearCookieSegManager_29, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2c7c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FieldClear@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK@Z
pub unsafe fn CRecordInfo_FieldClear(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x2c820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGuid@CRecordInfo@@UEAAJPEAU_GUID@@@Z
pub unsafe fn CRecordInfo_GetGuid(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2ca40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHRefOfRecordInfo@CRecordInfo@@UEAAJPEAUIRecordInfo@@PEAK@Z
pub unsafe fn CRecordInfo_GetHRefOfRecordInfo(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2ca90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefRecordInfo@CRecordInfo@@UEAAJKPEAPEAUIRecordInfo@@@Z
pub unsafe fn CRecordInfo_GetRefRecordInfo(this: *mut CRecordInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2cb00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSize@CRecordInfo@@UEAAJPEAK@Z
pub unsafe fn CRecordInfo_GetSize(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2cb80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsEnum@@YAHPEAUITypeInfo@@K@Z
pub unsafe fn IsEnum(p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x2ccd2);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Lookup@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z
pub unsafe fn HashTable_Lookup(this: *mut HashTable, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2cd88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HashTable, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CRecordInfo_QueryInterface(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2ce80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordClear@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_RecordClear(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2cf60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordCopy@CRecordInfo@@UEAAJPEAX0@Z
pub unsafe fn CRecordInfo_RecordCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2cff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CRecordInfo@@UEAAKXZ
pub unsafe fn CRecordInfo_Release(this: *mut CRecordInfo) -> u32 {
    let address = crate::resolve(0x2d120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTdesc@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn CRecordInfo_ReleaseTdesc(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2d320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseTypeAttr@@YAXPEAUtagTYPEATTR@@@Z
pub unsafe fn DoReleaseTypeAttr(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2d6f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubWrapper_Invoke(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2d7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Advise@GEN_CONNECTIONPOINT@@UEAAJPEAUIUnknown@@PEAK@Z
pub unsafe fn GEN_CONNECTIONPOINT_Advise(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2d9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FindConnectionPoint@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAUIConnectionPoint@@@Z
pub unsafe fn GEN_CPCONTAINER_FindConnectionPoint(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2dab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GEN_CONNECTIONPOINT@@UEAAKXZ
pub unsafe fn GEN_CONNECTIONPOINT_Release(this: *mut GEN_CONNECTIONPOINT) -> u32 {
    let address = crate::resolve(0x2db30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GEN_CPCONTAINER@@UEAAKXZ
pub unsafe fn GEN_CPCONTAINER_Release(this: *mut GEN_CPCONTAINER) -> u32 {
    let address = crate::resolve(0x2dbd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unadvise@GEN_CONNECTIONPOINT@@UEAAJK@Z
pub unsafe fn GEN_CONNECTIONPOINT_Unadvise(this: *mut GEN_CONNECTIONPOINT, p0: u32) -> i32 {
    let address = crate::resolve(0x2dc00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0GenericTypeLibOLE@@IEAA@XZ
pub unsafe fn GenericTypeLibOLE_GenericTypeLibOLE() -> () {
    let address = crate::resolve(0x35884);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GenericTypeLibOLE@@MEAA@XZ
pub unsafe fn GenericTypeLibOLE_GenericTypeLibOLE_2(this: *mut GenericTypeLibOLE) -> () {
    let address = crate::resolve(0x35adc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EGenericTypeLibOLE@@MEAAPEAXI@Z
pub unsafe fn GenericTypeLibOLE_vector_deleting_destructor(this: *mut GenericTypeLibOLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x35d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GGenericTypeLibOLE@@MEAAPEAXI@Z
pub unsafe fn GenericTypeLibOLE_scalar_deleting_destructor(this: *mut GenericTypeLibOLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x35d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GSHEAP_MGR@@QEAAPEAXI@Z
pub unsafe fn SHEAP_MGR_scalar_deleting_destructor(this: *mut SHEAP_MGR, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x35d64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SHEAP_MGR, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Add@GenericTypeLibOLE@@QEAAJPEAVGEN_DTINFO@@PEAG@Z
pub unsafe fn GenericTypeLibOLE_Add(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35d8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNameToCache@GenericTypeLibOLE@@QEAAJIK@Z
pub unsafe fn GenericTypeLibOLE_AddNameToCache(this: *mut GenericTypeLibOLE, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x35e8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddTypeEntry@GenericTypeLibOLE@@IEAAJPEADPEAG@Z
pub unsafe fn GenericTypeLibOLE_AddTypeEntry(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x35ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GenericTypeLibOLE@@SAJPEAUIStorage@@PEAPEAV1@@Z
pub unsafe fn GenericTypeLibOLE_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z
pub unsafe fn GenericTypeLibOLE_CreateHsz(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteHsz@GenericTypeLibOLE@@IEAAXI@Z
pub unsafe fn GenericTypeLibOLE_DeleteHsz(this: *mut GenericTypeLibOLE, p0: u32) -> () {
    let address = crate::resolve(0x36344);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindMembers@GenericTypeLibOLE@@QEAAJPEADKPEAPEAUITypeInfo@@PEAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_FindMembers(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@GenericTypeLibOLE@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn GenericTypeLibOLE_FindName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Free@BLK_DESC@@QEAAXXZ
pub unsafe fn BLK_DESC_Free(this: *mut BLK_DESC) -> () {
    let address = crate::resolve(0x36928);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBinddescOfSzName@GenericTypeLibOLE@@QEAAJPEADPEAUGENPROJ_BIND_DESC@@@Z
pub unsafe fn GenericTypeLibOLE_GetBinddescOfSzName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36984);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAUITypeInfo@@PEAPEAG@Z
pub unsafe fn GenericTypeLibOLE_GetCompressedTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@GenericTypeLibOLE@@UEAAJHPEAPEAG0PEAK0@Z
pub unsafe fn GenericTypeLibOLE_GetDocumentation(this: *mut GenericTypeLibOLE, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36c80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDstrMgr@GenericTypeLibOLE@@QEAAJPEAPEAVDOCSTR_MGR@@@Z
pub unsafe fn GenericTypeLibOLE_GetDstrMgr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36fd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGdtiOfItyp@GenericTypeLibOLE@@QEAAJIPEAPEAVGEN_DTINFO@@@Z
pub unsafe fn GenericTypeLibOLE_GetGdtiOfItyp(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x370c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@GenericTypeLibOLE@@UEAAJPEAPEAUtagTLIBATTR@@@Z
pub unsafe fn GenericTypeLibOLE_GetLibAttr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNamMgr@GenericTypeLibOLE@@QEAAJPEAPEAVNAMMGR@@@Z
pub unsafe fn GenericTypeLibOLE_GetNamMgr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x371a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSampleHashVal@GenericTypeLibOLE@@QEAAKXZ
pub unsafe fn GenericTypeLibOLE_GetSampleHashVal(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x372c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetStorage@GenericTypeLibOLE@@QEAAJKPEAPEAUIStorage@@@Z
pub unsafe fn GenericTypeLibOLE_GetStorage(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3730c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeBind@GenericTypeLibOLE@@QEAAJXZ
pub unsafe fn GenericTypeLibOLE_GetTypeBind(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x3751c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@GenericTypeLibOLE@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeComp(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@GenericTypeLibOLE@@UEAAJIPEAPEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeInfo(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeInfoOfGuid(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@GenericTypeLibOLE@@UEAAJIPEAW4tagTYPEKIND@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeInfoType(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x378f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GenericTypeLibOLE@@UEAAJXZ
pub unsafe fn GenericTypeLibOLE_Init(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x37930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InterlockedDecRefCnt@@YAHPEAK0@Z
pub unsafe fn InterlockedDecRefCnt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37a68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InterlockedRestoreRefCnt@@YAHPEAK0@Z
pub unsafe fn InterlockedRestoreRefCnt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37ab4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InvalidateNameCache@GenericTypeLibOLE@@QEAAXI@Z
pub unsafe fn GenericTypeLibOLE_InvalidateNameCache(this: *mut GenericTypeLibOLE, p0: u32) -> () {
    let address = crate::resolve(0x37ae8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDualDispinterface@GEN_DTINFO@@QEAAHXZ
pub unsafe fn GEN_DTINFO_IsDualDispinterface(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x37b14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@GenericTypeLibOLE@@UEAAJPEAGKPEAH@Z
pub unsafe fn GenericTypeLibOLE_IsName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsNameInCache@GenericTypeLibOLE@@QEBAHIK@Z
pub unsafe fn GenericTypeLibOLE_IsNameInCache(this: *const GenericTypeLibOLE, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x37c68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GenericTypeLibOLE, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidNameCache@GenericTypeLibOLE@@QEBAHI@Z
pub unsafe fn GenericTypeLibOLE_IsValidNameCache(this: *const GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x37cac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LoadNameCache@GenericTypeLibOLE@@QEAAJXZ
pub unsafe fn GenericTypeLibOLE_LoadNameCache(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x37cdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeLocalTypeId@GenericTypeLibOLE@@IEAAJPEAI@Z
pub unsafe fn GenericTypeLibOLE_MakeLocalTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QHteRef@GenericTypeLibOLE@@IEAAPEAGG@Z
pub unsafe fn GenericTypeLibOLE_QHteRef(this: *mut GenericTypeLibOLE, p0: u16) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x37fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u16) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QszLibIdOrFile@GenericTypeLibOLE@@IEAAPEAGXZ
pub unsafe fn GenericTypeLibOLE_QszLibIdOrFile(this: *mut GenericTypeLibOLE) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x380b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?QszOfHsz@GenericTypeLibOLE@@IEAAPEAGI@Z
pub unsafe fn GenericTypeLibOLE_QszOfHsz(this: *mut GenericTypeLibOLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x380d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GenericTypeLibOLE_QueryInterface(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z
pub unsafe fn GenericTypeLibOLE_Read(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x381f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GenericTypeLibOLE@@IEAAJXZ
pub unsafe fn GenericTypeLibOLE_Read_2(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x38708);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadNameCacheArray@GenericTypeLibOLE@@IEAAJXZ
pub unsafe fn GenericTypeLibOLE_ReadNameCacheArray(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x387a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@PEAI@Z
pub unsafe fn GenericTypeLibOLE_ReadString(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x388dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RegDeleteEntireKey@@YAJPEAUHKEY__@@PEBG@Z
pub unsafe fn RegDeleteEntireKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38a54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GenericTypeLibOLE@@UEAAKXZ
pub unsafe fn GenericTypeLibOLE_Release(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x38bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTLibAttr@GenericTypeLibOLE@@UEAAXPEAUtagTLIBATTR@@@Z
pub unsafe fn GenericTypeLibOLE_ReleaseTLibAttr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x38c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ResetHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z
pub unsafe fn GenericTypeLibOLE_ResetHsz(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveAllChanges@GenericTypeLibOLE@@UEAAJPEAUIStorage@@@Z
pub unsafe fn GenericTypeLibOLE_SaveAllChanges(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38cf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveAllChanges@GenericTypeLibOLE@@UEAAJXZ
pub unsafe fn GenericTypeLibOLE_SaveAllChanges_2(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x38d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveOrCopyChanges@GenericTypeLibOLE@@QEAAJPEAUIStorage@@H@Z
pub unsafe fn GenericTypeLibOLE_SaveOrCopyChanges(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x38efc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDirectory@GenericTypeLibOLE@@IEAAJPEAGH@Z
pub unsafe fn GenericTypeLibOLE_SetDirectory(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x3902c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@GenericTypeLibOLE@@UEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetDocString(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x390a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpFileName@GenericTypeLibOLE@@UEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetHelpFileName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x390d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLcid@GenericTypeLibOLE@@UEAAJK@Z
pub unsafe fn GenericTypeLibOLE_SetLcid(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x391c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLibFlags@GenericTypeLibOLE@@UEAAJI@Z
pub unsafe fn GenericTypeLibOLE_SetLibFlags(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x39250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLibId@GenericTypeLibOLE@@QEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetLibId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39278);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetModified@GenericTypeLibOLE@@QEAAJH@Z
pub unsafe fn GenericTypeLibOLE_SetModified(this: *mut GenericTypeLibOLE, p0: i32) -> i32 {
    let address = crate::resolve(0x392ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetName@GenericTypeLibOLE@@UEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x392d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDocString@GenericTypeLibOLE@@QEAAJIPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetTypeDocString(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3936c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TypeInfoFromCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAGPEAPEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_TypeInfoFromCompressedTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x393ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UnAddTypeEntry@GenericTypeLibOLE@@IEAAXI@Z
pub unsafe fn GenericTypeLibOLE_UnAddTypeEntry(this: *mut GenericTypeLibOLE, p0: u32) -> () {
    let address = crate::resolve(0x39548);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateTypeId@GenericTypeLibOLE@@QEAAJI@Z
pub unsafe fn GenericTypeLibOLE_UpdateTypeId(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x395d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z
pub unsafe fn GenericTypeLibOLE_Write(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x396c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GenericTypeLibOLE@@IEAAJXZ
pub unsafe fn GenericTypeLibOLE_Write_2(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x39df8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@I@Z
pub unsafe fn GenericTypeLibOLE_WriteString(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x39e7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteTypeId@GenericTypeLibOLE@@QEAAJPEAVSTREAM@@PEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_WriteTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UITypeLib@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ITypeLib_ComPtr_struct_ITypeLib(this: *mut Microsoft_WRL_ComPtr_struct_ITypeLib) -> () {
    let address = crate::resolve(0x3b698);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ITypeLib) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1HString@Wrappers@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_Wrappers_HString_HString(this: *mut Microsoft_WRL_Wrappers_HString) -> () {
    let address = crate::resolve(0x3b6e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Wrappers_HString) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ErrOpenFile@@YAJPEBGPEAHPEAG@Z
pub unsafe fn ErrOpenFile(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FFileExists@@YAHPEBG@Z
pub unsafe fn FFileExists(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b888);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FindTypeLibUnqual@@YAJPEBGPEAULoadInfo@@@Z
pub unsafe fn FindTypeLibUnqual(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRsrcIdList@@YAJHKPEAK0@Z
pub unsafe fn GetRsrcIdList(p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bdc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeLibResIdList@@YAJPEBGPEAK1@Z
pub unsafe fn GetTypeLibResIdList(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bef8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUserHiveOK@@YAJPEAH@Z
pub unsafe fn IsUserHiveOK_2(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3c0e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ClearTypeDesc@@YAXPEAUtagTYPEDESC@@@Z
pub unsafe fn ClearTypeDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3cb58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CompareHimptypes@@YAJQEAVTYPE_DATA@@I0IPEAH@Z
pub unsafe fn CompareHimptypes(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3cb98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FreeFuncDesc@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn FreeFuncDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3cc48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FreeVarDesc@@YAXPEAUtagVARDESC@@@Z
pub unsafe fn FreeVarDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3ccb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibIdOfRegLib@@YAJPEBGGGK00PEAPEAG@Z
pub unsafe fn GetLibIdOfRegLib(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3cd38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRegLibOfLibId@@YAJPEAGPEAPEAUITypeLib@@@Z
pub unsafe fn GetRegLibOfLibId(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3cf6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTimeStamp@@YAXPEAG@Z
pub unsafe fn GetTimeStamp(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3d030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfTypeId@@YAJPEAGPEAPEAUITypeInfo@@@Z
pub unsafe fn GetTypeInfoOfTypeId(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3d080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUnqualifiable@@YAHPEAVGEN_DTINFO@@@Z
pub unsafe fn IsUnqualifiable(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3d210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?QuickSortIndex@@YAXPEAKPEAII@Z
pub unsafe fn QuickSortIndex(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> () {
    let address = crate::resolve(0x3d240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SplitGuidLibId@@YAJPEAGPEAPEAG100PEAK11@Z
pub unsafe fn SplitGuidLibId(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3d364);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SwapElementIndex@@YAXPEAKPEAIII@Z
pub unsafe fn SwapElementIndex(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32) -> () {
    let address = crate::resolve(0x3d4a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MapDBChar@@YAGGK@Z
pub unsafe fn MapDBChar(p0: u16, p1: u32) -> u16 {
    let address = crate::resolve(0x3db3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16, u32) -> u16 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GTLibStorage@@IEAA@XZ
pub unsafe fn GTLibStorage_GTLibStorage(this: *mut GTLibStorage) -> () {
    let address = crate::resolve(0x3dc1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GTLibStream@@IEAA@XZ
pub unsafe fn GTLibStream_GTLibStream(this: *mut GTLibStream) -> () {
    let address = crate::resolve(0x3dc64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Commit@GTLibStorage@@UEAAJK@Z
pub unsafe fn GTLibStorage_Commit(this: *mut GTLibStorage, p0: u32) -> i32 {
    let address = crate::resolve(0x3dd10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GTLibStorage@@SAJPEAUILockBytes@@IPEAPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_Create(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3df1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GTLibStream@@SAJPEAUILockBytes@@KPEAVGTLibStorage@@PEAPEAUIStream@@@Z
pub unsafe fn GTLibStream_Create(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e05c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStream@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStream@@@Z
pub unsafe fn GTLibStorage_CreateStream(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupStream@GTLibStorage@@IEAAPEAUStreamInfo@@PEBD@Z
pub unsafe fn GTLibStorage_LookupStream(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3e258);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Open@GTLibStream@@SAJPEAUILockBytes@@KKPEAPEAUIStream@@@Z
pub unsafe fn GTLibStream_Open(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e2e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenForReadOnly@GTLibStorage@@SAJPEAUILockBytes@@PEAPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_OpenForReadOnly(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenStream@GTLibStorage@@UEAAJPEBGPEAXKKPEAPEAUIStream@@@Z
pub unsafe fn GTLibStorage_OpenStream(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GTLibStorage@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GTLibStorage_QueryInterface(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GTLibStream@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GTLibStream_QueryInterface(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e7a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GTLibStream@@UEAAJPEAXKPEAK@Z
pub unsafe fn GTLibStream_Read(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GTLibStorage@@UEAAKXZ
pub unsafe fn GTLibStorage_Release(this: *mut GTLibStorage) -> u32 {
    let address = crate::resolve(0x3e850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GTLibStream@@UEAAKXZ
pub unsafe fn GTLibStream_Release(this: *mut GTLibStream) -> u32 {
    let address = crate::resolve(0x3e890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SortStreamInfo@GTLibStorage@@IEAAXPEAUStreamInfo@@I@Z
pub unsafe fn GTLibStorage_SortStreamInfo(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x3e930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapStreamInfos@GTLibStorage@@IEAAXPEAUStreamInfo@@0@Z
pub unsafe fn GTLibStorage_SwapStreamInfos(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3ea7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GTLibStream@@UEAAJPEBXKPEAK@Z
pub unsafe fn GTLibStream_Write(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3eb10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SHEAP_MGR@@QEAA@XZ
pub unsafe fn SHEAP_MGR_SHEAP_MGR(this: *mut SHEAP_MGR) -> () {
    let address = crate::resolve(0x3ebac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SHEAP_MGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@SHEAP_MGR@@SAJPEAPEAV1@I@Z
pub unsafe fn SHEAP_MGR_Create(p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x3ebec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@BLK_DESC@@QEAAJPEAVSHEAP_MGR@@I@Z
pub unsafe fn BLK_DESC_Init(this: *mut BLK_DESC, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x3ec28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@BLK_DESC@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_DESC_Read(this: *mut BLK_DESC, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3eca8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Realloc@BLK_DESC@@QEAAJK@Z
pub unsafe fn BLK_DESC_Realloc(this: *mut BLK_DESC, p0: u32) -> i32 {
    let address = crate::resolve(0x3ed28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@BLK_DESC@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_DESC_Write(this: *mut BLK_DESC, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ed94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@FileLockBytes@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn FileLockBytes_QueryInterface(this: *mut FileLockBytes, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ef90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@FileLockBytesMemory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn FileLockBytesMemory_QueryInterface(this: *mut FileLockBytesMemory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ef90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddEntry@NAMMGR@@AEAAXI@Z
pub unsafe fn NAMMGR_AddEntry(this: *mut NAMMGR, p0: u32) -> () {
    let address = crate::resolve(0x3efc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrOfHlnam@NAMMGR@@QEBAJIPEAPEAD@Z
pub unsafe fn NAMMGR_BstrOfHlnam(this: *const NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NAMMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrWOfHlnam@NAMMGR@@QEBAJIPEAPEAG@Z
pub unsafe fn NAMMGR_BstrWOfHlnam(this: *const NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NAMMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FindTextNam@NAMMGR@@AEAAIPEBDIHPEAHH@Z
pub unsafe fn NAMMGR_FindTextNam(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32, p3: *mut ::core::ffi::c_void, p4: i32) -> u32 {
    let address = crate::resolve(0x3f164);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, u32, i32, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?GenerateSortKey@NAMMGR@@QEAAJXZ
pub unsafe fn NAMMGR_GenerateSortKey(this: *mut NAMMGR) -> i32 {
    let address = crate::resolve(0x3f2f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHgnamOfStrLhash@NAMMGR@@QEAAJPEADKPEAK@Z
pub unsafe fn NAMMGR_GetHgnamOfStrLhash(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f374);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HashOfHlnam@NAMMGR@@QEAAKI@Z
pub unsafe fn NAMMGR_HashOfHlnam(this: *mut NAMMGR, p0: u32) -> u32 {
    let address = crate::resolve(0x3f428);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HgnamOfHlnam@NAMMGR@@QEAAJIPEAK@Z
pub unsafe fn NAMMGR_HgnamOfHlnam(this: *mut NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f45c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HgnamOfStr@NAMMGR@@QEAAJPEADPEAK@Z
pub unsafe fn NAMMGR_HgnamOfStr(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f494);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HlnamOfStr@NAMMGR@@QEAAJPEBDPEAIHPEAHHH@Z
pub unsafe fn NAMMGR_HlnamOfStr(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x3f4e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?HlnamOfStrIfExist@NAMMGR@@QEAAIPEBD@Z
pub unsafe fn NAMMGR_HlnamOfStrIfExist(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x3f634);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HlnamOfStrW@NAMMGR@@QEAAJPEBGPEAIHPEAHHH@Z
pub unsafe fn NAMMGR_HlnamOfStrW(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x3f68c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@NAMMGR@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
pub unsafe fn NAMMGR_Init(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f6f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@NAMMGR@@QEAAJPEADKPEAH@Z
pub unsafe fn NAMMGR_IsName(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f794);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@NAMMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn NAMMGR_Read(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f844);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?StrOfHlnam@NAMMGR@@QEBAJIPEADI@Z
pub unsafe fn NAMMGR_StrOfHlnam(this: *const NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x3f8a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NAMMGR, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?StriEq@NAMMGR@@QEAAHPEBD0@Z
pub unsafe fn NAMMGR_StriEq(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f8fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SysAllocStringA@@YAPEADPEBD@Z
pub unsafe fn SysAllocStringA(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3f9e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@NAMMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn NAMMGR_Write(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fa04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddChunkToFreeList@BLK_MGR@@AEAAXII@Z
pub unsafe fn BLK_MGR_AddChunkToFreeList(this: *mut BLK_MGR, p0: u32, p1: u32) -> () {
    let address = crate::resolve(0x3fa70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocChunk2@BLK_MGR@@AEAAJPEAIII@Z
pub unsafe fn BLK_MGR_AllocChunk2(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> i32 {
    let address = crate::resolve(0x3fb84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CbSizeChunkTrue@BLK_MGR@@AEBAII@Z
pub unsafe fn BLK_MGR_CbSizeChunkTrue(this: *const BLK_MGR, p0: u32) -> u32 {
    let address = crate::resolve(0x3fc38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const BLK_MGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStandalone@BLK_MGR@@SAJPEAPEAV1@H@Z
pub unsafe fn BLK_MGR_CreateStandalone(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x3fc68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Free@BLK_MGR@@QEAAXXZ
pub unsafe fn BLK_MGR_Free(this: *mut BLK_MGR) -> () {
    let address = crate::resolve(0x3fd0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeChunk@BLK_MGR@@QEAAXII@Z
pub unsafe fn BLK_MGR_FreeChunk(this: *mut BLK_MGR, p0: u32, p1: u32) -> () {
    let address = crate::resolve(0x3fd3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HfreechunkOfCbSize@BLK_MGR@@AEAAII@Z
pub unsafe fn BLK_MGR_HfreechunkOfCbSize(this: *mut BLK_MGR, p0: u32) -> u32 {
    let address = crate::resolve(0x3fd60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@BLK_MGR@@QEAAJPEAVSHEAP_MGR@@HH@Z
pub unsafe fn BLK_MGR_Init(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x3fe08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@BLK_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_MGR_Read(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fe78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Trim@BLK_MGR@@AEAAJPEAI@Z
pub unsafe fn BLK_MGR_Trim(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ff10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@BLK_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_MGR_Write(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ffec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GENPROJ_TYPEBIND@@UEAA@XZ
pub unsafe fn GENPROJ_TYPEBIND_GENPROJ_TYPEBIND(this: *mut GENPROJ_TYPEBIND) -> () {
    let address = crate::resolve(0x4009c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EGENPROJ_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn GENPROJ_TYPEBIND_vector_deleting_destructor(this: *mut GENPROJ_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x400e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GGENPROJ_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn GENPROJ_TYPEBIND_scalar_deleting_destructor(this: *mut GENPROJ_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x400e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNameToTable@GENPROJ_TYPEBIND@@QEAAJPEADIH@Z
pub unsafe fn GENPROJ_TYPEBIND_AddNameToTable(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x4011c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GENPROJ_TYPEBIND@@QEAAJPEAVSHEAP_MGR@@@Z
pub unsafe fn GENPROJ_TYPEBIND_Init(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40d8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryProtocol@GENPROJ_TYPEBIND@@UEAAPEAXPEBG@Z
pub unsafe fn GENPROJ_TYPEBIND_QueryProtocol(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x40df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_TYPEBIND_Read(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40e3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GENPROJ_TYPEBIND@@UEAAXXZ
pub unsafe fn GENPROJ_TYPEBIND_Release(this: *mut GENPROJ_TYPEBIND) -> () {
    let address = crate::resolve(0x40eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveNameFromTable@GENPROJ_TYPEBIND@@QEAAJPEAG@Z
pub unsafe fn GENPROJ_TYPEBIND_RemoveNameFromTable(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40ec4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_TYPEBIND_Write(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40f54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DOCSTR_MGR@@QEAA@XZ
pub unsafe fn DOCSTR_MGR_DOCSTR_MGR(this: *mut DOCSTR_MGR) -> () {
    let address = crate::resolve(0x40fc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNewWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z
pub unsafe fn DOCSTR_MGR_AddNewWord(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z
pub unsafe fn DOCSTR_MGR_AddWord(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildCmptHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@@Z
pub unsafe fn DOCSTR_MGR_BuildCmptHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x412f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildHuffmanTree@DOCSTR_MGR@@AEAAJPEAPEAUWORD_ENTRY@@PEAJPEAI@Z
pub unsafe fn DOCSTR_MGR_BuildHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x413c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSubTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@0PEAPEAU2@@Z
pub unsafe fn DOCSTR_MGR_CreateSubTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x415ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDecodedDocStrOfHst@DOCSTR_MGR@@QEAAJPEAEPEAPEAG@Z
pub unsafe fn DOCSTR_MGR_GetDecodedDocStrOfHst(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41694);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEncodedDocStrOfHst@DOCSTR_MGR@@QEAAJIPEAPEADPEAI@Z
pub unsafe fn DOCSTR_MGR_GetEncodedDocStrOfHst(this: *mut DOCSTR_MGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x418a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHstOfHelpString@DOCSTR_MGR@@QEAAJPEBDPEAI@Z
pub unsafe fn DOCSTR_MGR_GetHstOfHelpString(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41994);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetWord@DOCSTR_MGR@@AEAAJPEAXPEAEPEAIPEADH@Z
pub unsafe fn DOCSTR_MGR_GetWord(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x41c40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@DOCSTR_MGR@@QEAAJXZ
pub unsafe fn DOCSTR_MGR_Init(this: *mut DOCSTR_MGR) -> i32 {
    let address = crate::resolve(0x41cd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ParseString@DOCSTR_MGR@@AEAAJPEBDPEAPEAPEADPEAI@Z
pub unsafe fn DOCSTR_MGR_ParseString(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41d94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ProcessDocStrings@DOCSTR_MGR@@QEAAJXZ
pub unsafe fn DOCSTR_MGR_ProcessDocStrings(this: *mut DOCSTR_MGR) -> i32 {
    let address = crate::resolve(0x41f18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DOCSTR_MGR_Read(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x421f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseHuffmanTree@DOCSTR_MGR@@AEAAXPEAUHUFFMAN_TREE_MEM@@@Z
pub unsafe fn DOCSTR_MGR_ReleaseHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x423b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?TraverseHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@PEAEI@Z
pub unsafe fn DOCSTR_MGR_TraverseHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x42554);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DOCSTR_MGR_Write(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42618);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FlushBuffer@DOCFILE_STREAM@@IEAAJXZ
pub unsafe fn DOCFILE_STREAM_FlushBuffer(this: *mut DOCFILE_STREAM) -> i32 {
    let address = crate::resolve(0x42710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPos@DOCFILE_STREAM@@UEAAJPEAJ@Z
pub unsafe fn DOCFILE_STREAM_GetPos(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x427a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DOCFILE_STREAM@@UEAAJPEAXK@Z
pub unsafe fn DOCFILE_STREAM_Read(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x42a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@DOCFILE_STREAM@@UEAAJXZ
pub unsafe fn DOCFILE_STREAM_Release(this: *mut DOCFILE_STREAM) -> i32 {
    let address = crate::resolve(0x42b20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPos@DOCFILE_STREAM@@UEAAJJ@Z
pub unsafe fn DOCFILE_STREAM_SetPos(this: *mut DOCFILE_STREAM, p0: i32) -> i32 {
    let address = crate::resolve(0x42c20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DOCFILE_STREAM@@UEAAJPEBXK@Z
pub unsafe fn DOCFILE_STREAM_Write(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x42cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DYN_TYPEROOT@@IEAA@XZ
pub unsafe fn DYN_TYPEROOT_DYN_TYPEROOT(this: *mut DYN_TYPEROOT) -> () {
    let address = crate::resolve(0x42d4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GEN_DTINFO@@MEAA@XZ
pub unsafe fn GEN_DTINFO_GEN_DTINFO(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x42e68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GDYN_TYPEROOT@@IEAAPEAXI@Z
pub unsafe fn DYN_TYPEROOT_scalar_deleting_destructor(this: *mut DYN_TYPEROOT, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x42eb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EGEN_DTINFO@@MEAAPEAXI@Z
pub unsafe fn GEN_DTINFO_vector_deleting_destructor(this: *mut GEN_DTINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x42ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GGEN_DTINFO@@MEAAPEAXI@Z
pub unsafe fn GEN_DTINFO_scalar_deleting_destructor(this: *mut GEN_DTINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x42ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ESTL_TYPEINFO@@MEAAPEAXI@Z
pub unsafe fn STL_TYPEINFO_vector_deleting_destructor(this: *mut STL_TYPEINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x42f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GSTL_TYPEINFO@@MEAAPEAXI@Z
pub unsafe fn STL_TYPEINFO_scalar_deleting_destructor(this: *mut STL_TYPEINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x42f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@GEN_DTINFO@@UEAAJIPEAUtagFUNCDESC@@@Z
pub unsafe fn GEN_DTINFO_AddFuncDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@GEN_DTINFO@@UEAAJIK@Z
pub unsafe fn GEN_DTINFO_AddImplType(this: *mut GEN_DTINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x43040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddRefTypeInfo@GEN_DTINFO@@UEAAJPEAUITypeInfo@@PEAK@Z
pub unsafe fn GEN_DTINFO_AddRefTypeInfo(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@GEN_DTINFO@@UEAAJIPEAUtagVARDESC@@@Z
pub unsafe fn GEN_DTINFO_AddVarDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x434c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocDllentrydefnByName@ENTRYMGR@@QEAAJIPEADPEAI@Z
pub unsafe fn ENTRYMGR_AllocDllentrydefnByName(this: *mut ENTRYMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x436dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@GEN_DTINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_DTINFO_CreateInstance(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DefineFuncAsDllEntry@GEN_DTINFO@@UEAAJIPEAG0@Z
pub unsafe fn GEN_DTINFO_DefineFuncAsDllEntry(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureInDeclaredState@DYN_TYPEROOT@@QEAAJXZ
pub unsafe fn DYN_TYPEROOT_EnsureInDeclaredState(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x43bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureInSemiDeclaredState@DYN_TYPEROOT@@QEAAJXZ
pub unsafe fn DYN_TYPEROOT_EnsureInSemiDeclaredState(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x43c2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsurePartsRead@DYN_TYPEROOT@@MEAAJXZ
pub unsafe fn DYN_TYPEROOT_EnsurePartsRead(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x43c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsurePartsRead@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_EnsurePartsRead(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x43d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDefnTypeBind@GEN_DTINFO@@UEAAJPEAPEAVDEFN_TYPEBIND@@@Z
pub unsafe fn GEN_DTINFO_GetDefnTypeBind(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43d30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@GEN_DTINFO@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn GEN_DTINFO_GetDocumentation(this: *mut GEN_DTINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDtmbrs@DYN_TYPEROOT@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z
pub unsafe fn DYN_TYPEROOT_GetDtmbrs(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDynTypeMembers@GEN_DTINFO@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z
pub unsafe fn GEN_DTINFO_GetDynTypeMembers(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x443e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEntMgr@DYN_TYPEROOT@@QEAAJPEAPEAVENTRYMGR@@@Z
pub unsafe fn DYN_TYPEROOT_GetEntMgr(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44418);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn GEN_DTINFO_GetFuncDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImpMgr@DYN_TYPEROOT@@QEAAJPEAPEAVIMPMGR@@@Z
pub unsafe fn DYN_TYPEROOT_GetImpMgr(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x448b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@GEN_DTINFO@@UEAAJIPEAH@Z
pub unsafe fn GEN_DTINFO_GetImplTypeFlags(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@CPTITypeInfoImpl@@UEAAJJPEAPEAG@Z
pub unsafe fn CPTITypeInfoImpl_GetMops(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@CTypeInfo2@@UEAAJJPEAPEAG@Z
pub unsafe fn CTypeInfo2_GetMops(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@GEN_DTINFO@@UEAAJJPEAPEAG@Z
pub unsafe fn GEN_DTINFO_GetMops(this: *mut GEN_DTINFO, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@GEN_DTINFO@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn GEN_DTINFO_GetNames(this: *mut GEN_DTINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44b70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNextDepTypeInfo@GEN_DTINFO@@UEAAJPEAPEAVDYNTYPEINFO@@@Z
pub unsafe fn GEN_DTINFO_GetNextDepTypeInfo(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@GEN_DTINFO@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn GEN_DTINFO_GetRefTypeInfo(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44ea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@GEN_DTINFO@@UEAAJIPEAK@Z
pub unsafe fn GEN_DTINFO_GetRefTypeOfImplType(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x451b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@GEN_DTINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn GEN_DTINFO_GetTypeAttr(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x452c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@GEN_DTINFO@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn GEN_DTINFO_GetTypeComp(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfImplType@@YAJPEAVGEN_DTINFO@@IPEAPEAUITypeInfo@@@Z
pub unsafe fn GetTypeInfoOfImplType(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x456d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn GEN_DTINFO_GetVarDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Hdllentrydefn@FUNC_DEFN@@QEBAIXZ
pub unsafe fn FUNC_DEFN_Hdllentrydefn(this: *const FUNC_DEFN) -> u32 {
    let address = crate::resolve(0x45900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_DEFN) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InterfaceFuncdescToDispatch@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn InterfaceFuncdescToDispatch(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x45a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsFunkyDispinterface@@YAJPEAVGEN_DTINFO@@PEAH@Z
pub unsafe fn IsFunkyDispinterface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45b04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIdMungable@DYN_TYPEROOT@@QEAAHKPEAG@Z
pub unsafe fn DYN_TYPEROOT_IsIdMungable(this: *mut DYN_TYPEROOT, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45b5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsInterfaceSupported@@YAJPEAUITypeInfo@@PEAH@Z
pub unsafe fn IsInterfaceSupported(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45c6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsReady@GEN_DTINFO@@UEAAHXZ
pub unsafe fn GEN_DTINFO_IsReady(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x45d40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IterationNotInProgress@GEN_DTINFO@@UEAAHXZ
pub unsafe fn GEN_DTINFO_IterationNotInProgress(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x45d60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayOut@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_LayOut(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x45d80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeDual@GEN_DTINFO@@QEAAJXZ
pub unsafe fn GEN_DTINFO_MakeDual(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x4605c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeHimptypeLevels@DYN_TYPEROOT@@QEAAJXZ
pub unsafe fn DYN_TYPEROOT_MakeHimptypeLevels(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x46204);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PdfntbindSemiDeclared@DYN_TYPEROOT@@QEAAJPEAPEAVDEFN_TYPEBIND@@@Z
pub unsafe fn DYN_TYPEROOT_PdfntbindSemiDeclared(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4634c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QtdefnResultOfHfdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z
pub unsafe fn TYPE_DATA_QtdefnResultOfHfdefn(this: *const TYPE_DATA, p0: u32, p1: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x463a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const TYPE_DATA, u32, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GEN_DTINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_DTINFO_QueryInterface(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x463e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_TYPEROOT@@MEAAJXZ
pub unsafe fn DYN_TYPEROOT_Read(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x46460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_Read(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x46590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_ReadFixed(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x465b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@GEN_DTINFO@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn GEN_DTINFO_ReleaseFuncDesc(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x466b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleasePublicResources@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_ReleasePublicResources(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x466c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@GEN_DTINFO@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn GEN_DTINFO_ReleaseTypeAttr(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x46710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@GEN_DTINFO@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn GEN_DTINFO_ReleaseVarDesc(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x46760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveInternalRefs@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_RemoveInternalRefs(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x46770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@GEN_DTINFO@@UEAAJPEAG@Z
pub unsafe fn GEN_DTINFO_SetDocString(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x467a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNames@GEN_DTINFO@@UEAAJIPEAPEAGI@Z
pub unsafe fn GEN_DTINFO_SetFuncAndParamNames(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x467e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetFuncDocString(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@GEN_DTINFO@@UEAAJIK@Z
pub unsafe fn GEN_DTINFO_SetFuncHelpContext(this: *mut GEN_DTINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x46930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@GEN_DTINFO@@UEAAJAEBU_GUID@@@Z
pub unsafe fn GEN_DTINFO_SetGuid(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x469a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@GEN_DTINFO@@UEAAJK@Z
pub unsafe fn GEN_DTINFO_SetHelpContext(this: *mut GEN_DTINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x469e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeFlags@GEN_DTINFO@@UEAAJIH@Z
pub unsafe fn GEN_DTINFO_SetImplTypeFlags(this: *mut GEN_DTINFO, p0: u32, p1: i32) -> i32 {
    let address = crate::resolve(0x46a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDescAlias@GEN_DTINFO@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn GEN_DTINFO_SetTypeDescAlias(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeFlags@GEN_DTINFO@@UEAAJI@Z
pub unsafe fn GEN_DTINFO_SetTypeFlags(this: *mut GEN_DTINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x46b20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetVarDocString(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46d30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@GEN_DTINFO@@UEAAJIK@Z
pub unsafe fn GEN_DTINFO_SetVarHelpContext(this: *mut GEN_DTINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x46dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetVarName(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@GEN_DTINFO@@UEAAJGG@Z
pub unsafe fn GEN_DTINFO_SetVersion(this: *mut GEN_DTINFO, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x46ec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_TYPEROOT@@MEAAJXZ
pub unsafe fn DYN_TYPEROOT_Write(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x46f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_Write(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x46ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_WriteFixed(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteParts@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_WriteParts(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteToStream@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_WriteToStream(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteToStream@GEN_DTINFO@@UEAAJPEAVSTREAM@@@Z
pub unsafe fn GEN_DTINFO_WriteToStream(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrToAInPlace@@YAJPEAPEAD@Z
pub unsafe fn ConvertBstrToAInPlace(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrToWInPlace@@YAJPEAPEAG@Z
pub unsafe fn ConvertBstrToWInPlace(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x473b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringToW@@YAJPEBDPEAPEAG@Z
pub unsafe fn ConvertStringToW(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47454);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@STL_TYPEINFO@@UEAAKXZ
pub unsafe fn STL_TYPEINFO_AddRef(this: *mut STL_TYPEINFO) -> u32 {
    let address = crate::resolve(0x475a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn STL_TYPEINFO_GetContainingTypeLib(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x475e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@STL_TYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn STL_TYPEINFO_QueryInterface(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RelInternalRef@STL_TYPEINFO@@QEAAXXZ
pub unsafe fn STL_TYPEINFO_RelInternalRef(this: *mut STL_TYPEINFO) -> () {
    let address = crate::resolve(0x476d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@STL_TYPEINFO@@UEAAKXZ
pub unsafe fn STL_TYPEINFO_Release(this: *mut STL_TYPEINFO) -> u32 {
    let address = crate::resolve(0x47770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleasePartner@STL_TYPEINFO@@QEAAXXZ
pub unsafe fn STL_TYPEINFO_ReleasePartner(this: *mut STL_TYPEINFO) -> () {
    let address = crate::resolve(0x47820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetContainingTypeLib@STL_TYPEINFO@@IEAAXPEAVGenericTypeLibOLE@@@Z
pub unsafe fn STL_TYPEINFO_SetContainingTypeLib(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x47848);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetModified@STL_TYPEINFO@@QEAAJH@Z
pub unsafe fn STL_TYPEINFO_SetModified(this: *mut STL_TYPEINFO, p0: i32) -> i32 {
    let address = crate::resolve(0x478ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECDefnTypeComp@@UEAAPEAXI@Z
pub unsafe fn CDefnTypeComp_vector_deleting_destructor(this: *mut CDefnTypeComp, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCDefnTypeComp@@UEAAPEAXI@Z
pub unsafe fn CDefnTypeComp_scalar_deleting_destructor(this: *mut CDefnTypeComp, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x47910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CDefnTypeComp@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CDefnTypeComp_Bind(this: *mut CDefnTypeComp, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CDefnTypeComp@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CDefnTypeComp_BindType(this: *mut CDefnTypeComp, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CDefnTypeComp@@SAJPEAPEAV1@PEAVDEFN_TYPEBIND@@@Z
pub unsafe fn CDefnTypeComp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47f28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CDefnTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDefnTypeComp_QueryInterface(this: *mut CDefnTypeComp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDefnTypeComp@@UEAAKXZ
pub unsafe fn CDefnTypeComp_Release(this: *mut CDefnTypeComp) -> u32 {
    let address = crate::resolve(0x48110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GENPROJ_BINDNAME_TABLE@@QEAA@XZ
pub unsafe fn GENPROJ_BINDNAME_TABLE_GENPROJ_BINDNAME_TABLE(this: *mut GENPROJ_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x4816c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNameToTable@GENPROJ_BINDNAME_TABLE@@QEAAJIIHH@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_AddNameToTable(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32, p1: u32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x481dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32, u32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?AddQgpbinddesc@GENPROJ_BINDNAME_TABLE@@IEAAXPEAUGENPROJ_BIND_DESC@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_AddQgpbinddesc(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4829c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocCaches@GENPROJ_BINDNAME_TABLE@@IEAAJII@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_AllocCaches(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x48340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeCaches@GENPROJ_BINDNAME_TABLE@@IEAAXXZ
pub unsafe fn GENPROJ_BINDNAME_TABLE_FreeCaches(this: *mut GENPROJ_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x483e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBucketOfHlnam@GENPROJ_BINDNAME_TABLE@@IEBAII@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_GetBucketOfHlnam(this: *const GENPROJ_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x48434);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GENPROJ_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Hlnam@GENPROJ_BIND_DESC@@QEAAIXZ
pub unsafe fn GENPROJ_BIND_DESC_Hlnam(this: *mut GENPROJ_BIND_DESC) -> u32 {
    let address = crate::resolve(0x4846c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BIND_DESC) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfHlnam@GENPROJ_BINDNAME_TABLE@@QEBAII@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_IndexOfHlnam(this: *const GENPROJ_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x48490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GENPROJ_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSHEAP_MGR@@PEAVNAMMGR@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_Init(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_Read(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseResources@GENPROJ_BINDNAME_TABLE@@QEAAXXZ
pub unsafe fn GENPROJ_BINDNAME_TABLE_ReleaseResources(this: *mut GENPROJ_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x48678);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveNameFromTableOfIbucket@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_RemoveNameFromTableOfIbucket(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x4870c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTableSize@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_SetTableSize(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x487cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_Write(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48964);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EDYN_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn DYN_TYPEBIND_vector_deleting_destructor(this: *mut DYN_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x48a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GDYN_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn DYN_TYPEBIND_scalar_deleting_destructor(this: *mut DYN_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x48a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@DYN_TYPEBIND@@UEAAXXZ
pub unsafe fn DYN_TYPEBIND_AddRef(this: *mut DYN_TYPEBIND) -> () {
    let address = crate::resolve(0x48b00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@VAR_DEFN@@QEBAGXZ
pub unsafe fn VAR_DEFN_GetImplTypeFlags(this: *const VAR_DEFN) -> u16 {
    let address = crate::resolve(0x49234);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const VAR_DEFN) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@DYN_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z
pub unsafe fn DYN_TYPEBIND_GetTypeInfo(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HdefnOfIndex@DYN_BINDNAME_TABLE@@QEBAII@Z
pub unsafe fn DYN_BINDNAME_TABLE_HdefnOfIndex(this: *const DYN_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x492a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexFirstOfHlnam@DYN_BINDNAME_TABLE@@QEBAII@Z
pub unsafe fn DYN_BINDNAME_TABLE_IndexFirstOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x492d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexNextOfHlnam@DYN_BINDNAME_TABLE@@QEBAIII@Z
pub unsafe fn DYN_BINDNAME_TABLE_IndexNextOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x49304);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryProtocol@DYN_TYPEBIND@@UEAAPEAXPEBG@Z
pub unsafe fn DYN_TYPEBIND_QueryProtocol(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x49340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEBIND_Read(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4938c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@DYN_TYPEBIND@@UEAAXXZ
pub unsafe fn DYN_TYPEBIND_Release(this: *mut DYN_TYPEBIND) -> () {
    let address = crate::resolve(0x49520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEBIND_Write(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadSz@STREAM@@QEAAJPEAPEAG@Z
pub unsafe fn STREAM_ReadSz(this: *mut STREAM, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x496d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STREAM, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@TYPE_DATA@@QEAAJIPEAUtagFUNCDESC@@PEAI@Z
pub unsafe fn TYPE_DATA_AddFuncDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49788);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@TYPE_DATA@@QEAAJIK@Z
pub unsafe fn TYPE_DATA_AddImplType(this: *mut TYPE_DATA, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x49d8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@TYPE_DATA@@QEAAJIPEAUtagVARDESC@@PEAI@Z
pub unsafe fn TYPE_DATA_AddVarDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49e78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocConstValOfVariant@TYPE_DATA@@AEAAJPEAUtagVARIANT@@I@Z
pub unsafe fn TYPE_DATA_AllocConstValOfVariant(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x4a1bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocTypeDefnOfTypeDesc@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@IPEAGHPEAH@Z
pub unsafe fn TYPE_DATA_AllocTypeDefnOfTypeDesc(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a4b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocTypeDescOfTypeDefn@TYPE_DATA@@QEAAJIHPEAUtagTYPEDESC@@@Z
pub unsafe fn TYPE_DATA_AllocTypeDescOfTypeDefn(this: *mut TYPE_DATA, p0: u32, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a934);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CArgsOpt@FUNC_TYPE_DEFN@@QEBAHXZ
pub unsafe fn FUNC_TYPE_DEFN_CArgsOpt(this: *const FUNC_TYPE_DEFN) -> i32 {
    let address = crate::resolve(0x4abdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_TYPE_DEFN) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EquivTypeDefnsIgnoreByRef@@YAJPEAVTYPE_DATA@@HG0HGGPEAHH@Z
pub unsafe fn EquivTypeDefnsIgnoreByRef(p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: i32, p5: u16, p6: u16, p7: *mut ::core::ffi::c_void, p8: i32) -> i32 {
    let address = crate::resolve(0x4ac08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, i32, u16, u16, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@TYPE_DATA@@QEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn TYPE_DATA_GetDocumentation(this: *mut TYPE_DATA, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4adc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDynTypeBindOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAVDYN_TYPEBIND@@PEAI@Z
pub unsafe fn TYPE_DATA_GetDynTypeBindOfHvdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4af60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEncodedHelpContext@TYPE_DATA@@QEAAJKPEAG@Z
pub unsafe fn TYPE_DATA_GetEncodedHelpContext(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b044);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDefnForDoc@TYPE_DATA@@QEAAII@Z
pub unsafe fn TYPE_DATA_GetFuncDefnForDoc(this: *mut TYPE_DATA, p0: u32) -> u32 {
    let address = crate::resolve(0x4b0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn TYPE_DATA_GetFuncDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b1c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDescOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn TYPE_DATA_GetFuncDescOfHfdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b228);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@TYPE_DATA@@QEAAJJPEAPEAGIPEAI@Z
pub unsafe fn TYPE_DATA_GetNames(this: *mut TYPE_DATA, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b4e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@TYPE_DATA@@QEAAJIPEAK@Z
pub unsafe fn TYPE_DATA_GetRefTypeOfImplType(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b6e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUITypeInfo@@PEAI@Z
pub unsafe fn TYPE_DATA_GetTypeInfoOfHvdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn TYPE_DATA_GetVarDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b8e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDescOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn TYPE_DATA_GetVarDescOfHvdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b948);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HchunkConstMbrVal@MBR_VAR_DEFN@@QEBAIXZ
pub unsafe fn MBR_VAR_DEFN_HchunkConstMbrVal(this: *const MBR_VAR_DEFN) -> u32 {
    let address = crate::resolve(0x4bd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const MBR_VAR_DEFN) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?HchunkOfString@TYPE_DATA@@AEAAJPEADPEAI@Z
pub unsafe fn TYPE_DATA_HchunkOfString(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4bdb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HfdefnNextOfHlnam@TYPE_DATA@@QEAAIIIPEAW4tagINVOKEKIND@@@Z
pub unsafe fn TYPE_DATA_HfdefnNextOfHlnam(this: *mut TYPE_DATA, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4be10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HfdefnOfIndex@TYPE_DATA@@QEAAJIPEAI@Z
pub unsafe fn TYPE_DATA_HfdefnOfIndex(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4be50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HmvdefnOfIndex@TYPE_DATA@@AEAAII@Z
pub unsafe fn TYPE_DATA_HmvdefnOfIndex(this: *mut TYPE_DATA, p0: u32) -> u32 {
    let address = crate::resolve(0x4be88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HvdefnOfHlnam@TYPE_DATA@@QEAAII@Z
pub unsafe fn TYPE_DATA_HvdefnOfHlnam(this: *mut TYPE_DATA, p0: u32) -> u32 {
    let address = crate::resolve(0x4bea8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsSub@FUNC_DEFN@@QEBAHXZ
pub unsafe fn FUNC_DEFN_IsSub(this: *const FUNC_DEFN) -> i32 {
    let address = crate::resolve(0x4bedc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_DEFN) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?PbConstVal@@YAPEAEPEAVTYPE_DATA@@PEAVVAR_DEFN@@@Z
pub unsafe fn PbConstVal(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4bf18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QtdefnOfHvdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z
pub unsafe fn TYPE_DATA_QtdefnOfHvdefn(this: *const TYPE_DATA, p0: u32, p1: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4bf5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const TYPE_DATA, u32, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNamesOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAGI@Z
pub unsafe fn TYPE_DATA_SetFuncAndParamNamesOfHfdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x4bf94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@TYPE_DATA@@QEAAJIPEAD@Z
pub unsafe fn TYPE_DATA_SetFuncDocString(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c124);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@TYPE_DATA@@QEAAJIK@Z
pub unsafe fn TYPE_DATA_SetFuncHelpContext(this: *mut TYPE_DATA, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4c190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDefnAlias@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn TYPE_DATA_SetTypeDefnAlias(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c1f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@TYPE_DATA@@QEAAJIPEAD@Z
pub unsafe fn TYPE_DATA_SetVarDocString(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c24c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@TYPE_DATA@@QEAAJIK@Z
pub unsafe fn TYPE_DATA_SetVarHelpContext(this: *mut TYPE_DATA, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4c2b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@TYPE_DATA@@QEAAJIPEAD@Z
pub unsafe fn TYPE_DATA_SetVarName(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c324);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?StringOfHchunk@TYPE_DATA@@QEAAJIPEAPEAD@Z
pub unsafe fn TYPE_DATA_StringOfHchunk(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c3dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UHelpContextOfEncoding@TYPE_DATA@@QEAAKG@Z
pub unsafe fn TYPE_DATA_UHelpContextOfEncoding(this: *mut TYPE_DATA, p0: u16) -> u32 {
    let address = crate::resolve(0x4c458);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u16) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateADocString@TYPE_DATA@@QEAAJPEAVDOCSTR_MGR@@IPEAI@Z
pub unsafe fn TYPE_DATA_UpdateADocString(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c498);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateDocStrings@TYPE_DATA@@QEAAJXZ
pub unsafe fn TYPE_DATA_UpdateDocStrings(this: *mut TYPE_DATA) -> i32 {
    let address = crate::resolve(0x4c52c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1IMPMGR@@QEAA@XZ
pub unsafe fn IMPMGR_IMPMGR(this: *mut IMPMGR) -> () {
    let address = crate::resolve(0x4c908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckRemainingDep@IMPMGR@@QEAAJPEAW4DEPEND_KIND@@@Z
pub unsafe fn IMPMGR_CheckRemainingDep(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c9a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHimptypeIfExists@IMPMGR@@QEAAIPEAUITypeInfo@@@Z
pub unsafe fn IMPMGR_GetHimptypeIfExists(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4cc58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HimptypeAlloc@IMPMGR@@AEAAJPEAG@Z
pub unsafe fn IMPMGR_HimptypeAlloc(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ccf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HimptypeNext@IMPMGR@@QEBAII@Z
pub unsafe fn IMPMGR_HimptypeNext(this: *const IMPMGR, p0: u32) -> u32 {
    let address = crate::resolve(0x4ce1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const IMPMGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@IMPMGR@@QEAAJPEAVSHEAP_MGR@@PEAVBLK_DESC@@1PEAVDYN_TYPEROOT@@@Z
pub unsafe fn IMPMGR_Init(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ce3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?NewEntry@IMPMGR@@AEAAJPEAPEAVUB_IMPTYPE@@PEAG@Z
pub unsafe fn IMPMGR_NewEntry(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4cee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@IMPMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn IMPMGR_Read(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4cf44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterDeclRefDep@IMPMGR@@QEAAJPEAUITypeInfo@@@Z
pub unsafe fn IMPMGR_RegisterDeclRefDep(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d0d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleasePtinfo@IMPMGR@@AEAAXI@Z
pub unsafe fn IMPMGR_ReleasePtinfo(this: *mut IMPMGR, p0: u32) -> () {
    let address = crate::resolve(0x4d148);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveInternalRefs@IMPMGR@@QEAAXXZ
pub unsafe fn IMPMGR_RemoveInternalRefs(this: *mut IMPMGR) -> () {
    let address = crate::resolve(0x4d1dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPtinfo@IMPMGR@@AEAAJIPEAUITypeInfo@@H@Z
pub unsafe fn IMPMGR_SetPtinfo(this: *mut IMPMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x4d238);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@IMPMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn IMPMGR_Write(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d36c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteLayoutEntries@IMPMGR@@QEAAJPEAVSTREAM@@H@Z
pub unsafe fn IMPMGR_WriteLayoutEntries(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x4d4c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryProtocol@DEFN_TYPEBIND@@UEAAPEAXPEBG@Z
pub unsafe fn DEFN_TYPEBIND_QueryProtocol(this: *mut DEFN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4d570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DYN_TYPEMEMBERS@@QEAA@XZ
pub unsafe fn DYN_TYPEMEMBERS_DYN_TYPEMEMBERS() -> () {
    let address = crate::resolve(0x4d5d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DYN_TYPEMEMBERS@@IEAA@XZ
pub unsafe fn DYN_TYPEMEMBERS_DYN_TYPEMEMBERS_2(this: *mut DYN_TYPEMEMBERS) -> () {
    let address = crate::resolve(0x4d6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1PROPERTY_NODE@@QEAA@XZ
pub unsafe fn PROPERTY_NODE_PROPERTY_NODE(this: *mut PROPERTY_NODE) -> () {
    let address = crate::resolve(0x4d718);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut PROPERTY_NODE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@DYN_TYPEMEMBERS@@UEAAXXZ
pub unsafe fn DYN_TYPEMEMBERS_AddRef(this: *mut DYN_TYPEMEMBERS) -> () {
    let address = crate::resolve(0x4d750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocHmembers@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_AllocHmembers(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x4d7c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildBindNameTable@DYN_TYPEMEMBERS@@QEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_BuildBindNameTable(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x4db0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildNameCache@DYN_TYPEMEMBERS@@QEAAJI@Z
pub unsafe fn DYN_TYPEMEMBERS_BuildNameCache(this: *mut DYN_TYPEMEMBERS, p0: u32) -> i32 {
    let address = crate::resolve(0x4dbfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?GenerateOverrides@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_GenerateOverrides(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x4de9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSize@DYN_TYPEMEMBERS@@UEAAIXZ
pub unsafe fn DYN_TYPEMEMBERS_GetSize(this: *mut DYN_TYPEMEMBERS) -> u32 {
    let address = crate::resolve(0x4df60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSizeAlignmentOfHtdefnUdt@DYN_TYPEMEMBERS@@QEAAJIPEAI0@Z
pub unsafe fn DYN_TYPEMEMBERS_GetSizeAlignmentOfHtdefnUdt(this: *mut DYN_TYPEMEMBERS, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@DYN_TYPEMEMBERS@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
pub unsafe fn DYN_TYPEMEMBERS_Init(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e45c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsHresultSub@FUNC_DEFN@@QEBAHXZ
pub unsafe fn FUNC_DEFN_IsHresultSub(this: *const FUNC_DEFN) -> i32 {
    let address = crate::resolve(0x4e548);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_DEFN) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Layout@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_Layout(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x4e588);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayoutMembers@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_LayoutMembers(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x4e850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeLaidOut@DYN_TYPEMEMBERS@@UEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_MakeLaidOut(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x4eb40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PnodeOfHlnam@PROPERTY_NODE@@QEAAPEAU1@I@Z
pub unsafe fn PROPERTY_NODE_PnodeOfHlnam(this: *mut PROPERTY_NODE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4eb9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut PROPERTY_NODE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEMEMBERS_Read(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ebbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@DYN_TYPEMEMBERS@@UEAAXXZ
pub unsafe fn DYN_TYPEMEMBERS_Release(this: *mut DYN_TYPEMEMBERS) -> () {
    let address = crate::resolve(0x4ec40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateBinderOptimization@DYN_TYPEMEMBERS@@IEAAJIIH@Z
pub unsafe fn DYN_TYPEMEMBERS_UpdateBinderOptimization(this: *mut DYN_TYPEMEMBERS, p0: u32, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x4ec58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, u32, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateNameCacheOfBaseClass@DYN_TYPEMEMBERS@@IEAAJPEAUITypeInfo@@I@Z
pub unsafe fn DYN_TYPEMEMBERS_UpdateNameCacheOfBaseClass(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x4edfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VerifyProperties@@YAJPEAVDYN_TYPEROOT@@PEAUPROPERTY_NODE@@@Z
pub unsafe fn VerifyProperties(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f2a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEMEMBERS_Write(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f8e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1TYPE_DATA@@QEAA@XZ
pub unsafe fn TYPE_DATA_TYPE_DATA(this: *mut TYPE_DATA) -> () {
    let address = crate::resolve(0x4f974);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocArrayDescriptor@TYPE_DATA@@AEAAJIPEAG@Z
pub unsafe fn TYPE_DATA_AllocArrayDescriptor(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f9a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z
pub unsafe fn TYPE_DATA_AllocFuncDefn(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x4fa30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocMbrVarDefn@TYPE_DATA@@AEAAJPEAGI@Z
pub unsafe fn TYPE_DATA_AllocMbrVarDefn(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x4fac8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocTypeDefn@TYPE_DATA@@AEAAJIQEAW4TYPEDESCKIND@@PEAG@Z
pub unsafe fn TYPE_DATA_AllocTypeDefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fb44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocVardefnPredeclared@TYPE_DATA@@QEAAJXZ
pub unsafe fn TYPE_DATA_AllocVardefnPredeclared(this: *mut TYPE_DATA) -> i32 {
    let address = crate::resolve(0x4fbc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocVirtualFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z
pub unsafe fn TYPE_DATA_AllocVirtualFuncDefn(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x4fd98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AppendMbrVarDefn@TYPE_DATA@@AEAAXI@Z
pub unsafe fn TYPE_DATA_AppendMbrVarDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x4fe3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DefnSize@TYPE_DEFN@@QEAAIXZ
pub unsafe fn TYPE_DEFN_DefnSize(this: *mut TYPE_DEFN) -> u32 {
    let address = crate::resolve(0x4febc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DEFN) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeArrayDescriptor@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeArrayDescriptor(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x4ff20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeFuncDefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeFuncDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x4ff5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeMbrVarDefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeMbrVarDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x500e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeTypeDefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeTypeDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x501c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeTypeDefnResources@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeTypeDefnResources(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x50208);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HdefnOfHmember@TYPE_DATA@@QEAAIKPEAI@Z
pub unsafe fn TYPE_DATA_HdefnOfHmember(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x502c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HfdefnOfHmember@TYPE_DATA@@QEBAIKI@Z
pub unsafe fn TYPE_DATA_HfdefnOfHmember(this: *const TYPE_DATA, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x50330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const TYPE_DATA, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@TYPE_DATA@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
pub unsafe fn TYPE_DATA_Init(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn TYPE_DATA_Read(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50424);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseDllentrydefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_ReleaseDllentrydefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x506a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SizeofConstVal@TYPE_DATA@@QEAAIPEAVVAR_DEFN@@I@Z
pub unsafe fn TYPE_DATA_SizeofConstVal(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x50740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn TYPE_DATA_Write(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x507b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocDllentrydefn@ENTRYMGR@@AEAAJPEAIIH@Z
pub unsafe fn ENTRYMGR_AllocDllentrydefn(this: *mut ENTRYMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x50aa4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, *mut ::core::ffi::c_void, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DllEntryNameOfHchunk@ENTRYMGR@@QEAAJIPEADI@Z
pub unsafe fn ENTRYMGR_DllEntryNameOfHchunk(this: *mut ENTRYMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x50b34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAddressOfDllentry@ENTRYMGR@@QEAAJIPEAPEAX@Z
pub unsafe fn ENTRYMGR_GetAddressOfDllentry(this: *mut ENTRYMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn ENTRYMGR_Read(this: *mut ENTRYMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50dac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn ENTRYMGR_Write(this: *mut ENTRYMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50e80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@GEN_DTINFO@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn GEN_DTINFO_GetIDsOfNames(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetInvokeArgs@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z
pub unsafe fn GEN_DTINFO_GetInvokeArgs(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: i32) -> i32 {
    let address = crate::resolve(0x51468);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@GEN_DTINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn GEN_DTINFO_Invoke(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?VariantVtOfHtdefn@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@HPEAGPEAU_GUID@@PEAPEAUIRecordInfo@@1@Z
pub unsafe fn GEN_DTINFO_VariantVtOfHtdefn(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52528);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EDYN_BINDNAME_TABLE@@UEAAPEAXI@Z
pub unsafe fn DYN_BINDNAME_TABLE_vector_deleting_destructor(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x525b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GDYN_BINDNAME_TABLE@@UEAAPEAXI@Z
pub unsafe fn DYN_BINDNAME_TABLE_scalar_deleting_destructor(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x525b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddHdefn@DYN_BINDNAME_TABLE@@QEAAXI@Z
pub unsafe fn DYN_BINDNAME_TABLE_AddHdefn(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> () {
    let address = crate::resolve(0x525e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindIndexOfHlnam@DYN_BINDNAME_TABLE@@IEBAIII@Z
pub unsafe fn DYN_BINDNAME_TABLE_FindIndexOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x5264c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBucketOfHlnam@DYN_BINDNAME_TABLE@@IEBAII@Z
pub unsafe fn DYN_BINDNAME_TABLE_GetBucketOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x526b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_BINDNAME_TABLE_Read(this: *mut DYN_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x526f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTable@DYN_BINDNAME_TABLE@@QEAAXXZ
pub unsafe fn DYN_BINDNAME_TABLE_ReleaseTable(this: *mut DYN_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x52774);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTableSize@DYN_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn DYN_BINDNAME_TABLE_SetTableSize(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x527ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?TraverseDefnList@DYN_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn DYN_BINDNAME_TABLE_TraverseDefnList(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x52844);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_BINDNAME_TABLE_Write(this: *mut DYN_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x529c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetItemCustomData@CTypeLib2@@QEAAJKPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeLib2_GetItemCustomData(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52d48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCTypeLib2@@QEAAPEAXI@Z
pub unsafe fn CTypeLib2_scalar_deleting_destructor(this: *mut CTypeLib2, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x52fac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadInfoRefs@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadInfoRefs(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x52fd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unload@ElemInfoTable@@QEAAXXZ
pub unsafe fn ElemInfoTable_Unload(this: *mut ElemInfoTable) -> () {
    let address = crate::resolve(0x5300c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseOutParamResources@@YAJPEAUtagVARIANT@@@Z
pub unsafe fn ReleaseOutParamResources(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5306c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddChunkToFreeList@HEAP@@AEAAXKK@Z
pub unsafe fn HEAP_AddChunkToFreeList(this: *mut HEAP, p0: u32, p1: u32) -> () {
    let address = crate::resolve(0x53140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@CTypeInfo2@@UEAAJIPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_AddVarDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x532b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddressOfModuleFunc@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAUtagFuncDescr@@PEAPEAX@Z
pub unsafe fn CTypeInfo2_AddressOfModuleFunc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x535e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocVardescPredeclared@CTypeInfo2@@QEAAJPEAPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_AllocVardescPredeclared(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53944);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CTypeInfo2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeInfo2_Bind(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x539d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindHname@CTypeInfo2@@QEAAJPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeInfo2_BindHname(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u16, p4: i32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, u32, u16, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?BindHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@HPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeInfo2_BindHnameBase(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: u32, p4: u32, p5: u16, p6: i32, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53da8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32, u32, u16, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CTypeInfo2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CTypeInfo2_BindType(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CTypeInfo2@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CTypeInfo2_CreateInstance(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DefineFuncAsDllEntry@CTypeInfo2@@UEAAJIPEAG0@Z
pub unsafe fn CTypeInfo2_DefineFuncAsDllEntry(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteFuncDesc@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_DeleteFuncDesc(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x54310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteImplType@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_DeleteImplType(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x54430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteVarDesc@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_DeleteVarDesc(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x54510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteVarDescByMemId@CTypeInfo2@@UEAAJJ@Z
pub unsafe fn CTypeInfo2_DeleteVarDescByMemId(this: *mut CTypeInfo2, p0: i32) -> i32 {
    let address = crate::resolve(0x545a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CTypeInfo2@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllCustData(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x545f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllFuncCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllFuncCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllImplTypeCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllImplTypeCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllParamCustData@CTypeInfo2@@UEAAJIIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllParamCustData(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x546d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllVarCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllVarCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetCustData(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CTypeInfo2@@UEAAJJKPEAPEAGPEAK0@Z
pub unsafe fn CTypeInfo2_GetDocumentation2(this: *mut CTypeInfo2, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetFuncCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustDataInternal@CTypeInfo2@@QEAAJIKIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetFuncCustDataInternal(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54c34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetImplTypeCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetImplTypeCustDataInternal(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetParamCustData(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54ea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CTypeInfo2@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CTypeInfo2_GetTypeComp(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFlags@CTypeInfo2@@UEAAJPEAK@Z
pub unsafe fn CTypeInfo2_GetTypeFlags(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeKind@CTypeInfo2@@UEAAJPEAW4tagTYPEKIND@@@Z
pub unsafe fn CTypeInfo2_GetTypeKind(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54f90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetVarCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetVarCustDataInternal(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemId@CTypeInfo2@@UEAAJJPEAI@Z
pub unsafe fn CTypeInfo2_GetVarIndexOfMemId(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x550b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invalidate@CTypeInfo2@@UEAAJXZ
pub unsafe fn CTypeInfo2_Invalidate(this: *mut CTypeInfo2) -> i32 {
    let address = crate::resolve(0x55130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsNameHname@CTypeInfo2@@QEAAJPEAGKKHPEAPEAUNameEntry@@PEAJ@Z
pub unsafe fn CTypeInfo2_IsNameHname(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: i32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55164);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, u32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAlignment@CTypeInfo2@@UEAAJG@Z
pub unsafe fn CTypeInfo2_SetAlignment(this: *mut CTypeInfo2, p0: u16) -> i32 {
    let address = crate::resolve(0x55350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@CTypeInfo2@@UEAAJPEAG@Z
pub unsafe fn CTypeInfo2_SetDocString(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x553f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetFuncCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetFuncDocString(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetFuncHelpContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x556a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpStringContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetFuncHelpStringContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x557a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@CTypeInfo2@@UEAAJK@Z
pub unsafe fn CTypeInfo2_SetHelpContext(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x558a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpStringContext@CTypeInfo2@@UEAAJK@Z
pub unsafe fn CTypeInfo2_SetHelpStringContext(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x55910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetImplTypeCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetName@CTypeInfo2@@UEAAJPEAG@Z
pub unsafe fn CTypeInfo2_SetName(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetParamCustData(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDescAlias@CTypeInfo2@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn CTypeInfo2_SetTypeDescAlias(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetVarCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55d70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetVarDocString(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetVarHelpContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x55f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpStringContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetVarHelpStringContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x55fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetVarName(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x560a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CTypeLib2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeLib2_Bind(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x561e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CTypeLib2_BindType(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteTypeInfo@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_DeleteTypeInfo(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindAllNamesSlowly@CTypeLib2@@QEAAJPEAGKKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn CTypeLib2_FindAllNamesSlowly(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x569d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn CTypeLib2_FindName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CTypeLib2@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeLib2_GetAllCustData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeLib2_GetCustData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CTypeLib2@@UEAAJHKPEAPEAGPEAK0@Z
pub unsafe fn CTypeLib2_GetDocumentation2(this: *mut CTypeLib2, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56ea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2Helper@CTypeLib2@@QEAAJKKKKPEAPEAGPEAK0@Z
pub unsafe fn CTypeLib2_GetDocumentation2Helper(this: *mut CTypeLib2, p0: u32, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56f54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHelpFile@CTypeLib2@@QEAAJKPEAPEAG@Z
pub unsafe fn CTypeLib2_GetHelpFile(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibStatistics@CTypeLib2@@UEAAJPEAK0@Z
pub unsafe fn CTypeLib2_GetLibStatistics(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CTypeLib2@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CTypeLib2_GetTypeComp(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseDesc@@YAXPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn ReleaseDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x57588);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAFileName@CTypeLib2@@QEAAJPEAGI@Z
pub unsafe fn CTypeLib2_SetAFileName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x575e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpFileName@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetHelpFileName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x576b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpStringDll@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetHelpStringDll(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x576d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLibFlags@CTypeLib2@@UEAAJI@Z
pub unsafe fn CTypeLib2_SetLibFlags(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x576f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateNameBindingInfo@CTypeLib2@@QEAAXKPEAUNameEntry@@@Z
pub unsafe fn CTypeLib2_UpdateNameBindingInfo(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x57714);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPtlibStdole2@CTypeLib2@@QEAAJPEAPEAUITypeLib@@@Z
pub unsafe fn CTypeLib2_GetPtlibStdole2(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x577cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrAIfExistsWithHashVal@CTypeLib2@@QEAAKPEADKPEAI@Z
pub unsafe fn CTypeLib2_HnameOfStrAIfExistsWithHashVal(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5785c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrWIfExists@CTypeLib2@@QEAAJPEAGKPEAK@Z
pub unsafe fn CTypeLib2_HnameOfStrWIfExists(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDescr@ElemInfoTable@@QEAAJIPEAK@Z
pub unsafe fn ElemInfoTable_AddVarDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57a14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AdjustElemDescrs@ElemInfoTable@@QEAAXKIH@Z
pub unsafe fn ElemInfoTable_AdjustElemDescrs(this: *mut ElemInfoTable, p0: u32, p1: u32, p2: i32) -> () {
    let address = crate::resolve(0x57a98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteAllNames@ElemInfoTable@@QEAAXPEAVCTypeLib2@@@Z
pub unsafe fn ElemInfoTable_DeleteAllNames(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x57c1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteElemDescr@ElemInfoTable@@QEAAXPEAVCTypeLib2@@I@Z
pub unsafe fn ElemInfoTable_DeleteElemDescr(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x57ca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteFuncDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z
pub unsafe fn ElemInfoTable_DeleteFuncDescr(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x57d6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteVarDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z
pub unsafe fn ElemInfoTable_DeleteVarDescr(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x57df8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ExpandFuncDescr@ElemInfoTable@@QEAAJKPEAPEAUtagFuncDescr@@@Z
pub unsafe fn ElemInfoTable_ExpandFuncDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57e3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ExpandVarDescr@ElemInfoTable@@QEAAJKPEAPEAUtagVarDescr@@@Z
pub unsafe fn ElemInfoTable_ExpandVarDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57fe8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemid@ElemInfoTable@@QEAAJJPEAI@Z
pub unsafe fn ElemInfoTable_GetVarIndexOfMemid(this: *mut ElemInfoTable, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x580c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBstr@@YAJAEAPEAG0PEAUtagVARIANT@@@Z
pub unsafe fn GetBstr(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58ddc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Div128By96@@YAKPEAK0@Z
pub unsafe fn Div128By96(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5dd24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FullDiv64By32@@YAKPEA_KK@Z
pub unsafe fn FullDiv64By32(p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x5df20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SearchScale@@YAHKKH@Z
pub unsafe fn SearchScale(p0: u32, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x5dfb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?BRECORD_GetCbRec@@YAXPEAKPEAE0@Z
pub unsafe fn BRECORD_GetCbRec(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5f058);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_RtlStagingConfig_RecordFeatureUsage@@YAJIIH@Z
pub unsafe fn wil_RtlStagingConfig_RecordFeatureUsage(p0: u32, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x6140c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_NtQueryWnfStateData@@YAJPEBU__WIL__WNF_STATE_NAME@@PEBU__WIL__WNF_TYPE_ID@@PEBXPEAKPEAX3@Z
pub unsafe fn wil_details_NtQueryWnfStateData(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x61484);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_NtUpdateWnfStateData@@YAJPEBU__WIL__WNF_STATE_NAME@@PEBXKPEBU__WIL__WNF_TYPE_ID@@1KK@Z
pub unsafe fn wil_details_NtUpdateWnfStateData(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let address = crate::resolve(0x61518);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_RtlRegisterFeatureConfigurationChangeNotification@@YAJP6AXPEAX@Z0PEA_KPEAPEAX@Z
pub unsafe fn wil_details_RtlRegisterFeatureConfigurationChangeNotification(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x615bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?nls_number_to_bstr@@YAJKKPEAGPEAPEAGH@Z
pub unsafe fn nls_number_to_bstr(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x64088);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocInvokeArgs@CDispTypeInfo@@AEAAJIPEAPEAUtagINVOKEARGS@@@Z
pub unsafe fn CDispTypeInfo_AllocInvokeArgs(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6636c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CDispTypeInfo@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn CDispTypeInfo_GetDocumentation(this: *mut CDispTypeInfo, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn CDispTypeInfo_GetFuncDesc(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CDispTypeInfo@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn CDispTypeInfo_GetIDsOfNames(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetInvokeArgs@CDispTypeInfo@@AEAAJPEAUtagMETHODDATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagINVOKEARGS@@PEAI@Z
pub unsafe fn CDispTypeInfo_GetInvokeArgs(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66854);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CDispTypeInfo@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn CDispTypeInfo_GetNames(this: *mut CDispTypeInfo, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CDispTypeInfo@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CDispTypeInfo_GetRefTypeInfo(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66ba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CDispTypeInfo@@UEAAJIPEAK@Z
pub unsafe fn CDispTypeInfo_GetRefTypeOfImplType(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CDispTypeInfo@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn CDispTypeInfo_GetTypeAttr(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66c10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CDispTypeInfo@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CDispTypeInfo_Invoke(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?PmdataOfDispid@CDispTypeInfo@@AEAAJJGPEAPEAUtagMETHODDATA@@@Z
pub unsafe fn CDispTypeInfo_PmdataOfDispid(this: *mut CDispTypeInfo, p0: i32, p1: u16, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66f5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CDispTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDispTypeInfo_QueryInterface(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x66fa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDispTypeInfo@@UEAAKXZ
pub unsafe fn CDispTypeInfo_Release(this: *mut CDispTypeInfo) -> u32 {
    let address = crate::resolve(0x67000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@CDispTypeInfo@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn CDispTypeInfo_ReleaseFuncDesc(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x67030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseInvokeArgs@CDispTypeInfo@@AEAAXPEAUtagINVOKEARGS@@@Z
pub unsafe fn CDispTypeInfo_ReleaseInvokeArgs(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x67060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@CDispTypeInfo@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn CDispTypeInfo_ReleaseTypeAttr(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x670f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?StrICmp@CDispTypeInfo@@QEAAHPEAGH0H@Z
pub unsafe fn CDispTypeInfo_StrICmp(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x67104);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStdDisp@@UEAAKXZ
pub unsafe fn CStdDisp_AddRef(this: *mut CStdDisp) -> u32 {
    let address = crate::resolve(0x671e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStdDisp@@SAJPEAUIUnknown@@PEAXPEAUITypeInfo@@PEAPEAU2@@Z
pub unsafe fn CStdDisp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67204);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z
pub unsafe fn CStdDisp_GetIDsOfNames(this: *mut CStdDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x672d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CStdDisp@@UEAAJIKPEAPEAUITypeInfo@@@Z
pub unsafe fn CStdDisp_GetTypeInfo(this: *mut CStdDisp, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CStdDisp@@UEAAJPEAI@Z
pub unsafe fn CStdDisp_GetTypeInfoCount(this: *mut CStdDisp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStdDisp@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CStdDisp_Invoke(this: *mut CStdDisp, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: u16, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x673b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, i32, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStdDispUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStdDispUnkImpl_QueryInterface(this: *mut CStdDispUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDispUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStdDisp@@UEAAKXZ
pub unsafe fn CStdDisp_Release(this: *mut CStdDisp) -> u32 {
    let address = crate::resolve(0x674c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStdDispUnkImpl@@UEAAKXZ
pub unsafe fn CStdDispUnkImpl_Release(this: *mut CStdDispUnkImpl) -> u32 {
    let address = crate::resolve(0x674f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDispUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@COleAutomationPSFactory@@SAPEAUIPSFactoryBuffer@@XZ
pub unsafe fn COleAutomationPSFactory_Create() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x67638);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxy@COleAutomationPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z
pub unsafe fn COleAutomationPSFactory_CreateProxy(this: *mut COleAutomationPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStub@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn COleAutomationPSFactory_CreateStub(this: *mut COleAutomationPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn COleAutomationPSFactory_QueryInterface(this: *mut COleAutomationPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x67ba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@COleAutomationPSFactory@@UEAAKXZ
pub unsafe fn COleAutomationPSFactory_Release(this: *mut COleAutomationPSFactory) -> u32 {
    let address = crate::resolve(0x67c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ActualSize@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAKPEAG@Z
pub unsafe fn CRecordInfo_ActualSize(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x68ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CopyTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAVCRecordInfo@@1H@Z
pub unsafe fn CopyTypeDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x692c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CStubRecordInfoCF@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfoCF_CreateInstance(this: *mut CStubRecordInfoCF, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DispUDT@@YAHPEAUITypeInfo@@@Z
pub unsafe fn DispUDT(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6958c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FieldCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK1@Z
pub unsafe fn CRecordInfo_FieldCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x697e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Free@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_Free(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetField@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_GetField(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFieldNames@CRecordInfo@@UEAAJPEAKPEAPEAG@Z
pub unsafe fn CRecordInfo_GetFieldNames(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFieldNoCopy@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@PEAPEAX@Z
pub unsafe fn CRecordInfo_GetFieldNoCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetName@CRecordInfo@@UEAAJPEAPEAG@Z
pub unsafe fn CRecordInfo_GetName(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRpcTypeMarshal@@YAJPEAUITypeInfo@@PEAPEAUITypeMarshal@@@Z
pub unsafe fn GetRpcTypeMarshal(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69e0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CRecordInfo@@UEAAJPEAPEAUITypeInfo@@@Z
pub unsafe fn CRecordInfo_GetTypeInfo(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69ec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?GrowByChunk@?$LinearCookieSegManager@$0BN@@@AEAAHXZ
pub unsafe fn LinearCookieSegManager_29_GrowByChunk(this: *mut LinearCookieSegManager_29) -> i32 {
    let address = crate::resolve(0x69f08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?GrowByOne@?$LinearCookieSegManager@$0BN@@@AEAAHXZ
pub unsafe fn LinearCookieSegManager_29_GrowByOne(this: *mut LinearCookieSegManager_29) -> i32 {
    let address = crate::resolve(0x69fd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfField@CRecordInfo@@UEAAJPEBGPEAK@Z
pub unsafe fn CRecordInfo_IndexOfField(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMatchingType@CRecordInfo@@UEAAHPEAUIRecordInfo@@@Z
pub unsafe fn CRecordInfo_IsMatchingType(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsTrusted@CRecordInfo@@SAHPEAUIRecordInfo@@@Z
pub unsafe fn CRecordInfo_IsTrusted(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a28c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_MakeVar(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAPEAUtagSAFEARRAY@@PEAXKPEAUtagVARIANT@@PEAPEAX@Z
pub unsafe fn CRecordInfo_MakeVarNoCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a9e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?Marshal@CRecordInfo@@UEAAJPEAXK0KPEAEPEAK@Z
pub unsafe fn CRecordInfo_Marshal(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6ae70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?MarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z
pub unsafe fn CRecordInfo_MarshalInterface(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let address = crate::resolve(0x6af60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?PutField@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_PutField(this: *mut CRecordInfo, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?PutFieldNoCopy@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_PutFieldNoCopy(this: *mut CRecordInfo, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfo_QueryInterface(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordCreate@CRecordInfo@@UEAAPEAXXZ
pub unsafe fn CRecordInfo_RecordCreate(this: *mut CRecordInfo) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordCreateCopy@CRecordInfo@@UEAAJPEAXPEAPEAX@Z
pub unsafe fn CRecordInfo_RecordCreateCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b2b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordDestroy@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_RecordDestroy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordInit@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_RecordInit(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Remove@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z
pub unsafe fn HashTable_Remove(this: *mut HashTable, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6b460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HashTable, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RemoveInd@@YAXPEAUtagVARIANT@@@Z
pub unsafe fn RemoveInd(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6b520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Size@CRecordInfo@@UEAAJPEAXK0PEAK@Z
pub unsafe fn CRecordInfo_Size(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVar(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVarNoCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6be10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVarNoCopyRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVarNoCopyRef(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c2c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVarRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVarRef(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Unmarshal@CRecordInfo@@UEAAJPEAXKKPEAEPEAK@Z
pub unsafe fn CRecordInfo_Unmarshal(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?UnmarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfo_UnmarshalInterface(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VtTdescToVar@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z
pub unsafe fn VtTdescToVar(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c8c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayReleaseData@@YAXPEAX_NK@Z
pub unsafe fn SafeArrayReleaseData(p0: *mut ::core::ffi::c_void, p1: bool, p2: u32) -> () {
    let address = crate::resolve(0x6da14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DuplicateString@@YAPEAGPEAG@Z
pub unsafe fn DuplicateString(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6f444);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUserInfo@@YAXPEAPEAD@Z
pub unsafe fn GetUserInfo(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6f4bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?IntOfString@@YAJKPEAGPEAH1@Z
pub unsafe fn IntOfString(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f624);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIntOverflow@@YAHHH@Z
pub unsafe fn IsIntOverflow(p0: i32, p1: i32) -> i32 {
    let address = crate::resolve(0x701f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsPrefix@@YAIPEBGI0PEBUtagDATEINFO@@@Z
pub unsafe fn IsPrefix(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x70220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsSameUser@@YAHPEAD0@Z
pub unsafe fn IsSameUser(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x705a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ResizeExtraPool@@YAJPEAUtagDATEINFO@@H@Z
pub unsafe fn ResizeExtraPool(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x70a0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FormatVarToNum@@YAJPEAUtagVARIANT@@0K@Z
pub unsafe fn FormatVarToNum(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x726e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMediumDateFormat@@YAXAEAPEAEK@Z
pub unsafe fn GetMediumDateFormat(p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x728cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNlsFormat@@YAXKAEAPEAEK@Z
pub unsafe fn GetNlsFormat(p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> () {
    let address = crate::resolve(0x729b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ParseFormatString@@YAJPEAGHPEAEHHHK@Z
pub unsafe fn ParseFormatString(p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32, p4: i32, p5: i32, p6: u32) -> i32 {
    let address = crate::resolve(0x72b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32, i32, i32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?TokenizeNumericFormat@@YAJPEAEHHHHHHI@Z
pub unsafe fn TokenizeNumericFormat(p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: u32) -> i32 {
    let address = crate::resolve(0x7396c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32, i32, i32, i32, i32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidDate@@YAJN@Z
pub unsafe fn IsValidDate(p0: f64) -> i32 {
    let address = crate::resolve(0x76718);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f64) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProxUniv@@QEAA@XZ
pub unsafe fn CProxUniv_CProxUniv(this: *mut CProxUniv) -> () {
    let address = crate::resolve(0x76740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCProxUniv@@QEAAPEAXI@Z
pub unsafe fn CProxUniv_scalar_deleting_destructor(this: *mut CProxUniv, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x76810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCStreamOnBuffer@@QEAAPEAXI@Z
pub unsafe fn CStreamOnBuffer_scalar_deleting_destructor(this: *mut CStreamOnBuffer, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7683c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CacheFuncDescs@CProxUniv@@QEAAJPEAUITypeInfo@@@Z
pub unsafe fn CProxUniv_CacheFuncDescs(this: *mut CProxUniv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76868);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CanWeRemoteIt@@YAJPEAUITypeInfo@@PEAPEAU1@PEAGPEAH@Z
pub unsafe fn CanWeRemoteIt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPriv@CProxUniv@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CProxUniv_CPriv_Connect(this: *mut CProxUniv_CPriv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76c30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubUniv@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubUniv_Connect(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubUniv@@UEAAKXZ
pub unsafe fn CStubUniv_CountRefs(this: *mut CStubUniv) -> u32 {
    let address = crate::resolve(0x76d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAU2@@Z
pub unsafe fn CProxUniv_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76d2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubUniv_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x76ef4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPriv@CProxUniv@@UEAAXXZ
pub unsafe fn CProxUniv_CPriv_Disconnect(this: *mut CProxUniv_CPriv) -> () {
    let address = crate::resolve(0x76fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubUniv@@UEAAXXZ
pub unsafe fn CStubUniv_Disconnect(this: *mut CStubUniv) -> () {
    let address = crate::resolve(0x77020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DispatchMethod@CStubUniv@@QEAAJH@Z
pub unsafe fn CStubUniv_DispatchMethod(this: *mut CStubUniv, p0: i32) -> i32 {
    let address = crate::resolve(0x77080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVtableSize@CVtableSizeCache@@SAJAEBU_GUID@@PEAK@Z
pub unsafe fn CVtableSizeCache_GetVtableSize(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77504);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubUniv_Invoke(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubUniv@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubUniv_IsIIDSupported(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x77880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Lookup@CVtableSizeCache@@CAPEAUVtableSize@1@AEBU_GUID@@PEAH@Z
pub unsafe fn CVtableSizeCache_Lookup(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x778ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?PSInit@CProxUniv@@QEAAJXZ
pub unsafe fn CProxUniv_PSInit(this: *mut CProxUniv) -> i32 {
    let address = crate::resolve(0x7793c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PSInit@CStubUniv@@QEAAJXZ
pub unsafe fn CStubUniv_PSInit(this: *mut CStubUniv) -> i32 {
    let address = crate::resolve(0x77ae8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPriv@CProxUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CProxUniv_CPriv_QueryInterface(this: *mut CProxUniv_CPriv, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubUniv_QueryInterface(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPriv@CProxUniv@@UEAAKXZ
pub unsafe fn CProxUniv_CPriv_Release(this: *mut CProxUniv_CPriv) -> u32 {
    let address = crate::resolve(0x77d60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubUniv@@UEAAKXZ
pub unsafe fn CStubUniv_Release(this: *mut CStubUniv) -> u32 {
    let address = crate::resolve(0x77da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalBuffer@CPriv@CProxUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z
pub unsafe fn CProxUniv_CPriv_ReleaseMarshalBuffer(this: *mut CProxUniv_CPriv, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalBuffer@CProxUniv@@QEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z
pub unsafe fn CProxUniv_ReleaseMarshalBuffer(this: *mut CProxUniv, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalBuffer@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z
pub unsafe fn CStubUniv_ReleaseMarshalBuffer(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x77f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?TryInvokeCall@@YAJPEAVCProxUniv@@PEAUIStream@@J@Z
pub unsafe fn TryInvokeCall(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x78208);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VarVtOfIface@@YAJPEAUITypeInfo@@PEAUtagTYPEATTR@@PEAGPEAU_GUID@@@Z
pub unsafe fn VarVtOfIface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VarVtOfTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z
pub unsafe fn VarVtOfTypeDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x782a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VarVtOfUDT@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z
pub unsafe fn VarVtOfUDT(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7847c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?BRECORD_ValidateBuffer@@YAXPEAKPEAEIH@Z
pub unsafe fn BRECORD_ValidateBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: i32) -> () {
    let address = crate::resolve(0x78c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_RetrieveRecordSize@@YAIPEAKAEAVSafeBuffer@@H@Z
pub unsafe fn SafeArray_RetrieveRecordSize(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> u32 {
    let address = crate::resolve(0x78e08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPDDispImpl@@QEAA@XZ
pub unsafe fn CPDDispImpl_CPDDispImpl(this: *mut CPDDispImpl) -> () {
    let address = crate::resolve(0x78f6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPDProxImpl@@QEAA@XZ
pub unsafe fn CPDProxImpl_CPDProxImpl(this: *mut CPDProxImpl) -> () {
    let address = crate::resolve(0x78fa8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProxDisp@@AEAA@XZ
pub unsafe fn CProxDisp_CProxDisp(this: *mut CProxDisp) -> () {
    let address = crate::resolve(0x78ff8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxDisp) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPDDispImpl@@UEAAKXZ
pub unsafe fn CPDDispImpl_AddRef(this: *mut CPDDispImpl) -> u32 {
    let address = crate::resolve(0x79030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPDProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPDProxImpl_Connect(this: *mut CPDProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxDisp@@SAPEAUIUnknown@@PEAU2@AEBU_GUID@@@Z
pub unsafe fn CProxDisp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x790c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPDProxImpl@@UEAAXXZ
pub unsafe fn CPDProxImpl_Disconnect(this: *mut CPDProxImpl) -> () {
    let address = crate::resolve(0x79150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z
pub unsafe fn CPDDispImpl_GetIDsOfNames(this: *mut CPDDispImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x791a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CPDDispImpl@@UEAAJIKPEAPEAUITypeInfo@@@Z
pub unsafe fn CPDDispImpl_GetTypeInfo(this: *mut CPDDispImpl, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x791f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CPDDispImpl@@UEAAJPEAI@Z
pub unsafe fn CPDDispImpl_GetTypeInfoCount(this: *mut CPDDispImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CPDDispImpl@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CPDDispImpl_Invoke(this: *mut CPDDispImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: u16, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, i32, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPDDispImpl_QueryInterface(this: *mut CPDDispImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPDProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPDProxImpl_QueryInterface(this: *mut CPDProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPDUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPDUnkImpl_QueryInterface(this: *mut CPDUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPDDispImpl@@UEAAKXZ
pub unsafe fn CPDDispImpl_Release(this: *mut CPDDispImpl) -> u32 {
    let address = crate::resolve(0x7a050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPDProxImpl@@UEAAKXZ
pub unsafe fn CPDProxImpl_Release(this: *mut CPDProxImpl) -> u32 {
    let address = crate::resolve(0x7a080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPDUnkImpl@@UEAAKXZ
pub unsafe fn CPDUnkImpl_Release(this: *mut CPDUnkImpl) -> u32 {
    let address = crate::resolve(0x7a0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CPDDispImpl@@UEAAJXZ
pub unsafe fn CPDDispImpl_SysKind(this: *mut CPDDispImpl) -> i32 {
    let address = crate::resolve(0x7a0f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPEVProxImpl@@QEAA@XZ
pub unsafe fn CPEVProxImpl_CPEVProxImpl(this: *mut CPEVProxImpl) -> () {
    let address = crate::resolve(0x7a218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPEVEnumVARIANTImpl@@UEAAKXZ
pub unsafe fn CPEVEnumVARIANTImpl_AddRef(this: *mut CPEVEnumVARIANTImpl) -> u32 {
    let address = crate::resolve(0x7a260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSupErrSupImpl@@UEAAKXZ
pub unsafe fn CPSupErrSupImpl_AddRef(this: *mut CPSupErrSupImpl) -> u32 {
    let address = crate::resolve(0x7a260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTITypeInfoImpl@@UEAAKXZ
pub unsafe fn CPTITypeInfoImpl_AddRef(this: *mut CPTITypeInfoImpl) -> u32 {
    let address = crate::resolve(0x7a260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Clone@CPEVEnumVARIANTImpl@@UEAAJPEAPEAUIEnumVARIANT@@@Z
pub unsafe fn CPEVEnumVARIANTImpl_Clone(this: *mut CPEVEnumVARIANTImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPEVProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPEVProxImpl_Connect(this: *mut CPEVProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPSupErrProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPSupErrProxImpl_Connect(this: *mut CPSupErrProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPTIProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPTIProxImpl_Connect(this: *mut CPTIProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxEnumVARIANT@@SAPEAUIUnknown@@PEAU2@@Z
pub unsafe fn CProxEnumVARIANT_Create(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7a3f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPEVProxImpl@@UEAAXXZ
pub unsafe fn CPEVProxImpl_Disconnect(this: *mut CPEVProxImpl) -> () {
    let address = crate::resolve(0x7a460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPSupErrProxImpl@@UEAAXXZ
pub unsafe fn CPSupErrProxImpl_Disconnect(this: *mut CPSupErrProxImpl) -> () {
    let address = crate::resolve(0x7a460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPTIProxImpl@@UEAAXXZ
pub unsafe fn CPTIProxImpl_Disconnect(this: *mut CPTIProxImpl) -> () {
    let address = crate::resolve(0x7a460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Next@CPEVEnumVARIANTImpl@@UEAAJKPEAUtagVARIANT@@PEAK@Z
pub unsafe fn CPEVEnumVARIANTImpl_Next(this: *mut CPEVEnumVARIANTImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a4b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPEVEnumVARIANTImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPEVEnumVARIANTImpl_QueryInterface(this: *mut CPEVEnumVARIANTImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSupErrSupImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSupErrSupImpl_QueryInterface(this: *mut CPSupErrSupImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTITypeInfoImpl_QueryInterface(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPEVProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPEVProxImpl_QueryInterface(this: *mut CPEVProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPEVUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPEVUnkImpl_QueryInterface(this: *mut CPEVUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPEVEnumVARIANTImpl@@UEAAKXZ
pub unsafe fn CPEVEnumVARIANTImpl_Release(this: *mut CPEVEnumVARIANTImpl) -> u32 {
    let address = crate::resolve(0x7a820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSupErrSupImpl@@UEAAKXZ
pub unsafe fn CPSupErrSupImpl_Release(this: *mut CPSupErrSupImpl) -> u32 {
    let address = crate::resolve(0x7a820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTITypeInfoImpl@@UEAAKXZ
pub unsafe fn CPTITypeInfoImpl_Release(this: *mut CPTITypeInfoImpl) -> u32 {
    let address = crate::resolve(0x7a820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPEVProxImpl@@UEAAKXZ
pub unsafe fn CPEVProxImpl_Release(this: *mut CPEVProxImpl) -> u32 {
    let address = crate::resolve(0x7a850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPEVUnkImpl@@UEAAKXZ
pub unsafe fn CPEVUnkImpl_Release(this: *mut CPEVUnkImpl) -> u32 {
    let address = crate::resolve(0x7a870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Reset@CPEVEnumVARIANTImpl@@UEAAJXZ
pub unsafe fn CPEVEnumVARIANTImpl_Reset(this: *mut CPEVEnumVARIANTImpl) -> i32 {
    let address = crate::resolve(0x7a8c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Skip@CPEVEnumVARIANTImpl@@UEAAJK@Z
pub unsafe fn CPEVEnumVARIANTImpl_Skip(this: *mut CPEVEnumVARIANTImpl, p0: u32) -> i32 {
    let address = crate::resolve(0x7a9a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPTIProxImpl@@QEAA@XZ
pub unsafe fn CPTIProxImpl_CPTIProxImpl(this: *mut CPTIProxImpl) -> () {
    let address = crate::resolve(0x7aaac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxTypeInfo@@SAPEAUIUnknown@@PEAU2@H@Z
pub unsafe fn CProxTypeInfo_Create(p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7aaec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CPTITypeInfoImpl@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTITypeInfoImpl_CreateInstance(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ab70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseDanglingParamDesc@@YAXPEAUtagPARAMDESC@@@Z
pub unsafe fn DoReleaseDanglingParamDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7acd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseDanglingTypeDesc@@YAXPEAUtagTYPEDESC@@@Z
pub unsafe fn DoReleaseDanglingTypeDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7ad0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseFuncDesc@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn DoReleaseFuncDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7ada4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseVarDesc@@YAXPEAUtagVARDESC@@@Z
pub unsafe fn DoReleaseVarDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7ae38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CPTITypeInfoImpl@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllCustData(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b1b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllFuncCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllFuncCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllImplTypeCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllImplTypeCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllParamCustData@CPTITypeInfoImpl@@UEAAJIIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllParamCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b2a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllVarCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllVarCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn CPTITypeInfoImpl_GetContainingTypeLib(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetCustData(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b4f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustDataProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@KPEAUtagCUSTDATA@@@Z
pub unsafe fn GetCustDataProxy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CPTITypeInfoImpl@@UEAAJJKPEAPEAGPEAK0@Z
pub unsafe fn CPTITypeInfoImpl_GetDocumentation2(this: *mut CPTITypeInfoImpl, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7bae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CPTITypeInfoImpl@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn CPTITypeInfoImpl_GetDocumentation(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7bb20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentationX@CPTITypeInfoImpl@@EEAAJJPEAPEAG0PEAK0KK@Z
pub unsafe fn CPTITypeInfoImpl_GetDocumentationX(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let address = crate::resolve(0x7bb60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetFuncCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7bf40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_GetFuncDesc(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7bfa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetImplTypeCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CPTITypeInfoImpl@@UEAAJIPEAH@Z
pub unsafe fn CPTITypeInfoImpl_GetImplTypeFlags(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CPTITypeInfoImpl@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn CPTITypeInfoImpl_GetNames(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParamCustData@CPTITypeInfoImpl@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetParamCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CPTITypeInfoImpl@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CPTITypeInfoImpl_GetRefTypeInfo(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CPTITypeInfoImpl@@UEAAJIPEAK@Z
pub unsafe fn CPTITypeInfoImpl_GetRefTypeOfImplType(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ca00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CPTITypeInfoImpl@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeAttr(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7cb90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeComp(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7cd60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFlags@CPTITypeInfoImpl@@UEAAJPEAK@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeFlags(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ce80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeKind@CPTITypeInfoImpl@@UEAAJPEAW4tagTYPEKIND@@@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeKind(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7cff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetVarCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_GetVarDesc(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d1c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemId@CPTITypeInfoImpl@@UEAAJJPEAI@Z
pub unsafe fn CPTITypeInfoImpl_GetVarIndexOfMemId(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVariantProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@K1PEAUtagVARIANT@@@Z
pub unsafe fn GetVariantProxy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTIProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTIProxImpl_QueryInterface(this: *mut CPTIProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7da10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTIUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTIUnkImpl_QueryInterface(this: *mut CPTIUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7da30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTIProxImpl@@UEAAKXZ
pub unsafe fn CPTIProxImpl_Release(this: *mut CPTIProxImpl) -> u32 {
    let address = crate::resolve(0x7db20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTIUnkImpl@@UEAAKXZ
pub unsafe fn CPTIUnkImpl_Release(this: *mut CPTIUnkImpl) -> u32 {
    let address = crate::resolve(0x7db40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@CPTITypeInfoImpl@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_ReleaseFuncDesc(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7db90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@CPTITypeInfoImpl@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn CPTITypeInfoImpl_ReleaseTypeAttr(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7dba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@CPTITypeInfoImpl@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_ReleaseVarDesc(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7dbb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPTLibProxImpl@@QEAA@XZ
pub unsafe fn CPTLibProxImpl_CPTLibProxImpl(this: *mut CPTLibProxImpl) -> () {
    let address = crate::resolve(0x7e2d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTCompTypeCompImpl@@UEAAKXZ
pub unsafe fn CPTCompTypeCompImpl_AddRef(this: *mut CPTCompTypeCompImpl) -> u32 {
    let address = crate::resolve(0x7e320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTLibTypeLibImpl@@UEAAKXZ
pub unsafe fn CPTLibTypeLibImpl_AddRef(this: *mut CPTLibTypeLibImpl) -> u32 {
    let address = crate::resolve(0x7e320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPTLibProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPTLibProxImpl_Connect(this: *mut CPTLibProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxTypeLib@@SAPEAUIUnknown@@PEAU2@H@Z
pub unsafe fn CProxTypeLib_Create(p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7e3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPTCompProxImpl@@UEAAXXZ
pub unsafe fn CPTCompProxImpl_Disconnect(this: *mut CPTCompProxImpl) -> () {
    let address = crate::resolve(0x7e430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPTLibProxImpl@@UEAAXXZ
pub unsafe fn CPTLibProxImpl_Disconnect(this: *mut CPTLibProxImpl) -> () {
    let address = crate::resolve(0x7e430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DoGetTypeInfoCount@CPTLibTypeLibImpl@@QEAAJPEAI@Z
pub unsafe fn CPTLibTypeLibImpl_DoGetTypeInfoCount(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e474);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn CPTLibTypeLibImpl_FindName(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e5a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CPTLibTypeLibImpl@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetAllCustData(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetCustData(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CPTLibTypeLibImpl@@UEAAJHKPEAPEAGPEAK0@Z
pub unsafe fn CPTLibTypeLibImpl_GetDocumentation2(this: *mut CPTLibTypeLibImpl, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ea00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CPTLibTypeLibImpl@@UEAAJHPEAPEAG0PEAK0@Z
pub unsafe fn CPTLibTypeLibImpl_GetDocumentation(this: *mut CPTLibTypeLibImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ea40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentationX@CPTLibTypeLibImpl@@EEAAJHPEAPEAG0PEAK0KK@Z
pub unsafe fn CPTLibTypeLibImpl_GetDocumentationX(this: *mut CPTLibTypeLibImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let address = crate::resolve(0x7ea80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@CPTLibTypeLibImpl@@UEAAJPEAPEAUtagTLIBATTR@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetLibAttr(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ee90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibStatistics@CPTLibTypeLibImpl@@UEAAJPEAK0@Z
pub unsafe fn CPTLibTypeLibImpl_GetLibStatistics(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7eff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CPTLibTypeLibImpl@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeComp(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f1b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CPTLibTypeLibImpl@@UEAAJIPEAPEAUITypeInfo@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfo(this: *mut CPTLibTypeLibImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CPTLibTypeLibImpl@@UEAAIXZ
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfoCount(this: *mut CPTLibTypeLibImpl) -> u32 {
    let address = crate::resolve(0x7f430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfoOfGuid(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@CPTLibTypeLibImpl@@UEAAJIPEAW4tagTYPEKIND@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfoType(this: *mut CPTLibTypeLibImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f5c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAH@Z
pub unsafe fn CPTLibTypeLibImpl_IsName(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTLibProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTLibProxImpl_QueryInterface(this: *mut CPTLibProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTCompTypeCompImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTCompTypeCompImpl_QueryInterface(this: *mut CPTCompTypeCompImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTLibTypeLibImpl_QueryInterface(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTLibUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTLibUnkImpl_QueryInterface(this: *mut CPTLibUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f9e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReadLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z
pub unsafe fn ReadLibAttr(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7fab8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTLibProxImpl@@UEAAKXZ
pub unsafe fn CPTLibProxImpl_Release(this: *mut CPTLibProxImpl) -> u32 {
    let address = crate::resolve(0x7fc40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTCompTypeCompImpl@@UEAAKXZ
pub unsafe fn CPTCompTypeCompImpl_Release(this: *mut CPTCompTypeCompImpl) -> u32 {
    let address = crate::resolve(0x7fc60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTLibTypeLibImpl@@UEAAKXZ
pub unsafe fn CPTLibTypeLibImpl_Release(this: *mut CPTLibTypeLibImpl) -> u32 {
    let address = crate::resolve(0x7fc60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTLibUnkImpl@@UEAAKXZ
pub unsafe fn CPTLibUnkImpl_Release(this: *mut CPTLibUnkImpl) -> u32 {
    let address = crate::resolve(0x7fc90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTLibAttr@CPTLibTypeLibImpl@@UEAAXPEAUtagTLIBATTR@@@Z
pub unsafe fn CPTLibTypeLibImpl_ReleaseTLibAttr(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7fce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CPTLibTypeLibImpl@@QEAAJXZ
pub unsafe fn CPTLibTypeLibImpl_SysKind(this: *mut CPTLibTypeLibImpl) -> i32 {
    let address = crate::resolve(0x7fd08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?WriteLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z
pub unsafe fn WriteLibAttr(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7fe68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPTCompProxImpl@@QEAA@XZ
pub unsafe fn CPTCompProxImpl_CPTCompProxImpl(this: *mut CPTCompProxImpl) -> () {
    let address = crate::resolve(0x7ff9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CPTCompTypeCompImpl@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CPTCompTypeCompImpl_Bind(this: *mut CPTCompTypeCompImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ffe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CPTCompTypeCompImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CPTCompTypeCompImpl_BindType(this: *mut CPTCompTypeCompImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPTCompProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPTCompProxImpl_Connect(this: *mut CPTCompProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxTypeComp@@SAPEAUIUnknown@@PEAU2@@Z
pub unsafe fn CProxTypeComp_Create(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x805a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTCompProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTCompProxImpl_QueryInterface(this: *mut CPTCompProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTCompUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTCompUnkImpl_QueryInterface(this: *mut CPTCompUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTCompProxImpl@@UEAAKXZ
pub unsafe fn CPTCompProxImpl_Release(this: *mut CPTCompProxImpl) -> u32 {
    let address = crate::resolve(0x806e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTCompUnkImpl@@UEAAKXZ
pub unsafe fn CPTCompUnkImpl_Release(this: *mut CPTCompUnkImpl) -> u32 {
    let address = crate::resolve(0x80700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CPTCompTypeCompImpl@@QEAAJXZ
pub unsafe fn CPTCompTypeCompImpl_SysKind(this: *mut CPTCompTypeCompImpl) -> i32 {
    let address = crate::resolve(0x8074c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPSupErrProxImpl@@QEAA@XZ
pub unsafe fn CPSupErrProxImpl_CPSupErrProxImpl(this: *mut CPSupErrProxImpl) -> () {
    let address = crate::resolve(0x808ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxSupportErrorInfo@@SAPEAUIUnknown@@PEAU2@@Z
pub unsafe fn CProxSupportErrorInfo_Create(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x808ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InterfaceSupportsErrorInfo@CPSupErrSupImpl@@UEAAJAEBU_GUID@@@Z
pub unsafe fn CPSupErrSupImpl_InterfaceSupportsErrorInfo(this: *mut CPSupErrSupImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSupErrProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSupErrProxImpl_QueryInterface(this: *mut CPSupErrProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSupErrUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSupErrUnkImpl_QueryInterface(this: *mut CPSupErrUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSupErrProxImpl@@UEAAKXZ
pub unsafe fn CPSupErrProxImpl_Release(this: *mut CPSupErrProxImpl) -> u32 {
    let address = crate::resolve(0x80b90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSupErrUnkImpl@@UEAAKXZ
pub unsafe fn CPSupErrUnkImpl_Release(this: *mut CPSupErrUnkImpl) -> u32 {
    let address = crate::resolve(0x80bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubDisp@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubDisp_Connect(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubDisp@@UEAAKXZ
pub unsafe fn CStubDisp_CountRefs(this: *mut CStubDisp) -> u32 {
    let address = crate::resolve(0x80c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubEnumVARIANT@@UEAAKXZ
pub unsafe fn CStubEnumVARIANT_CountRefs(this: *mut CStubEnumVARIANT) -> u32 {
    let address = crate::resolve(0x80c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubSupportErrorInfo@@UEAAKXZ
pub unsafe fn CStubSupportErrorInfo_CountRefs(this: *mut CStubSupportErrorInfo) -> u32 {
    let address = crate::resolve(0x80c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubTypeComp@@UEAAKXZ
pub unsafe fn CStubTypeComp_CountRefs(this: *mut CStubTypeComp) -> u32 {
    let address = crate::resolve(0x80c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubTypeInfo@@UEAAKXZ
pub unsafe fn CStubTypeInfo_CountRefs(this: *mut CStubTypeInfo) -> u32 {
    let address = crate::resolve(0x80c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubTypeLib@@UEAAKXZ
pub unsafe fn CStubTypeLib_CountRefs(this: *mut CStubTypeLib) -> u32 {
    let address = crate::resolve(0x80c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubDisp@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubDisp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80c8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubDisp@@UEAAXXZ
pub unsafe fn CStubDisp_Disconnect(this: *mut CStubDisp) -> () {
    let address = crate::resolve(0x80d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubEnumVARIANT@@UEAAXXZ
pub unsafe fn CStubEnumVARIANT_Disconnect(this: *mut CStubEnumVARIANT) -> () {
    let address = crate::resolve(0x80d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubSupportErrorInfo@@UEAAXXZ
pub unsafe fn CStubSupportErrorInfo_Disconnect(this: *mut CStubSupportErrorInfo) -> () {
    let address = crate::resolve(0x80d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubTypeComp@@UEAAXXZ
pub unsafe fn CStubTypeComp_Disconnect(this: *mut CStubTypeComp) -> () {
    let address = crate::resolve(0x80d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubTypeInfo@@UEAAXXZ
pub unsafe fn CStubTypeInfo_Disconnect(this: *mut CStubTypeInfo) -> () {
    let address = crate::resolve(0x80d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubTypeLib@@UEAAXXZ
pub unsafe fn CStubTypeLib_Disconnect(this: *mut CStubTypeLib) -> () {
    let address = crate::resolve(0x80d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubDisp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubDisp_Invoke(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubDisp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubDisp_IsIIDSupported(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x80ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubDisp_QueryInterface(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubEnumVARIANT@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubEnumVARIANT_QueryInterface(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubSupportErrorInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubSupportErrorInfo_QueryInterface(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubTypeComp_QueryInterface(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubTypeInfo_QueryInterface(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubTypeLib@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubTypeLib_QueryInterface(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubDisp@@UEAAKXZ
pub unsafe fn CStubDisp_Release(this: *mut CStubDisp) -> u32 {
    let address = crate::resolve(0x80f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubGetIDsOfNames@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubGetIDsOfNames(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubGetTypeInfo@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubGetTypeInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x814b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubGetTypeInfoCount@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubGetTypeInfoCount(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x815f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubInvoke@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubInvoke(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8168c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubEnumVARIANT@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubEnumVARIANT_Connect(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81c10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubEnumVARIANT@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubEnumVARIANT_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81c7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubEnumVARIANT@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubEnumVARIANT_Invoke(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x820f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubEnumVARIANT@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubEnumVARIANT_IsIIDSupported(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x821e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubEnumVARIANT@@UEAAKXZ
pub unsafe fn CStubEnumVARIANT_Release(this: *mut CStubEnumVARIANT) -> u32 {
    let address = crate::resolve(0x82220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubTypeInfo@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubTypeInfo_Connect(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubTypeInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z
pub unsafe fn CStubTypeInfo_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x82300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_CreateInstance(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x82380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetContainingTypeLib(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x824ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x82594);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustDataStub@CStubTypeInfo@@QEAAJK@Z
pub unsafe fn CStubTypeInfo_GetCustDataStub(this: *mut CStubTypeInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x826c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDllEntry@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetDllEntry(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x829dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CStubTypeInfo@@QEAAJK@Z
pub unsafe fn CStubTypeInfo_GetDocumentation(this: *mut CStubTypeInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x82bec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetFuncCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x82ef4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetFuncDesc(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x83064);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncIndexOfMemId@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetFuncIndexOfMemId(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x831d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetImplTypeCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x832fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetImplTypeFlags(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x8346c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetNames(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x83550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParamCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetParamCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x837a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetRefTypeInfo(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x83960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetRefTypeOfImplType(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x83a64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeAttr(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x83b3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeComp(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x83c6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFlags@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeFlags(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x83d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeKind@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeKind(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x83db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetVarCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x83e48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetVarDesc(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x83fb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemId@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetVarIndexOfMemId(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x84128);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubTypeInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubTypeInfo_Invoke(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x84210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubTypeInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubTypeInfo_IsIIDSupported(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x844b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubTypeInfo@@UEAAKXZ
pub unsafe fn CStubTypeInfo_Release(this: *mut CStubTypeInfo) -> u32 {
    let address = crate::resolve(0x84510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubTypeLib@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubTypeLib_Connect(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x84560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubTypeLib@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z
pub unsafe fn CStubTypeLib_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x845f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_FindName(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x84674);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetAllCustData(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x84950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetCustData(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x84a78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CStubTypeLib@@QEAAJK@Z
pub unsafe fn CStubTypeLib_GetDocumentation(this: *mut CStubTypeLib, p0: u32) -> i32 {
    let address = crate::resolve(0x84ba8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetLibAttr(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x84f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibStatistics@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetLibStatistics(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x84fb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeComp(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x85088);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfo(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x85140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfoCount(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x85230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfoOfGuid(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x85298);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfoType(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x853b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubTypeLib@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubTypeLib_Invoke(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x854a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubTypeLib@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubTypeLib_IsIIDSupported(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x85640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_IsName(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x85694);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubTypeLib@@UEAAKXZ
pub unsafe fn CStubTypeLib_Release(this: *mut CStubTypeLib) -> u32 {
    let address = crate::resolve(0x857e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CStubTypeComp@@QEAAJXZ
pub unsafe fn CStubTypeComp_SysKind(this: *mut CStubTypeComp) -> i32 {
    let address = crate::resolve(0x85830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_SysKind(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x85830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CStubTypeComp@@QEAAJXZ
pub unsafe fn CStubTypeComp_Bind(this: *mut CStubTypeComp) -> i32 {
    let address = crate::resolve(0x858dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CStubTypeComp@@QEAAJXZ
pub unsafe fn CStubTypeComp_BindType(this: *mut CStubTypeComp) -> i32 {
    let address = crate::resolve(0x85b8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubTypeComp@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubTypeComp_Connect(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x85cd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubTypeComp@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubTypeComp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x85d3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubTypeComp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubTypeComp_Invoke(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x85db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubTypeComp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubTypeComp_IsIIDSupported(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x85e80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubTypeComp@@UEAAKXZ
pub unsafe fn CStubTypeComp_Release(this: *mut CStubTypeComp) -> u32 {
    let address = crate::resolve(0x85ec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubSupportErrorInfo@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubSupportErrorInfo_Connect(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x85f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubSupportErrorInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubSupportErrorInfo_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x85f7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubSupportErrorInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubSupportErrorInfo_Invoke(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x860f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubSupportErrorInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubSupportErrorInfo_IsIIDSupported(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x861a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubSupportErrorInfo@@UEAAKXZ
pub unsafe fn CStubSupportErrorInfo_Release(this: *mut CStubSupportErrorInfo) -> u32 {
    let address = crate::resolve(0x861e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UITypeInfo@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ITypeInfo_ComPtr_struct_ITypeInfo(this: *mut Microsoft_WRL_ComPtr_struct_ITypeInfo) -> () {
    let address = crate::resolve(0x86824);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ITypeInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECDispStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CDispStubWrapper_vector_deleting_destructor(this: *mut CDispStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x86890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCDispStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CDispStubWrapper_scalar_deleting_destructor(this: *mut CDispStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x86890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubWrapper@@UEAAKXZ
pub unsafe fn CStubWrapper_CountRefs(this: *mut CStubWrapper) -> u32 {
    let address = crate::resolve(0x86900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z
pub unsafe fn CStubWrapper_DebugServerQueryInterface(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x86970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z
pub unsafe fn CStubWrapper_DebugServerRelease(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x869b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CDispStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CDispStubWrapper_Invoke(this: *mut CDispStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x869f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubWrapper_IsIIDSupported(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x86c40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CDispWrapper@CDispStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDispStubWrapper_CDispWrapper_QueryInterface(this: *mut CDispStubWrapper_CDispWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x86c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper_CDispWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDispWrapper@CDispStubWrapper@@UEAAKXZ
pub unsafe fn CDispStubWrapper_CDispWrapper_Release(this: *mut CDispStubWrapper_CDispWrapper) -> u32 {
    let address = crate::resolve(0x86cf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper_CDispWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DispUnmarshalInterfaceAndRelease@@YAJPEAUIStream@@@Z
pub unsafe fn DispUnmarshalInterfaceAndRelease(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x972a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Win16ScodeFromWin32Scode@@YAJJ@Z
pub unsafe fn Win16ScodeFromWin32Scode(p0: i32) -> i32 {
    let address = crate::resolve(0x99bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Win32ScodeFromWin16Scode@@YAJJ@Z
pub unsafe fn Win32ScodeFromWin16Scode(p0: i32) -> i32 {
    let address = crate::resolve(0x99c88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CStreamOnBuffer@@QEAA@PEAUIRpcChannelBuffer@@PEAUtagRPCOLEMESSAGE@@AEBU_GUID@@K@Z
pub unsafe fn CStreamOnBuffer_CStreamOnBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> () {
    let address = crate::resolve(0x99ea8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CStreamOnBuffer@@QEAA@XZ
pub unsafe fn CStreamOnBuffer_CStreamOnBuffer_2(this: *mut CStreamOnBuffer) -> () {
    let address = crate::resolve(0x99f4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Call@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_Call(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x99f90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStreamOnBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStreamOnBuffer_QueryInterface(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9a060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@CStreamOnBuffer@@UEAAJPEAXKPEAK@Z
pub unsafe fn CStreamOnBuffer_Read(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9a0c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStreamOnBuffer@@UEAAKXZ
pub unsafe fn CStreamOnBuffer_Release(this: *mut CStreamOnBuffer) -> u32 {
    let address = crate::resolve(0x9a140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ResetBuffer@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_ResetBuffer(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x9a1a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ResizeBuffer@CStreamOnBuffer@@UEAAJK@Z
pub unsafe fn CStreamOnBuffer_ResizeBuffer(this: *mut CStreamOnBuffer, p0: u32) -> i32 {
    let address = crate::resolve(0x9a220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RewindBuffer@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_RewindBuffer(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x9a2c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@CStreamOnBuffer@@UEAAJPEBXKPEAK@Z
pub unsafe fn CStreamOnBuffer_Write(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9a380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrimaryInterface@@YAJPEAUITypeInfo@@PEAPEAU1@@Z
pub unsafe fn GetPrimaryInterface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9a438);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CCritSecLock@ATL@@QEAA@XZ
pub unsafe fn ATL_CCritSecLock_CCritSecLock(this: *mut ATL_CCritSecLock) -> () {
    let address = crate::resolve(0x9aa40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CCritSecLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlThrowImpl@ATL@@YAXJ@Z
pub unsafe fn ATL_AtlThrowImpl(this: *mut ATL, p0: i32) -> () {
    let address = crate::resolve(0x9ab2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAJPEAUtagSAFEARRAY@@@Z
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_Increment(this: *mut RefCountMap_struct_tagSAFEARRAY, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9ab54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@?$RefCountMap@PEAX@@QEAAJPEAX@Z
pub unsafe fn RefCountMap_void_Increment(this: *mut RefCountMap_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9ace8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GDTINFO_CP@@SAPEAV1@XZ
pub unsafe fn GDTINFO_CP_Create() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x9b3bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?EnumConnectionPoints@GEN_CPCONTAINER@@UEAAJPEAPEAUIEnumConnectionPoints@@@Z
pub unsafe fn GEN_CPCONTAINER_EnumConnectionPoints(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9b410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumConnections@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIEnumConnections@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_EnumConnections(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9b430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetConnectionInterface@GEN_CONNECTIONPOINT@@UEAAJPEAU_GUID@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_GetConnectionInterface(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9b450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetConnectionPointContainer@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIConnectionPointContainer@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_GetConnectionPointContainer(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9b470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GEN_CONNECTIONPOINT@@QEAAJPEAVGEN_CPCONTAINER@@AEBU_GUID@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_Init(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9b4ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GEN_CONNECTIONPOINT@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_CONNECTIONPOINT_QueryInterface(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9b5b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_CPCONTAINER_QueryInterface(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9b650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveConnectionPoint@GEN_CPCONTAINER@@QEAAJPEAVGEN_CONNECTIONPOINT@@@Z
pub unsafe fn GEN_CPCONTAINER_RemoveConnectionPoint(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9b6cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeProxyPreCheck@@YAJPEAKPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAIPEAPEAIPEAPEAU2@5@Z
pub unsafe fn InvokeProxyPreCheck(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9c74c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeStubPostCheck@@YAJJPEAUtagDISPPARAMS@@PEAUtagEXCEPINFO@@PEAGIPEAIPEAUtagVARIANT@@@Z
pub unsafe fn InvokeStubPostCheck(p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9c8bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeStubPreCheck@@YAJPEAUtagDISPPARAMS@@PEAPEAGKPEAPEAUtagVARIANT@@PEAPEAUtagEXCEPINFO@@PEAPEAIIPEAIPEAU2@@Z
pub unsafe fn InvokeStubPreCheck(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: u32, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9c9b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SecureFuncDesc@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn SecureFuncDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x9caf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

