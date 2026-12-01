//! FFI bindings for `utilities`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "oleaut32", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// CFunc | PDB Internal | ABI __cdecl | ?Div96By32@@YAKPEAKK@Z
pub unsafe fn Div96By32(p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x1b28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@?$RefCountMap@PEAG@@QEAAJPEAG@Z
pub unsafe fn RefCountMap_unsigned_short_Increment(this: *mut RefCountMap_unsigned_short, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1InitOnceHolder@@QEAA@XZ
pub unsafe fn InitOnceHolder_InitOnceHolder(this: *mut InitOnceHolder) -> () {
    let address = crate::resolve(0x1c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InitOnceHolder) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Lock@CCritSecLock@ATL@@QEAAXXZ
pub unsafe fn ATL_CCritSecLock_Lock(this: *mut ATL_CCritSecLock) -> () {
    let address = crate::resolve(0x1ca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CCritSecLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BeginInitialize@InitOnceHolder@@QEAA_NPEAT_RTL_RUN_ONCE@@@Z
pub unsafe fn InitOnceHolder_BeginInitialize(this: *mut InitOnceHolder, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1cd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InitOnceHolder, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Get@?$RefCountMap@PEAG@@QEAAHPEAG@Z
pub unsafe fn RefCountMap_unsigned_short_Get(this: *mut RefCountMap_unsigned_short, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1d4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SplitResID@@YAJPEAGPEAPEAG@Z
pub unsafe fn SplitResID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1d8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?TiperrOfOFErr@@YAJI@Z
pub unsafe fn TiperrOfOFErr(p0: u32) -> i32 {
    let address = crate::resolve(0x2070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDBCS@@YAHK@Z
pub unsafe fn IsDBCS(p0: u32) -> i32 {
    let address = crate::resolve(0x35dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ULongAdd@@YAJKKPEAK@Z
pub unsafe fn ULongAdd(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3cbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Safe_Length_Align@@YAXAEAKH@Z
pub unsafe fn Safe_Length_Align(p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x3d58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ULongMult_RpcRaiseIfFailed@@YAXKKPEAK@Z
pub unsafe fn ULongMult_RpcRaiseIfFailed(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3d80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_ValidateVt@@YAXAEAVSafeBuffer@@GG@Z
pub unsafe fn SafeArray_ValidateVt(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16) -> () {
    let address = crate::resolve(0x4620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_ValidateCbElements@@YAXPEAKAEAVSafeBuffer@@IPEAIGH@Z
pub unsafe fn SafeArray_ValidateCbElements(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u16, p5: i32) -> () {
    let address = crate::resolve(0x4784);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u16, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CTypeInfo2@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn CTypeInfo2_GetIDsOfNames(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNamesHname@CTypeInfo2@@QEAAJKPEAPEAGIPEAJ@Z
pub unsafe fn CTypeInfo2_GetIDsOfNamesHname(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNamesHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@KPEAPEAGIPEAJ@Z
pub unsafe fn CTypeInfo2_GetIDsOfNamesHnameBase(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Mul@SafeBuffer@@QEAAIII@Z
pub unsafe fn SafeBuffer_Mul(this: *mut SafeBuffer, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x4e2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CTypeInfo2@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn CTypeInfo2_GetNames(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupRefdTypeLib@OLE_TYPEMGR@@QEAAPEAUITypeLib@@PEAUREFLIBATTR@@@Z
pub unsafe fn OLE_TYPEMGR_LookupRefdTypeLib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4f68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CTypeInfo2@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CTypeInfo2_QueryInterface(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CTypeInfo2@@UEAAKXZ
pub unsafe fn CTypeInfo2_AddRef(this: *mut CTypeInfo2) -> u32 {
    let address = crate::resolve(0x5150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_ValidateBuffer@@YAXPEAKPEAEPEBUtagSAFEARRAY@@H@Z
pub unsafe fn SafeArray_ValidateBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x5194);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBaseTypeInfo@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAPEAUITypeInfo@@PEAPEAV1@@Z
pub unsafe fn CTypeInfo2_GetBaseTypeInfo(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5458);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CTypeInfo2@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeInfo2_GetRefTypeInfo(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfInfoRef@CTypeLib2@@QEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoOfInfoRef(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5688);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNamesInternal@CTypeInfo2@@QEAAJJPEAPEAGIPEAIH@Z
pub unsafe fn CTypeInfo2_GetNamesInternal(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x5a6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrOfHname@CTypeLib2@@QEAAJKPEAPEAG@Z
pub unsafe fn CTypeLib2_BstrOfHname(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6718);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?BstrFromRgbData@@YAJPEAEKPEAPEAG@Z
pub unsafe fn BstrFromRgbData(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Variant_ValidateBuffer@@YAXPEAKPEAEH@Z
pub unsafe fn Variant_ValidateBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x734c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$Read@G@SafeBuffer@@QEAAGXZ
pub unsafe fn SafeBuffer_Read_unsigned_short(this: *mut SafeBuffer) -> u16 {
    let address = crate::resolve(0x77b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$Read@I@SafeBuffer@@QEAAIXZ
pub unsafe fn SafeBuffer_Read_unsigned_int(this: *mut SafeBuffer) -> u32 {
    let address = crate::resolve(0x77e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@SafeBuffer@@QEAAXI@Z
pub unsafe fn SafeBuffer_Increment(this: *mut SafeBuffer, p0: u32) -> () {
    let address = crate::resolve(0x7814);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SafeBuffer@@QEAA@PEAKPEAE@Z
pub unsafe fn SafeBuffer_SafeBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7838);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ShieldActivated@@YAHXZ
pub unsafe fn ShieldActivated() -> i32 {
    let address = crate::resolve(0x78a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CTypeInfo2@@UEAAKXZ
pub unsafe fn CTypeInfo2_Release(this: *mut CTypeInfo2) -> u32 {
    let address = crate::resolve(0x78d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CTypeLib2@@UEAAKXZ
pub unsafe fn CTypeLib2_Release(this: *mut CTypeLib2) -> u32 {
    let address = crate::resolve(0x7920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TypeLibUnloaded@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@@Z
pub unsafe fn OLE_TYPEMGR_TypeLibUnloaded(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@CTypeInfo2@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn CTypeInfo2_ReleaseTypeAttr(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7aa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CTypeInfo2@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn CTypeInfo2_GetTypeAttr(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfName@ElemInfoTable@@QEAAIKI@Z
pub unsafe fn ElemInfoTable_IndexOfName(this: *mut ElemInfoTable, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x7c88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Layout@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUITypeInfo@@G@Z
pub unsafe fn ElemInfoTable_Layout(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16) -> i32 {
    let address = crate::resolve(0x7cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfMemid@ElemInfoTable@@QEAAIJI@Z
pub unsafe fn ElemInfoTable_IndexOfMemid(this: *mut ElemInfoTable, p0: i32, p1: u32) -> u32 {
    let address = crate::resolve(0x7f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, i32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CTypeInfo2@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn CTypeInfo2_GetDocumentation(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@CTypeInfo2@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn CTypeInfo2_ReleaseFuncDesc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x84f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CTypeInfo2@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn CTypeInfo2_GetFuncDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureLayedOut@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z
pub unsafe fn CTypeInfo2_EnsureLayedOut(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x85e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupFuncDescr@ElemInfoTable@@QEAAJIPEAK@Z
pub unsafe fn ElemInfoTable_LookupFuncDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8604);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDescInternal@CTypeInfo2@@QEAAJIPEAPEAUtagFUNCDESC@@K@Z
pub unsafe fn CTypeInfo2_GetFuncDescInternal(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x862c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CTypeInfo2@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CTypeInfo2_Invoke(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsLegalVartype@@YAJG@Z
pub unsafe fn IsLegalVartype(p0: u16) -> i32 {
    let address = crate::resolve(0xa0bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetInvokeArgs@CTypeInfo2@@QEAAJPEAUtagFuncDescr@@PEAVInfoDef@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z
pub unsafe fn CTypeInfo2_GetInvokeArgs(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: i32) -> i32 {
    let address = crate::resolve(0xa400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SysFreeStringImpl@@YAXPEAG@Z
pub unsafe fn SysFreeStringImpl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xb1f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayDestroyData@@YAJPEAUtagSAFEARRAY@@H@Z
pub unsafe fn SafeArrayDestroyData(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0xb420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocCachedMem@APP_DATA@@QEAAPEAXK@Z
pub unsafe fn APP_DATA_AllocCachedMem(this: *mut APP_DATA, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xdae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut APP_DATA, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeCachedMem@APP_DATA@@QEAAXPEAXK@Z
pub unsafe fn APP_DATA_FreeCachedMem(this: *mut APP_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0xdc40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut APP_DATA, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayDestroy@@YAJPEAUtagSAFEARRAY@@H@Z
pub unsafe fn SafeArrayDestroy(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0xdd60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayReleaseDescriptor@@YAXPEAUtagSAFEARRAY@@_NK@Z
pub unsafe fn SafeArrayReleaseDescriptor(p0: *mut ::core::ffi::c_void, p1: bool, p2: u32) -> () {
    let address = crate::resolve(0xe100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseResources@@YAXPEAUtagSAFEARRAY@@PEAXKGK@Z
pub unsafe fn ReleaseResources(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u16, p4: u32) -> () {
    let address = crate::resolve(0xe190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u16, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@OLE_TYPEMGR@@SAJPEAPEAV1@@Z
pub unsafe fn OLE_TYPEMGR_Create(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xe6a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_ReadHeader(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xee38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Map32To64@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
pub unsafe fn HEAP_Map32To64(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0xeee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@ElemInfoTable@@QEAAJPEAVCTypeLib2@@H@Z
pub unsafe fn ElemInfoTable_Read(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x10140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsInfoDef@@YAHK@Z
pub unsafe fn IsInfoDef(p0: u32) -> i32 {
    let address = crate::resolve(0x10684);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoOfGuid(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@PEAK@Z
pub unsafe fn CTypeLib2_LookupGuidEntry(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10a5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfInfoDef@CTypeLib2@@QEAAJKPEAPEAVCTypeInfo2@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoOfInfoDef(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10afc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocCTypeInfo2@CTypeLib2@@QEAAJPEAPEAVCTypeInfo2@@@Z
pub unsafe fn CTypeLib2_AllocCTypeInfo2(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10c3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@CTypeLib2@@UEAAJPEAPEAUtagTLIBATTR@@@Z
pub unsafe fn CTypeLib2_GetLibAttr(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTLibAttr@CTypeLib2@@UEAAXPEAUtagTLIBATTR@@@Z
pub unsafe fn CTypeLib2_ReleaseTLibAttr(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x10d90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMalloc@@YAJPEAPEAUIMalloc@@@Z
pub unsafe fn GetMalloc(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11048);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAppData@@YAJPEAPEAUAPP_DATA@@@Z
pub unsafe fn GetAppData(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArraySize3@@YAKGKPEAUtagSAFEARRAYBOUND@@@Z
pub unsafe fn SafeArraySize3(p0: u16, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x11270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArrayElementSizeFeatures@@YAJGPEAG0PEAUIRecordInfo@@@Z
pub unsafe fn SafeArrayElementSizeFeatures(p0: u16, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x112d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateFileLockBytesOnHFILE@@YAJHHKKPEAPEAXPEAPEAUILockBytes@@@Z
pub unsafe fn CreateFileLockBytesOnHFILE(p0: i32, p1: i32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1188c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, i32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CTypeLib2@@QEAA@XZ
pub unsafe fn CTypeLib2_CTypeLib2() -> () {
    let address = crate::resolve(0x11c4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitProcessData@@YAJXZ
pub unsafe fn InitProcessData() -> i32 {
    let address = crate::resolve(0x11d50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?OaGetEnv@@YAPEADPEBD@Z
pub unsafe fn OaGetEnv(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x11f34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FindTypeLib@@YAJPEBGPEAULoadInfo@@H@Z
pub unsafe fn FindTypeLib(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x11fc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ErrOpen@@YAJPEBGPEAH@Z
pub unsafe fn ErrOpen(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x120d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadTypeDescrs@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadTypeDescrs(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x12174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadNames@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadNames(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x121ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadGuids@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadGuids(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x121e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_ReadHeap(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1221c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VerifyIsExeOrTlb@@YAJPEAULoadInfo@@@Z
pub unsafe fn VerifyIsExeOrTlb(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12424);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?UninitLoadInfo@@YAXPEAULoadInfo@@@Z
pub unsafe fn UninitLoadInfo(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x126ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CTypeLib2@@QEAA@XZ
pub unsafe fn CTypeLib2_CTypeLib2_2(this: *mut CTypeLib2) -> () {
    let address = crate::resolve(0x126e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseAppData@@YAXXZ
pub unsafe fn ReleaseAppData() -> () {
    let address = crate::resolve(0x12ab8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@OLE_TYPEMGR@@QEAAXXZ
pub unsafe fn OLE_TYPEMGR_Release(this: *mut OLE_TYPEMGR) -> () {
    let address = crate::resolve(0x12b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FlushMemCache@APP_DATA@@QEAAXXZ
pub unsafe fn APP_DATA_FlushMemCache(this: *mut APP_DATA) -> () {
    let address = crate::resolve(0x12bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut APP_DATA) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??3@YAXPEAX@Z
pub unsafe fn operator_delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x12ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Unload@HEAP@@QEAAXXZ
pub unsafe fn HEAP_Unload(this: *mut HEAP) -> () {
    let address = crate::resolve(0x12cb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Destroy@CTypeInfo2@@QEAAXXZ
pub unsafe fn CTypeInfo2_Destroy(this: *mut CTypeInfo2) -> () {
    let address = crate::resolve(0x12d94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteCTypeInfo2@CTypeLib2@@QEAAXPEAVCTypeInfo2@@@Z
pub unsafe fn CTypeLib2_DeleteCTypeInfo2(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x12e24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOffsetOfResource@@YAJHPEADHPEAU_IMAGE_DOS_HEADER@@PEAJ2@Z
pub unsafe fn GetOffsetOfResource(p0: i32, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12e5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRsrcDirEntry@@YAJHKPEAGKPEAU_IMAGE_RESOURCE_DIRECTORY_ENTRY@@@Z
pub unsafe fn GetRsrcDirEntry(p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?HrCurPos@@YAJHPEAK@Z
pub unsafe fn HrCurPos(p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1344c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1FileLockBytesMemory@@IEAA@XZ
pub unsafe fn FileLockBytesMemory_FileLockBytesMemory(this: *mut FileLockBytesMemory) -> () {
    let address = crate::resolve(0x1359c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseProcessData@@YAXXZ
pub unsafe fn ReleaseProcessData() -> () {
    let address = crate::resolve(0x136a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?ProxyStubCLSIDOfInterface@@YAJAEBU_GUID@@PEAU1@@Z
pub unsafe fn ProxyStubCLSIDOfInterface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1373c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CStubWrapper@@UEAA@XZ
pub unsafe fn CStubWrapper_CStubWrapper(this: *mut CStubWrapper) -> () {
    let address = crate::resolve(0x13890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxy@CPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z
pub unsafe fn CPSFactory_CreateProxy(this: *mut CPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsAutomationCLSID@@YAHAEBU_GUID@@@Z
pub unsafe fn IsAutomationCLSID(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13d74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStub@CPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CPSFactory_CreateStub(this: *mut CPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSFactory_QueryInterface(this: *mut CPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x140f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubWrapper_Connect(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@FileLockBytesMemory@@UEAAKXZ
pub unsafe fn FileLockBytesMemory_Release(this: *mut FileLockBytesMemory) -> u32 {
    let address = crate::resolve(0x14310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubRecordInfoCF@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfoCF_QueryInterface(this: *mut CStubRecordInfoCF, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitDateInfo@@YAJH@Z
pub unsafe fn InitDateInfo(p0: i32) -> i32 {
    let address = crate::resolve(0x143c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitNumInfo@@YAJH@Z
pub unsafe fn InitNumInfo(p0: i32) -> i32 {
    let address = crate::resolve(0x14424);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CStubWrapper_vector_deleting_destructor(this: *mut CStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x14490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECUnivStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CUnivStubWrapper_vector_deleting_destructor(this: *mut CUnivStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x14490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUnivStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CStubWrapper_scalar_deleting_destructor(this: *mut CStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x14490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCUnivStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CUnivStubWrapper_scalar_deleting_destructor(this: *mut CUnivStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x14490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUnivStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfIIDFwd@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@H@Z
pub unsafe fn GetTypeInfoOfIIDFwd(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x144cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SzLibIdOfIID@@YAJAEBU_GUID@@PEAGJ11PEAH@Z
pub unsafe fn SzLibIdOfIID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14a98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MapIIDToFusionTypeInfo@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn MapIIDToFusionTypeInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfIID@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn GetTypeInfoOfIID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14d38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RegOpenOtherKeyExW@@YAJPEAUHKEY__@@PEBGKKPEAPEAU1@PEAG@Z
pub unsafe fn RegOpenOtherKeyExW(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x151d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SuspendImpersonate@@YAJPEAPEAX@Z
pub unsafe fn SuspendImpersonate(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x153a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CalculateHklmOnlyClassicCOMCatalogGlobalOptionStatus@@YAJXZ
pub unsafe fn CalculateHklmOnlyClassicCOMCatalogGlobalOptionStatus() -> i32 {
    let address = crate::resolve(0x15414);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUserHiveOK@@YAJPEAXPEAH@Z
pub unsafe fn IsUserHiveOK(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x154f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUIAccessToken@@YAJPEAXPEAH@Z
pub unsafe fn IsUIAccessToken(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x155e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ResumeImpersonate@@YAXPEAX@Z
pub unsafe fn ResumeImpersonate(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x15648);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FIsLCID@@YAHPEBG@Z
pub unsafe fn FIsLCID(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15684);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubWrapper_QueryInterface(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CUnivStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CUnivStubWrapper_Invoke(this: *mut CUnivStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x157c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUnivStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FExistsRegisteredTypelib@@YAHPEAUHKEY__@@PEBGPEAPEBG@Z
pub unsafe fn FExistsRegisteredTypelib(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15a68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBestLcidMatch@@YAJPEAUHKEY__@@KPEAKPEAPEBG@Z
pub unsafe fn GetBestLcidMatch(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15b48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeLibPathFromRegistry@@YAJPEBGGGKHKPEAG11@Z
pub unsafe fn GetTypeLibPathFromRegistry(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: u32, p4: i32, p5: u32, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15c20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16, u32, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenTypeLibKey@@YAJPEBGGGHPEAUTLIBKEY@@PEAG2@Z
pub unsafe fn OpenTypeLibKey(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: i32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x163b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1TLIBKEY@@QEAA@XZ
pub unsafe fn TLIBKEY_TLIBKEY(this: *mut TLIBKEY) -> () {
    let address = crate::resolve(0x166e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TLIBKEY) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CNumInfo@@QEAAKXZ
pub unsafe fn CNumInfo_Release(this: *mut CNumInfo) -> u32 {
    let address = crate::resolve(0x16dec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CNumInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CNumInfo@@QEAA@XZ
pub unsafe fn CNumInfo_CNumInfo(this: *mut CNumInfo) -> () {
    let address = crate::resolve(0x16e48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CNumInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CDateInfo@@SAJKKPEAPEAV1@PEAPEAD@Z
pub unsafe fn CDateInfo_Create(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDateWindow@@YAJKPEAUtagDATEINFO@@K@Z
pub unsafe fn GetDateWindow(p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x17174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CDateInfo@@AEAAJKKPEAPEAD@Z
pub unsafe fn CDateInfo_Init(this: *mut CDateInfo, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1733c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDateInfo, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeGetLocaleInfoPooled@@YAJPEAUtagDATEINFO@@KPEAPEAGPEAH@Z
pub unsafe fn SafeGetLocaleInfoPooled(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x18184);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeGetLocaleInfo@@YAJKKPEAGH@Z
pub unsafe fn SafeGetLocaleInfo(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x18238);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MulPower10@@YAJPEANNH@Z
pub unsafe fn MulPower10(p0: *mut ::core::ffi::c_void, p1: f64, p2: i32) -> i32 {
    let address = crate::resolve(0x190e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, f64, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CNumInfo@@SAJKKPEAPEAV1@PEAPEAD@Z
pub unsafe fn CNumInfo_Create(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CNumInfo@@AEAAJKKPEAPEAD@Z
pub unsafe fn CNumInfo_Init(this: *mut CNumInfo, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19bc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CNumInfo, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ISOADIGIT@@YAHKG@Z
pub unsafe fn ISOADIGIT(p0: u32, p1: u16) -> i32 {
    let address = crate::resolve(0x1a13c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u16) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitializeUserCalendars@@YAXXZ
pub unsafe fn InitializeUserCalendars() -> () {
    let address = crate::resolve(0x1a3e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?DpMul@@YAXAEAUDBLPREC@@0@Z
pub unsafe fn DpMul(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1a474);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNumInfo@@YAJKKPEAPEAUtagNUMINFO@@@Z
pub unsafe fn GetNumInfo(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a618);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?fnDblPower10@@YANH@Z
pub unsafe fn fnDblPower10(p0: i32) -> f64 {
    let address = crate::resolve(0x1a860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> f64 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Decrement@?$RefCountMap@PEAG@@QEAAHPEAG@Z
pub unsafe fn RefCountMap_unsigned_short_Decrement(this: *mut RefCountMap_unsigned_short, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a9f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocChunk2@HEAP@@AEAAJPEAKKK@Z
pub unsafe fn HEAP_AllocChunk2(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> i32 {
    let address = crate::resolve(0x1aae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Decrement@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_Decrement(this: *mut RefCountMap_struct_tagSAFEARRAY, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ade0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayFreeData@@YAXPEAX@Z
pub unsafe fn SafeArrayFreeData(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ae20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Get@?$RefCountMap@PEAX@@QEAAHPEAX@Z
pub unsafe fn RefCountMap_void_Get(this: *mut RefCountMap_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ae90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Decrement@?$RefCountMap@PEAX@@QEAAHPEAX@Z
pub unsafe fn RefCountMap_void_Decrement(this: *mut RefCountMap_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1aed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Get@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_Get(this: *mut RefCountMap_struct_tagSAFEARRAY, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b03c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadBytes@CTypeLib2@@QEAAJPEAXK@Z
pub unsafe fn CTypeLib2_ReadBytes(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1bf80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?MarkAllForReLayout@CTypeLib2@@AEAAXXZ
pub unsafe fn CTypeLib2_MarkAllForReLayout(this: *mut CTypeLib2) -> () {
    let address = crate::resolve(0x1c014);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$RefCountMap@PEAX@@QEAA@XZ
pub unsafe fn RefCountMap_void_RefCountMap_void() -> () {
    let address = crate::resolve(0x1c304);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAA@XZ
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_RefCountMap_struct_tagSAFEARRAY() -> () {
    let address = crate::resolve(0x1c344);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$RefCountMap@PEAG@@QEAA@XZ
pub unsafe fn RefCountMap_unsigned_short_RefCountMap_unsigned_short() -> () {
    let address = crate::resolve(0x1c384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CCriticalSection@ATL@@QEAA@XZ
pub unsafe fn ATL_CCriticalSection_CCriticalSection() -> () {
    let address = crate::resolve(0x1c3c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubWrapper@@UEAAXXZ
pub unsafe fn CStubWrapper_Disconnect(this: *mut CStubWrapper) -> () {
    let address = crate::resolve(0x1c760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ
pub unsafe fn wil_details_GetNtDllModuleHandle() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1c82c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?EmptyTheList@InfodefOffsetsPatched@@QEAAXXZ
pub unsafe fn InfodefOffsetsPatched_EmptyTheList(this: *mut InfodefOffsetsPatched) -> () {
    let address = crate::resolve(0x1c864);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InfodefOffsetsPatched) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubWrapper@@UEAAKXZ
pub unsafe fn CStubWrapper_Release(this: *mut CStubWrapper) -> u32 {
    let address = crate::resolve(0x1c8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CTypeInfo2@@UEAAJIPEAK@Z
pub unsafe fn CTypeInfo2_GetRefTypeOfImplType(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1c9d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeDual@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z
pub unsafe fn CTypeInfo2_MakeDual(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1cca8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UICallLocalityInfo@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ICallLocalityInfo_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_ICallLocalityInfo) -> u32 {
    let address = crate::resolve(0x1d32c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ICallLocalityInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UITypeInfo@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ITypeInfo_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_ITypeInfo) -> u32 {
    let address = crate::resolve(0x1d32c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ITypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UITypeLibCatalogInternal@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ITypeLibCatalogInternal_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_ITypeLibCatalogInternal) -> u32 {
    let address = crate::resolve(0x1d32c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ITypeLibCatalogInternal) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalAddRef@CTypeInfo2@@QEAAXXZ
pub unsafe fn CTypeInfo2_InternalAddRef(this: *mut CTypeInfo2) -> () {
    let address = crate::resolve(0x1d364);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$RefCountMap@PEAG@@QEAA@XZ
pub unsafe fn RefCountMap_unsigned_short_RefCountMap_unsigned_short_2(this: *mut RefCountMap_unsigned_short) -> () {
    let address = crate::resolve(0x1d394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$RefCountMap@PEAX@@QEAA@XZ
pub unsafe fn RefCountMap_void_RefCountMap_void_2(this: *mut RefCountMap_void) -> () {
    let address = crate::resolve(0x1d400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAA@XZ
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_RefCountMap_struct_tagSAFEARRAY_2(this: *mut RefCountMap_struct_tagSAFEARRAY) -> () {
    let address = crate::resolve(0x1d444);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CTypeInfo2@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_GetVarDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1d770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupVarDescr@ElemInfoTable@@QEAAJIPEAK@Z
pub unsafe fn ElemInfoTable_LookupVarDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1d908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QtrOfHandle@HEAP@@QEBAPEAEK@Z
pub unsafe fn HEAP_QtrOfHandle(this: *const HEAP, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1dec8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const HEAP, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ExtractValueProperty@@YAJPEAUIDispatch@@KPEAUtagVARIANT@@@Z
pub unsafe fn ExtractValueProperty(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1df0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@CTypeInfo2@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_ReleaseVarDesc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1dfa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDateInfo@@QEAAKXZ
pub unsafe fn CDateInfo_Release(this: *mut CDateInfo) -> u32 {
    let address = crate::resolve(0x1e0dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDateInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GenericTypeLibOLE@@UEAAKXZ
pub unsafe fn GenericTypeLibOLE_AddRef(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x1e1c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@GenericTypeLibOLE@@UEAAIXZ
pub unsafe fn GenericTypeLibOLE_GetTypeInfoCount(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x1e1e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@@Z
pub unsafe fn GenericTypeLibOLE_SetGuid(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@GenericTypeLibOLE@@UEAAJK@Z
pub unsafe fn GenericTypeLibOLE_SetHelpContext(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x1e220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@GenericTypeLibOLE@@UEAAJGG@Z
pub unsafe fn GenericTypeLibOLE_SetVersion(this: *mut GenericTypeLibOLE, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x1e240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CDispTypeInfo@@UEAAKXZ
pub unsafe fn CDispTypeInfo_AddRef(this: *mut CDispTypeInfo) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@COleAutomationPSFactory@@UEAAKXZ
pub unsafe fn COleAutomationPSFactory_AddRef(this: *mut COleAutomationPSFactory) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubDisp@@UEAAKXZ
pub unsafe fn CStubDisp_AddRef(this: *mut CStubDisp) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubEnumVARIANT@@UEAAKXZ
pub unsafe fn CStubEnumVARIANT_AddRef(this: *mut CStubEnumVARIANT) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubSupportErrorInfo@@UEAAKXZ
pub unsafe fn CStubSupportErrorInfo_AddRef(this: *mut CStubSupportErrorInfo) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubTypeComp@@UEAAKXZ
pub unsafe fn CStubTypeComp_AddRef(this: *mut CStubTypeComp) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubTypeInfo@@UEAAKXZ
pub unsafe fn CStubTypeInfo_AddRef(this: *mut CStubTypeInfo) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubTypeLib@@UEAAKXZ
pub unsafe fn CStubTypeLib_AddRef(this: *mut CStubTypeLib) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubWrapper@@UEAAKXZ
pub unsafe fn CStubWrapper_AddRef(this: *mut CStubWrapper) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@FileLockBytes@@UEAAKXZ
pub unsafe fn FileLockBytes_AddRef(this: *mut FileLockBytes) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@FileLockBytesMemory@@UEAAKXZ
pub unsafe fn FileLockBytesMemory_AddRef(this: *mut FileLockBytesMemory) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GEN_CONNECTIONPOINT@@UEAAKXZ
pub unsafe fn GEN_CONNECTIONPOINT_AddRef(this: *mut GEN_CONNECTIONPOINT) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GEN_CPCONTAINER@@UEAAKXZ
pub unsafe fn GEN_CPCONTAINER_AddRef(this: *mut GEN_CPCONTAINER) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GTLibStorage@@UEAAKXZ
pub unsafe fn GTLibStorage_AddRef(this: *mut GTLibStorage) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GTLibStream@@UEAAKXZ
pub unsafe fn GTLibStream_AddRef(this: *mut GTLibStream) -> u32 {
    let address = crate::resolve(0x1e290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Clone@GTLibStream@@UEAAJPEAPEAUIStream@@@Z
pub unsafe fn GTLibStream_Clone(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e2b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Commit@GTLibStream@@UEAAJK@Z
pub unsafe fn GTLibStream_Commit(this: *mut GTLibStream, p0: u32) -> i32 {
    let address = crate::resolve(0x1e2c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CopyTo@GTLibStorage@@UEAAJKPEBU_GUID@@PEAPEAGPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_CopyTo(this: *mut GTLibStorage, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStorage@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_CreateStorage(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyElement@GTLibStorage@@UEAAJPEBG@Z
pub unsafe fn GTLibStorage_DestroyElement(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumElements@GTLibStorage@@UEAAJKPEAXKPEAPEAUIEnumSTATSTG@@@Z
pub unsafe fn GTLibStorage_EnumElements(this: *mut GTLibStorage, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?MoveElementTo@GTLibStorage@@UEAAJPEBGPEAUIStorage@@0K@Z
pub unsafe fn GTLibStorage_MoveElementTo(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x1e330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenStorage@GTLibStorage@@UEAAJPEBGPEAUIStorage@@KPEAPEAGKPEAPEAU2@@Z
pub unsafe fn GTLibStorage_OpenStorage(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?RenameElement@GTLibStorage@@UEAAJPEBG0@Z
pub unsafe fn GTLibStorage_RenameElement(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Revert@GTLibStorage@@UEAAJXZ
pub unsafe fn GTLibStorage_Revert(this: *mut GTLibStorage) -> i32 {
    let address = crate::resolve(0x1e360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Revert@GTLibStream@@UEAAJXZ
pub unsafe fn GTLibStream_Revert(this: *mut GTLibStream) -> i32 {
    let address = crate::resolve(0x1e370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetClass@GTLibStorage@@UEAAJAEBU_GUID@@@Z
pub unsafe fn GTLibStorage_SetClass(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetElementTimes@GTLibStorage@@UEAAJPEBGPEBU_FILETIME@@11@Z
pub unsafe fn GTLibStorage_SetElementTimes(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetStateBits@GTLibStorage@@UEAAJKK@Z
pub unsafe fn GTLibStorage_SetStateBits(this: *mut GTLibStorage, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x1e3c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@GTLibStorage@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn GTLibStorage_Stat(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1e3d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@GTLibStream@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn GTLibStream_Stat(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1e410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Flush@FileLockBytes@@UEAAJXZ
pub unsafe fn FileLockBytes_Flush(this: *mut FileLockBytes) -> i32 {
    let address = crate::resolve(0x1e430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Flush@FileLockBytesMemory@@UEAAJXZ
pub unsafe fn FileLockBytesMemory_Flush(this: *mut FileLockBytesMemory) -> i32 {
    let address = crate::resolve(0x1e430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@FileLockBytes@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn FileLockBytes_Stat(this: *mut FileLockBytes, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1e460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@FileLockBytesMemory@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn FileLockBytesMemory_Stat(this: *mut FileLockBytesMemory, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1e460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GENPROJ_TYPEBIND@@UEAAXXZ
pub unsafe fn GENPROJ_TYPEBIND_AddRef(this: *mut GENPROJ_TYPEBIND) -> () {
    let address = crate::resolve(0x1e490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAlignment@GENPROJ_TYPEBIND@@UEAAGXZ
pub unsafe fn GENPROJ_TYPEBIND_GetAlignment(this: *mut GENPROJ_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e4b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSize@GENPROJ_TYPEBIND@@UEAAGXZ
pub unsafe fn GENPROJ_TYPEBIND_GetCbSize(this: *mut GENPROJ_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e4c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@GENPROJ_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z
pub unsafe fn GENPROJ_TYPEBIND_GetTypeInfo(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e4d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsProtocol@GENPROJ_TYPEBIND@@UEAAHXZ
pub unsafe fn GENPROJ_TYPEBIND_IsProtocol(this: *mut GENPROJ_TYPEBIND) -> i32 {
    let address = crate::resolve(0x1e4f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadTextLine@DOCFILE_STREAM@@UEAAJPEADI@Z
pub unsafe fn DOCFILE_STREAM_ReadTextLine(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1e500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@STL_TYPEINFO@@UEAAJIPEAUtagFUNCDESC@@@Z
pub unsafe fn STL_TYPEINFO_AddFuncDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@STL_TYPEINFO@@UEAAJIK@Z
pub unsafe fn STL_TYPEINFO_AddImplType(this: *mut STL_TYPEINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x1e520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddRefTypeInfo@STL_TYPEINFO@@UEAAJPEAUITypeInfo@@PEAK@Z
pub unsafe fn STL_TYPEINFO_AddRefTypeInfo(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@STL_TYPEINFO@@UEAAJIPEAUtagVARDESC@@@Z
pub unsafe fn STL_TYPEINFO_AddVarDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllDepReady@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_AllDepReady(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x1e560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BeginDepIteration@GEN_DTINFO@@UEAAJPEAPEAUTINODE@@PEAPEAPEAU2@@Z
pub unsafe fn GEN_DTINFO_BeginDepIteration(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@STL_TYPEINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn STL_TYPEINFO_CreateInstance(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DefineFuncAsDllEntry@STL_TYPEINFO@@UEAAJIPEAG0@Z
pub unsafe fn STL_TYPEINFO_DefineFuncAsDllEntry(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EndDepIteration@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_EndDepIteration(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x1e5a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSizeVft@DYN_TYPEBIND@@UEAAGXZ
pub unsafe fn DYN_TYPEBIND_GetCbSizeVft(this: *mut DYN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e5c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@STL_TYPEINFO@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn STL_TYPEINFO_GetDocumentation(this: *mut STL_TYPEINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e5e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEmbeddedTypeInfo@GEN_DTINFO@@UEAAJPEAGPEAPEAVTYPEINFO@@@Z
pub unsafe fn GEN_DTINFO_GetEmbeddedTypeInfo(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e5f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn STL_TYPEINFO_GetFuncDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@STL_TYPEINFO@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn STL_TYPEINFO_GetIDsOfNames(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@STL_TYPEINFO@@UEAAJIPEAH@Z
pub unsafe fn STL_TYPEINFO_GetImplTypeFlags(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@STL_TYPEINFO@@UEAAJJPEAPEAG@Z
pub unsafe fn STL_TYPEINFO_GetMops(this: *mut STL_TYPEINFO, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@STL_TYPEINFO@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn STL_TYPEINFO_GetNames(this: *mut STL_TYPEINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@STL_TYPEINFO@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn STL_TYPEINFO_GetRefTypeInfo(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@STL_TYPEINFO@@UEAAJIPEAK@Z
pub unsafe fn STL_TYPEINFO_GetRefTypeOfImplType(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@STL_TYPEINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn STL_TYPEINFO_GetTypeAttr(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@STL_TYPEINFO@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn STL_TYPEINFO_GetTypeComp(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFixups@GEN_DTINFO@@UEAAJPEAPEAVTYPEFIXUPS@@@Z
pub unsafe fn GEN_DTINFO_GetTypeFixups(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn STL_TYPEINFO_GetVarDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e6a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InitializeIteration@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_InitializeIteration(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x1e6b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayOut@STL_TYPEINFO@@UEAAJXZ
pub unsafe fn STL_TYPEINFO_LayOut(this: *mut STL_TYPEINFO) -> i32 {
    let address = crate::resolve(0x1e6d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?NotReady@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_NotReady(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x1e6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepareForDestruction@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_PrepareForDestruction(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x1e710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepareForDestruction@STL_TYPEINFO@@UEAAXXZ
pub unsafe fn STL_TYPEINFO_PrepareForDestruction(this: *mut STL_TYPEINFO) -> () {
    let address = crate::resolve(0x1e710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@STL_TYPEINFO@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn STL_TYPEINFO_ReleaseFuncDesc(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@STL_TYPEINFO@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn STL_TYPEINFO_ReleaseTypeAttr(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@CDispTypeInfo@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn CDispTypeInfo_ReleaseVarDesc(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@STL_TYPEINFO@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn STL_TYPEINFO_ReleaseVarDesc(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAlignment@GEN_DTINFO@@UEAAJG@Z
pub unsafe fn GEN_DTINFO_SetAlignment(this: *mut GEN_DTINFO, p0: u16) -> i32 {
    let address = crate::resolve(0x1e750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAlignment@STL_TYPEINFO@@UEAAJG@Z
pub unsafe fn STL_TYPEINFO_SetAlignment(this: *mut STL_TYPEINFO, p0: u16) -> i32 {
    let address = crate::resolve(0x1e770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@STL_TYPEINFO@@UEAAJPEAG@Z
pub unsafe fn STL_TYPEINFO_SetDocString(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNames@STL_TYPEINFO@@UEAAJIPEAPEADI@Z
pub unsafe fn STL_TYPEINFO_SetFuncAndParamNames(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x1e790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@STL_TYPEINFO@@UEAAJIPEAG@Z
pub unsafe fn STL_TYPEINFO_SetFuncDocString(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e7a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@STL_TYPEINFO@@UEAAJIK@Z
pub unsafe fn STL_TYPEINFO_SetFuncHelpContext(this: *mut STL_TYPEINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x1e7b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@STL_TYPEINFO@@UEAAJAEBU_GUID@@@Z
pub unsafe fn STL_TYPEINFO_SetGuid(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e7c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@STL_TYPEINFO@@UEAAJK@Z
pub unsafe fn STL_TYPEINFO_SetHelpContext(this: *mut STL_TYPEINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x1e7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeFlags@STL_TYPEINFO@@UEAAJIH@Z
pub unsafe fn STL_TYPEINFO_SetImplTypeFlags(this: *mut STL_TYPEINFO, p0: u32, p1: i32) -> i32 {
    let address = crate::resolve(0x1e7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMops@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetMops(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMops@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetMops(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMops@STL_TYPEINFO@@UEAAJIPEAG@Z
pub unsafe fn STL_TYPEINFO_SetMops(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSchema@CTypeInfo2@@UEAAJPEAG@Z
pub unsafe fn CTypeInfo2_SetSchema(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSchema@GEN_DTINFO@@UEAAJPEAG@Z
pub unsafe fn GEN_DTINFO_SetSchema(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSchema@STL_TYPEINFO@@UEAAJPEAG@Z
pub unsafe fn STL_TYPEINFO_SetSchema(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDescAlias@STL_TYPEINFO@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn STL_TYPEINFO_SetTypeDescAlias(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeFlags@STL_TYPEINFO@@UEAAJI@Z
pub unsafe fn STL_TYPEINFO_SetTypeFlags(this: *mut STL_TYPEINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x1e840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeIdldesc@CTypeInfo2@@UEAAJPEAUtagIDLDESC@@@Z
pub unsafe fn CTypeInfo2_SetTypeIdldesc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeIdldesc@GEN_DTINFO@@UEAAJPEAUtagIDLDESC@@@Z
pub unsafe fn GEN_DTINFO_SetTypeIdldesc(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeIdldesc@STL_TYPEINFO@@UEAAJPEAUtagIDLDESC@@@Z
pub unsafe fn STL_TYPEINFO_SetTypeIdldesc(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@STL_TYPEINFO@@UEAAJIPEAG@Z
pub unsafe fn STL_TYPEINFO_SetVarDocString(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@STL_TYPEINFO@@UEAAJIK@Z
pub unsafe fn STL_TYPEINFO_SetVarHelpContext(this: *mut STL_TYPEINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x1e880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@STL_TYPEINFO@@UEAAJIPEAD@Z
pub unsafe fn STL_TYPEINFO_SetVarName(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@STL_TYPEINFO@@UEAAJGG@Z
pub unsafe fn STL_TYPEINFO_SetVersion(this: *mut STL_TYPEINFO, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x1e8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@STL_TYPEINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn STL_TYPEINFO_Invoke(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e8b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CDefnTypeComp@@UEAAKXZ
pub unsafe fn CDefnTypeComp_AddRef(this: *mut CDefnTypeComp) -> u32 {
    let address = crate::resolve(0x1e8c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPriv@CProxUniv@@UEAAKXZ
pub unsafe fn CProxUniv_CPriv_AddRef(this: *mut CProxUniv_CPriv) -> u32 {
    let address = crate::resolve(0x1e8c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubUniv@@UEAAKXZ
pub unsafe fn CStubUniv_AddRef(this: *mut CStubUniv) -> u32 {
    let address = crate::resolve(0x1e8c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAlignment@DYN_TYPEBIND@@UEAAGXZ
pub unsafe fn DYN_TYPEBIND_GetAlignment(this: *mut DYN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSize@DYN_TYPEBIND@@UEAAGXZ
pub unsafe fn DYN_TYPEBIND_GetCbSize(this: *mut DYN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOPvft@DYN_TYPEBIND@@UEAAJXZ
pub unsafe fn DYN_TYPEBIND_GetOPvft(this: *mut DYN_TYPEBIND) -> i32 {
    let address = crate::resolve(0x1e920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@DEFN_TYPEBIND@@UEAAJKPEADI@Z
pub unsafe fn DEFN_TYPEBIND_BindType(this: *mut DEFN_TYPEBIND, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x1e950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSizeVft@DEFN_TYPEBIND@@UEAAGXZ
pub unsafe fn DEFN_TYPEBIND_GetCbSizeVft(this: *mut DEFN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ
pub unsafe fn DEFN_TYPEBIND_GetOPvft(this: *mut DEFN_TYPEBIND) -> i32 {
    let address = crate::resolve(0x1e970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsLaidOut@DYN_TYPEMEMBERS@@UEAAHXZ
pub unsafe fn DYN_TYPEMEMBERS_IsLaidOut(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x1e9a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CTypeLib2@@UEAAKXZ
pub unsafe fn CTypeLib2_AddRef(this: *mut CTypeLib2) -> u32 {
    let address = crate::resolve(0x1e9c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CTypeLib2@@UEAAIXZ
pub unsafe fn CTypeLib2_GetTypeInfoCount(this: *mut CTypeLib2) -> u32 {
    let address = crate::resolve(0x1e9e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@CTypeLib2@@UEAAJK@Z
pub unsafe fn CTypeLib2_SetHelpContext(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x1e9f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpStringContext@CTypeLib2@@UEAAJK@Z
pub unsafe fn CTypeLib2_SetHelpStringContext(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x1ea10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CDispTypeInfo@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDispTypeInfo_CreateInstance(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ea50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CDispTypeInfo@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn CDispTypeInfo_GetContainingTypeLib(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ea60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CDispTypeInfo@@UEAAJIPEAH@Z
pub unsafe fn CDispTypeInfo_GetImplTypeFlags(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ea80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@CDispTypeInfo@@UEAAJJPEAPEAG@Z
pub unsafe fn CDispTypeInfo_GetMops(this: *mut CDispTypeInfo, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ea90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CDispTypeInfo@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CDispTypeInfo_GetTypeComp(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eaa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn CDispTypeInfo_GetVarDesc(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStdDispUnkImpl@@UEAAKXZ
pub unsafe fn CStdDispUnkImpl_AddRef(this: *mut CStdDispUnkImpl) -> u32 {
    let address = crate::resolve(0x1eac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDispUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CDispWrapper@CDispStubWrapper@@UEAAKXZ
pub unsafe fn CDispStubWrapper_CDispWrapper_AddRef(this: *mut CDispStubWrapper_CDispWrapper) -> u32 {
    let address = crate::resolve(0x1eae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper_CDispWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSFactory@@UEAAKXZ
pub unsafe fn CPSFactory_AddRef(this: *mut CPSFactory) -> u32 {
    let address = crate::resolve(0x1eae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubRecordInfo@@UEAAKXZ
pub unsafe fn CStubRecordInfo_AddRef(this: *mut CStubRecordInfo) -> u32 {
    let address = crate::resolve(0x1eae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubRecordInfoCF@@UEAAKXZ
pub unsafe fn CStubRecordInfoCF_AddRef(this: *mut CStubRecordInfoCF) -> u32 {
    let address = crate::resolve(0x1eae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DisconnectObject@CRecordInfo@@UEAAJK@Z
pub unsafe fn CRecordInfo_DisconnectObject(this: *mut CRecordInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x1eaf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DisconnectObject@CStubRecordInfo@@UEAAJK@Z
pub unsafe fn CStubRecordInfo_DisconnectObject(this: *mut CStubRecordInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x1eb00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMarshalSizeMax@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z
pub unsafe fn CRecordInfo_GetMarshalSizeMax(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eb10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMarshalSizeMax@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z
pub unsafe fn CStubRecordInfo_GetMarshalSizeMax(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eb30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnmarshalClass@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z
pub unsafe fn CRecordInfo_GetUnmarshalClass(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eb40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnmarshalClass@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z
pub unsafe fn CStubRecordInfo_GetUnmarshalClass(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eb60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?LockServer@CStubRecordInfoCF@@UEAAJH@Z
pub unsafe fn CStubRecordInfoCF_LockServer(this: *mut CStubRecordInfoCF, p0: i32) -> i32 {
    let address = crate::resolve(0x1eb70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z
pub unsafe fn CStubRecordInfo_MarshalInterface(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let address = crate::resolve(0x1eb80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSFactory@@UEAAKXZ
pub unsafe fn CPSFactory_Release(this: *mut CPSFactory) -> u32 {
    let address = crate::resolve(0x1eb90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubRecordInfo@@UEAAKXZ
pub unsafe fn CStubRecordInfo_Release(this: *mut CStubRecordInfo) -> u32 {
    let address = crate::resolve(0x1eb90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubRecordInfoCF@@UEAAKXZ
pub unsafe fn CStubRecordInfoCF_Release(this: *mut CStubRecordInfoCF) -> u32 {
    let address = crate::resolve(0x1eb90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalData@CRecordInfo@@UEAAJPEAUIStream@@@Z
pub unsafe fn CRecordInfo_ReleaseMarshalData(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalData@CStubRecordInfo@@UEAAJPEAUIStream@@@Z
pub unsafe fn CStubRecordInfo_ReleaseMarshalData(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ebb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnmarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CRecordInfo_UnmarshalInterface(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ebd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubUniv@@UEAAJPEAPEAX@Z
pub unsafe fn CStubUniv_DebugServerQueryInterface(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ebe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubDisp@@UEAAXPEAX@Z
pub unsafe fn CStubDisp_DebugServerRelease(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ec00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubEnumVARIANT@@UEAAXPEAX@Z
pub unsafe fn CStubEnumVARIANT_DebugServerRelease(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ec00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubSupportErrorInfo@@UEAAXPEAX@Z
pub unsafe fn CStubSupportErrorInfo_DebugServerRelease(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ec00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubTypeComp@@UEAAXPEAX@Z
pub unsafe fn CStubTypeComp_DebugServerRelease(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ec00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubTypeInfo@@UEAAXPEAX@Z
pub unsafe fn CStubTypeInfo_DebugServerRelease(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ec00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubTypeLib@@UEAAXPEAX@Z
pub unsafe fn CStubTypeLib_DebugServerRelease(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ec00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubUniv@@UEAAXPEAX@Z
pub unsafe fn CStubUniv_DebugServerRelease(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ec00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPDProxImpl@@UEAAKXZ
pub unsafe fn CPDProxImpl_AddRef(this: *mut CPDProxImpl) -> u32 {
    let address = crate::resolve(0x1ec10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPDUnkImpl@@UEAAKXZ
pub unsafe fn CPDUnkImpl_AddRef(this: *mut CPDUnkImpl) -> u32 {
    let address = crate::resolve(0x1ec30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPEVProxImpl@@UEAAKXZ
pub unsafe fn CPEVProxImpl_AddRef(this: *mut CPEVProxImpl) -> u32 {
    let address = crate::resolve(0x1ec50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSupErrProxImpl@@UEAAKXZ
pub unsafe fn CPSupErrProxImpl_AddRef(this: *mut CPSupErrProxImpl) -> u32 {
    let address = crate::resolve(0x1ec50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTIProxImpl@@UEAAKXZ
pub unsafe fn CPTIProxImpl_AddRef(this: *mut CPTIProxImpl) -> u32 {
    let address = crate::resolve(0x1ec50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPEVUnkImpl@@UEAAKXZ
pub unsafe fn CPEVUnkImpl_AddRef(this: *mut CPEVUnkImpl) -> u32 {
    let address = crate::resolve(0x1ec70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSupErrUnkImpl@@UEAAKXZ
pub unsafe fn CPSupErrUnkImpl_AddRef(this: *mut CPSupErrUnkImpl) -> u32 {
    let address = crate::resolve(0x1ec70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTIUnkImpl@@UEAAKXZ
pub unsafe fn CPTIUnkImpl_AddRef(this: *mut CPTIUnkImpl) -> u32 {
    let address = crate::resolve(0x1ec70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CPTITypeInfoImpl@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn CPTITypeInfoImpl_GetIDsOfNames(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ec90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CPTITypeInfoImpl@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CPTITypeInfoImpl_Invoke(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTCompProxImpl@@UEAAKXZ
pub unsafe fn CPTCompProxImpl_AddRef(this: *mut CPTCompProxImpl) -> u32 {
    let address = crate::resolve(0x1ecb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTLibProxImpl@@UEAAKXZ
pub unsafe fn CPTLibProxImpl_AddRef(this: *mut CPTLibProxImpl) -> u32 {
    let address = crate::resolve(0x1ecb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTCompUnkImpl@@UEAAKXZ
pub unsafe fn CPTCompUnkImpl_AddRef(this: *mut CPTCompUnkImpl) -> u32 {
    let address = crate::resolve(0x1ecd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTLibUnkImpl@@UEAAKXZ
pub unsafe fn CPTLibUnkImpl_AddRef(this: *mut CPTLibUnkImpl) -> u32 {
    let address = crate::resolve(0x1ecd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubDisp@@UEAAJPEAPEAX@Z
pub unsafe fn CStubDisp_DebugServerQueryInterface(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ecf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubEnumVARIANT@@UEAAJPEAPEAX@Z
pub unsafe fn CStubEnumVARIANT_DebugServerQueryInterface(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ecf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubSupportErrorInfo@@UEAAJPEAPEAX@Z
pub unsafe fn CStubSupportErrorInfo_DebugServerQueryInterface(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ecf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubTypeComp@@UEAAJPEAPEAX@Z
pub unsafe fn CStubTypeComp_DebugServerQueryInterface(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ecf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubTypeInfo@@UEAAJPEAPEAX@Z
pub unsafe fn CStubTypeInfo_DebugServerQueryInterface(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ecf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubTypeLib@@UEAAJPEAPEAX@Z
pub unsafe fn CStubTypeLib_DebugServerQueryInterface(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ecf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStreamOnBuffer@@UEAAKXZ
pub unsafe fn CStreamOnBuffer_AddRef(this: *mut CStreamOnBuffer) -> u32 {
    let address = crate::resolve(0x1ed30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Clone@CStreamOnBuffer@@UEAAJPEAPEAUIStream@@@Z
pub unsafe fn CStreamOnBuffer_Clone(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ed50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Commit@CStreamOnBuffer@@UEAAJK@Z
pub unsafe fn CStreamOnBuffer_Commit(this: *mut CStreamOnBuffer, p0: u32) -> i32 {
    let address = crate::resolve(0x1ed60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Revert@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_Revert(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x1ed90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@CStreamOnBuffer@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn CStreamOnBuffer_Stat(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1edb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?VerifyPropFuncs@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUtagFuncDescr@@1@Z
pub unsafe fn ElemInfoTable_VerifyPropFuncs(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1fb80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ProcessElemMatch@ElemInfoTable@@QEAAJIIPEAPEAUtagFuncDescr@@@Z
pub unsafe fn ElemInfoTable_ProcessElemMatch(this: *mut ElemInfoTable, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1fc98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?GETOADIGIT@@YAHKG@Z
pub unsafe fn GETOADIGIT(p0: u32, p1: u16) -> i32 {
    let address = crate::resolve(0x20c8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u16) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDateInfo@@QEAA@XZ
pub unsafe fn CDateInfo_CDateInfo(this: *mut CDateInfo) -> () {
    let address = crate::resolve(0x20ccc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDateInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@CTypeInfo2@@UEAAJAEBU_GUID@@@Z
pub unsafe fn CTypeInfo2_SetGuid(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20d80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CTypeLib2_QueryInterface(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20e50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FastRegSetValueEx@@YAJPEAUHKEY__@@PEBGK1K@Z
pub unsafe fn FastRegSetValueEx(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32) -> i32 {
    let address = crate::resolve(0x210ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FastRegCreateKey@@YAJPEAUHKEY__@@PEBGPEAPEAU1@K@Z
pub unsafe fn FastRegCreateKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x2116c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FastRegCreateSubKey@@YAJPEAUHKEY__@@PEBGPEAGHK@Z
pub unsafe fn FastRegCreateSubKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: u32) -> i32 {
    let address = crate::resolve(0x2128c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetCustData(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x21310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetItemCustomData@CTypeLib2@@QEAAJAEBU_GUID@@PEAUtagVARIANT@@PEAK@Z
pub unsafe fn CTypeLib2_SetItemCustomData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x21394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@KPEAK@Z
pub unsafe fn CTypeLib2_AllocGuidEntry(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x21458);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ConstDataFromVariant@CTypeLib2@@QEAAJPEAUtagVARIANT@@PEATHCONST@@@Z
pub unsafe fn CTypeLib2_ConstDataFromVariant(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2156c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrToA@@YAJPEAGPEAPEAD@Z
pub unsafe fn ConvertBstrToA(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x21894);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrAlloc@@YAJKPEAPEAG@Z
pub unsafe fn ConvertBstrAlloc(p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x21948);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InitNameTable@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_InitNameTable(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x222b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InitGuidTable@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_InitGuidTable(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x22338);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Map64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
pub unsafe fn HEAP_Map64To32(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x223bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?UnMap64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
pub unsafe fn HEAP_UnMap64To32(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x22b44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@CTypeInfo2@@UEAAJIPEAUtagFUNCDESC@@@Z
pub unsafe fn CTypeInfo2_AddFuncDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x231b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TypeDescrFromTYPEDESC@CTypeInfo2@@QEAAJPEAUtagTYPEDESC@@PEATHTYPE@@PEAG@Z
pub unsafe fn CTypeInfo2_TypeDescrFromTYPEDESC(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x23768);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDescr@ElemInfoTable@@QEAAJIGHPEAK@Z
pub unsafe fn ElemInfoTable_AddFuncDescr(this: *mut ElemInfoTable, p0: u32, p1: u16, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x23af8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u16, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?AddElemDescr@ElemInfoTable@@QEAAJIGPEAK@Z
pub unsafe fn ElemInfoTable_AddElemDescr(this: *mut ElemInfoTable, p0: u32, p1: u16, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x23c34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveAllChanges@CTypeLib2@@UEAAJXZ
pub unsafe fn CTypeLib2_SaveAllChanges(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x23d40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_WriteHeap(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x240f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Trim@HEAP@@AEAAJXZ
pub unsafe fn HEAP_Trim(this: *mut HEAP) -> i32 {
    let address = crate::resolve(0x24140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Trim@HEAP@@AEAAJPEAK@Z
pub unsafe fn HEAP_Trim_2(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x24178);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteLibHeader@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_WriteLibHeader(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x2422c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_WriteHeader(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x246ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@ElemInfoTable32Bit@@QEAAJPEAVCTypeLib2@@PEAVElemInfoTable@@@Z
pub unsafe fn ElemInfoTable32Bit_Write(this: *mut ElemInfoTable32Bit, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x246dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable32Bit, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteBytes@CTypeLib2@@QEAAJPEAXK@Z
pub unsafe fn CTypeLib2_WriteBytes(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x249a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Realloc@HEAP@@QEAAJK@Z
pub unsafe fn HEAP_Realloc(this: *mut HEAP, p0: u32) -> i32 {
    let address = crate::resolve(0x24a10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteSeek@CTypeLib2@@QEAAJK@Z
pub unsafe fn CTypeLib2_WriteSeek(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x24a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenFileLockBytes@@YAJHPEAGPEAPEAUILockBytes@@@Z
pub unsafe fn OpenFileLockBytes(p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x24ab8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetName@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x24f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNames@CTypeInfo2@@UEAAJIPEAPEAGI@Z
pub unsafe fn CTypeInfo2_SetFuncAndParamNames(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x251b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrW@CTypeLib2@@QEAAJPEAGPEAK@Z
pub unsafe fn CTypeLib2_HnameOfStrW(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25358);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrAIfExists@CTypeLib2@@QEBAKPEADPEAI1@Z
pub unsafe fn CTypeLib2_HnameOfStrAIfExists(this: *const CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x254c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfBucket@CTypeLib2@@AEBAKPEADII@Z
pub unsafe fn CTypeLib2_HnameOfBucket(this: *const CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> u32 {
    let address = crate::resolve(0x25564);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CTypeLib2, *mut ::core::ffi::c_void, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeInfoName@CTypeInfo2@@QEAAXPEAVInfoDef@@KPEAUNameEntry@@@Z
pub unsafe fn CTypeInfo2_SetTypeInfoName(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x25614);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateInfoDefOfName@CTypeInfo2@@QEAAXK@Z
pub unsafe fn CTypeInfo2_UpdateInfoDefOfName(this: *mut CTypeInfo2, p0: u32) -> () {
    let address = crate::resolve(0x25688);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_AddImplType(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x257c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CTypeLib2@@UEAAJHPEAPEAG0PEAK0@Z
pub unsafe fn CTypeLib2_GetDocumentation(this: *mut CTypeLib2, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CTypeLib2@@UEAAJIPEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeLib2_GetTypeInfo(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25c40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@CTypeLib2@@UEAAJIPEAW4tagTYPEKIND@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoType(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InfoDefOfIndex@CTypeLib2@@QEAAJIPEAK@Z
pub unsafe fn CTypeLib2_InfoDefOfIndex(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrOfHstring@CTypeLib2@@QEAAJKPEAPEAG@Z
pub unsafe fn CTypeLib2_BstrOfHstring(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25d2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddRefTypeInfo@CTypeInfo2@@UEAAJPEAUITypeInfo@@PEAK@Z
pub unsafe fn CTypeInfo2_AddRefTypeInfo(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInfoRef@CTypeLib2@@QEAAJPEAUITypeLib@@PEAUITypeInfo@@IPEAK@Z
pub unsafe fn CTypeLib2_CreateInfoRef(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25ed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPathOfLoadedTypelib@OLE_TYPEMGR@@QEAAPEBGPEAUITypeLib@@H@Z
pub unsafe fn OLE_TYPEMGR_GetPathOfLoadedTypelib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x26280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeFlags@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_SetTypeFlags(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x263d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeFlags@CTypeInfo2@@UEAAJIH@Z
pub unsafe fn CTypeInfo2_SetImplTypeFlags(this: *mut CTypeInfo2, p0: u32, p1: i32) -> i32 {
    let address = crate::resolve(0x268e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@CTypeInfo2@@UEAAJGG@Z
pub unsafe fn CTypeInfo2_SetVersion(this: *mut CTypeInfo2, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x26990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CTypeInfo2@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn CTypeInfo2_GetContainingTypeLib(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26a10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@CTypeLib2@@UEAAJGG@Z
pub unsafe fn CTypeLib2_SetVersion(this: *mut CTypeLib2, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x26a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@CTypeLib2@@UEAAJAEBU_GUID@@@Z
pub unsafe fn CTypeLib2_SetGuid(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26af0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLcid@CTypeLib2@@UEAAJK@Z
pub unsafe fn CTypeLib2_SetLcid(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x26b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@AEBU_GUID@@@Z
pub unsafe fn OLE_TYPEMGR_SetGuidOfLoadedTypelib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x26ba8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLcidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@K@Z
pub unsafe fn OLE_TYPEMGR_SetLcidOfLoadedTypelib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x26c14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RefLibAttrOfLoadedTypeLib@OLE_TYPEMGR@@QEAAPEAUREFLIBATTR@@PEAUITypeLib@@@Z
pub unsafe fn OLE_TYPEMGR_RefLibAttrOfLoadedTypeLib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x26c7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetDocString(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HstringOfStr@CTypeLib2@@QEAAJPEAGPEAK@Z
pub unsafe fn CTypeLib2_HstringOfStr(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26ce4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringToA@@YAJPEBGPEAPEAD@Z
pub unsafe fn ConvertStringToA(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringAlloc@@YAJKPEAPEAX@Z
pub unsafe fn ConvertStringAlloc(p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26ecc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringFree@@YAXPEAD@Z
pub unsafe fn ConvertStringFree(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x26f34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeWriteable@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_MakeWriteable(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x27030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayOut@CTypeInfo2@@UEAAJXZ
pub unsafe fn CTypeInfo2_LayOut(this: *mut CTypeInfo2) -> i32 {
    let address = crate::resolve(0x27070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertPathToUNC@@YAJPEBGPEAPEAG@Z
pub unsafe fn ConvertPathToUNC(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2708c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@FileLockBytes@@UEAAKXZ
pub unsafe fn FileLockBytes_Release(this: *mut FileLockBytes) -> u32 {
    let address = crate::resolve(0x27530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1FileLockBytes@@IEAA@XZ
pub unsafe fn FileLockBytes_FileLockBytes(this: *mut FileLockBytes) -> () {
    let address = crate::resolve(0x2756c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeLib2_SetCustData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x27700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??_V@YAXPEAX@Z
pub unsafe fn operator_delete_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x282e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Etype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_vector_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x28420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Gtype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_scalar_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x28420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_GetKernelBaseModuleHandle@@YAPEAUHINSTANCE__@@XZ
pub unsafe fn wil_details_GetKernelBaseModuleHandle() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x296f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_152aa9d2a3a0648fa2fa7fcef514b376>@@CA@PEAX@Z
pub unsafe fn lambda_152aa9d2a3a0648fa2fa7fcef514b376_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_1ad7ecfab602a777ecf020873216a663>@@CA@PEAX@Z
pub unsafe fn lambda_1ad7ecfab602a777ecf020873216a663_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_5035b992506f4af81a770c5842624510>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z
pub unsafe fn lambda_5035b992506f4af81a770c5842624510_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_d51448ba32f8ef42e59400edd4566183>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z
pub unsafe fn lambda_d51448ba32f8ef42e59400edd4566183_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_fee8cea507d2413a58be13acfb66740a>@@CA@PEAX@Z
pub unsafe fn lambda_fee8cea507d2413a58be13acfb66740a_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?AlignAndZeroGap@@YAXAEAPEAEE@Z
pub unsafe fn AlignAndZeroGap(p0: *mut ::core::ffi::c_void, p1: u8) -> () {
    let address = crate::resolve(0x2985c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u8) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_0374aa0a5d1201b2358c6bce99369c58>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z
pub unsafe fn lambda_0374aa0a5d1201b2358c6bce99369c58_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29e50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_aa194dc0bf891154933407eb98fb868a>@@CA@PEAX@Z
pub unsafe fn lambda_aa194dc0bf891154933407eb98fb868a_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UICallLocalityInfo@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ICallLocalityInfo_ComPtr_struct_ICallLocalityInfo(this: *mut Microsoft_WRL_ComPtr_struct_ICallLocalityInfo) -> () {
    let address = crate::resolve(0x2a874);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ICallLocalityInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetByRefTargetSize@@YAKG@Z
pub unsafe fn GetByRefTargetSize(p0: u16) -> u32 {
    let address = crate::resolve(0x2a880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> u32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeProxyPostCheck@@YAXPEAUtagDISPPARAMS@@PEAUtagVARIANT@@I1PEAI@Z
pub unsafe fn InvokeProxyPostCheck(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2ac50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeProxyPostCheck@@YAXPEAUtagDISPPARAMS@@PEAUtagVARIANT@@I1PEAIPEAUtagEXCEPINFO@@@Z
pub unsafe fn InvokeProxyPostCheck_2(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2ad04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RedirectByRefTarget@@YAJPEAUtagVARIANT@@@Z
pub unsafe fn RedirectByRefTarget(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2adcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RestoreByRefTarget@@YAXPEAUtagVARIANT@@0@Z
pub unsafe fn RestoreByRefTarget(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2afa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CTypeInfo2@@UEAAJIPEAH@Z
pub unsafe fn CTypeInfo2_GetImplTypeFlags(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2cfe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@CTypeLib2@@UEAAJPEAGKPEAH@Z
pub unsafe fn CTypeLib2_IsName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2d0b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncIndexOfElemInvkind@ElemInfoTable@@QEAAJIIHPEAI@Z
pub unsafe fn ElemInfoTable_GetFuncIndexOfElemInvkind(this: *mut ElemInfoTable, p0: u32, p1: u32, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2d27c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncIndexOfMemidInvkind@ElemInfoTable@@QEAAJJIPEAI@Z
pub unsafe fn ElemInfoTable_GetFuncIndexOfMemidInvkind(this: *mut ElemInfoTable, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2d36a);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, i32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DecFixInt@@YAKPEAUtagDEC@@0@Z
pub unsafe fn DecFixInt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x2d3c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScaleResult@@YAHPEAKHH@Z
pub unsafe fn ScaleResult(p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x2d472);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStdDisp_QueryInterface(this: *mut CStdDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2e100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CRecordInfo@@QEAA@XZ
pub unsafe fn CRecordInfo_CRecordInfo() -> () {
    let address = crate::resolve(0x2e176);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$LinearCookieSegManager@$0BN@@@QEAA@XZ
pub unsafe fn LinearCookieSegManager_29_LinearCookieSegManager_29(this: *mut LinearCookieSegManager_29) -> () {
    let address = crate::resolve(0x2e218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CRecordInfo@@QEAA@XZ
pub unsafe fn CRecordInfo_CRecordInfo_2(this: *mut CRecordInfo) -> () {
    let address = crate::resolve(0x2e27a);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCRecordInfo@@QEAAPEAXI@Z
pub unsafe fn CRecordInfo_scalar_deleting_destructor(this: *mut CRecordInfo, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2e2b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CRecordInfo@@UEAAKXZ
pub unsafe fn CRecordInfo_AddRef(this: *mut CRecordInfo) -> u32 {
    let address = crate::resolve(0x2e2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CanPack@?$LinearCookieSegManager@$0BN@@@AEAAHAEAK0@Z
pub unsafe fn LinearCookieSegManager_29_CanPack(this: *mut LinearCookieSegManager_29, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2e334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FieldClear@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK@Z
pub unsafe fn CRecordInfo_FieldClear(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x2e390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGuid@CRecordInfo@@UEAAJPEAU_GUID@@@Z
pub unsafe fn CRecordInfo_GetGuid(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2e5b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHRefOfRecordInfo@CRecordInfo@@UEAAJPEAUIRecordInfo@@PEAK@Z
pub unsafe fn CRecordInfo_GetHRefOfRecordInfo(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2e600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefRecordInfo@CRecordInfo@@UEAAJKPEAPEAUIRecordInfo@@@Z
pub unsafe fn CRecordInfo_GetRefRecordInfo(this: *mut CRecordInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2e670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSize@CRecordInfo@@UEAAJPEAK@Z
pub unsafe fn CRecordInfo_GetSize(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2e6f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsEnum@@YAHPEAUITypeInfo@@K@Z
pub unsafe fn IsEnum(p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x2e842);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Lookup@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z
pub unsafe fn HashTable_Lookup(this: *mut HashTable, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2e8f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HashTable, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CRecordInfo_QueryInterface(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2e9f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordClear@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_RecordClear(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2ead0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordCopy@CRecordInfo@@UEAAJPEAX0@Z
pub unsafe fn CRecordInfo_RecordCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2eb60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CRecordInfo@@UEAAKXZ
pub unsafe fn CRecordInfo_Release(this: *mut CRecordInfo) -> u32 {
    let address = crate::resolve(0x2ec90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTdesc@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn CRecordInfo_ReleaseTdesc(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2ee90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseTypeAttr@@YAXPEAUtagTYPEATTR@@@Z
pub unsafe fn DoReleaseTypeAttr(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2f264);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubWrapper_Invoke(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2f340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Advise@GEN_CONNECTIONPOINT@@UEAAJPEAUIUnknown@@PEAK@Z
pub unsafe fn GEN_CONNECTIONPOINT_Advise(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2f520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FindConnectionPoint@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAUIConnectionPoint@@@Z
pub unsafe fn GEN_CPCONTAINER_FindConnectionPoint(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2f620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GEN_CONNECTIONPOINT@@UEAAKXZ
pub unsafe fn GEN_CONNECTIONPOINT_Release(this: *mut GEN_CONNECTIONPOINT) -> u32 {
    let address = crate::resolve(0x2f6a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GEN_CPCONTAINER@@UEAAKXZ
pub unsafe fn GEN_CPCONTAINER_Release(this: *mut GEN_CPCONTAINER) -> u32 {
    let address = crate::resolve(0x2f740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unadvise@GEN_CONNECTIONPOINT@@UEAAJK@Z
pub unsafe fn GEN_CONNECTIONPOINT_Unadvise(this: *mut GEN_CONNECTIONPOINT, p0: u32) -> i32 {
    let address = crate::resolve(0x2f770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0GenericTypeLibOLE@@IEAA@XZ
pub unsafe fn GenericTypeLibOLE_GenericTypeLibOLE() -> () {
    let address = crate::resolve(0x37470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GenericTypeLibOLE@@MEAA@XZ
pub unsafe fn GenericTypeLibOLE_GenericTypeLibOLE_2(this: *mut GenericTypeLibOLE) -> () {
    let address = crate::resolve(0x376c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EGenericTypeLibOLE@@MEAAPEAXI@Z
pub unsafe fn GenericTypeLibOLE_vector_deleting_destructor(this: *mut GenericTypeLibOLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x378f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GGenericTypeLibOLE@@MEAAPEAXI@Z
pub unsafe fn GenericTypeLibOLE_scalar_deleting_destructor(this: *mut GenericTypeLibOLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x378f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GSHEAP_MGR@@QEAAPEAXI@Z
pub unsafe fn SHEAP_MGR_scalar_deleting_destructor(this: *mut SHEAP_MGR, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x37944);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SHEAP_MGR, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Add@GenericTypeLibOLE@@QEAAJPEAVGEN_DTINFO@@PEAG@Z
pub unsafe fn GenericTypeLibOLE_Add(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3796c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNameToCache@GenericTypeLibOLE@@QEAAJIK@Z
pub unsafe fn GenericTypeLibOLE_AddNameToCache(this: *mut GenericTypeLibOLE, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x37a6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddTypeEntry@GenericTypeLibOLE@@IEAAJPEADPEAG@Z
pub unsafe fn GenericTypeLibOLE_AddTypeEntry(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GenericTypeLibOLE@@SAJPEAUIStorage@@PEAPEAV1@@Z
pub unsafe fn GenericTypeLibOLE_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37d58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z
pub unsafe fn GenericTypeLibOLE_CreateHsz(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37df8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteHsz@GenericTypeLibOLE@@IEAAXI@Z
pub unsafe fn GenericTypeLibOLE_DeleteHsz(this: *mut GenericTypeLibOLE, p0: u32) -> () {
    let address = crate::resolve(0x37f24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindMembers@GenericTypeLibOLE@@QEAAJPEADKPEAPEAUITypeInfo@@PEAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_FindMembers(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x37f64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@GenericTypeLibOLE@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn GenericTypeLibOLE_FindName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Free@BLK_DESC@@QEAAXXZ
pub unsafe fn BLK_DESC_Free(this: *mut BLK_DESC) -> () {
    let address = crate::resolve(0x38508);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBinddescOfSzName@GenericTypeLibOLE@@QEAAJPEADPEAUGENPROJ_BIND_DESC@@@Z
pub unsafe fn GenericTypeLibOLE_GetBinddescOfSzName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38564);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAUITypeInfo@@PEAPEAG@Z
pub unsafe fn GenericTypeLibOLE_GetCompressedTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@GenericTypeLibOLE@@UEAAJHPEAPEAG0PEAK0@Z
pub unsafe fn GenericTypeLibOLE_GetDocumentation(this: *mut GenericTypeLibOLE, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDstrMgr@GenericTypeLibOLE@@QEAAJPEAPEAVDOCSTR_MGR@@@Z
pub unsafe fn GenericTypeLibOLE_GetDstrMgr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38bb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGdtiOfItyp@GenericTypeLibOLE@@QEAAJIPEAPEAVGEN_DTINFO@@@Z
pub unsafe fn GenericTypeLibOLE_GetGdtiOfItyp(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38ca8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@GenericTypeLibOLE@@UEAAJPEAPEAUtagTLIBATTR@@@Z
pub unsafe fn GenericTypeLibOLE_GetLibAttr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNamMgr@GenericTypeLibOLE@@QEAAJPEAPEAVNAMMGR@@@Z
pub unsafe fn GenericTypeLibOLE_GetNamMgr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38d84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSampleHashVal@GenericTypeLibOLE@@QEAAKXZ
pub unsafe fn GenericTypeLibOLE_GetSampleHashVal(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x38ea8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetStorage@GenericTypeLibOLE@@QEAAJKPEAPEAUIStorage@@@Z
pub unsafe fn GenericTypeLibOLE_GetStorage(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38eec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeBind@GenericTypeLibOLE@@QEAAJXZ
pub unsafe fn GenericTypeLibOLE_GetTypeBind(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x390fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@GenericTypeLibOLE@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeComp(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@GenericTypeLibOLE@@UEAAJIPEAPEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeInfo(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x392e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeInfoOfGuid(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@GenericTypeLibOLE@@UEAAJIPEAW4tagTYPEKIND@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeInfoType(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x394d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GenericTypeLibOLE@@UEAAJXZ
pub unsafe fn GenericTypeLibOLE_Init(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x39510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InterlockedDecRefCnt@@YAHPEAK0@Z
pub unsafe fn InterlockedDecRefCnt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39648);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InterlockedRestoreRefCnt@@YAHPEAK0@Z
pub unsafe fn InterlockedRestoreRefCnt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39694);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InvalidateNameCache@GenericTypeLibOLE@@QEAAXI@Z
pub unsafe fn GenericTypeLibOLE_InvalidateNameCache(this: *mut GenericTypeLibOLE, p0: u32) -> () {
    let address = crate::resolve(0x396c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDualDispinterface@GEN_DTINFO@@QEAAHXZ
pub unsafe fn GEN_DTINFO_IsDualDispinterface(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x396f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@GenericTypeLibOLE@@UEAAJPEAGKPEAH@Z
pub unsafe fn GenericTypeLibOLE_IsName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsNameInCache@GenericTypeLibOLE@@QEBAHIK@Z
pub unsafe fn GenericTypeLibOLE_IsNameInCache(this: *const GenericTypeLibOLE, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x39848);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GenericTypeLibOLE, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidNameCache@GenericTypeLibOLE@@QEBAHI@Z
pub unsafe fn GenericTypeLibOLE_IsValidNameCache(this: *const GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x3988c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LoadNameCache@GenericTypeLibOLE@@QEAAJXZ
pub unsafe fn GenericTypeLibOLE_LoadNameCache(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x398bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeLocalTypeId@GenericTypeLibOLE@@IEAAJPEAI@Z
pub unsafe fn GenericTypeLibOLE_MakeLocalTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x399b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OLDFORMAT_ENTER_CRITICALSECTION@@YAXXZ
pub unsafe fn OLDFORMAT_ENTER_CRITICALSECTION() -> () {
    let address = crate::resolve(0x39a08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?OLDFORMAT_EXIT_CRITICALSECTION@@YAXXZ
pub unsafe fn OLDFORMAT_EXIT_CRITICALSECTION() -> () {
    let address = crate::resolve(0x39a24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?QHteRef@GenericTypeLibOLE@@IEAAPEAGG@Z
pub unsafe fn GenericTypeLibOLE_QHteRef(this: *mut GenericTypeLibOLE, p0: u16) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x39be8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u16) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QszLibIdOrFile@GenericTypeLibOLE@@IEAAPEAGXZ
pub unsafe fn GenericTypeLibOLE_QszLibIdOrFile(this: *mut GenericTypeLibOLE) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x39ccc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?QszOfHsz@GenericTypeLibOLE@@IEAAPEAGI@Z
pub unsafe fn GenericTypeLibOLE_QszOfHsz(this: *mut GenericTypeLibOLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x39cec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GenericTypeLibOLE_QueryInterface(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z
pub unsafe fn GenericTypeLibOLE_Read(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GenericTypeLibOLE@@IEAAJXZ
pub unsafe fn GenericTypeLibOLE_Read_2(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x3a318);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadNameCacheArray@GenericTypeLibOLE@@IEAAJXZ
pub unsafe fn GenericTypeLibOLE_ReadNameCacheArray(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x3a3b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@PEAI@Z
pub unsafe fn GenericTypeLibOLE_ReadString(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a4ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RegDeleteEntireKey@@YAJPEAUHKEY__@@PEBG@Z
pub unsafe fn RegDeleteEntireKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a664);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GenericTypeLibOLE@@UEAAKXZ
pub unsafe fn GenericTypeLibOLE_Release(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x3a7c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTLibAttr@GenericTypeLibOLE@@UEAAXPEAUtagTLIBATTR@@@Z
pub unsafe fn GenericTypeLibOLE_ReleaseTLibAttr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3a880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ResetHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z
pub unsafe fn GenericTypeLibOLE_ResetHsz(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveAllChanges@GenericTypeLibOLE@@UEAAJPEAUIStorage@@@Z
pub unsafe fn GenericTypeLibOLE_SaveAllChanges(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveAllChanges@GenericTypeLibOLE@@UEAAJXZ
pub unsafe fn GenericTypeLibOLE_SaveAllChanges_2(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x3a910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveOrCopyChanges@GenericTypeLibOLE@@QEAAJPEAUIStorage@@H@Z
pub unsafe fn GenericTypeLibOLE_SaveOrCopyChanges(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x3ab0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDirectory@GenericTypeLibOLE@@IEAAJPEAGH@Z
pub unsafe fn GenericTypeLibOLE_SetDirectory(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x3ac3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@GenericTypeLibOLE@@UEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetDocString(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3acb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpFileName@GenericTypeLibOLE@@UEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetHelpFileName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ace0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLcid@GenericTypeLibOLE@@UEAAJK@Z
pub unsafe fn GenericTypeLibOLE_SetLcid(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x3add0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLibFlags@GenericTypeLibOLE@@UEAAJI@Z
pub unsafe fn GenericTypeLibOLE_SetLibFlags(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x3ae60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLibId@GenericTypeLibOLE@@QEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetLibId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ae88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetModified@GenericTypeLibOLE@@QEAAJH@Z
pub unsafe fn GenericTypeLibOLE_SetModified(this: *mut GenericTypeLibOLE, p0: i32) -> i32 {
    let address = crate::resolve(0x3aebc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetName@GenericTypeLibOLE@@UEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3aee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDocString@GenericTypeLibOLE@@QEAAJIPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetTypeDocString(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3af7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TypeInfoFromCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAGPEAPEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_TypeInfoFromCompressedTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3affc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UnAddTypeEntry@GenericTypeLibOLE@@IEAAXI@Z
pub unsafe fn GenericTypeLibOLE_UnAddTypeEntry(this: *mut GenericTypeLibOLE, p0: u32) -> () {
    let address = crate::resolve(0x3b158);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateTypeId@GenericTypeLibOLE@@QEAAJI@Z
pub unsafe fn GenericTypeLibOLE_UpdateTypeId(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x3b1e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z
pub unsafe fn GenericTypeLibOLE_Write(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b2d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GenericTypeLibOLE@@IEAAJXZ
pub unsafe fn GenericTypeLibOLE_Write_2(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x3ba08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@I@Z
pub unsafe fn GenericTypeLibOLE_WriteString(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x3ba8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteTypeId@GenericTypeLibOLE@@QEAAJPEAVSTREAM@@PEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_WriteTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bc10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UITypeLib@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ITypeLib_ComPtr_struct_ITypeLib(this: *mut Microsoft_WRL_ComPtr_struct_ITypeLib) -> () {
    let address = crate::resolve(0x3d2d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ITypeLib) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1HString@Wrappers@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_Wrappers_HString_HString(this: *mut Microsoft_WRL_Wrappers_HString) -> () {
    let address = crate::resolve(0x3d324);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Wrappers_HString) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ErrOpenFile@@YAJPEBGPEAHPEAG@Z
pub unsafe fn ErrOpenFile(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3d394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FFileExists@@YAHPEBG@Z
pub unsafe fn FFileExists(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3d4c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FindTypeLibUnqual@@YAJPEBGPEAULoadInfo@@@Z
pub unsafe fn FindTypeLibUnqual(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3d560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRsrcIdList@@YAJHKPEAK0@Z
pub unsafe fn GetRsrcIdList(p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3da04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeLibResIdList@@YAJPEBGPEAK1@Z
pub unsafe fn GetTypeLibResIdList(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3db38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUserHiveOK@@YAJPEAH@Z
pub unsafe fn IsUserHiveOK_2(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3dd24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ClearTypeDesc@@YAXPEAUtagTYPEDESC@@@Z
pub unsafe fn ClearTypeDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e798);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CompareHimptypes@@YAJQEAVTYPE_DATA@@I0IPEAH@Z
pub unsafe fn CompareHimptypes(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e7d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FreeFuncDesc@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn FreeFuncDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e888);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FreeVarDesc@@YAXPEAUtagVARDESC@@@Z
pub unsafe fn FreeVarDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3e8f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibIdOfRegLib@@YAJPEBGGGK00PEAPEAG@Z
pub unsafe fn GetLibIdOfRegLib(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e978);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRegLibOfLibId@@YAJPEAGPEAPEAUITypeLib@@@Z
pub unsafe fn GetRegLibOfLibId(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ebac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTimeStamp@@YAXPEAG@Z
pub unsafe fn GetTimeStamp(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3ec70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfTypeId@@YAJPEAGPEAPEAUITypeInfo@@@Z
pub unsafe fn GetTypeInfoOfTypeId(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ecc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUnqualifiable@@YAHPEAVGEN_DTINFO@@@Z
pub unsafe fn IsUnqualifiable(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ee50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?QuickSortIndex@@YAXPEAKPEAII@Z
pub unsafe fn QuickSortIndex(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> () {
    let address = crate::resolve(0x3ee80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SplitGuidLibId@@YAJPEAGPEAPEAG100PEAK11@Z
pub unsafe fn SplitGuidLibId(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3efa4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SwapElementIndex@@YAXPEAKPEAIII@Z
pub unsafe fn SwapElementIndex(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32) -> () {
    let address = crate::resolve(0x3f0e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MapDBChar@@YAGGK@Z
pub unsafe fn MapDBChar(p0: u16, p1: u32) -> u16 {
    let address = crate::resolve(0x3f77c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16, u32) -> u16 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GTLibStorage@@IEAA@XZ
pub unsafe fn GTLibStorage_GTLibStorage(this: *mut GTLibStorage) -> () {
    let address = crate::resolve(0x3f85c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GTLibStream@@IEAA@XZ
pub unsafe fn GTLibStream_GTLibStream(this: *mut GTLibStream) -> () {
    let address = crate::resolve(0x3f8a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Commit@GTLibStorage@@UEAAJK@Z
pub unsafe fn GTLibStorage_Commit(this: *mut GTLibStorage, p0: u32) -> i32 {
    let address = crate::resolve(0x3f950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GTLibStorage@@SAJPEAUILockBytes@@IPEAPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_Create(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fb5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GTLibStream@@SAJPEAUILockBytes@@KPEAVGTLibStorage@@PEAPEAUIStream@@@Z
pub unsafe fn GTLibStream_Create(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fc9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStream@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStream@@@Z
pub unsafe fn GTLibStorage_CreateStream(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupStream@GTLibStorage@@IEAAPEAUStreamInfo@@PEBD@Z
pub unsafe fn GTLibStorage_LookupStream(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3fe98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Open@GTLibStream@@SAJPEAUILockBytes@@KKPEAPEAUIStream@@@Z
pub unsafe fn GTLibStream_Open(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ff24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenForReadOnly@GTLibStorage@@SAJPEAUILockBytes@@PEAPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_OpenForReadOnly(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ffd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenStream@GTLibStorage@@UEAAJPEBGPEAXKKPEAPEAUIStream@@@Z
pub unsafe fn GTLibStorage_OpenStream(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x402b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GTLibStorage@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GTLibStorage_QueryInterface(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GTLibStream@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GTLibStream_QueryInterface(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x403e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GTLibStream@@UEAAJPEAXKPEAK@Z
pub unsafe fn GTLibStream_Read(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GTLibStorage@@UEAAKXZ
pub unsafe fn GTLibStorage_Release(this: *mut GTLibStorage) -> u32 {
    let address = crate::resolve(0x40490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GTLibStream@@UEAAKXZ
pub unsafe fn GTLibStream_Release(this: *mut GTLibStream) -> u32 {
    let address = crate::resolve(0x404d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SortStreamInfo@GTLibStorage@@IEAAXPEAUStreamInfo@@I@Z
pub unsafe fn GTLibStorage_SortStreamInfo(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x40570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapStreamInfos@GTLibStorage@@IEAAXPEAUStreamInfo@@0@Z
pub unsafe fn GTLibStorage_SwapStreamInfos(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x406bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GTLibStream@@UEAAJPEBXKPEAK@Z
pub unsafe fn GTLibStream_Write(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SHEAP_MGR@@QEAA@XZ
pub unsafe fn SHEAP_MGR_SHEAP_MGR(this: *mut SHEAP_MGR) -> () {
    let address = crate::resolve(0x407ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SHEAP_MGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@SHEAP_MGR@@SAJPEAPEAV1@I@Z
pub unsafe fn SHEAP_MGR_Create(p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x4082c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@BLK_DESC@@QEAAJPEAVSHEAP_MGR@@I@Z
pub unsafe fn BLK_DESC_Init(this: *mut BLK_DESC, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x40868);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@BLK_DESC@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_DESC_Read(this: *mut BLK_DESC, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x408e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Realloc@BLK_DESC@@QEAAJK@Z
pub unsafe fn BLK_DESC_Realloc(this: *mut BLK_DESC, p0: u32) -> i32 {
    let address = crate::resolve(0x40968);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@BLK_DESC@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_DESC_Write(this: *mut BLK_DESC, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x409d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@FileLockBytes@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn FileLockBytes_QueryInterface(this: *mut FileLockBytes, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@FileLockBytesMemory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn FileLockBytesMemory_QueryInterface(this: *mut FileLockBytesMemory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddEntry@NAMMGR@@AEAAXI@Z
pub unsafe fn NAMMGR_AddEntry(this: *mut NAMMGR, p0: u32) -> () {
    let address = crate::resolve(0x40c08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrOfHlnam@NAMMGR@@QEBAJIPEAPEAD@Z
pub unsafe fn NAMMGR_BstrOfHlnam(this: *const NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40ca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NAMMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrWOfHlnam@NAMMGR@@QEBAJIPEAPEAG@Z
pub unsafe fn NAMMGR_BstrWOfHlnam(this: *const NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NAMMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FindTextNam@NAMMGR@@AEAAIPEBDIHPEAHH@Z
pub unsafe fn NAMMGR_FindTextNam(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32, p3: *mut ::core::ffi::c_void, p4: i32) -> u32 {
    let address = crate::resolve(0x40da4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, u32, i32, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?GenerateSortKey@NAMMGR@@QEAAJXZ
pub unsafe fn NAMMGR_GenerateSortKey(this: *mut NAMMGR) -> i32 {
    let address = crate::resolve(0x40f34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHgnamOfStrLhash@NAMMGR@@QEAAJPEADKPEAK@Z
pub unsafe fn NAMMGR_GetHgnamOfStrLhash(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40fb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HashOfHlnam@NAMMGR@@QEAAKI@Z
pub unsafe fn NAMMGR_HashOfHlnam(this: *mut NAMMGR, p0: u32) -> u32 {
    let address = crate::resolve(0x41068);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HgnamOfHlnam@NAMMGR@@QEAAJIPEAK@Z
pub unsafe fn NAMMGR_HgnamOfHlnam(this: *mut NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4109c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HgnamOfStr@NAMMGR@@QEAAJPEADPEAK@Z
pub unsafe fn NAMMGR_HgnamOfStr(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x410d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HlnamOfStr@NAMMGR@@QEAAJPEBDPEAIHPEAHHH@Z
pub unsafe fn NAMMGR_HlnamOfStr(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x41128);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?HlnamOfStrIfExist@NAMMGR@@QEAAIPEBD@Z
pub unsafe fn NAMMGR_HlnamOfStrIfExist(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x41274);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HlnamOfStrW@NAMMGR@@QEAAJPEBGPEAIHPEAHHH@Z
pub unsafe fn NAMMGR_HlnamOfStrW(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x412cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@NAMMGR@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
pub unsafe fn NAMMGR_Init(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@NAMMGR@@QEAAJPEADKPEAH@Z
pub unsafe fn NAMMGR_IsName(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x413d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@NAMMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn NAMMGR_Read(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41484);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?StrOfHlnam@NAMMGR@@QEBAJIPEADI@Z
pub unsafe fn NAMMGR_StrOfHlnam(this: *const NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x414e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NAMMGR, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?StriEq@NAMMGR@@QEAAHPEBD0@Z
pub unsafe fn NAMMGR_StriEq(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4153c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SysAllocStringA@@YAPEADPEBD@Z
pub unsafe fn SysAllocStringA(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x41620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@NAMMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn NAMMGR_Write(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41644);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddChunkToFreeList@BLK_MGR@@AEAAXII@Z
pub unsafe fn BLK_MGR_AddChunkToFreeList(this: *mut BLK_MGR, p0: u32, p1: u32) -> () {
    let address = crate::resolve(0x416b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocChunk2@BLK_MGR@@AEAAJPEAIII@Z
pub unsafe fn BLK_MGR_AllocChunk2(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> i32 {
    let address = crate::resolve(0x417c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CbSizeChunkTrue@BLK_MGR@@AEBAII@Z
pub unsafe fn BLK_MGR_CbSizeChunkTrue(this: *const BLK_MGR, p0: u32) -> u32 {
    let address = crate::resolve(0x41878);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const BLK_MGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStandalone@BLK_MGR@@SAJPEAPEAV1@H@Z
pub unsafe fn BLK_MGR_CreateStandalone(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x418a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Free@BLK_MGR@@QEAAXXZ
pub unsafe fn BLK_MGR_Free(this: *mut BLK_MGR) -> () {
    let address = crate::resolve(0x4194c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeChunk@BLK_MGR@@QEAAXII@Z
pub unsafe fn BLK_MGR_FreeChunk(this: *mut BLK_MGR, p0: u32, p1: u32) -> () {
    let address = crate::resolve(0x4197c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HfreechunkOfCbSize@BLK_MGR@@AEAAII@Z
pub unsafe fn BLK_MGR_HfreechunkOfCbSize(this: *mut BLK_MGR, p0: u32) -> u32 {
    let address = crate::resolve(0x419a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@BLK_MGR@@QEAAJPEAVSHEAP_MGR@@HH@Z
pub unsafe fn BLK_MGR_Init(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x41a48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@BLK_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_MGR_Read(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41ab8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Trim@BLK_MGR@@AEAAJPEAI@Z
pub unsafe fn BLK_MGR_Trim(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@BLK_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_MGR_Write(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41c2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GENPROJ_TYPEBIND@@UEAA@XZ
pub unsafe fn GENPROJ_TYPEBIND_GENPROJ_TYPEBIND(this: *mut GENPROJ_TYPEBIND) -> () {
    let address = crate::resolve(0x41cdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EGENPROJ_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn GENPROJ_TYPEBIND_vector_deleting_destructor(this: *mut GENPROJ_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x41d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GGENPROJ_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn GENPROJ_TYPEBIND_scalar_deleting_destructor(this: *mut GENPROJ_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x41d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNameToTable@GENPROJ_TYPEBIND@@QEAAJPEADIH@Z
pub unsafe fn GENPROJ_TYPEBIND_AddNameToTable(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x41d5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GENPROJ_TYPEBIND@@QEAAJPEAVSHEAP_MGR@@@Z
pub unsafe fn GENPROJ_TYPEBIND_Init(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x429cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryProtocol@GENPROJ_TYPEBIND@@UEAAPEAXPEBG@Z
pub unsafe fn GENPROJ_TYPEBIND_QueryProtocol(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x42a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_TYPEBIND_Read(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42a7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GENPROJ_TYPEBIND@@UEAAXXZ
pub unsafe fn GENPROJ_TYPEBIND_Release(this: *mut GENPROJ_TYPEBIND) -> () {
    let address = crate::resolve(0x42af0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveNameFromTable@GENPROJ_TYPEBIND@@QEAAJPEAG@Z
pub unsafe fn GENPROJ_TYPEBIND_RemoveNameFromTable(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42b04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_TYPEBIND_Write(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42b94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DOCSTR_MGR@@QEAA@XZ
pub unsafe fn DOCSTR_MGR_DOCSTR_MGR(this: *mut DOCSTR_MGR) -> () {
    let address = crate::resolve(0x42c08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNewWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z
pub unsafe fn DOCSTR_MGR_AddNewWord(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42db4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z
pub unsafe fn DOCSTR_MGR_AddWord(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildCmptHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@@Z
pub unsafe fn DOCSTR_MGR_BuildCmptHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42f34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildHuffmanTree@DOCSTR_MGR@@AEAAJPEAPEAUWORD_ENTRY@@PEAJPEAI@Z
pub unsafe fn DOCSTR_MGR_BuildHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43008);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSubTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@0PEAPEAU2@@Z
pub unsafe fn DOCSTR_MGR_CreateSubTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4322c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDecodedDocStrOfHst@DOCSTR_MGR@@QEAAJPEAEPEAPEAG@Z
pub unsafe fn DOCSTR_MGR_GetDecodedDocStrOfHst(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x432d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEncodedDocStrOfHst@DOCSTR_MGR@@QEAAJIPEAPEADPEAI@Z
pub unsafe fn DOCSTR_MGR_GetEncodedDocStrOfHst(this: *mut DOCSTR_MGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x434e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHstOfHelpString@DOCSTR_MGR@@QEAAJPEBDPEAI@Z
pub unsafe fn DOCSTR_MGR_GetHstOfHelpString(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x435d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetWord@DOCSTR_MGR@@AEAAJPEAXPEAEPEAIPEADH@Z
pub unsafe fn DOCSTR_MGR_GetWord(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x43880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@DOCSTR_MGR@@QEAAJXZ
pub unsafe fn DOCSTR_MGR_Init(this: *mut DOCSTR_MGR) -> i32 {
    let address = crate::resolve(0x43914);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ParseString@DOCSTR_MGR@@AEAAJPEBDPEAPEAPEADPEAI@Z
pub unsafe fn DOCSTR_MGR_ParseString(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x439d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ProcessDocStrings@DOCSTR_MGR@@QEAAJXZ
pub unsafe fn DOCSTR_MGR_ProcessDocStrings(this: *mut DOCSTR_MGR) -> i32 {
    let address = crate::resolve(0x43b58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DOCSTR_MGR_Read(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43e38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseHuffmanTree@DOCSTR_MGR@@AEAAXPEAUHUFFMAN_TREE_MEM@@@Z
pub unsafe fn DOCSTR_MGR_ReleaseHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x43ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?TraverseHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@PEAEI@Z
pub unsafe fn DOCSTR_MGR_TraverseHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x44194);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DOCSTR_MGR_Write(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44258);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FlushBuffer@DOCFILE_STREAM@@IEAAJXZ
pub unsafe fn DOCFILE_STREAM_FlushBuffer(this: *mut DOCFILE_STREAM) -> i32 {
    let address = crate::resolve(0x44350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPos@DOCFILE_STREAM@@UEAAJPEAJ@Z
pub unsafe fn DOCFILE_STREAM_GetPos(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x443e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DOCFILE_STREAM@@UEAAJPEAXK@Z
pub unsafe fn DOCFILE_STREAM_Read(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x44660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@DOCFILE_STREAM@@UEAAJXZ
pub unsafe fn DOCFILE_STREAM_Release(this: *mut DOCFILE_STREAM) -> i32 {
    let address = crate::resolve(0x44760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPos@DOCFILE_STREAM@@UEAAJJ@Z
pub unsafe fn DOCFILE_STREAM_SetPos(this: *mut DOCFILE_STREAM, p0: i32) -> i32 {
    let address = crate::resolve(0x44860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DOCFILE_STREAM@@UEAAJPEBXK@Z
pub unsafe fn DOCFILE_STREAM_Write(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x448f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DYN_TYPEROOT@@IEAA@XZ
pub unsafe fn DYN_TYPEROOT_DYN_TYPEROOT(this: *mut DYN_TYPEROOT) -> () {
    let address = crate::resolve(0x4498c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GEN_DTINFO@@MEAA@XZ
pub unsafe fn GEN_DTINFO_GEN_DTINFO(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x44aa8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GDYN_TYPEROOT@@IEAAPEAXI@Z
pub unsafe fn DYN_TYPEROOT_scalar_deleting_destructor(this: *mut DYN_TYPEROOT, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x44af8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EGEN_DTINFO@@MEAAPEAXI@Z
pub unsafe fn GEN_DTINFO_vector_deleting_destructor(this: *mut GEN_DTINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x44b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GGEN_DTINFO@@MEAAPEAXI@Z
pub unsafe fn GEN_DTINFO_scalar_deleting_destructor(this: *mut GEN_DTINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x44b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ESTL_TYPEINFO@@MEAAPEAXI@Z
pub unsafe fn STL_TYPEINFO_vector_deleting_destructor(this: *mut STL_TYPEINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x44b70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GSTL_TYPEINFO@@MEAAPEAXI@Z
pub unsafe fn STL_TYPEINFO_scalar_deleting_destructor(this: *mut STL_TYPEINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x44b70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@GEN_DTINFO@@UEAAJIPEAUtagFUNCDESC@@@Z
pub unsafe fn GEN_DTINFO_AddFuncDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@GEN_DTINFO@@UEAAJIK@Z
pub unsafe fn GEN_DTINFO_AddImplType(this: *mut GEN_DTINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x44c80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddRefTypeInfo@GEN_DTINFO@@UEAAJPEAUITypeInfo@@PEAK@Z
pub unsafe fn GEN_DTINFO_AddRefTypeInfo(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@GEN_DTINFO@@UEAAJIPEAUtagVARDESC@@@Z
pub unsafe fn GEN_DTINFO_AddVarDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocDllentrydefnByName@ENTRYMGR@@QEAAJIPEADPEAI@Z
pub unsafe fn ENTRYMGR_AllocDllentrydefnByName(this: *mut ENTRYMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4531c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@GEN_DTINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_DTINFO_CreateInstance(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DefineFuncAsDllEntry@GEN_DTINFO@@UEAAJIPEAG0@Z
pub unsafe fn GEN_DTINFO_DefineFuncAsDllEntry(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureInDeclaredState@DYN_TYPEROOT@@QEAAJXZ
pub unsafe fn DYN_TYPEROOT_EnsureInDeclaredState(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x457f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureInSemiDeclaredState@DYN_TYPEROOT@@QEAAJXZ
pub unsafe fn DYN_TYPEROOT_EnsureInSemiDeclaredState(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x4586c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsurePartsRead@DYN_TYPEROOT@@MEAAJXZ
pub unsafe fn DYN_TYPEROOT_EnsurePartsRead(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x458d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsurePartsRead@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_EnsurePartsRead(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x45950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDefnTypeBind@GEN_DTINFO@@UEAAJPEAPEAVDEFN_TYPEBIND@@@Z
pub unsafe fn GEN_DTINFO_GetDefnTypeBind(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@GEN_DTINFO@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn GEN_DTINFO_GetDocumentation(this: *mut GEN_DTINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45c80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDtmbrs@DYN_TYPEROOT@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z
pub unsafe fn DYN_TYPEROOT_GetDtmbrs(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDynTypeMembers@GEN_DTINFO@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z
pub unsafe fn GEN_DTINFO_GetDynTypeMembers(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEntMgr@DYN_TYPEROOT@@QEAAJPEAPEAVENTRYMGR@@@Z
pub unsafe fn DYN_TYPEROOT_GetEntMgr(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46058);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn GEN_DTINFO_GetFuncDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x462b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImpMgr@DYN_TYPEROOT@@QEAAJPEAPEAVIMPMGR@@@Z
pub unsafe fn DYN_TYPEROOT_GetImpMgr(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x464f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@GEN_DTINFO@@UEAAJIPEAH@Z
pub unsafe fn GEN_DTINFO_GetImplTypeFlags(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x466e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@CPTITypeInfoImpl@@UEAAJJPEAPEAG@Z
pub unsafe fn CPTITypeInfoImpl_GetMops(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@CTypeInfo2@@UEAAJJPEAPEAG@Z
pub unsafe fn CTypeInfo2_GetMops(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@GEN_DTINFO@@UEAAJJPEAPEAG@Z
pub unsafe fn GEN_DTINFO_GetMops(this: *mut GEN_DTINFO, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@GEN_DTINFO@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn GEN_DTINFO_GetNames(this: *mut GEN_DTINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x467b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNextDepTypeInfo@GEN_DTINFO@@UEAAJPEAPEAVDYNTYPEINFO@@@Z
pub unsafe fn GEN_DTINFO_GetNextDepTypeInfo(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@GEN_DTINFO@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn GEN_DTINFO_GetRefTypeInfo(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@GEN_DTINFO@@UEAAJIPEAK@Z
pub unsafe fn GEN_DTINFO_GetRefTypeOfImplType(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@GEN_DTINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn GEN_DTINFO_GetTypeAttr(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@GEN_DTINFO@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn GEN_DTINFO_GetTypeComp(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfImplType@@YAJPEAVGEN_DTINFO@@IPEAPEAUITypeInfo@@@Z
pub unsafe fn GetTypeInfoOfImplType(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47318);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn GEN_DTINFO_GetVarDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x474a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Hdllentrydefn@FUNC_DEFN@@QEBAIXZ
pub unsafe fn FUNC_DEFN_Hdllentrydefn(this: *const FUNC_DEFN) -> u32 {
    let address = crate::resolve(0x47540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_DEFN) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InterfaceFuncdescToDispatch@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn InterfaceFuncdescToDispatch(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x47680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsFunkyDispinterface@@YAJPEAVGEN_DTINFO@@PEAH@Z
pub unsafe fn IsFunkyDispinterface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47744);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIdMungable@DYN_TYPEROOT@@QEAAHKPEAG@Z
pub unsafe fn DYN_TYPEROOT_IsIdMungable(this: *mut DYN_TYPEROOT, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4779c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsInterfaceSupported@@YAJPEAUITypeInfo@@PEAH@Z
pub unsafe fn IsInterfaceSupported(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x478ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsReady@GEN_DTINFO@@UEAAHXZ
pub unsafe fn GEN_DTINFO_IsReady(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x479f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IterationNotInProgress@GEN_DTINFO@@UEAAHXZ
pub unsafe fn GEN_DTINFO_IterationNotInProgress(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x47a10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayOut@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_LayOut(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x47a30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeDual@GEN_DTINFO@@QEAAJXZ
pub unsafe fn GEN_DTINFO_MakeDual(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x47d0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeHimptypeLevels@DYN_TYPEROOT@@QEAAJXZ
pub unsafe fn DYN_TYPEROOT_MakeHimptypeLevels(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x47eb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PdfntbindSemiDeclared@DYN_TYPEROOT@@QEAAJPEAPEAVDEFN_TYPEBIND@@@Z
pub unsafe fn DYN_TYPEROOT_PdfntbindSemiDeclared(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47ffc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QtdefnResultOfHfdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z
pub unsafe fn TYPE_DATA_QtdefnResultOfHfdefn(this: *const TYPE_DATA, p0: u32, p1: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x48050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const TYPE_DATA, u32, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GEN_DTINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_DTINFO_QueryInterface(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_TYPEROOT@@MEAAJXZ
pub unsafe fn DYN_TYPEROOT_Read(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x48110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_Read(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x48240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_ReadFixed(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@GEN_DTINFO@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn GEN_DTINFO_ReleaseFuncDesc(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x48360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleasePublicResources@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_ReleasePublicResources(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x48370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@GEN_DTINFO@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn GEN_DTINFO_ReleaseTypeAttr(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x483c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@GEN_DTINFO@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn GEN_DTINFO_ReleaseVarDesc(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x48410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveInternalRefs@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_RemoveInternalRefs(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x48420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@GEN_DTINFO@@UEAAJPEAG@Z
pub unsafe fn GEN_DTINFO_SetDocString(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNames@GEN_DTINFO@@UEAAJIPEAPEAGI@Z
pub unsafe fn GEN_DTINFO_SetFuncAndParamNames(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x48490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetFuncDocString(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@GEN_DTINFO@@UEAAJIK@Z
pub unsafe fn GEN_DTINFO_SetFuncHelpContext(this: *mut GEN_DTINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x485e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@GEN_DTINFO@@UEAAJAEBU_GUID@@@Z
pub unsafe fn GEN_DTINFO_SetGuid(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@GEN_DTINFO@@UEAAJK@Z
pub unsafe fn GEN_DTINFO_SetHelpContext(this: *mut GEN_DTINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x48690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeFlags@GEN_DTINFO@@UEAAJIH@Z
pub unsafe fn GEN_DTINFO_SetImplTypeFlags(this: *mut GEN_DTINFO, p0: u32, p1: i32) -> i32 {
    let address = crate::resolve(0x486d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDescAlias@GEN_DTINFO@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn GEN_DTINFO_SetTypeDescAlias(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeFlags@GEN_DTINFO@@UEAAJI@Z
pub unsafe fn GEN_DTINFO_SetTypeFlags(this: *mut GEN_DTINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x487d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetVarDocString(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x489e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@GEN_DTINFO@@UEAAJIK@Z
pub unsafe fn GEN_DTINFO_SetVarHelpContext(this: *mut GEN_DTINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x48a70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetVarName(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@GEN_DTINFO@@UEAAJGG@Z
pub unsafe fn GEN_DTINFO_SetVersion(this: *mut GEN_DTINFO, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x48b70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_TYPEROOT@@MEAAJXZ
pub unsafe fn DYN_TYPEROOT_Write(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x48bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_Write(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x48ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_WriteFixed(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48cc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteParts@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_WriteParts(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteToStream@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_WriteToStream(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48f10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteToStream@GEN_DTINFO@@UEAAJPEAVSTREAM@@@Z
pub unsafe fn GEN_DTINFO_WriteToStream(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrToAInPlace@@YAJPEAPEAD@Z
pub unsafe fn ConvertBstrToAInPlace(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrToWInPlace@@YAJPEAPEAG@Z
pub unsafe fn ConvertBstrToWInPlace(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49068);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringToW@@YAJPEBDPEAPEAG@Z
pub unsafe fn ConvertStringToW(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49104);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@STL_TYPEINFO@@UEAAKXZ
pub unsafe fn STL_TYPEINFO_AddRef(this: *mut STL_TYPEINFO) -> u32 {
    let address = crate::resolve(0x49250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn STL_TYPEINFO_GetContainingTypeLib(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@STL_TYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn STL_TYPEINFO_QueryInterface(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x492d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RelInternalRef@STL_TYPEINFO@@QEAAXXZ
pub unsafe fn STL_TYPEINFO_RelInternalRef(this: *mut STL_TYPEINFO) -> () {
    let address = crate::resolve(0x49384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@STL_TYPEINFO@@UEAAKXZ
pub unsafe fn STL_TYPEINFO_Release(this: *mut STL_TYPEINFO) -> u32 {
    let address = crate::resolve(0x49420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleasePartner@STL_TYPEINFO@@QEAAXXZ
pub unsafe fn STL_TYPEINFO_ReleasePartner(this: *mut STL_TYPEINFO) -> () {
    let address = crate::resolve(0x494d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetContainingTypeLib@STL_TYPEINFO@@IEAAXPEAVGenericTypeLibOLE@@@Z
pub unsafe fn STL_TYPEINFO_SetContainingTypeLib(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x494f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetModified@STL_TYPEINFO@@QEAAJH@Z
pub unsafe fn STL_TYPEINFO_SetModified(this: *mut STL_TYPEINFO, p0: i32) -> i32 {
    let address = crate::resolve(0x4955c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECDefnTypeComp@@UEAAPEAXI@Z
pub unsafe fn CDefnTypeComp_vector_deleting_destructor(this: *mut CDefnTypeComp, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x495c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCDefnTypeComp@@UEAAPEAXI@Z
pub unsafe fn CDefnTypeComp_scalar_deleting_destructor(this: *mut CDefnTypeComp, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x495c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CDefnTypeComp@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CDefnTypeComp_Bind(this: *mut CDefnTypeComp, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CDefnTypeComp@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CDefnTypeComp_BindType(this: *mut CDefnTypeComp, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x499b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CDefnTypeComp@@SAJPEAPEAV1@PEAVDEFN_TYPEBIND@@@Z
pub unsafe fn CDefnTypeComp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49bd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CDefnTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDefnTypeComp_QueryInterface(this: *mut CDefnTypeComp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDefnTypeComp@@UEAAKXZ
pub unsafe fn CDefnTypeComp_Release(this: *mut CDefnTypeComp) -> u32 {
    let address = crate::resolve(0x49dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GENPROJ_BINDNAME_TABLE@@QEAA@XZ
pub unsafe fn GENPROJ_BINDNAME_TABLE_GENPROJ_BINDNAME_TABLE(this: *mut GENPROJ_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x49e1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNameToTable@GENPROJ_BINDNAME_TABLE@@QEAAJIIHH@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_AddNameToTable(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32, p1: u32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x49e8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32, u32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?AddQgpbinddesc@GENPROJ_BINDNAME_TABLE@@IEAAXPEAUGENPROJ_BIND_DESC@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_AddQgpbinddesc(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x49f4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocCaches@GENPROJ_BINDNAME_TABLE@@IEAAJII@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_AllocCaches(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x49ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeCaches@GENPROJ_BINDNAME_TABLE@@IEAAXXZ
pub unsafe fn GENPROJ_BINDNAME_TABLE_FreeCaches(this: *mut GENPROJ_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x4a098);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBucketOfHlnam@GENPROJ_BINDNAME_TABLE@@IEBAII@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_GetBucketOfHlnam(this: *const GENPROJ_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x4a0e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GENPROJ_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Hlnam@GENPROJ_BIND_DESC@@QEAAIXZ
pub unsafe fn GENPROJ_BIND_DESC_Hlnam(this: *mut GENPROJ_BIND_DESC) -> u32 {
    let address = crate::resolve(0x4a11c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BIND_DESC) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfHlnam@GENPROJ_BINDNAME_TABLE@@QEBAII@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_IndexOfHlnam(this: *const GENPROJ_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x4a140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GENPROJ_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSHEAP_MGR@@PEAVNAMMGR@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_Init(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a1c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_Read(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseResources@GENPROJ_BINDNAME_TABLE@@QEAAXXZ
pub unsafe fn GENPROJ_BINDNAME_TABLE_ReleaseResources(this: *mut GENPROJ_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x4a328);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveNameFromTableOfIbucket@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_RemoveNameFromTableOfIbucket(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x4a3bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTableSize@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_SetTableSize(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x4a47c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_Write(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a614);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EDYN_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn DYN_TYPEBIND_vector_deleting_destructor(this: *mut DYN_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4a740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GDYN_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn DYN_TYPEBIND_scalar_deleting_destructor(this: *mut DYN_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4a740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@DYN_TYPEBIND@@UEAAXXZ
pub unsafe fn DYN_TYPEBIND_AddRef(this: *mut DYN_TYPEBIND) -> () {
    let address = crate::resolve(0x4a7b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@VAR_DEFN@@QEBAGXZ
pub unsafe fn VAR_DEFN_GetImplTypeFlags(this: *const VAR_DEFN) -> u16 {
    let address = crate::resolve(0x4aee4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const VAR_DEFN) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@DYN_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z
pub unsafe fn DYN_TYPEBIND_GetTypeInfo(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4af20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HdefnOfIndex@DYN_BINDNAME_TABLE@@QEBAII@Z
pub unsafe fn DYN_BINDNAME_TABLE_HdefnOfIndex(this: *const DYN_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x4af54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexFirstOfHlnam@DYN_BINDNAME_TABLE@@QEBAII@Z
pub unsafe fn DYN_BINDNAME_TABLE_IndexFirstOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x4af80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexNextOfHlnam@DYN_BINDNAME_TABLE@@QEBAIII@Z
pub unsafe fn DYN_BINDNAME_TABLE_IndexNextOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x4afb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryProtocol@DYN_TYPEBIND@@UEAAPEAXPEBG@Z
pub unsafe fn DYN_TYPEBIND_QueryProtocol(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4aff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEBIND_Read(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b03c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@DYN_TYPEBIND@@UEAAXXZ
pub unsafe fn DYN_TYPEBIND_Release(this: *mut DYN_TYPEBIND) -> () {
    let address = crate::resolve(0x4b1d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEBIND_Write(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b1e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadSz@STREAM@@QEAAJPEAPEAG@Z
pub unsafe fn STREAM_ReadSz(this: *mut STREAM, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STREAM, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@TYPE_DATA@@QEAAJIPEAUtagFUNCDESC@@PEAI@Z
pub unsafe fn TYPE_DATA_AddFuncDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b438);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@TYPE_DATA@@QEAAJIK@Z
pub unsafe fn TYPE_DATA_AddImplType(this: *mut TYPE_DATA, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4ba3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@TYPE_DATA@@QEAAJIPEAUtagVARDESC@@PEAI@Z
pub unsafe fn TYPE_DATA_AddVarDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4bb28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocConstValOfVariant@TYPE_DATA@@AEAAJPEAUtagVARIANT@@I@Z
pub unsafe fn TYPE_DATA_AllocConstValOfVariant(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x4be6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocTypeDefnOfTypeDesc@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@IPEAGHPEAH@Z
pub unsafe fn TYPE_DATA_AllocTypeDefnOfTypeDesc(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocTypeDescOfTypeDefn@TYPE_DATA@@QEAAJIHPEAUtagTYPEDESC@@@Z
pub unsafe fn TYPE_DATA_AllocTypeDescOfTypeDefn(this: *mut TYPE_DATA, p0: u32, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c5e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CArgsOpt@FUNC_TYPE_DEFN@@QEBAHXZ
pub unsafe fn FUNC_TYPE_DEFN_CArgsOpt(this: *const FUNC_TYPE_DEFN) -> i32 {
    let address = crate::resolve(0x4c88c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_TYPE_DEFN) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EquivTypeDefnsIgnoreByRef@@YAJPEAVTYPE_DATA@@HG0HGGPEAHH@Z
pub unsafe fn EquivTypeDefnsIgnoreByRef(p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: i32, p5: u16, p6: u16, p7: *mut ::core::ffi::c_void, p8: i32) -> i32 {
    let address = crate::resolve(0x4c8b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, i32, u16, u16, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@TYPE_DATA@@QEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn TYPE_DATA_GetDocumentation(this: *mut TYPE_DATA, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ca70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDynTypeBindOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAVDYN_TYPEBIND@@PEAI@Z
pub unsafe fn TYPE_DATA_GetDynTypeBindOfHvdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4cc10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEncodedHelpContext@TYPE_DATA@@QEAAJKPEAG@Z
pub unsafe fn TYPE_DATA_GetEncodedHelpContext(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ccf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDefnForDoc@TYPE_DATA@@QEAAII@Z
pub unsafe fn TYPE_DATA_GetFuncDefnForDoc(this: *mut TYPE_DATA, p0: u32) -> u32 {
    let address = crate::resolve(0x4cd90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn TYPE_DATA_GetFuncDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ce74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDescOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn TYPE_DATA_GetFuncDescOfHfdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ced8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@TYPE_DATA@@QEAAJJPEAPEAGIPEAI@Z
pub unsafe fn TYPE_DATA_GetNames(this: *mut TYPE_DATA, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d194);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@TYPE_DATA@@QEAAJIPEAK@Z
pub unsafe fn TYPE_DATA_GetRefTypeOfImplType(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d398);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUITypeInfo@@PEAI@Z
pub unsafe fn TYPE_DATA_GetTypeInfoOfHvdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d428);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn TYPE_DATA_GetVarDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d590);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDescOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn TYPE_DATA_GetVarDescOfHvdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d5f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HchunkConstMbrVal@MBR_VAR_DEFN@@QEBAIXZ
pub unsafe fn MBR_VAR_DEFN_HchunkConstMbrVal(this: *const MBR_VAR_DEFN) -> u32 {
    let address = crate::resolve(0x4da30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const MBR_VAR_DEFN) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?HchunkOfString@TYPE_DATA@@AEAAJPEADPEAI@Z
pub unsafe fn TYPE_DATA_HchunkOfString(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4da64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HfdefnNextOfHlnam@TYPE_DATA@@QEAAIIIPEAW4tagINVOKEKIND@@@Z
pub unsafe fn TYPE_DATA_HfdefnNextOfHlnam(this: *mut TYPE_DATA, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4dac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HfdefnOfIndex@TYPE_DATA@@QEAAJIPEAI@Z
pub unsafe fn TYPE_DATA_HfdefnOfIndex(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4db00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HmvdefnOfIndex@TYPE_DATA@@AEAAII@Z
pub unsafe fn TYPE_DATA_HmvdefnOfIndex(this: *mut TYPE_DATA, p0: u32) -> u32 {
    let address = crate::resolve(0x4db38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HvdefnOfHlnam@TYPE_DATA@@QEAAII@Z
pub unsafe fn TYPE_DATA_HvdefnOfHlnam(this: *mut TYPE_DATA, p0: u32) -> u32 {
    let address = crate::resolve(0x4db58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsSub@FUNC_DEFN@@QEBAHXZ
pub unsafe fn FUNC_DEFN_IsSub(this: *const FUNC_DEFN) -> i32 {
    let address = crate::resolve(0x4db8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_DEFN) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?PbConstVal@@YAPEAEPEAVTYPE_DATA@@PEAVVAR_DEFN@@@Z
pub unsafe fn PbConstVal(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4dbc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QtdefnOfHvdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z
pub unsafe fn TYPE_DATA_QtdefnOfHvdefn(this: *const TYPE_DATA, p0: u32, p1: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4dc0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const TYPE_DATA, u32, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNamesOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAGI@Z
pub unsafe fn TYPE_DATA_SetFuncAndParamNamesOfHfdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x4dc44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@TYPE_DATA@@QEAAJIPEAD@Z
pub unsafe fn TYPE_DATA_SetFuncDocString(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ddd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@TYPE_DATA@@QEAAJIK@Z
pub unsafe fn TYPE_DATA_SetFuncHelpContext(this: *mut TYPE_DATA, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4de40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDefnAlias@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn TYPE_DATA_SetTypeDefnAlias(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4dea8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@TYPE_DATA@@QEAAJIPEAD@Z
pub unsafe fn TYPE_DATA_SetVarDocString(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4defc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@TYPE_DATA@@QEAAJIK@Z
pub unsafe fn TYPE_DATA_SetVarHelpContext(this: *mut TYPE_DATA, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4df68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@TYPE_DATA@@QEAAJIPEAD@Z
pub unsafe fn TYPE_DATA_SetVarName(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4dfd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?StringOfHchunk@TYPE_DATA@@QEAAJIPEAPEAD@Z
pub unsafe fn TYPE_DATA_StringOfHchunk(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e08c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UHelpContextOfEncoding@TYPE_DATA@@QEAAKG@Z
pub unsafe fn TYPE_DATA_UHelpContextOfEncoding(this: *mut TYPE_DATA, p0: u16) -> u32 {
    let address = crate::resolve(0x4e108);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u16) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateADocString@TYPE_DATA@@QEAAJPEAVDOCSTR_MGR@@IPEAI@Z
pub unsafe fn TYPE_DATA_UpdateADocString(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e148);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateDocStrings@TYPE_DATA@@QEAAJXZ
pub unsafe fn TYPE_DATA_UpdateDocStrings(this: *mut TYPE_DATA) -> i32 {
    let address = crate::resolve(0x4e1dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1IMPMGR@@QEAA@XZ
pub unsafe fn IMPMGR_IMPMGR(this: *mut IMPMGR) -> () {
    let address = crate::resolve(0x4e5b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckRemainingDep@IMPMGR@@QEAAJPEAW4DEPEND_KIND@@@Z
pub unsafe fn IMPMGR_CheckRemainingDep(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e654);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHimptypeIfExists@IMPMGR@@QEAAIPEAUITypeInfo@@@Z
pub unsafe fn IMPMGR_GetHimptypeIfExists(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4e908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HimptypeAlloc@IMPMGR@@AEAAJPEAG@Z
pub unsafe fn IMPMGR_HimptypeAlloc(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e9a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HimptypeNext@IMPMGR@@QEBAII@Z
pub unsafe fn IMPMGR_HimptypeNext(this: *const IMPMGR, p0: u32) -> u32 {
    let address = crate::resolve(0x4eacc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const IMPMGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@IMPMGR@@QEAAJPEAVSHEAP_MGR@@PEAVBLK_DESC@@1PEAVDYN_TYPEROOT@@@Z
pub unsafe fn IMPMGR_Init(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4eaec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?NewEntry@IMPMGR@@AEAAJPEAPEAVUB_IMPTYPE@@PEAG@Z
pub unsafe fn IMPMGR_NewEntry(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4eb90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@IMPMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn IMPMGR_Read(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ebf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterDeclRefDep@IMPMGR@@QEAAJPEAUITypeInfo@@@Z
pub unsafe fn IMPMGR_RegisterDeclRefDep(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ed84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleasePtinfo@IMPMGR@@AEAAXI@Z
pub unsafe fn IMPMGR_ReleasePtinfo(this: *mut IMPMGR, p0: u32) -> () {
    let address = crate::resolve(0x4edf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveInternalRefs@IMPMGR@@QEAAXXZ
pub unsafe fn IMPMGR_RemoveInternalRefs(this: *mut IMPMGR) -> () {
    let address = crate::resolve(0x4ee8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPtinfo@IMPMGR@@AEAAJIPEAUITypeInfo@@H@Z
pub unsafe fn IMPMGR_SetPtinfo(this: *mut IMPMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x4eee8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@IMPMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn IMPMGR_Write(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f01c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteLayoutEntries@IMPMGR@@QEAAJPEAVSTREAM@@H@Z
pub unsafe fn IMPMGR_WriteLayoutEntries(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x4f174);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryProtocol@DEFN_TYPEBIND@@UEAAPEAXPEBG@Z
pub unsafe fn DEFN_TYPEBIND_QueryProtocol(this: *mut DEFN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4f220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DYN_TYPEMEMBERS@@QEAA@XZ
pub unsafe fn DYN_TYPEMEMBERS_DYN_TYPEMEMBERS() -> () {
    let address = crate::resolve(0x4f280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DYN_TYPEMEMBERS@@IEAA@XZ
pub unsafe fn DYN_TYPEMEMBERS_DYN_TYPEMEMBERS_2(this: *mut DYN_TYPEMEMBERS) -> () {
    let address = crate::resolve(0x4f390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1PROPERTY_NODE@@QEAA@XZ
pub unsafe fn PROPERTY_NODE_PROPERTY_NODE(this: *mut PROPERTY_NODE) -> () {
    let address = crate::resolve(0x4f3c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut PROPERTY_NODE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@DYN_TYPEMEMBERS@@UEAAXXZ
pub unsafe fn DYN_TYPEMEMBERS_AddRef(this: *mut DYN_TYPEMEMBERS) -> () {
    let address = crate::resolve(0x4f400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocHmembers@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_AllocHmembers(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x4f478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildBindNameTable@DYN_TYPEMEMBERS@@QEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_BuildBindNameTable(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x4f7bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildNameCache@DYN_TYPEMEMBERS@@QEAAJI@Z
pub unsafe fn DYN_TYPEMEMBERS_BuildNameCache(this: *mut DYN_TYPEMEMBERS, p0: u32) -> i32 {
    let address = crate::resolve(0x4f8ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?GenerateOverrides@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_GenerateOverrides(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x4fb4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSize@DYN_TYPEMEMBERS@@UEAAIXZ
pub unsafe fn DYN_TYPEMEMBERS_GetSize(this: *mut DYN_TYPEMEMBERS) -> u32 {
    let address = crate::resolve(0x4fc10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSizeAlignmentOfHtdefnUdt@DYN_TYPEMEMBERS@@QEAAJIPEAI0@Z
pub unsafe fn DYN_TYPEMEMBERS_GetSizeAlignmentOfHtdefnUdt(this: *mut DYN_TYPEMEMBERS, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@DYN_TYPEMEMBERS@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
pub unsafe fn DYN_TYPEMEMBERS_Init(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5010c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsHresultSub@FUNC_DEFN@@QEBAHXZ
pub unsafe fn FUNC_DEFN_IsHresultSub(this: *const FUNC_DEFN) -> i32 {
    let address = crate::resolve(0x501f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_DEFN) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Layout@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_Layout(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x50238);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayoutMembers@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_LayoutMembers(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x50500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeLaidOut@DYN_TYPEMEMBERS@@UEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_MakeLaidOut(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x507f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PnodeOfHlnam@PROPERTY_NODE@@QEAAPEAU1@I@Z
pub unsafe fn PROPERTY_NODE_PnodeOfHlnam(this: *mut PROPERTY_NODE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5084c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut PROPERTY_NODE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEMEMBERS_Read(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5086c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@DYN_TYPEMEMBERS@@UEAAXXZ
pub unsafe fn DYN_TYPEMEMBERS_Release(this: *mut DYN_TYPEMEMBERS) -> () {
    let address = crate::resolve(0x508f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateBinderOptimization@DYN_TYPEMEMBERS@@IEAAJIIH@Z
pub unsafe fn DYN_TYPEMEMBERS_UpdateBinderOptimization(this: *mut DYN_TYPEMEMBERS, p0: u32, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x50908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, u32, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateNameCacheOfBaseClass@DYN_TYPEMEMBERS@@IEAAJPEAUITypeInfo@@I@Z
pub unsafe fn DYN_TYPEMEMBERS_UpdateNameCacheOfBaseClass(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x50aac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VerifyProperties@@YAJPEAVDYN_TYPEROOT@@PEAUPROPERTY_NODE@@@Z
pub unsafe fn VerifyProperties(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEMEMBERS_Write(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51598);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1TYPE_DATA@@QEAA@XZ
pub unsafe fn TYPE_DATA_TYPE_DATA(this: *mut TYPE_DATA) -> () {
    let address = crate::resolve(0x51624);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocArrayDescriptor@TYPE_DATA@@AEAAJIPEAG@Z
pub unsafe fn TYPE_DATA_AllocArrayDescriptor(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51654);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z
pub unsafe fn TYPE_DATA_AllocFuncDefn(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x516e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocMbrVarDefn@TYPE_DATA@@AEAAJPEAGI@Z
pub unsafe fn TYPE_DATA_AllocMbrVarDefn(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x51778);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocTypeDefn@TYPE_DATA@@AEAAJIQEAW4TYPEDESCKIND@@PEAG@Z
pub unsafe fn TYPE_DATA_AllocTypeDefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x517f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocVardefnPredeclared@TYPE_DATA@@QEAAJXZ
pub unsafe fn TYPE_DATA_AllocVardefnPredeclared(this: *mut TYPE_DATA) -> i32 {
    let address = crate::resolve(0x51878);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocVirtualFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z
pub unsafe fn TYPE_DATA_AllocVirtualFuncDefn(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x51a48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AppendMbrVarDefn@TYPE_DATA@@AEAAXI@Z
pub unsafe fn TYPE_DATA_AppendMbrVarDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x51aec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DefnSize@TYPE_DEFN@@QEAAIXZ
pub unsafe fn TYPE_DEFN_DefnSize(this: *mut TYPE_DEFN) -> u32 {
    let address = crate::resolve(0x51b6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DEFN) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeArrayDescriptor@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeArrayDescriptor(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x51bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeFuncDefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeFuncDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x51c0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeMbrVarDefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeMbrVarDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x51d90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeTypeDefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeTypeDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x51e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeTypeDefnResources@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeTypeDefnResources(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x51eb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HdefnOfHmember@TYPE_DATA@@QEAAIKPEAI@Z
pub unsafe fn TYPE_DATA_HdefnOfHmember(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x51f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HfdefnOfHmember@TYPE_DATA@@QEBAIKI@Z
pub unsafe fn TYPE_DATA_HfdefnOfHmember(this: *const TYPE_DATA, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x51fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const TYPE_DATA, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@TYPE_DATA@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
pub unsafe fn TYPE_DATA_Init(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn TYPE_DATA_Read(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x520d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseDllentrydefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_ReleaseDllentrydefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x52350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SizeofConstVal@TYPE_DATA@@QEAAIPEAVVAR_DEFN@@I@Z
pub unsafe fn TYPE_DATA_SizeofConstVal(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x523f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn TYPE_DATA_Write(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocDllentrydefn@ENTRYMGR@@AEAAJPEAIIH@Z
pub unsafe fn ENTRYMGR_AllocDllentrydefn(this: *mut ENTRYMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x52754);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, *mut ::core::ffi::c_void, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DllEntryNameOfHchunk@ENTRYMGR@@QEAAJIPEADI@Z
pub unsafe fn ENTRYMGR_DllEntryNameOfHchunk(this: *mut ENTRYMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x527e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAddressOfDllentry@ENTRYMGR@@QEAAJIPEAPEAX@Z
pub unsafe fn ENTRYMGR_GetAddressOfDllentry(this: *mut ENTRYMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52834);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn ENTRYMGR_Read(this: *mut ENTRYMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52a5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn ENTRYMGR_Write(this: *mut ENTRYMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@GEN_DTINFO@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn GEN_DTINFO_GetIDsOfNames(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetInvokeArgs@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z
pub unsafe fn GEN_DTINFO_GetInvokeArgs(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: i32) -> i32 {
    let address = crate::resolve(0x53118);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@GEN_DTINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn GEN_DTINFO_Invoke(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x537f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?VariantVtOfHtdefn@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@HPEAGPEAU_GUID@@PEAPEAUIRecordInfo@@1@Z
pub unsafe fn GEN_DTINFO_VariantVtOfHtdefn(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x541d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EDYN_BINDNAME_TABLE@@UEAAPEAXI@Z
pub unsafe fn DYN_BINDNAME_TABLE_vector_deleting_destructor(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x54260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GDYN_BINDNAME_TABLE@@UEAAPEAXI@Z
pub unsafe fn DYN_BINDNAME_TABLE_scalar_deleting_destructor(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x54260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddHdefn@DYN_BINDNAME_TABLE@@QEAAXI@Z
pub unsafe fn DYN_BINDNAME_TABLE_AddHdefn(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> () {
    let address = crate::resolve(0x54294);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindIndexOfHlnam@DYN_BINDNAME_TABLE@@IEBAIII@Z
pub unsafe fn DYN_BINDNAME_TABLE_FindIndexOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x542fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBucketOfHlnam@DYN_BINDNAME_TABLE@@IEBAII@Z
pub unsafe fn DYN_BINDNAME_TABLE_GetBucketOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x54368);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_BINDNAME_TABLE_Read(this: *mut DYN_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x543a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTable@DYN_BINDNAME_TABLE@@QEAAXXZ
pub unsafe fn DYN_BINDNAME_TABLE_ReleaseTable(this: *mut DYN_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x54424);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTableSize@DYN_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn DYN_BINDNAME_TABLE_SetTableSize(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x5445c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?TraverseDefnList@DYN_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn DYN_BINDNAME_TABLE_TraverseDefnList(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x544f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_BINDNAME_TABLE_Write(this: *mut DYN_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54674);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetItemCustomData@CTypeLib2@@QEAAJKPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeLib2_GetItemCustomData(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x549f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCTypeLib2@@QEAAPEAXI@Z
pub unsafe fn CTypeLib2_scalar_deleting_destructor(this: *mut CTypeLib2, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x54c5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadInfoRefs@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadInfoRefs(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x54c88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unload@ElemInfoTable@@QEAAXXZ
pub unsafe fn ElemInfoTable_Unload(this: *mut ElemInfoTable) -> () {
    let address = crate::resolve(0x54cbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseOutParamResources@@YAJPEAUtagVARIANT@@@Z
pub unsafe fn ReleaseOutParamResources(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54d1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddChunkToFreeList@HEAP@@AEAAXKK@Z
pub unsafe fn HEAP_AddChunkToFreeList(this: *mut HEAP, p0: u32, p1: u32) -> () {
    let address = crate::resolve(0x54df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@CTypeInfo2@@UEAAJIPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_AddVarDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54f60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddressOfModuleFunc@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAUtagFuncDescr@@PEAPEAX@Z
pub unsafe fn CTypeInfo2_AddressOfModuleFunc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55298);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocVardescPredeclared@CTypeInfo2@@QEAAJPEAPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_AllocVardescPredeclared(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x555f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CTypeInfo2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeInfo2_Bind(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindHname@CTypeInfo2@@QEAAJPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeInfo2_BindHname(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u16, p4: i32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, u32, u16, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?BindHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@HPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeInfo2_BindHnameBase(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: u32, p4: u32, p5: u16, p6: i32, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55a58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32, u32, u16, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CTypeInfo2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CTypeInfo2_BindType(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55c50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CTypeInfo2@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CTypeInfo2_CreateInstance(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55c80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DefineFuncAsDllEntry@CTypeInfo2@@UEAAJIPEAG0@Z
pub unsafe fn CTypeInfo2_DefineFuncAsDllEntry(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteFuncDesc@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_DeleteFuncDesc(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x55fc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteImplType@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_DeleteImplType(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x560e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteVarDesc@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_DeleteVarDesc(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x561c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteVarDescByMemId@CTypeInfo2@@UEAAJJ@Z
pub unsafe fn CTypeInfo2_DeleteVarDescByMemId(this: *mut CTypeInfo2, p0: i32) -> i32 {
    let address = crate::resolve(0x56250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CTypeInfo2@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllCustData(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x562a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllFuncCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllFuncCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x562f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllImplTypeCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllImplTypeCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllParamCustData@CTypeInfo2@@UEAAJIIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllParamCustData(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllVarCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllVarCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x563e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetCustData(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CTypeInfo2@@UEAAJJKPEAPEAGPEAK0@Z
pub unsafe fn CTypeInfo2_GetDocumentation2(this: *mut CTypeInfo2, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetFuncCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x568a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustDataInternal@CTypeInfo2@@QEAAJIKIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetFuncCustDataInternal(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x568e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetImplTypeCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetImplTypeCustDataInternal(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetParamCustData(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CTypeInfo2@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CTypeInfo2_GetTypeComp(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFlags@CTypeInfo2@@UEAAJPEAK@Z
pub unsafe fn CTypeInfo2_GetTypeFlags(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56c00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeKind@CTypeInfo2@@UEAAJPEAW4tagTYPEKIND@@@Z
pub unsafe fn CTypeInfo2_GetTypeKind(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56c40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetVarCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetVarCustDataInternal(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemId@CTypeInfo2@@UEAAJJPEAI@Z
pub unsafe fn CTypeInfo2_GetVarIndexOfMemId(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56d60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invalidate@CTypeInfo2@@UEAAJXZ
pub unsafe fn CTypeInfo2_Invalidate(this: *mut CTypeInfo2) -> i32 {
    let address = crate::resolve(0x56de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsNameHname@CTypeInfo2@@QEAAJPEAGKKHPEAPEAUNameEntry@@PEAJ@Z
pub unsafe fn CTypeInfo2_IsNameHname(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: i32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56e14);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, u32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAlignment@CTypeInfo2@@UEAAJG@Z
pub unsafe fn CTypeInfo2_SetAlignment(this: *mut CTypeInfo2, p0: u16) -> i32 {
    let address = crate::resolve(0x57000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@CTypeInfo2@@UEAAJPEAG@Z
pub unsafe fn CTypeInfo2_SetDocString(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x570a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetFuncCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetFuncDocString(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetFuncHelpContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x57350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpStringContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetFuncHelpStringContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x57450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@CTypeInfo2@@UEAAJK@Z
pub unsafe fn CTypeInfo2_SetHelpContext(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x57550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpStringContext@CTypeInfo2@@UEAAJK@Z
pub unsafe fn CTypeInfo2_SetHelpStringContext(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x575c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetImplTypeCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetName@CTypeInfo2@@UEAAJPEAG@Z
pub unsafe fn CTypeInfo2_SetName(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetParamCustData(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDescAlias@CTypeInfo2@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn CTypeInfo2_SetTypeDescAlias(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetVarCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetVarDocString(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57af0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetVarHelpContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x57bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpStringContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetVarHelpStringContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x57c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetVarName(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57d50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CTypeLib2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeLib2_Bind(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CTypeLib2_BindType(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x583d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteTypeInfo@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_DeleteTypeInfo(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x584d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindAllNamesSlowly@CTypeLib2@@QEAAJPEAGKKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn CTypeLib2_FindAllNamesSlowly(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58688);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn CTypeLib2_FindName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CTypeLib2@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeLib2_GetAllCustData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeLib2_GetCustData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58b10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CTypeLib2@@UEAAJHKPEAPEAGPEAK0@Z
pub unsafe fn CTypeLib2_GetDocumentation2(this: *mut CTypeLib2, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2Helper@CTypeLib2@@QEAAJKKKKPEAPEAGPEAK0@Z
pub unsafe fn CTypeLib2_GetDocumentation2Helper(this: *mut CTypeLib2, p0: u32, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58c04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHelpFile@CTypeLib2@@QEAAJKPEAPEAG@Z
pub unsafe fn CTypeLib2_GetHelpFile(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibStatistics@CTypeLib2@@UEAAJPEAK0@Z
pub unsafe fn CTypeLib2_GetLibStatistics(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x591d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CTypeLib2@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CTypeLib2_GetTypeComp(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseDesc@@YAXPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn ReleaseDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59238);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAFileName@CTypeLib2@@QEAAJPEAGI@Z
pub unsafe fn CTypeLib2_SetAFileName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x59294);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpFileName@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetHelpFileName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpStringDll@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetHelpStringDll(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLibFlags@CTypeLib2@@UEAAJI@Z
pub unsafe fn CTypeLib2_SetLibFlags(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x593a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateNameBindingInfo@CTypeLib2@@QEAAXKPEAUNameEntry@@@Z
pub unsafe fn CTypeLib2_UpdateNameBindingInfo(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x593c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPtlibStdole2@CTypeLib2@@QEAAJPEAPEAUITypeLib@@@Z
pub unsafe fn CTypeLib2_GetPtlibStdole2(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5947c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrAIfExistsWithHashVal@CTypeLib2@@QEAAKPEADKPEAI@Z
pub unsafe fn CTypeLib2_HnameOfStrAIfExistsWithHashVal(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5950c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrWIfExists@CTypeLib2@@QEAAJPEAGKPEAK@Z
pub unsafe fn CTypeLib2_HnameOfStrWIfExists(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x595b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDescr@ElemInfoTable@@QEAAJIPEAK@Z
pub unsafe fn ElemInfoTable_AddVarDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x596c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AdjustElemDescrs@ElemInfoTable@@QEAAXKIH@Z
pub unsafe fn ElemInfoTable_AdjustElemDescrs(this: *mut ElemInfoTable, p0: u32, p1: u32, p2: i32) -> () {
    let address = crate::resolve(0x59748);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteAllNames@ElemInfoTable@@QEAAXPEAVCTypeLib2@@@Z
pub unsafe fn ElemInfoTable_DeleteAllNames(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x598cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteElemDescr@ElemInfoTable@@QEAAXPEAVCTypeLib2@@I@Z
pub unsafe fn ElemInfoTable_DeleteElemDescr(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x59954);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteFuncDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z
pub unsafe fn ElemInfoTable_DeleteFuncDescr(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x59a1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteVarDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z
pub unsafe fn ElemInfoTable_DeleteVarDescr(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x59aa8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ExpandFuncDescr@ElemInfoTable@@QEAAJKPEAPEAUtagFuncDescr@@@Z
pub unsafe fn ElemInfoTable_ExpandFuncDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59aec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ExpandVarDescr@ElemInfoTable@@QEAAJKPEAPEAUtagVarDescr@@@Z
pub unsafe fn ElemInfoTable_ExpandVarDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59c98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemid@ElemInfoTable@@QEAAJJPEAI@Z
pub unsafe fn ElemInfoTable_GetVarIndexOfMemid(this: *mut ElemInfoTable, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59d78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBstr@@YAJAEAPEAG0PEAUtagVARIANT@@@Z
pub unsafe fn GetBstr(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5aa8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Div128By96@@YAKPEAK0@Z
pub unsafe fn Div128By96(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5f9d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FullDiv64By32@@YAKPEA_KK@Z
pub unsafe fn FullDiv64By32(p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x5fbd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SearchScale@@YAHKKH@Z
pub unsafe fn SearchScale(p0: u32, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x5fc64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?BRECORD_GetCbRec@@YAXPEAKPEAE0@Z
pub unsafe fn BRECORD_GetCbRec(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x60d08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?nls_number_to_bstr@@YAJKKPEAGPEAPEAGH@Z
pub unsafe fn nls_number_to_bstr(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x65fd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocInvokeArgs@CDispTypeInfo@@AEAAJIPEAPEAUtagINVOKEARGS@@@Z
pub unsafe fn CDispTypeInfo_AllocInvokeArgs(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x682bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CDispTypeInfo@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn CDispTypeInfo_GetDocumentation(this: *mut CDispTypeInfo, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x68450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn CDispTypeInfo_GetFuncDesc(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x684c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CDispTypeInfo@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn CDispTypeInfo_GetIDsOfNames(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x68660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetInvokeArgs@CDispTypeInfo@@AEAAJPEAUtagMETHODDATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagINVOKEARGS@@PEAI@Z
pub unsafe fn CDispTypeInfo_GetInvokeArgs(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x687a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CDispTypeInfo@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn CDispTypeInfo_GetNames(this: *mut CDispTypeInfo, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x689f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CDispTypeInfo@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CDispTypeInfo_GetRefTypeInfo(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x68af0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CDispTypeInfo@@UEAAJIPEAK@Z
pub unsafe fn CDispTypeInfo_GetRefTypeOfImplType(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x68b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CDispTypeInfo@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn CDispTypeInfo_GetTypeAttr(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x68b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CDispTypeInfo@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CDispTypeInfo_Invoke(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x68c30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?PmdataOfDispid@CDispTypeInfo@@AEAAJJGPEAPEAUtagMETHODDATA@@@Z
pub unsafe fn CDispTypeInfo_PmdataOfDispid(this: *mut CDispTypeInfo, p0: i32, p1: u16, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x68eac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CDispTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDispTypeInfo_QueryInterface(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x68ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDispTypeInfo@@UEAAKXZ
pub unsafe fn CDispTypeInfo_Release(this: *mut CDispTypeInfo) -> u32 {
    let address = crate::resolve(0x68f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@CDispTypeInfo@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn CDispTypeInfo_ReleaseFuncDesc(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x68f80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseInvokeArgs@CDispTypeInfo@@AEAAXPEAUtagINVOKEARGS@@@Z
pub unsafe fn CDispTypeInfo_ReleaseInvokeArgs(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x68fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@CDispTypeInfo@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn CDispTypeInfo_ReleaseTypeAttr(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x69040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?StrICmp@CDispTypeInfo@@QEAAHPEAGH0H@Z
pub unsafe fn CDispTypeInfo_StrICmp(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x69054);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStdDisp@@UEAAKXZ
pub unsafe fn CStdDisp_AddRef(this: *mut CStdDisp) -> u32 {
    let address = crate::resolve(0x69130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStdDisp@@SAJPEAUIUnknown@@PEAXPEAUITypeInfo@@PEAPEAU2@@Z
pub unsafe fn CStdDisp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69154);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z
pub unsafe fn CStdDisp_GetIDsOfNames(this: *mut CStdDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CStdDisp@@UEAAJIKPEAPEAUITypeInfo@@@Z
pub unsafe fn CStdDisp_GetTypeInfo(this: *mut CStdDisp, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CStdDisp@@UEAAJPEAI@Z
pub unsafe fn CStdDisp_GetTypeInfoCount(this: *mut CStdDisp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x692e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStdDisp@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CStdDisp_Invoke(this: *mut CStdDisp, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: u16, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, i32, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStdDispUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStdDispUnkImpl_QueryInterface(this: *mut CStdDispUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDispUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStdDisp@@UEAAKXZ
pub unsafe fn CStdDisp_Release(this: *mut CStdDisp) -> u32 {
    let address = crate::resolve(0x69410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStdDispUnkImpl@@UEAAKXZ
pub unsafe fn CStdDispUnkImpl_Release(this: *mut CStdDispUnkImpl) -> u32 {
    let address = crate::resolve(0x69440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDispUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@COleAutomationPSFactory@@SAPEAUIPSFactoryBuffer@@XZ
pub unsafe fn COleAutomationPSFactory_Create() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x69588);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxy@COleAutomationPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z
pub unsafe fn COleAutomationPSFactory_CreateProxy(this: *mut COleAutomationPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x695c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStub@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn COleAutomationPSFactory_CreateStub(this: *mut COleAutomationPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn COleAutomationPSFactory_QueryInterface(this: *mut COleAutomationPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69af0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@COleAutomationPSFactory@@UEAAKXZ
pub unsafe fn COleAutomationPSFactory_Release(this: *mut COleAutomationPSFactory) -> u32 {
    let address = crate::resolve(0x69b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ActualSize@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAKPEAG@Z
pub unsafe fn CRecordInfo_ActualSize(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6aa30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CopyTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAVCRecordInfo@@1H@Z
pub unsafe fn CopyTypeDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x6b218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CStubRecordInfoCF@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfoCF_CreateInstance(this: *mut CStubRecordInfoCF, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b4b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DispUDT@@YAHPEAUITypeInfo@@@Z
pub unsafe fn DispUDT(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b4dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FieldCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK1@Z
pub unsafe fn CRecordInfo_FieldCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Free@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_Free(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6ba00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetField@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_GetField(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6bab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFieldNames@CRecordInfo@@UEAAJPEAKPEAPEAG@Z
pub unsafe fn CRecordInfo_GetFieldNames(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6bb50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFieldNoCopy@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@PEAPEAX@Z
pub unsafe fn CRecordInfo_GetFieldNoCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6bc60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetName@CRecordInfo@@UEAAJPEAPEAG@Z
pub unsafe fn CRecordInfo_GetName(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6bd10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRpcTypeMarshal@@YAJPEAUITypeInfo@@PEAPEAUITypeMarshal@@@Z
pub unsafe fn GetRpcTypeMarshal(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6bd5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CRecordInfo@@UEAAJPEAPEAUITypeInfo@@@Z
pub unsafe fn CRecordInfo_GetTypeInfo(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6be10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?GrowByChunk@?$LinearCookieSegManager@$0BN@@@AEAAHXZ
pub unsafe fn LinearCookieSegManager_29_GrowByChunk(this: *mut LinearCookieSegManager_29) -> i32 {
    let address = crate::resolve(0x6be58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?GrowByOne@?$LinearCookieSegManager@$0BN@@@AEAAHXZ
pub unsafe fn LinearCookieSegManager_29_GrowByOne(this: *mut LinearCookieSegManager_29) -> i32 {
    let address = crate::resolve(0x6bf24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfField@CRecordInfo@@UEAAJPEBGPEAK@Z
pub unsafe fn CRecordInfo_IndexOfField(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6bf90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMatchingType@CRecordInfo@@UEAAHPEAUIRecordInfo@@@Z
pub unsafe fn CRecordInfo_IsMatchingType(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsTrusted@CRecordInfo@@SAHPEAUIRecordInfo@@@Z
pub unsafe fn CRecordInfo_IsTrusted(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c1dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_MakeVar(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAPEAUtagSAFEARRAY@@PEAXKPEAUtagVARIANT@@PEAPEAX@Z
pub unsafe fn CRecordInfo_MakeVarNoCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c930);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?Marshal@CRecordInfo@@UEAAJPEAXK0KPEAEPEAK@Z
pub unsafe fn CRecordInfo_Marshal(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6cdc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?MarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z
pub unsafe fn CRecordInfo_MarshalInterface(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let address = crate::resolve(0x6ceb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?PutField@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_PutField(this: *mut CRecordInfo, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6cff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?PutFieldNoCopy@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_PutFieldNoCopy(this: *mut CRecordInfo, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6d0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfo_QueryInterface(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6d150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordCreate@CRecordInfo@@UEAAPEAXXZ
pub unsafe fn CRecordInfo_RecordCreate(this: *mut CRecordInfo) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6d1b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordCreateCopy@CRecordInfo@@UEAAJPEAXPEAPEAX@Z
pub unsafe fn CRecordInfo_RecordCreateCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6d200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordDestroy@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_RecordDestroy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6d340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordInit@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_RecordInit(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6d380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Remove@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z
pub unsafe fn HashTable_Remove(this: *mut HashTable, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6d3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HashTable, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RemoveInd@@YAXPEAUtagVARIANT@@@Z
pub unsafe fn RemoveInd(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6d470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Size@CRecordInfo@@UEAAJPEAXK0PEAK@Z
pub unsafe fn CRecordInfo_Size(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6d580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVar(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6d650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVarNoCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6dd60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVarNoCopyRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVarNoCopyRef(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVarRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVarRef(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e2a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Unmarshal@CRecordInfo@@UEAAJPEAXKKPEAEPEAK@Z
pub unsafe fn CRecordInfo_Unmarshal(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?UnmarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfo_UnmarshalInterface(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VtTdescToVar@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z
pub unsafe fn VtTdescToVar(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e818);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayReleaseData@@YAXPEAX_NK@Z
pub unsafe fn SafeArrayReleaseData(p0: *mut ::core::ffi::c_void, p1: bool, p2: u32) -> () {
    let address = crate::resolve(0x6f964);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DuplicateString@@YAPEAGPEAG@Z
pub unsafe fn DuplicateString(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x71394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUserInfo@@YAXPEAPEAD@Z
pub unsafe fn GetUserInfo(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7140c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?IntOfString@@YAJKPEAGPEAH1@Z
pub unsafe fn IntOfString(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x71574);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIntOverflow@@YAHHH@Z
pub unsafe fn IsIntOverflow(p0: i32, p1: i32) -> i32 {
    let address = crate::resolve(0x72144);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsPrefix@@YAIPEBGI0PEBUtagDATEINFO@@@Z
pub unsafe fn IsPrefix(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x72170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsSameUser@@YAHPEAD0@Z
pub unsafe fn IsSameUser(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x724f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ResizeExtraPool@@YAJPEAUtagDATEINFO@@H@Z
pub unsafe fn ResizeExtraPool(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x7295c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FormatVarToNum@@YAJPEAUtagVARIANT@@0K@Z
pub unsafe fn FormatVarToNum(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x74634);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMediumDateFormat@@YAXAEAPEAEK@Z
pub unsafe fn GetMediumDateFormat(p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x7481c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNlsFormat@@YAXKAEAPEAEK@Z
pub unsafe fn GetNlsFormat(p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> () {
    let address = crate::resolve(0x74908);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ParseFormatString@@YAJPEAGHPEAEHHHK@Z
pub unsafe fn ParseFormatString(p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32, p4: i32, p5: i32, p6: u32) -> i32 {
    let address = crate::resolve(0x74ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32, i32, i32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?TokenizeNumericFormat@@YAJPEAEHHHHHHI@Z
pub unsafe fn TokenizeNumericFormat(p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: u32) -> i32 {
    let address = crate::resolve(0x758bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32, i32, i32, i32, i32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidDate@@YAJN@Z
pub unsafe fn IsValidDate(p0: f64) -> i32 {
    let address = crate::resolve(0x78668);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f64) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProxUniv@@QEAA@XZ
pub unsafe fn CProxUniv_CProxUniv(this: *mut CProxUniv) -> () {
    let address = crate::resolve(0x78690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCProxUniv@@QEAAPEAXI@Z
pub unsafe fn CProxUniv_scalar_deleting_destructor(this: *mut CProxUniv, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x78760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCStreamOnBuffer@@QEAAPEAXI@Z
pub unsafe fn CStreamOnBuffer_scalar_deleting_destructor(this: *mut CStreamOnBuffer, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7878c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CacheFuncDescs@CProxUniv@@QEAAJPEAUITypeInfo@@@Z
pub unsafe fn CProxUniv_CacheFuncDescs(this: *mut CProxUniv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x787b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CanWeRemoteIt@@YAJPEAUITypeInfo@@PEAPEAU1@PEAGPEAH@Z
pub unsafe fn CanWeRemoteIt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78980);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPriv@CProxUniv@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CProxUniv_CPriv_Connect(this: *mut CProxUniv_CPriv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubUniv@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubUniv_Connect(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubUniv@@UEAAKXZ
pub unsafe fn CStubUniv_CountRefs(this: *mut CStubUniv) -> u32 {
    let address = crate::resolve(0x78c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAU2@@Z
pub unsafe fn CProxUniv_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78c7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubUniv_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x78e44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPriv@CProxUniv@@UEAAXXZ
pub unsafe fn CProxUniv_CPriv_Disconnect(this: *mut CProxUniv_CPriv) -> () {
    let address = crate::resolve(0x78f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubUniv@@UEAAXXZ
pub unsafe fn CStubUniv_Disconnect(this: *mut CStubUniv) -> () {
    let address = crate::resolve(0x78f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DispatchMethod@CStubUniv@@QEAAJH@Z
pub unsafe fn CStubUniv_DispatchMethod(this: *mut CStubUniv, p0: i32) -> i32 {
    let address = crate::resolve(0x78fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVtableSize@CVtableSizeCache@@SAJAEBU_GUID@@PEAK@Z
pub unsafe fn CVtableSizeCache_GetVtableSize(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79454);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubUniv_Invoke(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubUniv@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubUniv_IsIIDSupported(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x797d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Lookup@CVtableSizeCache@@CAPEAUVtableSize@1@AEBU_GUID@@PEAH@Z
pub unsafe fn CVtableSizeCache_Lookup(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x797fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?PSInit@CProxUniv@@QEAAJXZ
pub unsafe fn CProxUniv_PSInit(this: *mut CProxUniv) -> i32 {
    let address = crate::resolve(0x7988c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PSInit@CStubUniv@@QEAAJXZ
pub unsafe fn CStubUniv_PSInit(this: *mut CStubUniv) -> i32 {
    let address = crate::resolve(0x79a38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPriv@CProxUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CProxUniv_CPriv_QueryInterface(this: *mut CProxUniv_CPriv, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubUniv_QueryInterface(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79c10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPriv@CProxUniv@@UEAAKXZ
pub unsafe fn CProxUniv_CPriv_Release(this: *mut CProxUniv_CPriv) -> u32 {
    let address = crate::resolve(0x79cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubUniv@@UEAAKXZ
pub unsafe fn CStubUniv_Release(this: *mut CStubUniv) -> u32 {
    let address = crate::resolve(0x79cf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalBuffer@CPriv@CProxUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z
pub unsafe fn CProxUniv_CPriv_ReleaseMarshalBuffer(this: *mut CProxUniv_CPriv, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79d50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalBuffer@CProxUniv@@QEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z
pub unsafe fn CProxUniv_ReleaseMarshalBuffer(this: *mut CProxUniv, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79d60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalBuffer@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z
pub unsafe fn CStubUniv_ReleaseMarshalBuffer(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79ed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?TryInvokeCall@@YAJPEAVCProxUniv@@PEAUIStream@@J@Z
pub unsafe fn TryInvokeCall(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x7a158);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VarVtOfIface@@YAJPEAUITypeInfo@@PEAUtagTYPEATTR@@PEAGPEAU_GUID@@@Z
pub unsafe fn VarVtOfIface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a1b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VarVtOfTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z
pub unsafe fn VarVtOfTypeDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a1f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VarVtOfUDT@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z
pub unsafe fn VarVtOfUDT(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a3cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?BRECORD_ValidateBuffer@@YAXPEAKPEAEIH@Z
pub unsafe fn BRECORD_ValidateBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: i32) -> () {
    let address = crate::resolve(0x7ad94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_RetrieveRecordSize@@YAIPEAKAEAVSafeBuffer@@H@Z
pub unsafe fn SafeArray_RetrieveRecordSize(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> u32 {
    let address = crate::resolve(0x7af9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPDDispImpl@@QEAA@XZ
pub unsafe fn CPDDispImpl_CPDDispImpl(this: *mut CPDDispImpl) -> () {
    let address = crate::resolve(0x7b100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPDProxImpl@@QEAA@XZ
pub unsafe fn CPDProxImpl_CPDProxImpl(this: *mut CPDProxImpl) -> () {
    let address = crate::resolve(0x7b13c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProxDisp@@AEAA@XZ
pub unsafe fn CProxDisp_CProxDisp(this: *mut CProxDisp) -> () {
    let address = crate::resolve(0x7b18c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxDisp) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPDDispImpl@@UEAAKXZ
pub unsafe fn CPDDispImpl_AddRef(this: *mut CPDDispImpl) -> u32 {
    let address = crate::resolve(0x7b1c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPDProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPDProxImpl_Connect(this: *mut CPDProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b1f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxDisp@@SAPEAUIUnknown@@PEAU2@AEBU_GUID@@@Z
pub unsafe fn CProxDisp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7b250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPDProxImpl@@UEAAXXZ
pub unsafe fn CPDProxImpl_Disconnect(this: *mut CPDProxImpl) -> () {
    let address = crate::resolve(0x7b2e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z
pub unsafe fn CPDDispImpl_GetIDsOfNames(this: *mut CPDDispImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CPDDispImpl@@UEAAJIKPEAPEAUITypeInfo@@@Z
pub unsafe fn CPDDispImpl_GetTypeInfo(this: *mut CPDDispImpl, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CPDDispImpl@@UEAAJPEAI@Z
pub unsafe fn CPDDispImpl_GetTypeInfoCount(this: *mut CPDDispImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b3c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CPDDispImpl@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CPDDispImpl_Invoke(this: *mut CPDDispImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: u16, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b3e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, i32, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPDDispImpl_QueryInterface(this: *mut CPDDispImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c0b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPDProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPDProxImpl_QueryInterface(this: *mut CPDProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPDUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPDUnkImpl_QueryInterface(this: *mut CPDUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPDDispImpl@@UEAAKXZ
pub unsafe fn CPDDispImpl_Release(this: *mut CPDDispImpl) -> u32 {
    let address = crate::resolve(0x7c1e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPDProxImpl@@UEAAKXZ
pub unsafe fn CPDProxImpl_Release(this: *mut CPDProxImpl) -> u32 {
    let address = crate::resolve(0x7c210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPDUnkImpl@@UEAAKXZ
pub unsafe fn CPDUnkImpl_Release(this: *mut CPDUnkImpl) -> u32 {
    let address = crate::resolve(0x7c230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CPDDispImpl@@UEAAJXZ
pub unsafe fn CPDDispImpl_SysKind(this: *mut CPDDispImpl) -> i32 {
    let address = crate::resolve(0x7c280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPEVProxImpl@@QEAA@XZ
pub unsafe fn CPEVProxImpl_CPEVProxImpl(this: *mut CPEVProxImpl) -> () {
    let address = crate::resolve(0x7c3a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPEVEnumVARIANTImpl@@UEAAKXZ
pub unsafe fn CPEVEnumVARIANTImpl_AddRef(this: *mut CPEVEnumVARIANTImpl) -> u32 {
    let address = crate::resolve(0x7c3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSupErrSupImpl@@UEAAKXZ
pub unsafe fn CPSupErrSupImpl_AddRef(this: *mut CPSupErrSupImpl) -> u32 {
    let address = crate::resolve(0x7c3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTITypeInfoImpl@@UEAAKXZ
pub unsafe fn CPTITypeInfoImpl_AddRef(this: *mut CPTITypeInfoImpl) -> u32 {
    let address = crate::resolve(0x7c3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Clone@CPEVEnumVARIANTImpl@@UEAAJPEAPEAUIEnumVARIANT@@@Z
pub unsafe fn CPEVEnumVARIANTImpl_Clone(this: *mut CPEVEnumVARIANTImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPEVProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPEVProxImpl_Connect(this: *mut CPEVProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPSupErrProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPSupErrProxImpl_Connect(this: *mut CPSupErrProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPTIProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPTIProxImpl_Connect(this: *mut CPTIProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxEnumVARIANT@@SAPEAUIUnknown@@PEAU2@@Z
pub unsafe fn CProxEnumVARIANT_Create(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7c584);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPEVProxImpl@@UEAAXXZ
pub unsafe fn CPEVProxImpl_Disconnect(this: *mut CPEVProxImpl) -> () {
    let address = crate::resolve(0x7c5f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPSupErrProxImpl@@UEAAXXZ
pub unsafe fn CPSupErrProxImpl_Disconnect(this: *mut CPSupErrProxImpl) -> () {
    let address = crate::resolve(0x7c5f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPTIProxImpl@@UEAAXXZ
pub unsafe fn CPTIProxImpl_Disconnect(this: *mut CPTIProxImpl) -> () {
    let address = crate::resolve(0x7c5f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Next@CPEVEnumVARIANTImpl@@UEAAJKPEAUtagVARIANT@@PEAK@Z
pub unsafe fn CPEVEnumVARIANTImpl_Next(this: *mut CPEVEnumVARIANTImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPEVEnumVARIANTImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPEVEnumVARIANTImpl_QueryInterface(this: *mut CPEVEnumVARIANTImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSupErrSupImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSupErrSupImpl_QueryInterface(this: *mut CPSupErrSupImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTITypeInfoImpl_QueryInterface(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPEVProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPEVProxImpl_QueryInterface(this: *mut CPEVProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c8d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPEVUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPEVUnkImpl_QueryInterface(this: *mut CPEVUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c8f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPEVEnumVARIANTImpl@@UEAAKXZ
pub unsafe fn CPEVEnumVARIANTImpl_Release(this: *mut CPEVEnumVARIANTImpl) -> u32 {
    let address = crate::resolve(0x7c9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSupErrSupImpl@@UEAAKXZ
pub unsafe fn CPSupErrSupImpl_Release(this: *mut CPSupErrSupImpl) -> u32 {
    let address = crate::resolve(0x7c9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTITypeInfoImpl@@UEAAKXZ
pub unsafe fn CPTITypeInfoImpl_Release(this: *mut CPTITypeInfoImpl) -> u32 {
    let address = crate::resolve(0x7c9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPEVProxImpl@@UEAAKXZ
pub unsafe fn CPEVProxImpl_Release(this: *mut CPEVProxImpl) -> u32 {
    let address = crate::resolve(0x7c9e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPEVUnkImpl@@UEAAKXZ
pub unsafe fn CPEVUnkImpl_Release(this: *mut CPEVUnkImpl) -> u32 {
    let address = crate::resolve(0x7ca00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Reset@CPEVEnumVARIANTImpl@@UEAAJXZ
pub unsafe fn CPEVEnumVARIANTImpl_Reset(this: *mut CPEVEnumVARIANTImpl) -> i32 {
    let address = crate::resolve(0x7ca50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Skip@CPEVEnumVARIANTImpl@@UEAAJK@Z
pub unsafe fn CPEVEnumVARIANTImpl_Skip(this: *mut CPEVEnumVARIANTImpl, p0: u32) -> i32 {
    let address = crate::resolve(0x7cb30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPTIProxImpl@@QEAA@XZ
pub unsafe fn CPTIProxImpl_CPTIProxImpl(this: *mut CPTIProxImpl) -> () {
    let address = crate::resolve(0x7cc3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxTypeInfo@@SAPEAUIUnknown@@PEAU2@H@Z
pub unsafe fn CProxTypeInfo_Create(p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7cc7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CPTITypeInfoImpl@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTITypeInfoImpl_CreateInstance(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7cd00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseDanglingParamDesc@@YAXPEAUtagPARAMDESC@@@Z
pub unsafe fn DoReleaseDanglingParamDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7ce64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseDanglingTypeDesc@@YAXPEAUtagTYPEDESC@@@Z
pub unsafe fn DoReleaseDanglingTypeDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7ce9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseFuncDesc@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn DoReleaseFuncDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7cf34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseVarDesc@@YAXPEAUtagVARDESC@@@Z
pub unsafe fn DoReleaseVarDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7cfc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CPTITypeInfoImpl@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllCustData(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllFuncCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllFuncCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllImplTypeCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllImplTypeCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d3e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllParamCustData@CPTITypeInfoImpl@@UEAAJIIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllParamCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllVarCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllVarCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn CPTITypeInfoImpl_GetContainingTypeLib(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d4e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetCustData(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustDataProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@KPEAUtagCUSTDATA@@@Z
pub unsafe fn GetCustDataProxy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d6d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CPTITypeInfoImpl@@UEAAJJKPEAPEAGPEAK0@Z
pub unsafe fn CPTITypeInfoImpl_GetDocumentation2(this: *mut CPTITypeInfoImpl, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7dc70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CPTITypeInfoImpl@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn CPTITypeInfoImpl_GetDocumentation(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7dcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentationX@CPTITypeInfoImpl@@EEAAJJPEAPEAG0PEAK0KK@Z
pub unsafe fn CPTITypeInfoImpl_GetDocumentationX(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let address = crate::resolve(0x7dcf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetFuncCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e0d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_GetFuncDesc(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetImplTypeCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e4e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CPTITypeInfoImpl@@UEAAJIPEAH@Z
pub unsafe fn CPTITypeInfoImpl_GetImplTypeFlags(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CPTITypeInfoImpl@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn CPTITypeInfoImpl_GetNames(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e6d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParamCustData@CPTITypeInfoImpl@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetParamCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e9c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CPTITypeInfoImpl@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CPTITypeInfoImpl_GetRefTypeInfo(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ea30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CPTITypeInfoImpl@@UEAAJIPEAK@Z
pub unsafe fn CPTITypeInfoImpl_GetRefTypeOfImplType(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7eb90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CPTITypeInfoImpl@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeAttr(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ed20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeComp(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7eef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFlags@CPTITypeInfoImpl@@UEAAJPEAK@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeFlags(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeKind@CPTITypeInfoImpl@@UEAAJPEAW4tagTYPEKIND@@@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeKind(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetVarCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_GetVarDesc(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemId@CPTITypeInfoImpl@@UEAAJJPEAI@Z
pub unsafe fn CPTITypeInfoImpl_GetVarIndexOfMemId(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVariantProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@K1PEAUtagVARIANT@@@Z
pub unsafe fn GetVariantProxy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f6d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTIProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTIProxImpl_QueryInterface(this: *mut CPTIProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7fba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTIUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTIUnkImpl_QueryInterface(this: *mut CPTIUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7fbc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTIProxImpl@@UEAAKXZ
pub unsafe fn CPTIProxImpl_Release(this: *mut CPTIProxImpl) -> u32 {
    let address = crate::resolve(0x7fcb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTIUnkImpl@@UEAAKXZ
pub unsafe fn CPTIUnkImpl_Release(this: *mut CPTIUnkImpl) -> u32 {
    let address = crate::resolve(0x7fcd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@CPTITypeInfoImpl@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_ReleaseFuncDesc(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7fd20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@CPTITypeInfoImpl@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn CPTITypeInfoImpl_ReleaseTypeAttr(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7fd30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@CPTITypeInfoImpl@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_ReleaseVarDesc(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7fd40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPTLibProxImpl@@QEAA@XZ
pub unsafe fn CPTLibProxImpl_CPTLibProxImpl(this: *mut CPTLibProxImpl) -> () {
    let address = crate::resolve(0x80464);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTCompTypeCompImpl@@UEAAKXZ
pub unsafe fn CPTCompTypeCompImpl_AddRef(this: *mut CPTCompTypeCompImpl) -> u32 {
    let address = crate::resolve(0x804b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTLibTypeLibImpl@@UEAAKXZ
pub unsafe fn CPTLibTypeLibImpl_AddRef(this: *mut CPTLibTypeLibImpl) -> u32 {
    let address = crate::resolve(0x804b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPTLibProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPTLibProxImpl_Connect(this: *mut CPTLibProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x804e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxTypeLib@@SAPEAUIUnknown@@PEAU2@H@Z
pub unsafe fn CProxTypeLib_Create(p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x80540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPTCompProxImpl@@UEAAXXZ
pub unsafe fn CPTCompProxImpl_Disconnect(this: *mut CPTCompProxImpl) -> () {
    let address = crate::resolve(0x805c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPTLibProxImpl@@UEAAXXZ
pub unsafe fn CPTLibProxImpl_Disconnect(this: *mut CPTLibProxImpl) -> () {
    let address = crate::resolve(0x805c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DoGetTypeInfoCount@CPTLibTypeLibImpl@@QEAAJPEAI@Z
pub unsafe fn CPTLibTypeLibImpl_DoGetTypeInfoCount(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80604);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn CPTLibTypeLibImpl_FindName(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CPTLibTypeLibImpl@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetAllCustData(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80af0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetCustData(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CPTLibTypeLibImpl@@UEAAJHKPEAPEAGPEAK0@Z
pub unsafe fn CPTLibTypeLibImpl_GetDocumentation2(this: *mut CPTLibTypeLibImpl, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80b90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CPTLibTypeLibImpl@@UEAAJHPEAPEAG0PEAK0@Z
pub unsafe fn CPTLibTypeLibImpl_GetDocumentation(this: *mut CPTLibTypeLibImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentationX@CPTLibTypeLibImpl@@EEAAJHPEAPEAG0PEAK0KK@Z
pub unsafe fn CPTLibTypeLibImpl_GetDocumentationX(this: *mut CPTLibTypeLibImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let address = crate::resolve(0x80c10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@CPTLibTypeLibImpl@@UEAAJPEAPEAUtagTLIBATTR@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetLibAttr(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibStatistics@CPTLibTypeLibImpl@@UEAAJPEAK0@Z
pub unsafe fn CPTLibTypeLibImpl_GetLibStatistics(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CPTLibTypeLibImpl@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeComp(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CPTLibTypeLibImpl@@UEAAJIPEAPEAUITypeInfo@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfo(this: *mut CPTLibTypeLibImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CPTLibTypeLibImpl@@UEAAIXZ
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfoCount(this: *mut CPTLibTypeLibImpl) -> u32 {
    let address = crate::resolve(0x815c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfoOfGuid(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x815f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@CPTLibTypeLibImpl@@UEAAJIPEAW4tagTYPEKIND@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfoType(this: *mut CPTLibTypeLibImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAH@Z
pub unsafe fn CPTLibTypeLibImpl_IsName(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x818e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTLibProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTLibProxImpl_QueryInterface(this: *mut CPTLibProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81b20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTCompTypeCompImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTCompTypeCompImpl_QueryInterface(this: *mut CPTCompTypeCompImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTLibTypeLibImpl_QueryInterface(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTLibUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTLibUnkImpl_QueryInterface(this: *mut CPTLibUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81b70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReadLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z
pub unsafe fn ReadLibAttr(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81c48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTLibProxImpl@@UEAAKXZ
pub unsafe fn CPTLibProxImpl_Release(this: *mut CPTLibProxImpl) -> u32 {
    let address = crate::resolve(0x81dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTCompTypeCompImpl@@UEAAKXZ
pub unsafe fn CPTCompTypeCompImpl_Release(this: *mut CPTCompTypeCompImpl) -> u32 {
    let address = crate::resolve(0x81df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTLibTypeLibImpl@@UEAAKXZ
pub unsafe fn CPTLibTypeLibImpl_Release(this: *mut CPTLibTypeLibImpl) -> u32 {
    let address = crate::resolve(0x81df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTLibUnkImpl@@UEAAKXZ
pub unsafe fn CPTLibUnkImpl_Release(this: *mut CPTLibUnkImpl) -> u32 {
    let address = crate::resolve(0x81e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTLibAttr@CPTLibTypeLibImpl@@UEAAXPEAUtagTLIBATTR@@@Z
pub unsafe fn CPTLibTypeLibImpl_ReleaseTLibAttr(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x81e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CPTLibTypeLibImpl@@QEAAJXZ
pub unsafe fn CPTLibTypeLibImpl_SysKind(this: *mut CPTLibTypeLibImpl) -> i32 {
    let address = crate::resolve(0x81e98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?WriteLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z
pub unsafe fn WriteLibAttr(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81ff8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPTCompProxImpl@@QEAA@XZ
pub unsafe fn CPTCompProxImpl_CPTCompProxImpl(this: *mut CPTCompProxImpl) -> () {
    let address = crate::resolve(0x8212c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CPTCompTypeCompImpl@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CPTCompTypeCompImpl_Bind(this: *mut CPTCompTypeCompImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CPTCompTypeCompImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CPTCompTypeCompImpl_BindType(this: *mut CPTCompTypeCompImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x824c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPTCompProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPTCompProxImpl_Connect(this: *mut CPTCompProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x826d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxTypeComp@@SAPEAUIUnknown@@PEAU2@@Z
pub unsafe fn CProxTypeComp_Create(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x82730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTCompProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTCompProxImpl_QueryInterface(this: *mut CPTCompProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x827a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTCompUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTCompUnkImpl_QueryInterface(this: *mut CPTCompUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x827c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTCompProxImpl@@UEAAKXZ
pub unsafe fn CPTCompProxImpl_Release(this: *mut CPTCompProxImpl) -> u32 {
    let address = crate::resolve(0x82870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTCompUnkImpl@@UEAAKXZ
pub unsafe fn CPTCompUnkImpl_Release(this: *mut CPTCompUnkImpl) -> u32 {
    let address = crate::resolve(0x82890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CPTCompTypeCompImpl@@QEAAJXZ
pub unsafe fn CPTCompTypeCompImpl_SysKind(this: *mut CPTCompTypeCompImpl) -> i32 {
    let address = crate::resolve(0x828dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPSupErrProxImpl@@QEAA@XZ
pub unsafe fn CPSupErrProxImpl_CPSupErrProxImpl(this: *mut CPSupErrProxImpl) -> () {
    let address = crate::resolve(0x82a3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxSupportErrorInfo@@SAPEAUIUnknown@@PEAU2@@Z
pub unsafe fn CProxSupportErrorInfo_Create(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x82a7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InterfaceSupportsErrorInfo@CPSupErrSupImpl@@UEAAJAEBU_GUID@@@Z
pub unsafe fn CPSupErrSupImpl_InterfaceSupportsErrorInfo(this: *mut CPSupErrSupImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82af0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSupErrProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSupErrProxImpl_QueryInterface(this: *mut CPSupErrProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82c40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSupErrUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSupErrUnkImpl_QueryInterface(this: *mut CPSupErrUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSupErrProxImpl@@UEAAKXZ
pub unsafe fn CPSupErrProxImpl_Release(this: *mut CPSupErrProxImpl) -> u32 {
    let address = crate::resolve(0x82d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSupErrUnkImpl@@UEAAKXZ
pub unsafe fn CPSupErrUnkImpl_Release(this: *mut CPSupErrUnkImpl) -> u32 {
    let address = crate::resolve(0x82d40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubDisp@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubDisp_Connect(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82d90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubDisp@@UEAAKXZ
pub unsafe fn CStubDisp_CountRefs(this: *mut CStubDisp) -> u32 {
    let address = crate::resolve(0x82e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubEnumVARIANT@@UEAAKXZ
pub unsafe fn CStubEnumVARIANT_CountRefs(this: *mut CStubEnumVARIANT) -> u32 {
    let address = crate::resolve(0x82e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubSupportErrorInfo@@UEAAKXZ
pub unsafe fn CStubSupportErrorInfo_CountRefs(this: *mut CStubSupportErrorInfo) -> u32 {
    let address = crate::resolve(0x82e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubTypeComp@@UEAAKXZ
pub unsafe fn CStubTypeComp_CountRefs(this: *mut CStubTypeComp) -> u32 {
    let address = crate::resolve(0x82e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubTypeInfo@@UEAAKXZ
pub unsafe fn CStubTypeInfo_CountRefs(this: *mut CStubTypeInfo) -> u32 {
    let address = crate::resolve(0x82e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubTypeLib@@UEAAKXZ
pub unsafe fn CStubTypeLib_CountRefs(this: *mut CStubTypeLib) -> u32 {
    let address = crate::resolve(0x82e00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubDisp@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubDisp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82e1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubDisp@@UEAAXXZ
pub unsafe fn CStubDisp_Disconnect(this: *mut CStubDisp) -> () {
    let address = crate::resolve(0x82eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubEnumVARIANT@@UEAAXXZ
pub unsafe fn CStubEnumVARIANT_Disconnect(this: *mut CStubEnumVARIANT) -> () {
    let address = crate::resolve(0x82eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubSupportErrorInfo@@UEAAXXZ
pub unsafe fn CStubSupportErrorInfo_Disconnect(this: *mut CStubSupportErrorInfo) -> () {
    let address = crate::resolve(0x82eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubTypeComp@@UEAAXXZ
pub unsafe fn CStubTypeComp_Disconnect(this: *mut CStubTypeComp) -> () {
    let address = crate::resolve(0x82eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubTypeInfo@@UEAAXXZ
pub unsafe fn CStubTypeInfo_Disconnect(this: *mut CStubTypeInfo) -> () {
    let address = crate::resolve(0x82eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubTypeLib@@UEAAXXZ
pub unsafe fn CStubTypeLib_Disconnect(this: *mut CStubTypeLib) -> () {
    let address = crate::resolve(0x82eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubDisp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubDisp_Invoke(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubDisp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubDisp_IsIIDSupported(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x83070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubDisp_QueryInterface(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x830b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubEnumVARIANT@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubEnumVARIANT_QueryInterface(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x830b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubSupportErrorInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubSupportErrorInfo_QueryInterface(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x830b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubTypeComp_QueryInterface(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x830b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubTypeInfo_QueryInterface(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x830b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubTypeLib@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubTypeLib_QueryInterface(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x830b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubDisp@@UEAAKXZ
pub unsafe fn CStubDisp_Release(this: *mut CStubDisp) -> u32 {
    let address = crate::resolve(0x83110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubGetIDsOfNames@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubGetIDsOfNames(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubGetTypeInfo@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubGetTypeInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubGetTypeInfoCount@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubGetTypeInfoCount(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubInvoke@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubInvoke(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8381c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubEnumVARIANT@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubEnumVARIANT_Connect(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubEnumVARIANT@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubEnumVARIANT_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83e0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubEnumVARIANT@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubEnumVARIANT_Invoke(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x84280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubEnumVARIANT@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubEnumVARIANT_IsIIDSupported(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x84370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubEnumVARIANT@@UEAAKXZ
pub unsafe fn CStubEnumVARIANT_Release(this: *mut CStubEnumVARIANT) -> u32 {
    let address = crate::resolve(0x843b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubTypeInfo@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubTypeInfo_Connect(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x84400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubTypeInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z
pub unsafe fn CStubTypeInfo_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x84490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_CreateInstance(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x84510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetContainingTypeLib(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x8463c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x84724);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustDataStub@CStubTypeInfo@@QEAAJK@Z
pub unsafe fn CStubTypeInfo_GetCustDataStub(this: *mut CStubTypeInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x84854);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDllEntry@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetDllEntry(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x84b6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CStubTypeInfo@@QEAAJK@Z
pub unsafe fn CStubTypeInfo_GetDocumentation(this: *mut CStubTypeInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x84d7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetFuncCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x85084);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetFuncDesc(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x851f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncIndexOfMemId@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetFuncIndexOfMemId(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x85364);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetImplTypeCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x8548c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetImplTypeFlags(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x855fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetNames(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x856e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParamCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetParamCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x85938);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetRefTypeInfo(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x85af0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetRefTypeOfImplType(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x85bf4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeAttr(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x85ccc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeComp(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x85dfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFlags@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeFlags(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x85eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeKind@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeKind(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x85f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetVarCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x85fd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetVarDesc(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x86148);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemId@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetVarIndexOfMemId(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x862b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubTypeInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubTypeInfo_Invoke(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x863a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubTypeInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubTypeInfo_IsIIDSupported(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x86640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubTypeInfo@@UEAAKXZ
pub unsafe fn CStubTypeInfo_Release(this: *mut CStubTypeInfo) -> u32 {
    let address = crate::resolve(0x866a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubTypeLib@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubTypeLib_Connect(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x866f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubTypeLib@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z
pub unsafe fn CStubTypeLib_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x86780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_FindName(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x86804);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetAllCustData(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x86ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetCustData(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x86c08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CStubTypeLib@@QEAAJK@Z
pub unsafe fn CStubTypeLib_GetDocumentation(this: *mut CStubTypeLib, p0: u32) -> i32 {
    let address = crate::resolve(0x86d38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetLibAttr(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x87090);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibStatistics@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetLibStatistics(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x87144);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeComp(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x87218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfo(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x872d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfoCount(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x873c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfoOfGuid(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x87428);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfoType(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x87544);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubTypeLib@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubTypeLib_Invoke(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x87630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubTypeLib@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubTypeLib_IsIIDSupported(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x877d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_IsName(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x87824);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubTypeLib@@UEAAKXZ
pub unsafe fn CStubTypeLib_Release(this: *mut CStubTypeLib) -> u32 {
    let address = crate::resolve(0x87970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CStubTypeComp@@QEAAJXZ
pub unsafe fn CStubTypeComp_SysKind(this: *mut CStubTypeComp) -> i32 {
    let address = crate::resolve(0x879c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_SysKind(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x879c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CStubTypeComp@@QEAAJXZ
pub unsafe fn CStubTypeComp_Bind(this: *mut CStubTypeComp) -> i32 {
    let address = crate::resolve(0x87a6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CStubTypeComp@@QEAAJXZ
pub unsafe fn CStubTypeComp_BindType(this: *mut CStubTypeComp) -> i32 {
    let address = crate::resolve(0x87d1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubTypeComp@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubTypeComp_Connect(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x87e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubTypeComp@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubTypeComp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x87ecc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubTypeComp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubTypeComp_Invoke(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x87f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubTypeComp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubTypeComp_IsIIDSupported(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x88010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubTypeComp@@UEAAKXZ
pub unsafe fn CStubTypeComp_Release(this: *mut CStubTypeComp) -> u32 {
    let address = crate::resolve(0x88050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubSupportErrorInfo@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubSupportErrorInfo_Connect(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x880a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubSupportErrorInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubSupportErrorInfo_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8810c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubSupportErrorInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubSupportErrorInfo_Invoke(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x88280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubSupportErrorInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubSupportErrorInfo_IsIIDSupported(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x88330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubSupportErrorInfo@@UEAAKXZ
pub unsafe fn CStubSupportErrorInfo_Release(this: *mut CStubSupportErrorInfo) -> u32 {
    let address = crate::resolve(0x88370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UITypeInfo@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ITypeInfo_ComPtr_struct_ITypeInfo(this: *mut Microsoft_WRL_ComPtr_struct_ITypeInfo) -> () {
    let address = crate::resolve(0x889b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ITypeInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECDispStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CDispStubWrapper_vector_deleting_destructor(this: *mut CDispStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x88a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCDispStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CDispStubWrapper_scalar_deleting_destructor(this: *mut CDispStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x88a20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubWrapper@@UEAAKXZ
pub unsafe fn CStubWrapper_CountRefs(this: *mut CStubWrapper) -> u32 {
    let address = crate::resolve(0x88a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z
pub unsafe fn CStubWrapper_DebugServerQueryInterface(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x88b00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z
pub unsafe fn CStubWrapper_DebugServerRelease(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x88b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CDispStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CDispStubWrapper_Invoke(this: *mut CDispStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x88b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubWrapper_IsIIDSupported(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x88dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CDispWrapper@CDispStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDispStubWrapper_CDispWrapper_QueryInterface(this: *mut CDispStubWrapper_CDispWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x88e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper_CDispWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDispWrapper@CDispStubWrapper@@UEAAKXZ
pub unsafe fn CDispStubWrapper_CDispWrapper_Release(this: *mut CDispStubWrapper_CDispWrapper) -> u32 {
    let address = crate::resolve(0x88e80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper_CDispWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DispUnmarshalInterfaceAndRelease@@YAJPEAUIStream@@@Z
pub unsafe fn DispUnmarshalInterfaceAndRelease(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x99438);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Win16ScodeFromWin32Scode@@YAJJ@Z
pub unsafe fn Win16ScodeFromWin32Scode(p0: i32) -> i32 {
    let address = crate::resolve(0x9bd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Win32ScodeFromWin16Scode@@YAJJ@Z
pub unsafe fn Win32ScodeFromWin16Scode(p0: i32) -> i32 {
    let address = crate::resolve(0x9be18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CStreamOnBuffer@@QEAA@PEAUIRpcChannelBuffer@@PEAUtagRPCOLEMESSAGE@@AEBU_GUID@@K@Z
pub unsafe fn CStreamOnBuffer_CStreamOnBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> () {
    let address = crate::resolve(0x9c038);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CStreamOnBuffer@@QEAA@XZ
pub unsafe fn CStreamOnBuffer_CStreamOnBuffer_2(this: *mut CStreamOnBuffer) -> () {
    let address = crate::resolve(0x9c0dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Call@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_Call(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x9c120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStreamOnBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStreamOnBuffer_QueryInterface(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9c1f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@CStreamOnBuffer@@UEAAJPEAXKPEAK@Z
pub unsafe fn CStreamOnBuffer_Read(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9c250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStreamOnBuffer@@UEAAKXZ
pub unsafe fn CStreamOnBuffer_Release(this: *mut CStreamOnBuffer) -> u32 {
    let address = crate::resolve(0x9c2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ResetBuffer@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_ResetBuffer(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x9c330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ResizeBuffer@CStreamOnBuffer@@UEAAJK@Z
pub unsafe fn CStreamOnBuffer_ResizeBuffer(this: *mut CStreamOnBuffer, p0: u32) -> i32 {
    let address = crate::resolve(0x9c3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RewindBuffer@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_RewindBuffer(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x9c450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@CStreamOnBuffer@@UEAAJPEBXKPEAK@Z
pub unsafe fn CStreamOnBuffer_Write(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9c510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrimaryInterface@@YAJPEAUITypeInfo@@PEAPEAU1@@Z
pub unsafe fn GetPrimaryInterface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9c5c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CCritSecLock@ATL@@QEAA@XZ
pub unsafe fn ATL_CCritSecLock_CCritSecLock(this: *mut ATL_CCritSecLock) -> () {
    let address = crate::resolve(0x9cbd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CCritSecLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlThrowImpl@ATL@@YAXJ@Z
pub unsafe fn ATL_AtlThrowImpl(this: *mut ATL, p0: i32) -> () {
    let address = crate::resolve(0x9ccbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAJPEAUtagSAFEARRAY@@@Z
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_Increment(this: *mut RefCountMap_struct_tagSAFEARRAY, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9cce4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@?$RefCountMap@PEAX@@QEAAJPEAX@Z
pub unsafe fn RefCountMap_void_Increment(this: *mut RefCountMap_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9ce78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GDTINFO_CP@@SAPEAV1@XZ
pub unsafe fn GDTINFO_CP_Create() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x9d54c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?EnumConnectionPoints@GEN_CPCONTAINER@@UEAAJPEAPEAUIEnumConnectionPoints@@@Z
pub unsafe fn GEN_CPCONTAINER_EnumConnectionPoints(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9d5a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumConnections@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIEnumConnections@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_EnumConnections(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9d5c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetConnectionInterface@GEN_CONNECTIONPOINT@@UEAAJPEAU_GUID@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_GetConnectionInterface(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9d5e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetConnectionPointContainer@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIConnectionPointContainer@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_GetConnectionPointContainer(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9d600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GEN_CONNECTIONPOINT@@QEAAJPEAVGEN_CPCONTAINER@@AEBU_GUID@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_Init(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9d63c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GEN_CONNECTIONPOINT@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_CONNECTIONPOINT_QueryInterface(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9d740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_CPCONTAINER_QueryInterface(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9d7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveConnectionPoint@GEN_CPCONTAINER@@QEAAJPEAVGEN_CONNECTIONPOINT@@@Z
pub unsafe fn GEN_CPCONTAINER_RemoveConnectionPoint(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9d85c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeProxyPreCheck@@YAJPEAKPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAIPEAPEAIPEAPEAU2@5@Z
pub unsafe fn InvokeProxyPreCheck(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9e8ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeStubPostCheck@@YAJJPEAUtagDISPPARAMS@@PEAUtagEXCEPINFO@@PEAGIPEAIPEAUtagVARIANT@@@Z
pub unsafe fn InvokeStubPostCheck(p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9eac4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeStubPreCheck@@YAJPEAUtagDISPPARAMS@@PEAPEAGKPEAPEAUtagVARIANT@@PEAPEAUtagEXCEPINFO@@PEAPEAIIPEAIPEAU2@@Z
pub unsafe fn InvokeStubPreCheck(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: u32, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9ebbc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SecureFuncDesc@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn SecureFuncDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x9ed00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

