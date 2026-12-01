//! FFI bindings for `utilities`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "oleaut32", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// CFunc | PDB Internal | ABI __cdecl | ?Div96By32@@YAKPEAKK@Z
pub unsafe fn Div96By32(p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x1b38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@?$RefCountMap@PEAG@@QEAAJPEAG@Z
pub unsafe fn RefCountMap_unsigned_short_Increment(this: *mut RefCountMap_unsigned_short, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1InitOnceHolder@@QEAA@XZ
pub unsafe fn InitOnceHolder_InitOnceHolder(this: *mut InitOnceHolder) -> () {
    let address = crate::resolve(0x1ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InitOnceHolder) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Lock@CCritSecLock@ATL@@QEAAXXZ
pub unsafe fn ATL_CCritSecLock_Lock(this: *mut ATL_CCritSecLock) -> () {
    let address = crate::resolve(0x1cb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CCritSecLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BeginInitialize@InitOnceHolder@@QEAA_NPEAT_RTL_RUN_ONCE@@@Z
pub unsafe fn InitOnceHolder_BeginInitialize(this: *mut InitOnceHolder, p0: *mut ::core::ffi::c_void) -> bool {
    let address = crate::resolve(0x1ce8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InitOnceHolder, *mut ::core::ffi::c_void) -> bool = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Get@?$RefCountMap@PEAG@@QEAAHPEAG@Z
pub unsafe fn RefCountMap_unsigned_short_Get(this: *mut RefCountMap_unsigned_short, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1d5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SplitResID@@YAJPEAGPEAPEAG@Z
pub unsafe fn SplitResID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1d9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?TiperrOfOFErr@@YAJI@Z
pub unsafe fn TiperrOfOFErr(p0: u32) -> i32 {
    let address = crate::resolve(0x2080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDBCS@@YAHK@Z
pub unsafe fn IsDBCS(p0: u32) -> i32 {
    let address = crate::resolve(0x35ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ULongAdd@@YAJKKPEAK@Z
pub unsafe fn ULongAdd(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ccc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Safe_Length_Align@@YAXAEAKH@Z
pub unsafe fn Safe_Length_Align(p0: *mut ::core::ffi::c_void, p1: i32) -> () {
    let address = crate::resolve(0x3d68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ULongMult_RpcRaiseIfFailed@@YAXKKPEAK@Z
pub unsafe fn ULongMult_RpcRaiseIfFailed(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3d90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_ValidateVt@@YAXAEAVSafeBuffer@@GG@Z
pub unsafe fn SafeArray_ValidateVt(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16) -> () {
    let address = crate::resolve(0x4630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_ValidateCbElements@@YAXPEAKAEAVSafeBuffer@@IPEAIGH@Z
pub unsafe fn SafeArray_ValidateCbElements(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u16, p5: i32) -> () {
    let address = crate::resolve(0x4794);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u16, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CTypeInfo2@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn CTypeInfo2_GetIDsOfNames(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4920);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNamesHname@CTypeInfo2@@QEAAJKPEAPEAGIPEAJ@Z
pub unsafe fn CTypeInfo2_GetIDsOfNamesHname(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNamesHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@KPEAPEAGIPEAJ@Z
pub unsafe fn CTypeInfo2_GetIDsOfNamesHnameBase(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Mul@SafeBuffer@@QEAAIII@Z
pub unsafe fn SafeBuffer_Mul(this: *mut SafeBuffer, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x4e3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CTypeInfo2@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn CTypeInfo2_GetNames(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupRefdTypeLib@OLE_TYPEMGR@@QEAAPEAUITypeLib@@PEAUREFLIBATTR@@@Z
pub unsafe fn OLE_TYPEMGR_LookupRefdTypeLib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4f78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CTypeInfo2@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CTypeInfo2_QueryInterface(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CTypeInfo2@@UEAAKXZ
pub unsafe fn CTypeInfo2_AddRef(this: *mut CTypeInfo2) -> u32 {
    let address = crate::resolve(0x5160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_ValidateBuffer@@YAXPEAKPEAEPEBUtagSAFEARRAY@@H@Z
pub unsafe fn SafeArray_ValidateBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32) -> () {
    let address = crate::resolve(0x51a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBaseTypeInfo@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAPEAUITypeInfo@@PEAPEAV1@@Z
pub unsafe fn CTypeInfo2_GetBaseTypeInfo(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5468);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CTypeInfo2@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeInfo2_GetRefTypeInfo(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfInfoRef@CTypeLib2@@QEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoOfInfoRef(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5698);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNamesInternal@CTypeInfo2@@QEAAJJPEAPEAGIPEAIH@Z
pub unsafe fn CTypeInfo2_GetNamesInternal(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x5a7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrOfHname@CTypeLib2@@QEAAJKPEAPEAG@Z
pub unsafe fn CTypeLib2_BstrOfHname(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6728);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?BstrFromRgbData@@YAJPEAEKPEAPEAG@Z
pub unsafe fn BstrFromRgbData(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Variant_ValidateBuffer@@YAXPEAKPEAEH@Z
pub unsafe fn Variant_ValidateBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> () {
    let address = crate::resolve(0x7390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ??$Read@G@SafeBuffer@@QEAAGXZ
pub unsafe fn SafeBuffer_Read_unsigned_short(this: *mut SafeBuffer) -> u16 {
    let address = crate::resolve(0x77f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ??$Read@I@SafeBuffer@@QEAAIXZ
pub unsafe fn SafeBuffer_Read_unsigned_int(this: *mut SafeBuffer) -> u32 {
    let address = crate::resolve(0x7828);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@SafeBuffer@@QEAAXI@Z
pub unsafe fn SafeBuffer_Increment(this: *mut SafeBuffer, p0: u32) -> () {
    let address = crate::resolve(0x7858);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SafeBuffer, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0SafeBuffer@@QEAA@PEAKPEAE@Z
pub unsafe fn SafeBuffer_SafeBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x787c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ShieldActivated@@YAHXZ
pub unsafe fn ShieldActivated() -> i32 {
    let address = crate::resolve(0x78ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CTypeInfo2@@UEAAKXZ
pub unsafe fn CTypeInfo2_Release(this: *mut CTypeInfo2) -> u32 {
    let address = crate::resolve(0x7910);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CTypeLib2@@UEAAKXZ
pub unsafe fn CTypeLib2_Release(this: *mut CTypeLib2) -> u32 {
    let address = crate::resolve(0x7960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?TypeLibUnloaded@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@@Z
pub unsafe fn OLE_TYPEMGR_TypeLibUnloaded(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@CTypeInfo2@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn CTypeInfo2_ReleaseTypeAttr(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CTypeInfo2@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn CTypeInfo2_GetTypeAttr(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfName@ElemInfoTable@@QEAAIKI@Z
pub unsafe fn ElemInfoTable_IndexOfName(this: *mut ElemInfoTable, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x7cc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Layout@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUITypeInfo@@G@Z
pub unsafe fn ElemInfoTable_Layout(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16) -> i32 {
    let address = crate::resolve(0x7d00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfMemid@ElemInfoTable@@QEAAIJI@Z
pub unsafe fn ElemInfoTable_IndexOfMemid(this: *mut ElemInfoTable, p0: i32, p1: u32) -> u32 {
    let address = crate::resolve(0x7f90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, i32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CTypeInfo2@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn CTypeInfo2_GetDocumentation(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@CTypeInfo2@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn CTypeInfo2_ReleaseFuncDesc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x8530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CTypeInfo2@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn CTypeInfo2_GetFuncDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureLayedOut@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z
pub unsafe fn CTypeInfo2_EnsureLayedOut(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupFuncDescr@ElemInfoTable@@QEAAJIPEAK@Z
pub unsafe fn ElemInfoTable_LookupFuncDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8644);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDescInternal@CTypeInfo2@@QEAAJIPEAPEAUtagFUNCDESC@@K@Z
pub unsafe fn CTypeInfo2_GetFuncDescInternal(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x866c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CTypeInfo2@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CTypeInfo2_Invoke(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x95a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsLegalVartype@@YAJG@Z
pub unsafe fn IsLegalVartype(p0: u16) -> i32 {
    let address = crate::resolve(0xa0fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetInvokeArgs@CTypeInfo2@@QEAAJPEAUtagFuncDescr@@PEAVInfoDef@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z
pub unsafe fn CTypeInfo2_GetInvokeArgs(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: i32) -> i32 {
    let address = crate::resolve(0xa440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SysFreeStringImpl@@YAXPEAG@Z
pub unsafe fn SysFreeStringImpl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0xb238);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayDestroyData@@YAJPEAUtagSAFEARRAY@@H@Z
pub unsafe fn SafeArrayDestroyData(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0xb460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocCachedMem@APP_DATA@@QEAAPEAXK@Z
pub unsafe fn APP_DATA_AllocCachedMem(this: *mut APP_DATA, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0xdb20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut APP_DATA, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeCachedMem@APP_DATA@@QEAAXPEAXK@Z
pub unsafe fn APP_DATA_FreeCachedMem(this: *mut APP_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0xdc80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut APP_DATA, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayDestroy@@YAJPEAUtagSAFEARRAY@@H@Z
pub unsafe fn SafeArrayDestroy(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0xdda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayReleaseDescriptor@@YAXPEAUtagSAFEARRAY@@_NK@Z
pub unsafe fn SafeArrayReleaseDescriptor(p0: *mut ::core::ffi::c_void, p1: bool, p2: u32) -> () {
    let address = crate::resolve(0xe140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseResources@@YAXPEAUtagSAFEARRAY@@PEAXKGK@Z
pub unsafe fn ReleaseResources(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u16, p4: u32) -> () {
    let address = crate::resolve(0xe1d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u16, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@OLE_TYPEMGR@@SAJPEAPEAV1@@Z
pub unsafe fn OLE_TYPEMGR_Create(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xe6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_ReadHeader(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0xee78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Map32To64@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
pub unsafe fn HEAP_Map32To64(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0xef20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@ElemInfoTable@@QEAAJPEAVCTypeLib2@@H@Z
pub unsafe fn ElemInfoTable_Read(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x10180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsInfoDef@@YAHK@Z
pub unsafe fn IsInfoDef(p0: u32) -> i32 {
    let address = crate::resolve(0x106c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoOfGuid(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x109b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@PEAK@Z
pub unsafe fn CTypeLib2_LookupGuidEntry(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10a9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfInfoDef@CTypeLib2@@QEAAJKPEAPEAVCTypeInfo2@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoOfInfoDef(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10b3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocCTypeInfo2@CTypeLib2@@QEAAJPEAPEAVCTypeInfo2@@@Z
pub unsafe fn CTypeLib2_AllocCTypeInfo2(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10c7c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@CTypeLib2@@UEAAJPEAPEAUtagTLIBATTR@@@Z
pub unsafe fn CTypeLib2_GetLibAttr(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x10cf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTLibAttr@CTypeLib2@@UEAAXPEAUtagTLIBATTR@@@Z
pub unsafe fn CTypeLib2_ReleaseTLibAttr(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x10dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMalloc@@YAJPEAPEAUIMalloc@@@Z
pub unsafe fn GetMalloc(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11088);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAppData@@YAJPEAPEAUAPP_DATA@@@Z
pub unsafe fn GetAppData(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11258);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArraySize3@@YAKGKPEAUtagSAFEARRAYBOUND@@@Z
pub unsafe fn SafeArraySize3(p0: u16, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x112b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArrayElementSizeFeatures@@YAJGPEAG0PEAUIRecordInfo@@@Z
pub unsafe fn SafeArrayElementSizeFeatures(p0: u16, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x11318);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CreateFileLockBytesOnHFILE@@YAJHHKKPEAPEAXPEAPEAUILockBytes@@@Z
pub unsafe fn CreateFileLockBytesOnHFILE(p0: i32, p1: i32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x118cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, i32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CTypeLib2@@QEAA@XZ
pub unsafe fn CTypeLib2_CTypeLib2() -> () {
    let address = crate::resolve(0x11c8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitProcessData@@YAJXZ
pub unsafe fn InitProcessData() -> i32 {
    let address = crate::resolve(0x11d90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?OaGetEnv@@YAPEADPEBD@Z
pub unsafe fn OaGetEnv(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x11f74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FindTypeLib@@YAJPEBGPEAULoadInfo@@H@Z
pub unsafe fn FindTypeLib(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x12008);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ErrOpen@@YAJPEBGPEAH@Z
pub unsafe fn ErrOpen(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12114);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadTypeDescrs@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadTypeDescrs(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x121b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadNames@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadNames(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x121ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadGuids@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadGuids(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x12224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_ReadHeap(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1225c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VerifyIsExeOrTlb@@YAJPEAULoadInfo@@@Z
pub unsafe fn VerifyIsExeOrTlb(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12464);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?UninitLoadInfo@@YAXPEAULoadInfo@@@Z
pub unsafe fn UninitLoadInfo(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x126ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CTypeLib2@@QEAA@XZ
pub unsafe fn CTypeLib2_CTypeLib2_2(this: *mut CTypeLib2) -> () {
    let address = crate::resolve(0x12720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseAppData@@YAXXZ
pub unsafe fn ReleaseAppData() -> () {
    let address = crate::resolve(0x12af8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@OLE_TYPEMGR@@QEAAXXZ
pub unsafe fn OLE_TYPEMGR_Release(this: *mut OLE_TYPEMGR) -> () {
    let address = crate::resolve(0x12bc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FlushMemCache@APP_DATA@@QEAAXXZ
pub unsafe fn APP_DATA_FlushMemCache(this: *mut APP_DATA) -> () {
    let address = crate::resolve(0x12c30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut APP_DATA) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Operator | PDB Internal | ABI __cdecl | ??3@YAXPEAX@Z
pub unsafe fn operator_delete(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x12ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Unload@HEAP@@QEAAXXZ
pub unsafe fn HEAP_Unload(this: *mut HEAP) -> () {
    let address = crate::resolve(0x12cf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Destroy@CTypeInfo2@@QEAAXXZ
pub unsafe fn CTypeInfo2_Destroy(this: *mut CTypeInfo2) -> () {
    let address = crate::resolve(0x12dd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteCTypeInfo2@CTypeLib2@@QEAAXPEAVCTypeInfo2@@@Z
pub unsafe fn CTypeLib2_DeleteCTypeInfo2(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x12e64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOffsetOfResource@@YAJHPEADHPEAU_IMAGE_DOS_HEADER@@PEAJ2@Z
pub unsafe fn GetOffsetOfResource(p0: i32, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x12e9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRsrcDirEntry@@YAJHKPEAGKPEAU_IMAGE_RESOURCE_DIRECTORY_ENTRY@@@Z
pub unsafe fn GetRsrcDirEntry(p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?HrCurPos@@YAJHPEAK@Z
pub unsafe fn HrCurPos(p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1348c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1FileLockBytesMemory@@IEAA@XZ
pub unsafe fn FileLockBytesMemory_FileLockBytesMemory(this: *mut FileLockBytesMemory) -> () {
    let address = crate::resolve(0x135dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseProcessData@@YAXXZ
pub unsafe fn ReleaseProcessData() -> () {
    let address = crate::resolve(0x136e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?ProxyStubCLSIDOfInterface@@YAJAEBU_GUID@@PEAU1@@Z
pub unsafe fn ProxyStubCLSIDOfInterface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1377c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CStubWrapper@@UEAA@XZ
pub unsafe fn CStubWrapper_CStubWrapper(this: *mut CStubWrapper) -> () {
    let address = crate::resolve(0x138d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxy@CPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z
pub unsafe fn CPSFactory_CreateProxy(this: *mut CPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsAutomationCLSID@@YAHAEBU_GUID@@@Z
pub unsafe fn IsAutomationCLSID(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13db4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStub@CPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CPSFactory_CreateStub(this: *mut CPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x13ea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSFactory_QueryInterface(this: *mut CPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubWrapper@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubWrapper_Connect(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x141b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@FileLockBytesMemory@@UEAAKXZ
pub unsafe fn FileLockBytesMemory_Release(this: *mut FileLockBytesMemory) -> u32 {
    let address = crate::resolve(0x14350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubRecordInfoCF@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfoCF_QueryInterface(this: *mut CStubRecordInfoCF, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x143d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitDateInfo@@YAJH@Z
pub unsafe fn InitDateInfo(p0: i32) -> i32 {
    let address = crate::resolve(0x14400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitNumInfo@@YAJH@Z
pub unsafe fn InitNumInfo(p0: i32) -> i32 {
    let address = crate::resolve(0x14464);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CStubWrapper_vector_deleting_destructor(this: *mut CStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x144d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECUnivStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CUnivStubWrapper_vector_deleting_destructor(this: *mut CUnivStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x144d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUnivStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CStubWrapper_scalar_deleting_destructor(this: *mut CStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x144d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCUnivStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CUnivStubWrapper_scalar_deleting_destructor(this: *mut CUnivStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x144d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUnivStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfIIDFwd@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@H@Z
pub unsafe fn GetTypeInfoOfIIDFwd(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x1450c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SzLibIdOfIID@@YAJAEBU_GUID@@PEAGJ11PEAH@Z
pub unsafe fn SzLibIdOfIID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14ad8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MapIIDToFusionTypeInfo@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn MapIIDToFusionTypeInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfIID@@YAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn GetTypeInfoOfIID(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x14d78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RegOpenOtherKeyExW@@YAJPEAUHKEY__@@PEBGKKPEAPEAU1@PEAG@Z
pub unsafe fn RegOpenOtherKeyExW(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SuspendImpersonate@@YAJPEAPEAX@Z
pub unsafe fn SuspendImpersonate(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x153e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CalculateHklmOnlyClassicCOMCatalogGlobalOptionStatus@@YAJXZ
pub unsafe fn CalculateHklmOnlyClassicCOMCatalogGlobalOptionStatus() -> i32 {
    let address = crate::resolve(0x15454);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> i32 = ::core::mem::transmute(address);
    f()
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUserHiveOK@@YAJPEAXPEAH@Z
pub unsafe fn IsUserHiveOK(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15538);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUIAccessToken@@YAJPEAXPEAH@Z
pub unsafe fn IsUIAccessToken(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15628);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ResumeImpersonate@@YAXPEAX@Z
pub unsafe fn ResumeImpersonate(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x15688);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FIsLCID@@YAHPEBG@Z
pub unsafe fn FIsLCID(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x156c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubWrapper_QueryInterface(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CUnivStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CUnivStubWrapper_Invoke(this: *mut CUnivStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CUnivStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FExistsRegisteredTypelib@@YAHPEAUHKEY__@@PEBGPEAPEBG@Z
pub unsafe fn FExistsRegisteredTypelib(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15aa8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBestLcidMatch@@YAJPEAUHKEY__@@KPEAKPEAPEBG@Z
pub unsafe fn GetBestLcidMatch(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15b88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeLibPathFromRegistry@@YAJPEBGGGKHKPEAG11@Z
pub unsafe fn GetTypeLibPathFromRegistry(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: u32, p4: i32, p5: u32, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x15c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16, u32, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenTypeLibKey@@YAJPEBGGGHPEAUTLIBKEY@@PEAG2@Z
pub unsafe fn OpenTypeLibKey(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: i32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x163f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1TLIBKEY@@QEAA@XZ
pub unsafe fn TLIBKEY_TLIBKEY(this: *mut TLIBKEY) -> () {
    let address = crate::resolve(0x16724);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TLIBKEY) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CNumInfo@@QEAAKXZ
pub unsafe fn CNumInfo_Release(this: *mut CNumInfo) -> u32 {
    let address = crate::resolve(0x16e2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CNumInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CNumInfo@@QEAA@XZ
pub unsafe fn CNumInfo_CNumInfo(this: *mut CNumInfo) -> () {
    let address = crate::resolve(0x16e88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CNumInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CDateInfo@@SAJKKPEAPEAV1@PEAPEAD@Z
pub unsafe fn CDateInfo_Create(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x17050);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDateWindow@@YAJKPEAUtagDATEINFO@@K@Z
pub unsafe fn GetDateWindow(p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x171b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CDateInfo@@AEAAJKKPEAPEAD@Z
pub unsafe fn CDateInfo_Init(this: *mut CDateInfo, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1737c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDateInfo, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeGetLocaleInfoPooled@@YAJPEAUtagDATEINFO@@KPEAPEAGPEAH@Z
pub unsafe fn SafeGetLocaleInfoPooled(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x181c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeGetLocaleInfo@@YAJKKPEAGH@Z
pub unsafe fn SafeGetLocaleInfo(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x18278);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MulPower10@@YAJPEANNH@Z
pub unsafe fn MulPower10(p0: *mut ::core::ffi::c_void, p1: f64, p2: i32) -> i32 {
    let address = crate::resolve(0x19124);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, f64, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CNumInfo@@SAJKKPEAPEAV1@PEAPEAD@Z
pub unsafe fn CNumInfo_Create(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@CNumInfo@@AEAAJKKPEAPEAD@Z
pub unsafe fn CNumInfo_Init(this: *mut CNumInfo, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x19c08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CNumInfo, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ISOADIGIT@@YAHKG@Z
pub unsafe fn ISOADIGIT(p0: u32, p1: u16) -> i32 {
    let address = crate::resolve(0x1a17c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u16) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InitializeUserCalendars@@YAXXZ
pub unsafe fn InitializeUserCalendars() -> () {
    let address = crate::resolve(0x1a428);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?DpMul@@YAXAEAUDBLPREC@@0@Z
pub unsafe fn DpMul(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1a4b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNumInfo@@YAJKKPEAPEAUtagNUMINFO@@@Z
pub unsafe fn GetNumInfo(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1a658);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?fnDblPower10@@YANH@Z
pub unsafe fn fnDblPower10(p0: i32) -> f64 {
    let address = crate::resolve(0x1a8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> f64 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Decrement@?$RefCountMap@PEAG@@QEAAHPEAG@Z
pub unsafe fn RefCountMap_unsigned_short_Decrement(this: *mut RefCountMap_unsigned_short, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1aa30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocChunk2@HEAP@@AEAAJPEAKKK@Z
pub unsafe fn HEAP_AllocChunk2(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> i32 {
    let address = crate::resolve(0x1ab20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Decrement@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_Decrement(this: *mut RefCountMap_struct_tagSAFEARRAY, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ae20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayFreeData@@YAXPEAX@Z
pub unsafe fn SafeArrayFreeData(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ae60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Get@?$RefCountMap@PEAX@@QEAAHPEAX@Z
pub unsafe fn RefCountMap_void_Get(this: *mut RefCountMap_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1aed0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Decrement@?$RefCountMap@PEAX@@QEAAHPEAX@Z
pub unsafe fn RefCountMap_void_Decrement(this: *mut RefCountMap_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1af10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Get@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAHPEAUtagSAFEARRAY@@@Z
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_Get(this: *mut RefCountMap_struct_tagSAFEARRAY, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1b07c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadBytes@CTypeLib2@@QEAAJPEAXK@Z
pub unsafe fn CTypeLib2_ReadBytes(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1bfc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?MarkAllForReLayout@CTypeLib2@@AEAAXXZ
pub unsafe fn CTypeLib2_MarkAllForReLayout(this: *mut CTypeLib2) -> () {
    let address = crate::resolve(0x1c054);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$RefCountMap@PEAX@@QEAA@XZ
pub unsafe fn RefCountMap_void_RefCountMap_void() -> () {
    let address = crate::resolve(0x1c344);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAA@XZ
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_RefCountMap_struct_tagSAFEARRAY() -> () {
    let address = crate::resolve(0x1c384);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0?$RefCountMap@PEAG@@QEAA@XZ
pub unsafe fn RefCountMap_unsigned_short_RefCountMap_unsigned_short() -> () {
    let address = crate::resolve(0x1c3c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CCriticalSection@ATL@@QEAA@XZ
pub unsafe fn ATL_CCriticalSection_CCriticalSection() -> () {
    let address = crate::resolve(0x1c404);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubWrapper@@UEAAXXZ
pub unsafe fn CStubWrapper_Disconnect(this: *mut CStubWrapper) -> () {
    let address = crate::resolve(0x1c7a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_GetNtDllModuleHandle@@YAPEAUHINSTANCE__@@XZ
pub unsafe fn wil_details_GetNtDllModuleHandle() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1c86c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?EmptyTheList@InfodefOffsetsPatched@@QEAAXXZ
pub unsafe fn InfodefOffsetsPatched_EmptyTheList(this: *mut InfodefOffsetsPatched) -> () {
    let address = crate::resolve(0x1c8a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut InfodefOffsetsPatched) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubWrapper@@UEAAKXZ
pub unsafe fn CStubWrapper_Release(this: *mut CStubWrapper) -> u32 {
    let address = crate::resolve(0x1c8e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CTypeInfo2@@UEAAJIPEAK@Z
pub unsafe fn CTypeInfo2_GetRefTypeOfImplType(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ca10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeDual@CTypeInfo2@@QEAAJPEAVInfoDef@@@Z
pub unsafe fn CTypeInfo2_MakeDual(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1cce8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UICallLocalityInfo@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ICallLocalityInfo_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_ICallLocalityInfo) -> u32 {
    let address = crate::resolve(0x1d36c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ICallLocalityInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UITypeInfo@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ITypeInfo_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_ITypeInfo) -> u32 {
    let address = crate::resolve(0x1d36c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ITypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UITypeLibCatalogInternal@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ITypeLibCatalogInternal_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_ITypeLibCatalogInternal) -> u32 {
    let address = crate::resolve(0x1d36c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ITypeLibCatalogInternal) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalAddRef@CTypeInfo2@@QEAAXXZ
pub unsafe fn CTypeInfo2_InternalAddRef(this: *mut CTypeInfo2) -> () {
    let address = crate::resolve(0x1d3a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$RefCountMap@PEAG@@QEAA@XZ
pub unsafe fn RefCountMap_unsigned_short_RefCountMap_unsigned_short_2(this: *mut RefCountMap_unsigned_short) -> () {
    let address = crate::resolve(0x1d3d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_unsigned_short) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$RefCountMap@PEAX@@QEAA@XZ
pub unsafe fn RefCountMap_void_RefCountMap_void_2(this: *mut RefCountMap_void) -> () {
    let address = crate::resolve(0x1d440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAA@XZ
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_RefCountMap_struct_tagSAFEARRAY_2(this: *mut RefCountMap_struct_tagSAFEARRAY) -> () {
    let address = crate::resolve(0x1d484);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CTypeInfo2@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_GetVarDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1d7b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupVarDescr@ElemInfoTable@@QEAAJIPEAK@Z
pub unsafe fn ElemInfoTable_LookupVarDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1d948);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QtrOfHandle@HEAP@@QEBAPEAEK@Z
pub unsafe fn HEAP_QtrOfHandle(this: *const HEAP, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x1df08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const HEAP, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ExtractValueProperty@@YAJPEAUIDispatch@@KPEAUtagVARIANT@@@Z
pub unsafe fn ExtractValueProperty(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1df4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@CTypeInfo2@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_ReleaseVarDesc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1dfe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDateInfo@@QEAAKXZ
pub unsafe fn CDateInfo_Release(this: *mut CDateInfo) -> u32 {
    let address = crate::resolve(0x1e11c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDateInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GenericTypeLibOLE@@UEAAKXZ
pub unsafe fn GenericTypeLibOLE_AddRef(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x1e200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@GenericTypeLibOLE@@UEAAIXZ
pub unsafe fn GenericTypeLibOLE_GetTypeInfoCount(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x1e220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@@Z
pub unsafe fn GenericTypeLibOLE_SetGuid(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@GenericTypeLibOLE@@UEAAJK@Z
pub unsafe fn GenericTypeLibOLE_SetHelpContext(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x1e260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@GenericTypeLibOLE@@UEAAJGG@Z
pub unsafe fn GenericTypeLibOLE_SetVersion(this: *mut GenericTypeLibOLE, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x1e280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CDispTypeInfo@@UEAAKXZ
pub unsafe fn CDispTypeInfo_AddRef(this: *mut CDispTypeInfo) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@COleAutomationPSFactory@@UEAAKXZ
pub unsafe fn COleAutomationPSFactory_AddRef(this: *mut COleAutomationPSFactory) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubDisp@@UEAAKXZ
pub unsafe fn CStubDisp_AddRef(this: *mut CStubDisp) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubEnumVARIANT@@UEAAKXZ
pub unsafe fn CStubEnumVARIANT_AddRef(this: *mut CStubEnumVARIANT) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubSupportErrorInfo@@UEAAKXZ
pub unsafe fn CStubSupportErrorInfo_AddRef(this: *mut CStubSupportErrorInfo) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubTypeComp@@UEAAKXZ
pub unsafe fn CStubTypeComp_AddRef(this: *mut CStubTypeComp) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubTypeInfo@@UEAAKXZ
pub unsafe fn CStubTypeInfo_AddRef(this: *mut CStubTypeInfo) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubTypeLib@@UEAAKXZ
pub unsafe fn CStubTypeLib_AddRef(this: *mut CStubTypeLib) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubWrapper@@UEAAKXZ
pub unsafe fn CStubWrapper_AddRef(this: *mut CStubWrapper) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@FileLockBytes@@UEAAKXZ
pub unsafe fn FileLockBytes_AddRef(this: *mut FileLockBytes) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@FileLockBytesMemory@@UEAAKXZ
pub unsafe fn FileLockBytesMemory_AddRef(this: *mut FileLockBytesMemory) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GEN_CONNECTIONPOINT@@UEAAKXZ
pub unsafe fn GEN_CONNECTIONPOINT_AddRef(this: *mut GEN_CONNECTIONPOINT) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GEN_CPCONTAINER@@UEAAKXZ
pub unsafe fn GEN_CPCONTAINER_AddRef(this: *mut GEN_CPCONTAINER) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GTLibStorage@@UEAAKXZ
pub unsafe fn GTLibStorage_AddRef(this: *mut GTLibStorage) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GTLibStream@@UEAAKXZ
pub unsafe fn GTLibStream_AddRef(this: *mut GTLibStream) -> u32 {
    let address = crate::resolve(0x1e2d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Clone@GTLibStream@@UEAAJPEAPEAUIStream@@@Z
pub unsafe fn GTLibStream_Clone(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Commit@GTLibStream@@UEAAJK@Z
pub unsafe fn GTLibStream_Commit(this: *mut GTLibStream, p0: u32) -> i32 {
    let address = crate::resolve(0x1e300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CopyTo@GTLibStorage@@UEAAJKPEBU_GUID@@PEAPEAGPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_CopyTo(this: *mut GTLibStorage, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStorage@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_CreateStorage(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?DestroyElement@GTLibStorage@@UEAAJPEBG@Z
pub unsafe fn GTLibStorage_DestroyElement(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e340);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumElements@GTLibStorage@@UEAAJKPEAXKPEAPEAUIEnumSTATSTG@@@Z
pub unsafe fn GTLibStorage_EnumElements(this: *mut GTLibStorage, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?MoveElementTo@GTLibStorage@@UEAAJPEBGPEAUIStorage@@0K@Z
pub unsafe fn GTLibStorage_MoveElementTo(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x1e370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenStorage@GTLibStorage@@UEAAJPEBGPEAUIStorage@@KPEAPEAGKPEAPEAU2@@Z
pub unsafe fn GTLibStorage_OpenStorage(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?RenameElement@GTLibStorage@@UEAAJPEBG0@Z
pub unsafe fn GTLibStorage_RenameElement(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Revert@GTLibStorage@@UEAAJXZ
pub unsafe fn GTLibStorage_Revert(this: *mut GTLibStorage) -> i32 {
    let address = crate::resolve(0x1e3a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Revert@GTLibStream@@UEAAJXZ
pub unsafe fn GTLibStream_Revert(this: *mut GTLibStream) -> i32 {
    let address = crate::resolve(0x1e3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetClass@GTLibStorage@@UEAAJAEBU_GUID@@@Z
pub unsafe fn GTLibStorage_SetClass(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e3c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetElementTimes@GTLibStorage@@UEAAJPEBGPEBU_FILETIME@@11@Z
pub unsafe fn GTLibStorage_SetElementTimes(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e3e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetStateBits@GTLibStorage@@UEAAJKK@Z
pub unsafe fn GTLibStorage_SetStateBits(this: *mut GTLibStorage, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x1e400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@GTLibStorage@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn GTLibStorage_Stat(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1e410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@GTLibStream@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn GTLibStream_Stat(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1e450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Flush@FileLockBytes@@UEAAJXZ
pub unsafe fn FileLockBytes_Flush(this: *mut FileLockBytes) -> i32 {
    let address = crate::resolve(0x1e470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Flush@FileLockBytesMemory@@UEAAJXZ
pub unsafe fn FileLockBytesMemory_Flush(this: *mut FileLockBytesMemory) -> i32 {
    let address = crate::resolve(0x1e470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@FileLockBytes@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn FileLockBytes_Stat(this: *mut FileLockBytes, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1e4a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@FileLockBytesMemory@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn FileLockBytesMemory_Stat(this: *mut FileLockBytesMemory, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1e4a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@GENPROJ_TYPEBIND@@UEAAXXZ
pub unsafe fn GENPROJ_TYPEBIND_AddRef(this: *mut GENPROJ_TYPEBIND) -> () {
    let address = crate::resolve(0x1e4d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAlignment@GENPROJ_TYPEBIND@@UEAAGXZ
pub unsafe fn GENPROJ_TYPEBIND_GetAlignment(this: *mut GENPROJ_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e4f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSize@GENPROJ_TYPEBIND@@UEAAGXZ
pub unsafe fn GENPROJ_TYPEBIND_GetCbSize(this: *mut GENPROJ_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@GENPROJ_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z
pub unsafe fn GENPROJ_TYPEBIND_GetTypeInfo(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e510);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsProtocol@GENPROJ_TYPEBIND@@UEAAHXZ
pub unsafe fn GENPROJ_TYPEBIND_IsProtocol(this: *mut GENPROJ_TYPEBIND) -> i32 {
    let address = crate::resolve(0x1e530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadTextLine@DOCFILE_STREAM@@UEAAJPEADI@Z
pub unsafe fn DOCFILE_STREAM_ReadTextLine(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1e540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@STL_TYPEINFO@@UEAAJIPEAUtagFUNCDESC@@@Z
pub unsafe fn STL_TYPEINFO_AddFuncDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@STL_TYPEINFO@@UEAAJIK@Z
pub unsafe fn STL_TYPEINFO_AddImplType(this: *mut STL_TYPEINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x1e560);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddRefTypeInfo@STL_TYPEINFO@@UEAAJPEAUITypeInfo@@PEAK@Z
pub unsafe fn STL_TYPEINFO_AddRefTypeInfo(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@STL_TYPEINFO@@UEAAJIPEAUtagVARDESC@@@Z
pub unsafe fn STL_TYPEINFO_AddVarDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllDepReady@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_AllDepReady(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x1e5a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BeginDepIteration@GEN_DTINFO@@UEAAJPEAPEAUTINODE@@PEAPEAPEAU2@@Z
pub unsafe fn GEN_DTINFO_BeginDepIteration(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e5b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@STL_TYPEINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn STL_TYPEINFO_CreateInstance(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e5c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DefineFuncAsDllEntry@STL_TYPEINFO@@UEAAJIPEAG0@Z
pub unsafe fn STL_TYPEINFO_DefineFuncAsDllEntry(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e5d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EndDepIteration@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_EndDepIteration(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x1e5e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSizeVft@DYN_TYPEBIND@@UEAAGXZ
pub unsafe fn DYN_TYPEBIND_GetCbSizeVft(this: *mut DYN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@STL_TYPEINFO@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn STL_TYPEINFO_GetDocumentation(this: *mut STL_TYPEINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEmbeddedTypeInfo@GEN_DTINFO@@UEAAJPEAGPEAPEAVTYPEINFO@@@Z
pub unsafe fn GEN_DTINFO_GetEmbeddedTypeInfo(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e630);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn STL_TYPEINFO_GetFuncDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@STL_TYPEINFO@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn STL_TYPEINFO_GetIDsOfNames(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e650);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@STL_TYPEINFO@@UEAAJIPEAH@Z
pub unsafe fn STL_TYPEINFO_GetImplTypeFlags(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@STL_TYPEINFO@@UEAAJJPEAPEAG@Z
pub unsafe fn STL_TYPEINFO_GetMops(this: *mut STL_TYPEINFO, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@STL_TYPEINFO@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn STL_TYPEINFO_GetNames(this: *mut STL_TYPEINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e680);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@STL_TYPEINFO@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn STL_TYPEINFO_GetRefTypeInfo(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@STL_TYPEINFO@@UEAAJIPEAK@Z
pub unsafe fn STL_TYPEINFO_GetRefTypeOfImplType(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e6a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@STL_TYPEINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn STL_TYPEINFO_GetTypeAttr(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e6b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@STL_TYPEINFO@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn STL_TYPEINFO_GetTypeComp(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e6c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFixups@GEN_DTINFO@@UEAAJPEAPEAVTYPEFIXUPS@@@Z
pub unsafe fn GEN_DTINFO_GetTypeFixups(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e6d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@STL_TYPEINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn STL_TYPEINFO_GetVarDesc(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InitializeIteration@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_InitializeIteration(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x1e6f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayOut@STL_TYPEINFO@@UEAAJXZ
pub unsafe fn STL_TYPEINFO_LayOut(this: *mut STL_TYPEINFO) -> i32 {
    let address = crate::resolve(0x1e710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?NotReady@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_NotReady(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x1e720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepareForDestruction@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_PrepareForDestruction(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x1e750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PrepareForDestruction@STL_TYPEINFO@@UEAAXXZ
pub unsafe fn STL_TYPEINFO_PrepareForDestruction(this: *mut STL_TYPEINFO) -> () {
    let address = crate::resolve(0x1e750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@STL_TYPEINFO@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn STL_TYPEINFO_ReleaseFuncDesc(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@STL_TYPEINFO@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn STL_TYPEINFO_ReleaseTypeAttr(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@CDispTypeInfo@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn CDispTypeInfo_ReleaseVarDesc(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@STL_TYPEINFO@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn STL_TYPEINFO_ReleaseVarDesc(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1e780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAlignment@GEN_DTINFO@@UEAAJG@Z
pub unsafe fn GEN_DTINFO_SetAlignment(this: *mut GEN_DTINFO, p0: u16) -> i32 {
    let address = crate::resolve(0x1e790);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAlignment@STL_TYPEINFO@@UEAAJG@Z
pub unsafe fn STL_TYPEINFO_SetAlignment(this: *mut STL_TYPEINFO, p0: u16) -> i32 {
    let address = crate::resolve(0x1e7b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@STL_TYPEINFO@@UEAAJPEAG@Z
pub unsafe fn STL_TYPEINFO_SetDocString(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e7c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNames@STL_TYPEINFO@@UEAAJIPEAPEADI@Z
pub unsafe fn STL_TYPEINFO_SetFuncAndParamNames(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x1e7d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@STL_TYPEINFO@@UEAAJIPEAG@Z
pub unsafe fn STL_TYPEINFO_SetFuncDocString(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@STL_TYPEINFO@@UEAAJIK@Z
pub unsafe fn STL_TYPEINFO_SetFuncHelpContext(this: *mut STL_TYPEINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x1e7f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@STL_TYPEINFO@@UEAAJAEBU_GUID@@@Z
pub unsafe fn STL_TYPEINFO_SetGuid(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@STL_TYPEINFO@@UEAAJK@Z
pub unsafe fn STL_TYPEINFO_SetHelpContext(this: *mut STL_TYPEINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x1e810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeFlags@STL_TYPEINFO@@UEAAJIH@Z
pub unsafe fn STL_TYPEINFO_SetImplTypeFlags(this: *mut STL_TYPEINFO, p0: u32, p1: i32) -> i32 {
    let address = crate::resolve(0x1e820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMops@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetMops(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMops@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetMops(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetMops@STL_TYPEINFO@@UEAAJIPEAG@Z
pub unsafe fn STL_TYPEINFO_SetMops(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSchema@CTypeInfo2@@UEAAJPEAG@Z
pub unsafe fn CTypeInfo2_SetSchema(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSchema@GEN_DTINFO@@UEAAJPEAG@Z
pub unsafe fn GEN_DTINFO_SetSchema(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetSchema@STL_TYPEINFO@@UEAAJPEAG@Z
pub unsafe fn STL_TYPEINFO_SetSchema(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDescAlias@STL_TYPEINFO@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn STL_TYPEINFO_SetTypeDescAlias(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeFlags@STL_TYPEINFO@@UEAAJI@Z
pub unsafe fn STL_TYPEINFO_SetTypeFlags(this: *mut STL_TYPEINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x1e880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeIdldesc@CTypeInfo2@@UEAAJPEAUtagIDLDESC@@@Z
pub unsafe fn CTypeInfo2_SetTypeIdldesc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeIdldesc@GEN_DTINFO@@UEAAJPEAUtagIDLDESC@@@Z
pub unsafe fn GEN_DTINFO_SetTypeIdldesc(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeIdldesc@STL_TYPEINFO@@UEAAJPEAUtagIDLDESC@@@Z
pub unsafe fn STL_TYPEINFO_SetTypeIdldesc(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@STL_TYPEINFO@@UEAAJIPEAG@Z
pub unsafe fn STL_TYPEINFO_SetVarDocString(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e8b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@STL_TYPEINFO@@UEAAJIK@Z
pub unsafe fn STL_TYPEINFO_SetVarHelpContext(this: *mut STL_TYPEINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x1e8c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@STL_TYPEINFO@@UEAAJIPEAD@Z
pub unsafe fn STL_TYPEINFO_SetVarName(this: *mut STL_TYPEINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e8d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@STL_TYPEINFO@@UEAAJGG@Z
pub unsafe fn STL_TYPEINFO_SetVersion(this: *mut STL_TYPEINFO, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x1e8e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@STL_TYPEINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn STL_TYPEINFO_Invoke(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1e8f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CDefnTypeComp@@UEAAKXZ
pub unsafe fn CDefnTypeComp_AddRef(this: *mut CDefnTypeComp) -> u32 {
    let address = crate::resolve(0x1e900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPriv@CProxUniv@@UEAAKXZ
pub unsafe fn CProxUniv_CPriv_AddRef(this: *mut CProxUniv_CPriv) -> u32 {
    let address = crate::resolve(0x1e900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubUniv@@UEAAKXZ
pub unsafe fn CStubUniv_AddRef(this: *mut CStubUniv) -> u32 {
    let address = crate::resolve(0x1e900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAlignment@DYN_TYPEBIND@@UEAAGXZ
pub unsafe fn DYN_TYPEBIND_GetAlignment(this: *mut DYN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSize@DYN_TYPEBIND@@UEAAGXZ
pub unsafe fn DYN_TYPEBIND_GetCbSize(this: *mut DYN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOPvft@DYN_TYPEBIND@@UEAAJXZ
pub unsafe fn DYN_TYPEBIND_GetOPvft(this: *mut DYN_TYPEBIND) -> i32 {
    let address = crate::resolve(0x1e960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@DEFN_TYPEBIND@@UEAAJKPEADI@Z
pub unsafe fn DEFN_TYPEBIND_BindType(this: *mut DEFN_TYPEBIND, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x1e990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCbSizeVft@DEFN_TYPEBIND@@UEAAGXZ
pub unsafe fn DEFN_TYPEBIND_GetCbSizeVft(this: *mut DEFN_TYPEBIND) -> u16 {
    let address = crate::resolve(0x1e9a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetOPvft@DEFN_TYPEBIND@@UEAAJXZ
pub unsafe fn DEFN_TYPEBIND_GetOPvft(this: *mut DEFN_TYPEBIND) -> i32 {
    let address = crate::resolve(0x1e9b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsLaidOut@DYN_TYPEMEMBERS@@UEAAHXZ
pub unsafe fn DYN_TYPEMEMBERS_IsLaidOut(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x1e9e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CTypeLib2@@UEAAKXZ
pub unsafe fn CTypeLib2_AddRef(this: *mut CTypeLib2) -> u32 {
    let address = crate::resolve(0x1ea00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CTypeLib2@@UEAAIXZ
pub unsafe fn CTypeLib2_GetTypeInfoCount(this: *mut CTypeLib2) -> u32 {
    let address = crate::resolve(0x1ea20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@CTypeLib2@@UEAAJK@Z
pub unsafe fn CTypeLib2_SetHelpContext(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x1ea30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpStringContext@CTypeLib2@@UEAAJK@Z
pub unsafe fn CTypeLib2_SetHelpStringContext(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x1ea50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CDispTypeInfo@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDispTypeInfo_CreateInstance(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ea90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CDispTypeInfo@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn CDispTypeInfo_GetContainingTypeLib(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eaa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CDispTypeInfo@@UEAAJIPEAH@Z
pub unsafe fn CDispTypeInfo_GetImplTypeFlags(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@CDispTypeInfo@@UEAAJJPEAPEAG@Z
pub unsafe fn CDispTypeInfo_GetMops(this: *mut CDispTypeInfo, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ead0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CDispTypeInfo@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CDispTypeInfo_GetTypeComp(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn CDispTypeInfo_GetVarDesc(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eaf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStdDispUnkImpl@@UEAAKXZ
pub unsafe fn CStdDispUnkImpl_AddRef(this: *mut CStdDispUnkImpl) -> u32 {
    let address = crate::resolve(0x1eb00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDispUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CDispWrapper@CDispStubWrapper@@UEAAKXZ
pub unsafe fn CDispStubWrapper_CDispWrapper_AddRef(this: *mut CDispStubWrapper_CDispWrapper) -> u32 {
    let address = crate::resolve(0x1eb20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper_CDispWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSFactory@@UEAAKXZ
pub unsafe fn CPSFactory_AddRef(this: *mut CPSFactory) -> u32 {
    let address = crate::resolve(0x1eb20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubRecordInfo@@UEAAKXZ
pub unsafe fn CStubRecordInfo_AddRef(this: *mut CStubRecordInfo) -> u32 {
    let address = crate::resolve(0x1eb20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStubRecordInfoCF@@UEAAKXZ
pub unsafe fn CStubRecordInfoCF_AddRef(this: *mut CStubRecordInfoCF) -> u32 {
    let address = crate::resolve(0x1eb20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DisconnectObject@CRecordInfo@@UEAAJK@Z
pub unsafe fn CRecordInfo_DisconnectObject(this: *mut CRecordInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x1eb30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DisconnectObject@CStubRecordInfo@@UEAAJK@Z
pub unsafe fn CStubRecordInfo_DisconnectObject(this: *mut CStubRecordInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x1eb40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMarshalSizeMax@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z
pub unsafe fn CRecordInfo_GetMarshalSizeMax(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eb50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMarshalSizeMax@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAK@Z
pub unsafe fn CStubRecordInfo_GetMarshalSizeMax(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eb70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnmarshalClass@CRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z
pub unsafe fn CRecordInfo_GetUnmarshalClass(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eb80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUnmarshalClass@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAXK1KPEAU2@@Z
pub unsafe fn CStubRecordInfo_GetUnmarshalClass(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1eba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?LockServer@CStubRecordInfoCF@@UEAAJH@Z
pub unsafe fn CStubRecordInfoCF_LockServer(this: *mut CStubRecordInfoCF, p0: i32) -> i32 {
    let address = crate::resolve(0x1ebb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z
pub unsafe fn CStubRecordInfo_MarshalInterface(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let address = crate::resolve(0x1ebc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSFactory@@UEAAKXZ
pub unsafe fn CPSFactory_Release(this: *mut CPSFactory) -> u32 {
    let address = crate::resolve(0x1ebd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubRecordInfo@@UEAAKXZ
pub unsafe fn CStubRecordInfo_Release(this: *mut CStubRecordInfo) -> u32 {
    let address = crate::resolve(0x1ebd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubRecordInfoCF@@UEAAKXZ
pub unsafe fn CStubRecordInfoCF_Release(this: *mut CStubRecordInfoCF) -> u32 {
    let address = crate::resolve(0x1ebd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalData@CRecordInfo@@UEAAJPEAUIStream@@@Z
pub unsafe fn CRecordInfo_ReleaseMarshalData(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ebe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalData@CStubRecordInfo@@UEAAJPEAUIStream@@@Z
pub unsafe fn CStubRecordInfo_ReleaseMarshalData(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ebf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UnmarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CRecordInfo_UnmarshalInterface(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ec10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubUniv@@UEAAJPEAPEAX@Z
pub unsafe fn CStubUniv_DebugServerQueryInterface(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ec20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubDisp@@UEAAXPEAX@Z
pub unsafe fn CStubDisp_DebugServerRelease(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ec40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubEnumVARIANT@@UEAAXPEAX@Z
pub unsafe fn CStubEnumVARIANT_DebugServerRelease(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ec40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubSupportErrorInfo@@UEAAXPEAX@Z
pub unsafe fn CStubSupportErrorInfo_DebugServerRelease(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ec40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubTypeComp@@UEAAXPEAX@Z
pub unsafe fn CStubTypeComp_DebugServerRelease(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ec40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubTypeInfo@@UEAAXPEAX@Z
pub unsafe fn CStubTypeInfo_DebugServerRelease(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ec40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubTypeLib@@UEAAXPEAX@Z
pub unsafe fn CStubTypeLib_DebugServerRelease(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ec40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubUniv@@UEAAXPEAX@Z
pub unsafe fn CStubUniv_DebugServerRelease(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x1ec40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPDProxImpl@@UEAAKXZ
pub unsafe fn CPDProxImpl_AddRef(this: *mut CPDProxImpl) -> u32 {
    let address = crate::resolve(0x1ec50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPDUnkImpl@@UEAAKXZ
pub unsafe fn CPDUnkImpl_AddRef(this: *mut CPDUnkImpl) -> u32 {
    let address = crate::resolve(0x1ec70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPEVProxImpl@@UEAAKXZ
pub unsafe fn CPEVProxImpl_AddRef(this: *mut CPEVProxImpl) -> u32 {
    let address = crate::resolve(0x1ec90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSupErrProxImpl@@UEAAKXZ
pub unsafe fn CPSupErrProxImpl_AddRef(this: *mut CPSupErrProxImpl) -> u32 {
    let address = crate::resolve(0x1ec90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTIProxImpl@@UEAAKXZ
pub unsafe fn CPTIProxImpl_AddRef(this: *mut CPTIProxImpl) -> u32 {
    let address = crate::resolve(0x1ec90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPEVUnkImpl@@UEAAKXZ
pub unsafe fn CPEVUnkImpl_AddRef(this: *mut CPEVUnkImpl) -> u32 {
    let address = crate::resolve(0x1ecb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSupErrUnkImpl@@UEAAKXZ
pub unsafe fn CPSupErrUnkImpl_AddRef(this: *mut CPSupErrUnkImpl) -> u32 {
    let address = crate::resolve(0x1ecb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTIUnkImpl@@UEAAKXZ
pub unsafe fn CPTIUnkImpl_AddRef(this: *mut CPTIUnkImpl) -> u32 {
    let address = crate::resolve(0x1ecb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CPTITypeInfoImpl@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn CPTITypeInfoImpl_GetIDsOfNames(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ecd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CPTITypeInfoImpl@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CPTITypeInfoImpl_Invoke(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ece0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTCompProxImpl@@UEAAKXZ
pub unsafe fn CPTCompProxImpl_AddRef(this: *mut CPTCompProxImpl) -> u32 {
    let address = crate::resolve(0x1ecf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTLibProxImpl@@UEAAKXZ
pub unsafe fn CPTLibProxImpl_AddRef(this: *mut CPTLibProxImpl) -> u32 {
    let address = crate::resolve(0x1ecf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTCompUnkImpl@@UEAAKXZ
pub unsafe fn CPTCompUnkImpl_AddRef(this: *mut CPTCompUnkImpl) -> u32 {
    let address = crate::resolve(0x1ed10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTLibUnkImpl@@UEAAKXZ
pub unsafe fn CPTLibUnkImpl_AddRef(this: *mut CPTLibUnkImpl) -> u32 {
    let address = crate::resolve(0x1ed10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubDisp@@UEAAJPEAPEAX@Z
pub unsafe fn CStubDisp_DebugServerQueryInterface(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ed30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubEnumVARIANT@@UEAAJPEAPEAX@Z
pub unsafe fn CStubEnumVARIANT_DebugServerQueryInterface(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ed30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubSupportErrorInfo@@UEAAJPEAPEAX@Z
pub unsafe fn CStubSupportErrorInfo_DebugServerQueryInterface(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ed30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubTypeComp@@UEAAJPEAPEAX@Z
pub unsafe fn CStubTypeComp_DebugServerQueryInterface(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ed30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubTypeInfo@@UEAAJPEAPEAX@Z
pub unsafe fn CStubTypeInfo_DebugServerQueryInterface(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ed30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubTypeLib@@UEAAJPEAPEAX@Z
pub unsafe fn CStubTypeLib_DebugServerQueryInterface(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ed30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStreamOnBuffer@@UEAAKXZ
pub unsafe fn CStreamOnBuffer_AddRef(this: *mut CStreamOnBuffer) -> u32 {
    let address = crate::resolve(0x1ed70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Clone@CStreamOnBuffer@@UEAAJPEAPEAUIStream@@@Z
pub unsafe fn CStreamOnBuffer_Clone(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1ed90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Commit@CStreamOnBuffer@@UEAAJK@Z
pub unsafe fn CStreamOnBuffer_Commit(this: *mut CStreamOnBuffer, p0: u32) -> i32 {
    let address = crate::resolve(0x1eda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Revert@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_Revert(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x1edd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Stat@CStreamOnBuffer@@UEAAJPEAUtagSTATSTG@@K@Z
pub unsafe fn CStreamOnBuffer_Stat(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x1edf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?VerifyPropFuncs@ElemInfoTable@@QEAAJPEAVCTypeLib2@@PEAUtagFuncDescr@@1@Z
pub unsafe fn ElemInfoTable_VerifyPropFuncs(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1fbc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ProcessElemMatch@ElemInfoTable@@QEAAJIIPEAPEAUtagFuncDescr@@@Z
pub unsafe fn ElemInfoTable_ProcessElemMatch(this: *mut ElemInfoTable, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1fcd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?GETOADIGIT@@YAHKG@Z
pub unsafe fn GETOADIGIT(p0: u32, p1: u16) -> i32 {
    let address = crate::resolve(0x20cfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u16) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CDateInfo@@QEAA@XZ
pub unsafe fn CDateInfo_CDateInfo(this: *mut CDateInfo) -> () {
    let address = crate::resolve(0x20d3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDateInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@CTypeInfo2@@UEAAJAEBU_GUID@@@Z
pub unsafe fn CTypeInfo2_SetGuid(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CTypeLib2@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CTypeLib2_QueryInterface(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x20ec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FastRegSetValueEx@@YAJPEAUHKEY__@@PEBGK1K@Z
pub unsafe fn FastRegSetValueEx(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: u32) -> i32 {
    let address = crate::resolve(0x2111c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FastRegCreateKey@@YAJPEAUHKEY__@@PEBGPEAPEAU1@K@Z
pub unsafe fn FastRegCreateKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x211dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FastRegCreateSubKey@@YAJPEAUHKEY__@@PEBGPEAGHK@Z
pub unsafe fn FastRegCreateSubKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: i32, p4: u32) -> i32 {
    let address = crate::resolve(0x212fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetCustData(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x21380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetItemCustomData@CTypeLib2@@QEAAJAEBU_GUID@@PEAUtagVARIANT@@PEAK@Z
pub unsafe fn CTypeLib2_SetItemCustomData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x21404);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocGuidEntry@CTypeLib2@@QEAAJAEBU_GUID@@KPEAK@Z
pub unsafe fn CTypeLib2_AllocGuidEntry(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x214c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ConstDataFromVariant@CTypeLib2@@QEAAJPEAUtagVARIANT@@PEATHCONST@@@Z
pub unsafe fn CTypeLib2_ConstDataFromVariant(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x215dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrToA@@YAJPEAGPEAPEAD@Z
pub unsafe fn ConvertBstrToA(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x21904);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrAlloc@@YAJKPEAPEAG@Z
pub unsafe fn ConvertBstrAlloc(p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x219b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InitNameTable@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_InitNameTable(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x22320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?InitGuidTable@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_InitGuidTable(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x223a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Map64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
pub unsafe fn HEAP_Map64To32(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x2242c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?UnMap64To32@HEAP@@QEAAJPEAVCTypeLib2@@PEAV1@PEAKK@Z
pub unsafe fn HEAP_UnMap64To32(this: *mut HEAP, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> i32 {
    let address = crate::resolve(0x22bb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@CTypeInfo2@@UEAAJIPEAUtagFUNCDESC@@@Z
pub unsafe fn CTypeInfo2_AddFuncDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x23220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TypeDescrFromTYPEDESC@CTypeInfo2@@QEAAJPEAUtagTYPEDESC@@PEATHTYPE@@PEAG@Z
pub unsafe fn CTypeInfo2_TypeDescrFromTYPEDESC(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x237d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDescr@ElemInfoTable@@QEAAJIGHPEAK@Z
pub unsafe fn ElemInfoTable_AddFuncDescr(this: *mut ElemInfoTable, p0: u32, p1: u16, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x23b68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u16, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?AddElemDescr@ElemInfoTable@@QEAAJIGPEAK@Z
pub unsafe fn ElemInfoTable_AddElemDescr(this: *mut ElemInfoTable, p0: u32, p1: u16, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x23ca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveAllChanges@CTypeLib2@@UEAAJXZ
pub unsafe fn CTypeLib2_SaveAllChanges(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x23db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteHeap@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_WriteHeap(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x24168);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Trim@HEAP@@AEAAJXZ
pub unsafe fn HEAP_Trim(this: *mut HEAP) -> i32 {
    let address = crate::resolve(0x241b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Trim@HEAP@@AEAAJPEAK@Z
pub unsafe fn HEAP_Trim_2(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x241e8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteLibHeader@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_WriteLibHeader(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x2429c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteHeader@HEAP@@QEAAJPEAVCTypeLib2@@@Z
pub unsafe fn HEAP_WriteHeader(this: *mut HEAP, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2471c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@ElemInfoTable32Bit@@QEAAJPEAVCTypeLib2@@PEAVElemInfoTable@@@Z
pub unsafe fn ElemInfoTable32Bit_Write(this: *mut ElemInfoTable32Bit, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2474c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable32Bit, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteBytes@CTypeLib2@@QEAAJPEAXK@Z
pub unsafe fn CTypeLib2_WriteBytes(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x24a10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Realloc@HEAP@@QEAAJK@Z
pub unsafe fn HEAP_Realloc(this: *mut HEAP, p0: u32) -> i32 {
    let address = crate::resolve(0x24a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteSeek@CTypeLib2@@QEAAJK@Z
pub unsafe fn CTypeLib2_WriteSeek(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x24ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OpenFileLockBytes@@YAJHPEAGPEAPEAUILockBytes@@@Z
pub unsafe fn OpenFileLockBytes(p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x24b28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetName@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x24fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNames@CTypeInfo2@@UEAAJIPEAPEAGI@Z
pub unsafe fn CTypeInfo2_SetFuncAndParamNames(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x25220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrW@CTypeLib2@@QEAAJPEAGPEAK@Z
pub unsafe fn CTypeLib2_HnameOfStrW(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x253c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrAIfExists@CTypeLib2@@QEBAKPEADPEAI1@Z
pub unsafe fn CTypeLib2_HnameOfStrAIfExists(this: *const CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x25538);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfBucket@CTypeLib2@@AEBAKPEADII@Z
pub unsafe fn CTypeLib2_HnameOfBucket(this: *const CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> u32 {
    let address = crate::resolve(0x255d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const CTypeLib2, *mut ::core::ffi::c_void, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeInfoName@CTypeInfo2@@QEAAXPEAVInfoDef@@KPEAUNameEntry@@@Z
pub unsafe fn CTypeInfo2_SetTypeInfoName(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x25684);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateInfoDefOfName@CTypeInfo2@@QEAAXK@Z
pub unsafe fn CTypeInfo2_UpdateInfoDefOfName(this: *mut CTypeInfo2, p0: u32) -> () {
    let address = crate::resolve(0x256f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_AddImplType(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x25830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CTypeLib2@@UEAAJHPEAPEAG0PEAK0@Z
pub unsafe fn CTypeLib2_GetDocumentation(this: *mut CTypeLib2, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CTypeLib2@@UEAAJIPEAPEAUITypeInfo@@@Z
pub unsafe fn CTypeLib2_GetTypeInfo(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25cb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@CTypeLib2@@UEAAJIPEAW4tagTYPEKIND@@@Z
pub unsafe fn CTypeLib2_GetTypeInfoType(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25d20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InfoDefOfIndex@CTypeLib2@@QEAAJIPEAK@Z
pub unsafe fn CTypeLib2_InfoDefOfIndex(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25d70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrOfHstring@CTypeLib2@@QEAAJKPEAPEAG@Z
pub unsafe fn CTypeLib2_BstrOfHstring(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25d9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddRefTypeInfo@CTypeInfo2@@UEAAJPEAUITypeInfo@@PEAK@Z
pub unsafe fn CTypeInfo2_AddRefTypeInfo(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInfoRef@CTypeLib2@@QEAAJPEAUITypeLib@@PEAUITypeInfo@@IPEAK@Z
pub unsafe fn CTypeLib2_CreateInfoRef(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x25f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPathOfLoadedTypelib@OLE_TYPEMGR@@QEAAPEBGPEAUITypeLib@@H@Z
pub unsafe fn OLE_TYPEMGR_GetPathOfLoadedTypelib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x262f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeFlags@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_SetTypeFlags(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x26440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeFlags@CTypeInfo2@@UEAAJIH@Z
pub unsafe fn CTypeInfo2_SetImplTypeFlags(this: *mut CTypeInfo2, p0: u32, p1: i32) -> i32 {
    let address = crate::resolve(0x26950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@CTypeInfo2@@UEAAJGG@Z
pub unsafe fn CTypeInfo2_SetVersion(this: *mut CTypeInfo2, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x26a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CTypeInfo2@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn CTypeInfo2_GetContainingTypeLib(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@CTypeLib2@@UEAAJGG@Z
pub unsafe fn CTypeLib2_SetVersion(this: *mut CTypeLib2, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x26ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@CTypeLib2@@UEAAJAEBU_GUID@@@Z
pub unsafe fn CTypeLib2_SetGuid(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLcid@CTypeLib2@@UEAAJK@Z
pub unsafe fn CTypeLib2_SetLcid(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x26bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@AEBU_GUID@@@Z
pub unsafe fn OLE_TYPEMGR_SetGuidOfLoadedTypelib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x26c18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLcidOfLoadedTypelib@OLE_TYPEMGR@@QEAAXPEAUITypeLib@@K@Z
pub unsafe fn OLE_TYPEMGR_SetLcidOfLoadedTypelib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x26c84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RefLibAttrOfLoadedTypeLib@OLE_TYPEMGR@@QEAAPEAUREFLIBATTR@@PEAUITypeLib@@@Z
pub unsafe fn OLE_TYPEMGR_RefLibAttrOfLoadedTypeLib(this: *mut OLE_TYPEMGR, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x26cec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut OLE_TYPEMGR, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetDocString(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26d30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HstringOfStr@CTypeLib2@@QEAAJPEAGPEAK@Z
pub unsafe fn CTypeLib2_HstringOfStr(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26d54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringToA@@YAJPEBGPEAPEAD@Z
pub unsafe fn ConvertStringToA(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26e70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringAlloc@@YAJKPEAPEAX@Z
pub unsafe fn ConvertStringAlloc(p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x26f3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringFree@@YAXPEAD@Z
pub unsafe fn ConvertStringFree(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x26fa4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeWriteable@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_MakeWriteable(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x270a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayOut@CTypeInfo2@@UEAAJXZ
pub unsafe fn CTypeInfo2_LayOut(this: *mut CTypeInfo2) -> i32 {
    let address = crate::resolve(0x270e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertPathToUNC@@YAJPEBGPEAPEAG@Z
pub unsafe fn ConvertPathToUNC(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x270fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@FileLockBytes@@UEAAKXZ
pub unsafe fn FileLockBytes_Release(this: *mut FileLockBytes) -> u32 {
    let address = crate::resolve(0x275a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1FileLockBytes@@IEAA@XZ
pub unsafe fn FileLockBytes_FileLockBytes(this: *mut FileLockBytes) -> () {
    let address = crate::resolve(0x275dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeLib2_SetCustData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x27770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Operator | PDB Internal | ABI __cdecl | ??_V@YAXPEAX@Z
pub unsafe fn operator_delete_2(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x28374);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Etype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_vector_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x28660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_Gtype_info@@UEAAPEAXI@Z
pub unsafe fn type_info_scalar_deleting_destructor(this: *mut type_info, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x28660);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut type_info, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?wil_details_GetKernelBaseModuleHandle@@YAPEAUHINSTANCE__@@XZ
pub unsafe fn wil_details_GetKernelBaseModuleHandle() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x29954);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_0374aa0a5d1201b2358c6bce99369c58>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z
pub unsafe fn lambda_0374aa0a5d1201b2358c6bce99369c58_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_152aa9d2a3a0648fa2fa7fcef514b376>@@CA@PEAX@Z
pub unsafe fn lambda_152aa9d2a3a0648fa2fa7fcef514b376_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x299a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_1ad7ecfab602a777ecf020873216a663>@@CA@PEAX@Z
pub unsafe fn lambda_1ad7ecfab602a777ecf020873216a663_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x299d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_5035b992506f4af81a770c5842624510>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z
pub unsafe fn lambda_5035b992506f4af81a770c5842624510_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_aa194dc0bf891154933407eb98fb868a>@@CA@PEAX@Z
pub unsafe fn lambda_aa194dc0bf891154933407eb98fb868a_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29a70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_d51448ba32f8ef42e59400edd4566183>@@CA@PEAU_TP_CALLBACK_INSTANCE@@PEAXPEAU_TP_TIMER@@@Z
pub unsafe fn lambda_d51448ba32f8ef42e59400edd4566183_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29a90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?<lambda_invoker_cdecl>@<lambda_fee8cea507d2413a58be13acfb66740a>@@CA@PEAX@Z
pub unsafe fn lambda_fee8cea507d2413a58be13acfb66740a_lambda_invoker_cdecl(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?AlignAndZeroGap@@YAXAEAPEAEE@Z
pub unsafe fn AlignAndZeroGap(p0: *mut ::core::ffi::c_void, p1: u8) -> () {
    let address = crate::resolve(0x29aec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u8) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?BRECORD_GetCbRec64@@YAXPEAKPEAE0@Z
pub unsafe fn BRECORD_GetCbRec64(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x29b20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UICallLocalityInfo@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ICallLocalityInfo_ComPtr_struct_ICallLocalityInfo(this: *mut Microsoft_WRL_ComPtr_struct_ICallLocalityInfo) -> () {
    let address = crate::resolve(0x2b524);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ICallLocalityInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeProxyPostCheck@@YAXPEAUtagDISPPARAMS@@PEAUtagVARIANT@@IPEAUtagEXCEPINFO@@@Z
pub unsafe fn InvokeProxyPostCheck(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2bac4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CTypeInfo2@@UEAAJIPEAH@Z
pub unsafe fn CTypeInfo2_GetImplTypeFlags(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2dbf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@CTypeLib2@@UEAAJPEAGKPEAH@Z
pub unsafe fn CTypeLib2_IsName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2dcc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncIndexOfElemInvkind@ElemInfoTable@@QEAAJIIHPEAI@Z
pub unsafe fn ElemInfoTable_GetFuncIndexOfElemInvkind(this: *mut ElemInfoTable, p0: u32, p1: u32, p2: i32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2de8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncIndexOfMemidInvkind@ElemInfoTable@@QEAAJJIPEAI@Z
pub unsafe fn ElemInfoTable_GetFuncIndexOfMemidInvkind(this: *mut ElemInfoTable, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2df7a);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, i32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DecFixInt@@YAKPEAUtagDEC@@0@Z
pub unsafe fn DecFixInt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x2dfd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ScaleResult@@YAHPEAKHH@Z
pub unsafe fn ScaleResult(p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x2e082);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStdDisp_QueryInterface(this: *mut CStdDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2ed10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CRecordInfo@@QEAA@XZ
pub unsafe fn CRecordInfo_CRecordInfo() -> () {
    let address = crate::resolve(0x2ed86);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$LinearCookieSegManager@$0BN@@@QEAA@XZ
pub unsafe fn LinearCookieSegManager_29_LinearCookieSegManager_29(this: *mut LinearCookieSegManager_29) -> () {
    let address = crate::resolve(0x2ee28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CRecordInfo@@QEAA@XZ
pub unsafe fn CRecordInfo_CRecordInfo_2(this: *mut CRecordInfo) -> () {
    let address = crate::resolve(0x2ee8a);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCRecordInfo@@QEAAPEAXI@Z
pub unsafe fn CRecordInfo_scalar_deleting_destructor(this: *mut CRecordInfo, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2eec8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CRecordInfo@@UEAAKXZ
pub unsafe fn CRecordInfo_AddRef(this: *mut CRecordInfo) -> u32 {
    let address = crate::resolve(0x2ef00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CanPack@?$LinearCookieSegManager@$0BN@@@AEAAHAEAK0@Z
pub unsafe fn LinearCookieSegManager_29_CanPack(this: *mut LinearCookieSegManager_29, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2ef44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FieldClear@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK@Z
pub unsafe fn CRecordInfo_FieldClear(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x2efa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGuid@CRecordInfo@@UEAAJPEAU_GUID@@@Z
pub unsafe fn CRecordInfo_GetGuid(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2f1c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHRefOfRecordInfo@CRecordInfo@@UEAAJPEAUIRecordInfo@@PEAK@Z
pub unsafe fn CRecordInfo_GetHRefOfRecordInfo(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2f210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefRecordInfo@CRecordInfo@@UEAAJKPEAPEAUIRecordInfo@@@Z
pub unsafe fn CRecordInfo_GetRefRecordInfo(this: *mut CRecordInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2f280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSize@CRecordInfo@@UEAAJPEAK@Z
pub unsafe fn CRecordInfo_GetSize(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2f300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsEnum@@YAHPEAUITypeInfo@@K@Z
pub unsafe fn IsEnum(p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x2f452);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Lookup@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z
pub unsafe fn HashTable_Lookup(this: *mut HashTable, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2f508);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HashTable, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CRecordInfo_QueryInterface(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2f600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordClear@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_RecordClear(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2f6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordCopy@CRecordInfo@@UEAAJPEAX0@Z
pub unsafe fn CRecordInfo_RecordCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2f770);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CRecordInfo@@UEAAKXZ
pub unsafe fn CRecordInfo_Release(this: *mut CRecordInfo) -> u32 {
    let address = crate::resolve(0x2f8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTdesc@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn CRecordInfo_ReleaseTdesc(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2faa0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseTypeAttr@@YAXPEAUtagTYPEATTR@@@Z
pub unsafe fn DoReleaseTypeAttr(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x2fe74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubWrapper_Invoke(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x2ff50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Advise@GEN_CONNECTIONPOINT@@UEAAJPEAUIUnknown@@PEAK@Z
pub unsafe fn GEN_CONNECTIONPOINT_Advise(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x30130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FindConnectionPoint@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAUIConnectionPoint@@@Z
pub unsafe fn GEN_CPCONTAINER_FindConnectionPoint(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x30230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GEN_CONNECTIONPOINT@@UEAAKXZ
pub unsafe fn GEN_CONNECTIONPOINT_Release(this: *mut GEN_CONNECTIONPOINT) -> u32 {
    let address = crate::resolve(0x302b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GEN_CPCONTAINER@@UEAAKXZ
pub unsafe fn GEN_CPCONTAINER_Release(this: *mut GEN_CPCONTAINER) -> u32 {
    let address = crate::resolve(0x30350);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Unadvise@GEN_CONNECTIONPOINT@@UEAAJK@Z
pub unsafe fn GEN_CONNECTIONPOINT_Unadvise(this: *mut GEN_CONNECTIONPOINT, p0: u32) -> i32 {
    let address = crate::resolve(0x30380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0GenericTypeLibOLE@@IEAA@XZ
pub unsafe fn GenericTypeLibOLE_GenericTypeLibOLE() -> () {
    let address = crate::resolve(0x38040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GenericTypeLibOLE@@MEAA@XZ
pub unsafe fn GenericTypeLibOLE_GenericTypeLibOLE_2(this: *mut GenericTypeLibOLE) -> () {
    let address = crate::resolve(0x38298);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EGenericTypeLibOLE@@MEAAPEAXI@Z
pub unsafe fn GenericTypeLibOLE_vector_deleting_destructor(this: *mut GenericTypeLibOLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x384c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GGenericTypeLibOLE@@MEAAPEAXI@Z
pub unsafe fn GenericTypeLibOLE_scalar_deleting_destructor(this: *mut GenericTypeLibOLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x384c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GSHEAP_MGR@@QEAAPEAXI@Z
pub unsafe fn SHEAP_MGR_scalar_deleting_destructor(this: *mut SHEAP_MGR, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x38514);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SHEAP_MGR, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Add@GenericTypeLibOLE@@QEAAJPEAVGEN_DTINFO@@PEAG@Z
pub unsafe fn GenericTypeLibOLE_Add(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3853c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNameToCache@GenericTypeLibOLE@@QEAAJIK@Z
pub unsafe fn GenericTypeLibOLE_AddNameToCache(this: *mut GenericTypeLibOLE, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x3863c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddTypeEntry@GenericTypeLibOLE@@IEAAJPEADPEAG@Z
pub unsafe fn GenericTypeLibOLE_AddTypeEntry(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x386a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GenericTypeLibOLE@@SAJPEAUIStorage@@PEAPEAV1@@Z
pub unsafe fn GenericTypeLibOLE_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38928);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z
pub unsafe fn GenericTypeLibOLE_CreateHsz(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x389c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteHsz@GenericTypeLibOLE@@IEAAXI@Z
pub unsafe fn GenericTypeLibOLE_DeleteHsz(this: *mut GenericTypeLibOLE, p0: u32) -> () {
    let address = crate::resolve(0x38af4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindMembers@GenericTypeLibOLE@@QEAAJPEADKPEAPEAUITypeInfo@@PEAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_FindMembers(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38b34);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@GenericTypeLibOLE@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn GenericTypeLibOLE_FindName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x38f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Free@BLK_DESC@@QEAAXXZ
pub unsafe fn BLK_DESC_Free(this: *mut BLK_DESC) -> () {
    let address = crate::resolve(0x390d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBinddescOfSzName@GenericTypeLibOLE@@QEAAJPEADPEAUGENPROJ_BIND_DESC@@@Z
pub unsafe fn GenericTypeLibOLE_GetBinddescOfSzName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39134);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAUITypeInfo@@PEAPEAG@Z
pub unsafe fn GenericTypeLibOLE_GetCompressedTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x391f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@GenericTypeLibOLE@@UEAAJHPEAPEAG0PEAK0@Z
pub unsafe fn GenericTypeLibOLE_GetDocumentation(this: *mut GenericTypeLibOLE, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDstrMgr@GenericTypeLibOLE@@QEAAJPEAPEAVDOCSTR_MGR@@@Z
pub unsafe fn GenericTypeLibOLE_GetDstrMgr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39788);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetGdtiOfItyp@GenericTypeLibOLE@@QEAAJIPEAPEAVGEN_DTINFO@@@Z
pub unsafe fn GenericTypeLibOLE_GetGdtiOfItyp(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39878);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@GenericTypeLibOLE@@UEAAJPEAPEAUtagTLIBATTR@@@Z
pub unsafe fn GenericTypeLibOLE_GetLibAttr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x398b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNamMgr@GenericTypeLibOLE@@QEAAJPEAPEAVNAMMGR@@@Z
pub unsafe fn GenericTypeLibOLE_GetNamMgr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39954);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSampleHashVal@GenericTypeLibOLE@@QEAAKXZ
pub unsafe fn GenericTypeLibOLE_GetSampleHashVal(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x39a78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetStorage@GenericTypeLibOLE@@QEAAJKPEAPEAUIStorage@@@Z
pub unsafe fn GenericTypeLibOLE_GetStorage(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39abc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeBind@GenericTypeLibOLE@@QEAAJXZ
pub unsafe fn GenericTypeLibOLE_GetTypeBind(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x39ccc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@GenericTypeLibOLE@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeComp(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@GenericTypeLibOLE@@UEAAJIPEAPEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeInfo(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x39eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeInfoOfGuid(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@GenericTypeLibOLE@@UEAAJIPEAW4tagTYPEKIND@@@Z
pub unsafe fn GenericTypeLibOLE_GetTypeInfoType(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GenericTypeLibOLE@@UEAAJXZ
pub unsafe fn GenericTypeLibOLE_Init(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x3a0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InterlockedDecRefCnt@@YAHPEAK0@Z
pub unsafe fn InterlockedDecRefCnt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a218);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InterlockedRestoreRefCnt@@YAHPEAK0@Z
pub unsafe fn InterlockedRestoreRefCnt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a264);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InvalidateNameCache@GenericTypeLibOLE@@QEAAXI@Z
pub unsafe fn GenericTypeLibOLE_InvalidateNameCache(this: *mut GenericTypeLibOLE, p0: u32) -> () {
    let address = crate::resolve(0x3a298);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsDualDispinterface@GEN_DTINFO@@QEAAHXZ
pub unsafe fn GEN_DTINFO_IsDualDispinterface(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x3a2c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@GenericTypeLibOLE@@UEAAJPEAGKPEAH@Z
pub unsafe fn GenericTypeLibOLE_IsName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsNameInCache@GenericTypeLibOLE@@QEBAHIK@Z
pub unsafe fn GenericTypeLibOLE_IsNameInCache(this: *const GenericTypeLibOLE, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x3a418);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GenericTypeLibOLE, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidNameCache@GenericTypeLibOLE@@QEBAHI@Z
pub unsafe fn GenericTypeLibOLE_IsValidNameCache(this: *const GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x3a45c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?LoadNameCache@GenericTypeLibOLE@@QEAAJXZ
pub unsafe fn GenericTypeLibOLE_LoadNameCache(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x3a48c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeLocalTypeId@GenericTypeLibOLE@@IEAAJPEAI@Z
pub unsafe fn GenericTypeLibOLE_MakeLocalTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a584);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?OLDFORMAT_ENTER_CRITICALSECTION@@YAXXZ
pub unsafe fn OLDFORMAT_ENTER_CRITICALSECTION() -> () {
    let address = crate::resolve(0x3a5d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// CFunc | PDB Internal | ABI __cdecl | ?OLDFORMAT_EXIT_CRITICALSECTION@@YAXXZ
pub unsafe fn OLDFORMAT_EXIT_CRITICALSECTION() -> () {
    let address = crate::resolve(0x3a5f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?QHteRef@GenericTypeLibOLE@@IEAAPEAGG@Z
pub unsafe fn GenericTypeLibOLE_QHteRef(this: *mut GenericTypeLibOLE, p0: u16) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3a7b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u16) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QszLibIdOrFile@GenericTypeLibOLE@@IEAAPEAGXZ
pub unsafe fn GenericTypeLibOLE_QszLibIdOrFile(this: *mut GenericTypeLibOLE) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3a89c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?QszOfHsz@GenericTypeLibOLE@@IEAAPEAGI@Z
pub unsafe fn GenericTypeLibOLE_QszOfHsz(this: *mut GenericTypeLibOLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x3a8bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GenericTypeLibOLE@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GenericTypeLibOLE_QueryInterface(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a8e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z
pub unsafe fn GenericTypeLibOLE_Read(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3a9d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GenericTypeLibOLE@@IEAAJXZ
pub unsafe fn GenericTypeLibOLE_Read_2(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x3aee8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadNameCacheArray@GenericTypeLibOLE@@IEAAJXZ
pub unsafe fn GenericTypeLibOLE_ReadNameCacheArray(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x3af88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@PEAI@Z
pub unsafe fn GenericTypeLibOLE_ReadString(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b0bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RegDeleteEntireKey@@YAJPEAUHKEY__@@PEBG@Z
pub unsafe fn RegDeleteEntireKey(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b234);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GenericTypeLibOLE@@UEAAKXZ
pub unsafe fn GenericTypeLibOLE_Release(this: *mut GenericTypeLibOLE) -> u32 {
    let address = crate::resolve(0x3b390);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTLibAttr@GenericTypeLibOLE@@UEAAXPEAUtagTLIBATTR@@@Z
pub unsafe fn GenericTypeLibOLE_ReleaseTLibAttr(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3b450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ResetHsz@GenericTypeLibOLE@@IEAAJPEAGPEAI@Z
pub unsafe fn GenericTypeLibOLE_ResetHsz(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveAllChanges@GenericTypeLibOLE@@UEAAJPEAUIStorage@@@Z
pub unsafe fn GenericTypeLibOLE_SaveAllChanges(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b4d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveAllChanges@GenericTypeLibOLE@@UEAAJXZ
pub unsafe fn GenericTypeLibOLE_SaveAllChanges_2(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x3b4e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SaveOrCopyChanges@GenericTypeLibOLE@@QEAAJPEAUIStorage@@H@Z
pub unsafe fn GenericTypeLibOLE_SaveOrCopyChanges(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x3b6dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDirectory@GenericTypeLibOLE@@IEAAJPEAGH@Z
pub unsafe fn GenericTypeLibOLE_SetDirectory(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x3b80c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@GenericTypeLibOLE@@UEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetDocString(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpFileName@GenericTypeLibOLE@@UEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetHelpFileName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3b8b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLcid@GenericTypeLibOLE@@UEAAJK@Z
pub unsafe fn GenericTypeLibOLE_SetLcid(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x3b9a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLibFlags@GenericTypeLibOLE@@UEAAJI@Z
pub unsafe fn GenericTypeLibOLE_SetLibFlags(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x3ba30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLibId@GenericTypeLibOLE@@QEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetLibId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3ba58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetModified@GenericTypeLibOLE@@QEAAJH@Z
pub unsafe fn GenericTypeLibOLE_SetModified(this: *mut GenericTypeLibOLE, p0: i32) -> i32 {
    let address = crate::resolve(0x3ba8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetName@GenericTypeLibOLE@@UEAAJPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetName(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDocString@GenericTypeLibOLE@@QEAAJIPEAG@Z
pub unsafe fn GenericTypeLibOLE_SetTypeDocString(this: *mut GenericTypeLibOLE, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bb4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?TypeInfoFromCompressedTypeId@GenericTypeLibOLE@@QEAAJPEAGPEAPEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_TypeInfoFromCompressedTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bbcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UnAddTypeEntry@GenericTypeLibOLE@@IEAAXI@Z
pub unsafe fn GenericTypeLibOLE_UnAddTypeEntry(this: *mut GenericTypeLibOLE, p0: u32) -> () {
    let address = crate::resolve(0x3bd28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateTypeId@GenericTypeLibOLE@@QEAAJI@Z
pub unsafe fn GenericTypeLibOLE_UpdateTypeId(this: *mut GenericTypeLibOLE, p0: u32) -> i32 {
    let address = crate::resolve(0x3bdb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@@Z
pub unsafe fn GenericTypeLibOLE_Write(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3bea4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GenericTypeLibOLE@@IEAAJXZ
pub unsafe fn GenericTypeLibOLE_Write_2(this: *mut GenericTypeLibOLE) -> i32 {
    let address = crate::resolve(0x3c5d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteString@GenericTypeLibOLE@@IEAAJPEAVSTREAM@@I@Z
pub unsafe fn GenericTypeLibOLE_WriteString(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x3c65c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteTypeId@GenericTypeLibOLE@@QEAAJPEAVSTREAM@@PEAUITypeInfo@@@Z
pub unsafe fn GenericTypeLibOLE_WriteTypeId(this: *mut GenericTypeLibOLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3c7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GenericTypeLibOLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UITypeLib@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ITypeLib_ComPtr_struct_ITypeLib(this: *mut Microsoft_WRL_ComPtr_struct_ITypeLib) -> () {
    let address = crate::resolve(0x3dea4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ITypeLib) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1HString@Wrappers@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_Wrappers_HString_HString(this: *mut Microsoft_WRL_Wrappers_HString) -> () {
    let address = crate::resolve(0x3def4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_Wrappers_HString) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ErrOpenFile@@YAJPEBGPEAHPEAG@Z
pub unsafe fn ErrOpenFile(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3df64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FFileExists@@YAHPEBG@Z
pub unsafe fn FFileExists(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e098);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FindTypeLibUnqual@@YAJPEBGPEAULoadInfo@@@Z
pub unsafe fn FindTypeLibUnqual(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRsrcIdList@@YAJHKPEAK0@Z
pub unsafe fn GetRsrcIdList(p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e5d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeLibResIdList@@YAJPEBGPEAK1@Z
pub unsafe fn GetTypeLibResIdList(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e708);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUserHiveOK@@YAJPEAH@Z
pub unsafe fn IsUserHiveOK_2(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3e8f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ClearTypeDesc@@YAXPEAUtagTYPEDESC@@@Z
pub unsafe fn ClearTypeDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3f368);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CompareHimptypes@@YAJQEAVTYPE_DATA@@I0IPEAH@Z
pub unsafe fn CompareHimptypes(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f3a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FreeFuncDesc@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn FreeFuncDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3f458);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FreeVarDesc@@YAXPEAUtagVARDESC@@@Z
pub unsafe fn FreeVarDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3f4c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibIdOfRegLib@@YAJPEBGGGK00PEAPEAG@Z
pub unsafe fn GetLibIdOfRegLib(p0: *mut ::core::ffi::c_void, p1: u16, p2: u16, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f548);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u16, u16, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRegLibOfLibId@@YAJPEAGPEAPEAUITypeLib@@@Z
pub unsafe fn GetRegLibOfLibId(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f77c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTimeStamp@@YAXPEAG@Z
pub unsafe fn GetTimeStamp(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x3f840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfTypeId@@YAJPEAGPEAPEAUITypeInfo@@@Z
pub unsafe fn GetTypeInfoOfTypeId(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3f890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsUnqualifiable@@YAHPEAVGEN_DTINFO@@@Z
pub unsafe fn IsUnqualifiable(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fa20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?QuickSortIndex@@YAXPEAKPEAII@Z
pub unsafe fn QuickSortIndex(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> () {
    let address = crate::resolve(0x3fa50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SplitGuidLibId@@YAJPEAGPEAPEAG100PEAK11@Z
pub unsafe fn SplitGuidLibId(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x3fb74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SwapElementIndex@@YAXPEAKPEAIII@Z
pub unsafe fn SwapElementIndex(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32) -> () {
    let address = crate::resolve(0x3fcb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?MapDBChar@@YAGGK@Z
pub unsafe fn MapDBChar(p0: u16, p1: u32) -> u16 {
    let address = crate::resolve(0x4034c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u16, u32) -> u16 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GTLibStorage@@IEAA@XZ
pub unsafe fn GTLibStorage_GTLibStorage(this: *mut GTLibStorage) -> () {
    let address = crate::resolve(0x4042c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GTLibStream@@IEAA@XZ
pub unsafe fn GTLibStream_GTLibStream(this: *mut GTLibStream) -> () {
    let address = crate::resolve(0x40474);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Commit@GTLibStorage@@UEAAJK@Z
pub unsafe fn GTLibStorage_Commit(this: *mut GTLibStorage, p0: u32) -> i32 {
    let address = crate::resolve(0x40520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GTLibStorage@@SAJPEAUILockBytes@@IPEAPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_Create(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4072c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GTLibStream@@SAJPEAUILockBytes@@KPEAVGTLibStorage@@PEAPEAUIStream@@@Z
pub unsafe fn GTLibStream_Create(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4086c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStream@GTLibStorage@@UEAAJPEBGKKKPEAPEAUIStream@@@Z
pub unsafe fn GTLibStorage_CreateStream(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?LookupStream@GTLibStorage@@IEAAPEAUStreamInfo@@PEBD@Z
pub unsafe fn GTLibStorage_LookupStream(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x40a68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Open@GTLibStream@@SAJPEAUILockBytes@@KKPEAPEAUIStream@@@Z
pub unsafe fn GTLibStream_Open(p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40af4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenForReadOnly@GTLibStorage@@SAJPEAUILockBytes@@PEAPEAUIStorage@@@Z
pub unsafe fn GTLibStorage_OpenForReadOnly(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40ba4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?OpenStream@GTLibStorage@@UEAAJPEBGPEAXKKPEAPEAUIStream@@@Z
pub unsafe fn GTLibStorage_OpenStream(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40e80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GTLibStorage@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GTLibStorage_QueryInterface(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GTLibStream@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GTLibStream_QueryInterface(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GTLibStream@@UEAAJPEAXKPEAK@Z
pub unsafe fn GTLibStream_Read(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x40ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GTLibStorage@@UEAAKXZ
pub unsafe fn GTLibStorage_Release(this: *mut GTLibStorage) -> u32 {
    let address = crate::resolve(0x41060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GTLibStream@@UEAAKXZ
pub unsafe fn GTLibStream_Release(this: *mut GTLibStream) -> u32 {
    let address = crate::resolve(0x410a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SortStreamInfo@GTLibStorage@@IEAAXPEAUStreamInfo@@I@Z
pub unsafe fn GTLibStorage_SortStreamInfo(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x41140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?SwapStreamInfos@GTLibStorage@@IEAAXPEAUStreamInfo@@0@Z
pub unsafe fn GTLibStorage_SwapStreamInfos(this: *mut GTLibStorage, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4128c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStorage, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GTLibStream@@UEAAJPEBXKPEAK@Z
pub unsafe fn GTLibStream_Write(this: *mut GTLibStream, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GTLibStream, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1SHEAP_MGR@@QEAA@XZ
pub unsafe fn SHEAP_MGR_SHEAP_MGR(this: *mut SHEAP_MGR) -> () {
    let address = crate::resolve(0x413bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut SHEAP_MGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@SHEAP_MGR@@SAJPEAPEAV1@I@Z
pub unsafe fn SHEAP_MGR_Create(p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x413fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@BLK_DESC@@QEAAJPEAVSHEAP_MGR@@I@Z
pub unsafe fn BLK_DESC_Init(this: *mut BLK_DESC, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x41438);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@BLK_DESC@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_DESC_Read(this: *mut BLK_DESC, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x414b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Realloc@BLK_DESC@@QEAAJK@Z
pub unsafe fn BLK_DESC_Realloc(this: *mut BLK_DESC, p0: u32) -> i32 {
    let address = crate::resolve(0x41538);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@BLK_DESC@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_DESC_Write(this: *mut BLK_DESC, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x415a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_DESC, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@FileLockBytes@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn FileLockBytes_QueryInterface(this: *mut FileLockBytes, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x417a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytes, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@FileLockBytesMemory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn FileLockBytesMemory_QueryInterface(this: *mut FileLockBytesMemory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x417a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut FileLockBytesMemory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddEntry@NAMMGR@@AEAAXI@Z
pub unsafe fn NAMMGR_AddEntry(this: *mut NAMMGR, p0: u32) -> () {
    let address = crate::resolve(0x417d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrOfHlnam@NAMMGR@@QEBAJIPEAPEAD@Z
pub unsafe fn NAMMGR_BstrOfHlnam(this: *const NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41874);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NAMMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?BstrWOfHlnam@NAMMGR@@QEBAJIPEAPEAG@Z
pub unsafe fn NAMMGR_BstrWOfHlnam(this: *const NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x418b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NAMMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FindTextNam@NAMMGR@@AEAAIPEBDIHPEAHH@Z
pub unsafe fn NAMMGR_FindTextNam(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32, p3: *mut ::core::ffi::c_void, p4: i32) -> u32 {
    let address = crate::resolve(0x41974);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, u32, i32, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?GenerateSortKey@NAMMGR@@QEAAJXZ
pub unsafe fn NAMMGR_GenerateSortKey(this: *mut NAMMGR) -> i32 {
    let address = crate::resolve(0x41b04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHgnamOfStrLhash@NAMMGR@@QEAAJPEADKPEAK@Z
pub unsafe fn NAMMGR_GetHgnamOfStrLhash(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41b84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HashOfHlnam@NAMMGR@@QEAAKI@Z
pub unsafe fn NAMMGR_HashOfHlnam(this: *mut NAMMGR, p0: u32) -> u32 {
    let address = crate::resolve(0x41c38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HgnamOfHlnam@NAMMGR@@QEAAJIPEAK@Z
pub unsafe fn NAMMGR_HgnamOfHlnam(this: *mut NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41c6c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HgnamOfStr@NAMMGR@@QEAAJPEADPEAK@Z
pub unsafe fn NAMMGR_HgnamOfStr(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41ca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HlnamOfStr@NAMMGR@@QEAAJPEBDPEAIHPEAHHH@Z
pub unsafe fn NAMMGR_HlnamOfStr(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x41cf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?HlnamOfStrIfExist@NAMMGR@@QEAAIPEBD@Z
pub unsafe fn NAMMGR_HlnamOfStrIfExist(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x41e44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HlnamOfStrW@NAMMGR@@QEAAJPEBGPEAIHPEAHHH@Z
pub unsafe fn NAMMGR_HlnamOfStrW(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: i32, p5: i32) -> i32 {
    let address = crate::resolve(0x41e9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@NAMMGR@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
pub unsafe fn NAMMGR_Init(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41f00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@NAMMGR@@QEAAJPEADKPEAH@Z
pub unsafe fn NAMMGR_IsName(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x41fa4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@NAMMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn NAMMGR_Read(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42054);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?StrOfHlnam@NAMMGR@@QEBAJIPEADI@Z
pub unsafe fn NAMMGR_StrOfHlnam(this: *const NAMMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x420b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const NAMMGR, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?StriEq@NAMMGR@@QEAAHPEBD0@Z
pub unsafe fn NAMMGR_StriEq(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4210c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SysAllocStringA@@YAPEADPEBD@Z
pub unsafe fn SysAllocStringA(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x421f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@NAMMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn NAMMGR_Write(this: *mut NAMMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42214);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut NAMMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddChunkToFreeList@BLK_MGR@@AEAAXII@Z
pub unsafe fn BLK_MGR_AddChunkToFreeList(this: *mut BLK_MGR, p0: u32, p1: u32) -> () {
    let address = crate::resolve(0x42280);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocChunk2@BLK_MGR@@AEAAJPEAIII@Z
pub unsafe fn BLK_MGR_AllocChunk2(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32) -> i32 {
    let address = crate::resolve(0x42394);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CbSizeChunkTrue@BLK_MGR@@AEBAII@Z
pub unsafe fn BLK_MGR_CbSizeChunkTrue(this: *const BLK_MGR, p0: u32) -> u32 {
    let address = crate::resolve(0x42448);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const BLK_MGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStandalone@BLK_MGR@@SAJPEAPEAV1@H@Z
pub unsafe fn BLK_MGR_CreateStandalone(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x42478);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Free@BLK_MGR@@QEAAXXZ
pub unsafe fn BLK_MGR_Free(this: *mut BLK_MGR) -> () {
    let address = crate::resolve(0x4251c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeChunk@BLK_MGR@@QEAAXII@Z
pub unsafe fn BLK_MGR_FreeChunk(this: *mut BLK_MGR, p0: u32, p1: u32) -> () {
    let address = crate::resolve(0x4254c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HfreechunkOfCbSize@BLK_MGR@@AEAAII@Z
pub unsafe fn BLK_MGR_HfreechunkOfCbSize(this: *mut BLK_MGR, p0: u32) -> u32 {
    let address = crate::resolve(0x42570);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@BLK_MGR@@QEAAJPEAVSHEAP_MGR@@HH@Z
pub unsafe fn BLK_MGR_Init(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void, p1: i32, p2: i32) -> i32 {
    let address = crate::resolve(0x42618);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@BLK_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_MGR_Read(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42688);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Trim@BLK_MGR@@AEAAJPEAI@Z
pub unsafe fn BLK_MGR_Trim(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x42720);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@BLK_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn BLK_MGR_Write(this: *mut BLK_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x427fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut BLK_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GENPROJ_TYPEBIND@@UEAA@XZ
pub unsafe fn GENPROJ_TYPEBIND_GENPROJ_TYPEBIND(this: *mut GENPROJ_TYPEBIND) -> () {
    let address = crate::resolve(0x428ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EGENPROJ_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn GENPROJ_TYPEBIND_vector_deleting_destructor(this: *mut GENPROJ_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x428f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GGENPROJ_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn GENPROJ_TYPEBIND_scalar_deleting_destructor(this: *mut GENPROJ_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x428f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNameToTable@GENPROJ_TYPEBIND@@QEAAJPEADIH@Z
pub unsafe fn GENPROJ_TYPEBIND_AddNameToTable(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x4292c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GENPROJ_TYPEBIND@@QEAAJPEAVSHEAP_MGR@@@Z
pub unsafe fn GENPROJ_TYPEBIND_Init(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4359c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryProtocol@GENPROJ_TYPEBIND@@UEAAPEAXPEBG@Z
pub unsafe fn GENPROJ_TYPEBIND_QueryProtocol(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x43600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_TYPEBIND_Read(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4364c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@GENPROJ_TYPEBIND@@UEAAXXZ
pub unsafe fn GENPROJ_TYPEBIND_Release(this: *mut GENPROJ_TYPEBIND) -> () {
    let address = crate::resolve(0x436c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveNameFromTable@GENPROJ_TYPEBIND@@QEAAJPEAG@Z
pub unsafe fn GENPROJ_TYPEBIND_RemoveNameFromTable(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x436d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GENPROJ_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_TYPEBIND_Write(this: *mut GENPROJ_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43764);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DOCSTR_MGR@@QEAA@XZ
pub unsafe fn DOCSTR_MGR_DOCSTR_MGR(this: *mut DOCSTR_MGR) -> () {
    let address = crate::resolve(0x437d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNewWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z
pub unsafe fn DOCSTR_MGR_AddNewWord(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43984);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z
pub unsafe fn DOCSTR_MGR_AddWord(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildCmptHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@@Z
pub unsafe fn DOCSTR_MGR_BuildCmptHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43b04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildHuffmanTree@DOCSTR_MGR@@AEAAJPEAPEAUWORD_ENTRY@@PEAJPEAI@Z
pub unsafe fn DOCSTR_MGR_BuildHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43bd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateSubTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@0PEAPEAU2@@Z
pub unsafe fn DOCSTR_MGR_CreateSubTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43dfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDecodedDocStrOfHst@DOCSTR_MGR@@QEAAJPEAEPEAPEAG@Z
pub unsafe fn DOCSTR_MGR_GetDecodedDocStrOfHst(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x43ea4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEncodedDocStrOfHst@DOCSTR_MGR@@QEAAJIPEAPEADPEAI@Z
pub unsafe fn DOCSTR_MGR_GetEncodedDocStrOfHst(this: *mut DOCSTR_MGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x440b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHstOfHelpString@DOCSTR_MGR@@QEAAJPEBDPEAI@Z
pub unsafe fn DOCSTR_MGR_GetHstOfHelpString(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x441a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetWord@DOCSTR_MGR@@AEAAJPEAXPEAEPEAIPEADH@Z
pub unsafe fn DOCSTR_MGR_GetWord(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x44450);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@DOCSTR_MGR@@QEAAJXZ
pub unsafe fn DOCSTR_MGR_Init(this: *mut DOCSTR_MGR) -> i32 {
    let address = crate::resolve(0x444e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ParseString@DOCSTR_MGR@@AEAAJPEBDPEAPEAPEADPEAI@Z
pub unsafe fn DOCSTR_MGR_ParseString(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x445a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ProcessDocStrings@DOCSTR_MGR@@QEAAJXZ
pub unsafe fn DOCSTR_MGR_ProcessDocStrings(this: *mut DOCSTR_MGR) -> i32 {
    let address = crate::resolve(0x44728);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DOCSTR_MGR_Read(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44a08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseHuffmanTree@DOCSTR_MGR@@AEAAXPEAUHUFFMAN_TREE_MEM@@@Z
pub unsafe fn DOCSTR_MGR_ReleaseHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x44bc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?TraverseHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@PEAEI@Z
pub unsafe fn DOCSTR_MGR_TraverseHuffmanTree(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x44d64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DOCSTR_MGR_Write(this: *mut DOCSTR_MGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44e28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCSTR_MGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FlushBuffer@DOCFILE_STREAM@@IEAAJXZ
pub unsafe fn DOCFILE_STREAM_FlushBuffer(this: *mut DOCFILE_STREAM) -> i32 {
    let address = crate::resolve(0x44f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPos@DOCFILE_STREAM@@UEAAJPEAJ@Z
pub unsafe fn DOCFILE_STREAM_GetPos(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DOCFILE_STREAM@@UEAAJPEAXK@Z
pub unsafe fn DOCFILE_STREAM_Read(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x45230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@DOCFILE_STREAM@@UEAAJXZ
pub unsafe fn DOCFILE_STREAM_Release(this: *mut DOCFILE_STREAM) -> i32 {
    let address = crate::resolve(0x45330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPos@DOCFILE_STREAM@@UEAAJJ@Z
pub unsafe fn DOCFILE_STREAM_SetPos(this: *mut DOCFILE_STREAM, p0: i32) -> i32 {
    let address = crate::resolve(0x45430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DOCFILE_STREAM@@UEAAJPEBXK@Z
pub unsafe fn DOCFILE_STREAM_Write(this: *mut DOCFILE_STREAM, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x454c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DOCFILE_STREAM, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DYN_TYPEROOT@@IEAA@XZ
pub unsafe fn DYN_TYPEROOT_DYN_TYPEROOT(this: *mut DYN_TYPEROOT) -> () {
    let address = crate::resolve(0x4555c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GEN_DTINFO@@MEAA@XZ
pub unsafe fn GEN_DTINFO_GEN_DTINFO(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x45678);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GDYN_TYPEROOT@@IEAAPEAXI@Z
pub unsafe fn DYN_TYPEROOT_scalar_deleting_destructor(this: *mut DYN_TYPEROOT, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x456c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EGEN_DTINFO@@MEAAPEAXI@Z
pub unsafe fn GEN_DTINFO_vector_deleting_destructor(this: *mut GEN_DTINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x45700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GGEN_DTINFO@@MEAAPEAXI@Z
pub unsafe fn GEN_DTINFO_scalar_deleting_destructor(this: *mut GEN_DTINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x45700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ESTL_TYPEINFO@@MEAAPEAXI@Z
pub unsafe fn STL_TYPEINFO_vector_deleting_destructor(this: *mut STL_TYPEINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x45740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GSTL_TYPEINFO@@MEAAPEAXI@Z
pub unsafe fn STL_TYPEINFO_scalar_deleting_destructor(this: *mut STL_TYPEINFO, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x45740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@GEN_DTINFO@@UEAAJIPEAUtagFUNCDESC@@@Z
pub unsafe fn GEN_DTINFO_AddFuncDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@GEN_DTINFO@@UEAAJIK@Z
pub unsafe fn GEN_DTINFO_AddImplType(this: *mut GEN_DTINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x45850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddRefTypeInfo@GEN_DTINFO@@UEAAJPEAUITypeInfo@@PEAK@Z
pub unsafe fn GEN_DTINFO_AddRefTypeInfo(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@GEN_DTINFO@@UEAAJIPEAUtagVARDESC@@@Z
pub unsafe fn GEN_DTINFO_AddVarDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45cd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocDllentrydefnByName@ENTRYMGR@@QEAAJIPEADPEAI@Z
pub unsafe fn ENTRYMGR_AllocDllentrydefnByName(this: *mut ENTRYMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x45eec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@GEN_DTINFO@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_DTINFO_CreateInstance(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DefineFuncAsDllEntry@GEN_DTINFO@@UEAAJIPEAG0@Z
pub unsafe fn GEN_DTINFO_DefineFuncAsDllEntry(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureInDeclaredState@DYN_TYPEROOT@@QEAAJXZ
pub unsafe fn DYN_TYPEROOT_EnsureInDeclaredState(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x463c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsureInSemiDeclaredState@DYN_TYPEROOT@@QEAAJXZ
pub unsafe fn DYN_TYPEROOT_EnsureInSemiDeclaredState(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x4643c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsurePartsRead@DYN_TYPEROOT@@MEAAJXZ
pub unsafe fn DYN_TYPEROOT_EnsurePartsRead(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x464a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?EnsurePartsRead@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_EnsurePartsRead(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x46520);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDefnTypeBind@GEN_DTINFO@@UEAAJPEAPEAVDEFN_TYPEBIND@@@Z
pub unsafe fn GEN_DTINFO_GetDefnTypeBind(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46540);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@GEN_DTINFO@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn GEN_DTINFO_GetDocumentation(this: *mut GEN_DTINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDtmbrs@DYN_TYPEROOT@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z
pub unsafe fn DYN_TYPEROOT_GetDtmbrs(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDynTypeMembers@GEN_DTINFO@@UEAAJPEAPEAVDYN_TYPEMEMBERS@@@Z
pub unsafe fn GEN_DTINFO_GetDynTypeMembers(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEntMgr@DYN_TYPEROOT@@QEAAJPEAPEAVENTRYMGR@@@Z
pub unsafe fn DYN_TYPEROOT_GetEntMgr(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46c28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn GEN_DTINFO_GetFuncDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x46e80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImpMgr@DYN_TYPEROOT@@QEAAJPEAPEAVIMPMGR@@@Z
pub unsafe fn DYN_TYPEROOT_GetImpMgr(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x470c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@GEN_DTINFO@@UEAAJIPEAH@Z
pub unsafe fn GEN_DTINFO_GetImplTypeFlags(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x472b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@CPTITypeInfoImpl@@UEAAJJPEAPEAG@Z
pub unsafe fn CPTITypeInfoImpl_GetMops(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@CTypeInfo2@@UEAAJJPEAPEAG@Z
pub unsafe fn CTypeInfo2_GetMops(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMops@GEN_DTINFO@@UEAAJJPEAPEAG@Z
pub unsafe fn GEN_DTINFO_GetMops(this: *mut GEN_DTINFO, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@GEN_DTINFO@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn GEN_DTINFO_GetNames(this: *mut GEN_DTINFO, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNextDepTypeInfo@GEN_DTINFO@@UEAAJPEAPEAVDYNTYPEINFO@@@Z
pub unsafe fn GEN_DTINFO_GetNextDepTypeInfo(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@GEN_DTINFO@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn GEN_DTINFO_GetRefTypeInfo(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x476b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@GEN_DTINFO@@UEAAJIPEAK@Z
pub unsafe fn GEN_DTINFO_GetRefTypeOfImplType(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x479c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@GEN_DTINFO@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn GEN_DTINFO_GetTypeAttr(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@GEN_DTINFO@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn GEN_DTINFO_GetTypeComp(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfImplType@@YAJPEAVGEN_DTINFO@@IPEAPEAUITypeInfo@@@Z
pub unsafe fn GetTypeInfoOfImplType(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x47ee8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@GEN_DTINFO@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn GEN_DTINFO_GetVarDesc(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Hdllentrydefn@FUNC_DEFN@@QEBAIXZ
pub unsafe fn FUNC_DEFN_Hdllentrydefn(this: *const FUNC_DEFN) -> u32 {
    let address = crate::resolve(0x48110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_DEFN) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InterfaceFuncdescToDispatch@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn InterfaceFuncdescToDispatch(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x48250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsFunkyDispinterface@@YAJPEAVGEN_DTINFO@@PEAH@Z
pub unsafe fn IsFunkyDispinterface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48314);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIdMungable@DYN_TYPEROOT@@QEAAHKPEAG@Z
pub unsafe fn DYN_TYPEROOT_IsIdMungable(this: *mut DYN_TYPEROOT, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4836c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsInterfaceSupported@@YAJPEAUITypeInfo@@PEAH@Z
pub unsafe fn IsInterfaceSupported(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4847c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsReady@GEN_DTINFO@@UEAAHXZ
pub unsafe fn GEN_DTINFO_IsReady(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x485c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IterationNotInProgress@GEN_DTINFO@@UEAAHXZ
pub unsafe fn GEN_DTINFO_IterationNotInProgress(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x485e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayOut@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_LayOut(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x48600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeDual@GEN_DTINFO@@QEAAJXZ
pub unsafe fn GEN_DTINFO_MakeDual(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x488dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeHimptypeLevels@DYN_TYPEROOT@@QEAAJXZ
pub unsafe fn DYN_TYPEROOT_MakeHimptypeLevels(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x48a84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PdfntbindSemiDeclared@DYN_TYPEROOT@@QEAAJPEAPEAVDEFN_TYPEBIND@@@Z
pub unsafe fn DYN_TYPEROOT_PdfntbindSemiDeclared(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48bcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?QtdefnResultOfHfdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z
pub unsafe fn TYPE_DATA_QtdefnResultOfHfdefn(this: *const TYPE_DATA, p0: u32, p1: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x48c20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const TYPE_DATA, u32, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GEN_DTINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_DTINFO_QueryInterface(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48c60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_TYPEROOT@@MEAAJXZ
pub unsafe fn DYN_TYPEROOT_Read(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x48ce0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_Read(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x48e10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_ReadFixed(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x48e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@GEN_DTINFO@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn GEN_DTINFO_ReleaseFuncDesc(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x48f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleasePublicResources@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_ReleasePublicResources(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x48f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@GEN_DTINFO@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn GEN_DTINFO_ReleaseTypeAttr(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x48f90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@GEN_DTINFO@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn GEN_DTINFO_ReleaseVarDesc(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x48fe0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveInternalRefs@GEN_DTINFO@@UEAAXXZ
pub unsafe fn GEN_DTINFO_RemoveInternalRefs(this: *mut GEN_DTINFO) -> () {
    let address = crate::resolve(0x48ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@GEN_DTINFO@@UEAAJPEAG@Z
pub unsafe fn GEN_DTINFO_SetDocString(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNames@GEN_DTINFO@@UEAAJIPEAPEAGI@Z
pub unsafe fn GEN_DTINFO_SetFuncAndParamNames(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x49060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetFuncDocString(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49100);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@GEN_DTINFO@@UEAAJIK@Z
pub unsafe fn GEN_DTINFO_SetFuncHelpContext(this: *mut GEN_DTINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x491b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetGuid@GEN_DTINFO@@UEAAJAEBU_GUID@@@Z
pub unsafe fn GEN_DTINFO_SetGuid(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@GEN_DTINFO@@UEAAJK@Z
pub unsafe fn GEN_DTINFO_SetHelpContext(this: *mut GEN_DTINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x49260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeFlags@GEN_DTINFO@@UEAAJIH@Z
pub unsafe fn GEN_DTINFO_SetImplTypeFlags(this: *mut GEN_DTINFO, p0: u32, p1: i32) -> i32 {
    let address = crate::resolve(0x492a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDescAlias@GEN_DTINFO@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn GEN_DTINFO_SetTypeDescAlias(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeFlags@GEN_DTINFO@@UEAAJI@Z
pub unsafe fn GEN_DTINFO_SetTypeFlags(this: *mut GEN_DTINFO, p0: u32) -> i32 {
    let address = crate::resolve(0x493a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetVarDocString(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x495b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@GEN_DTINFO@@UEAAJIK@Z
pub unsafe fn GEN_DTINFO_SetVarHelpContext(this: *mut GEN_DTINFO, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x49640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@GEN_DTINFO@@UEAAJIPEAG@Z
pub unsafe fn GEN_DTINFO_SetVarName(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x496b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVersion@GEN_DTINFO@@UEAAJGG@Z
pub unsafe fn GEN_DTINFO_SetVersion(this: *mut GEN_DTINFO, p0: u16, p1: u16) -> i32 {
    let address = crate::resolve(0x49740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u16, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_TYPEROOT@@MEAAJXZ
pub unsafe fn DYN_TYPEROOT_Write(this: *mut DYN_TYPEROOT) -> i32 {
    let address = crate::resolve(0x497a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GEN_DTINFO@@UEAAJXZ
pub unsafe fn GEN_DTINFO_Write(this: *mut GEN_DTINFO) -> i32 {
    let address = crate::resolve(0x49870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteFixed@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_WriteFixed(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49890);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteParts@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_WriteParts(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x499b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteToStream@DYN_TYPEROOT@@MEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEROOT_WriteToStream(this: *mut DYN_TYPEROOT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49ae0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEROOT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteToStream@GEN_DTINFO@@UEAAJPEAVSTREAM@@@Z
pub unsafe fn GEN_DTINFO_WriteToStream(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49be0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrToAInPlace@@YAJPEAPEAD@Z
pub unsafe fn ConvertBstrToAInPlace(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertBstrToWInPlace@@YAJPEAPEAG@Z
pub unsafe fn ConvertBstrToWInPlace(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49c38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ConvertStringToW@@YAJPEBDPEAPEAG@Z
pub unsafe fn ConvertStringToW(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49cd4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@STL_TYPEINFO@@UEAAKXZ
pub unsafe fn STL_TYPEINFO_AddRef(this: *mut STL_TYPEINFO) -> u32 {
    let address = crate::resolve(0x49e20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@STL_TYPEINFO@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn STL_TYPEINFO_GetContainingTypeLib(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@STL_TYPEINFO@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn STL_TYPEINFO_QueryInterface(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x49ea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RelInternalRef@STL_TYPEINFO@@QEAAXXZ
pub unsafe fn STL_TYPEINFO_RelInternalRef(this: *mut STL_TYPEINFO) -> () {
    let address = crate::resolve(0x49f54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@STL_TYPEINFO@@UEAAKXZ
pub unsafe fn STL_TYPEINFO_Release(this: *mut STL_TYPEINFO) -> u32 {
    let address = crate::resolve(0x49ff0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleasePartner@STL_TYPEINFO@@QEAAXXZ
pub unsafe fn STL_TYPEINFO_ReleasePartner(this: *mut STL_TYPEINFO) -> () {
    let address = crate::resolve(0x4a0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetContainingTypeLib@STL_TYPEINFO@@IEAAXPEAVGenericTypeLibOLE@@@Z
pub unsafe fn STL_TYPEINFO_SetContainingTypeLib(this: *mut STL_TYPEINFO, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4a0c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetModified@STL_TYPEINFO@@QEAAJH@Z
pub unsafe fn STL_TYPEINFO_SetModified(this: *mut STL_TYPEINFO, p0: i32) -> i32 {
    let address = crate::resolve(0x4a12c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STL_TYPEINFO, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECDefnTypeComp@@UEAAPEAXI@Z
pub unsafe fn CDefnTypeComp_vector_deleting_destructor(this: *mut CDefnTypeComp, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4a190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCDefnTypeComp@@UEAAPEAXI@Z
pub unsafe fn CDefnTypeComp_scalar_deleting_destructor(this: *mut CDefnTypeComp, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4a190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CDefnTypeComp@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CDefnTypeComp_Bind(this: *mut CDefnTypeComp, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a1f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CDefnTypeComp@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CDefnTypeComp_BindType(this: *mut CDefnTypeComp, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a580);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CDefnTypeComp@@SAJPEAPEAV1@PEAVDEFN_TYPEBIND@@@Z
pub unsafe fn CDefnTypeComp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a7a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CDefnTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDefnTypeComp_QueryInterface(this: *mut CDefnTypeComp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4a830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDefnTypeComp@@UEAAKXZ
pub unsafe fn CDefnTypeComp_Release(this: *mut CDefnTypeComp) -> u32 {
    let address = crate::resolve(0x4a990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDefnTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1GENPROJ_BINDNAME_TABLE@@QEAA@XZ
pub unsafe fn GENPROJ_BINDNAME_TABLE_GENPROJ_BINDNAME_TABLE(this: *mut GENPROJ_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x4a9ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AddNameToTable@GENPROJ_BINDNAME_TABLE@@QEAAJIIHH@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_AddNameToTable(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32, p1: u32, p2: i32, p3: i32) -> i32 {
    let address = crate::resolve(0x4aa5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32, u32, i32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?AddQgpbinddesc@GENPROJ_BINDNAME_TABLE@@IEAAXPEAUGENPROJ_BIND_DESC@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_AddQgpbinddesc(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x4ab1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocCaches@GENPROJ_BINDNAME_TABLE@@IEAAJII@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_AllocCaches(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4abc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeCaches@GENPROJ_BINDNAME_TABLE@@IEAAXXZ
pub unsafe fn GENPROJ_BINDNAME_TABLE_FreeCaches(this: *mut GENPROJ_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x4ac68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBucketOfHlnam@GENPROJ_BINDNAME_TABLE@@IEBAII@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_GetBucketOfHlnam(this: *const GENPROJ_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x4acb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GENPROJ_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Hlnam@GENPROJ_BIND_DESC@@QEAAIXZ
pub unsafe fn GENPROJ_BIND_DESC_Hlnam(this: *mut GENPROJ_BIND_DESC) -> u32 {
    let address = crate::resolve(0x4acec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BIND_DESC) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfHlnam@GENPROJ_BINDNAME_TABLE@@QEBAII@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_IndexOfHlnam(this: *const GENPROJ_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x4ad10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const GENPROJ_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSHEAP_MGR@@PEAVNAMMGR@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_Init(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ad90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_Read(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4adf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseResources@GENPROJ_BINDNAME_TABLE@@QEAAXXZ
pub unsafe fn GENPROJ_BINDNAME_TABLE_ReleaseResources(this: *mut GENPROJ_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x4aef8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveNameFromTableOfIbucket@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_RemoveNameFromTableOfIbucket(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x4af8c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTableSize@GENPROJ_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_SetTableSize(this: *mut GENPROJ_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x4b04c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@GENPROJ_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn GENPROJ_BINDNAME_TABLE_Write(this: *mut GENPROJ_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4b1e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GENPROJ_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EDYN_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn DYN_TYPEBIND_vector_deleting_destructor(this: *mut DYN_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4b310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GDYN_TYPEBIND@@UEAAPEAXI@Z
pub unsafe fn DYN_TYPEBIND_scalar_deleting_destructor(this: *mut DYN_TYPEBIND, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4b310);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@DYN_TYPEBIND@@UEAAXXZ
pub unsafe fn DYN_TYPEBIND_AddRef(this: *mut DYN_TYPEBIND) -> () {
    let address = crate::resolve(0x4b380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@VAR_DEFN@@QEBAGXZ
pub unsafe fn VAR_DEFN_GetImplTypeFlags(this: *const VAR_DEFN) -> u16 {
    let address = crate::resolve(0x4bab4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const VAR_DEFN) -> u16 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@DYN_TYPEBIND@@UEAAJPEAPEAVTYPEINFO@@@Z
pub unsafe fn DYN_TYPEBIND_GetTypeInfo(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4baf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HdefnOfIndex@DYN_BINDNAME_TABLE@@QEBAII@Z
pub unsafe fn DYN_BINDNAME_TABLE_HdefnOfIndex(this: *const DYN_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x4bb24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexFirstOfHlnam@DYN_BINDNAME_TABLE@@QEBAII@Z
pub unsafe fn DYN_BINDNAME_TABLE_IndexFirstOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x4bb50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexNextOfHlnam@DYN_BINDNAME_TABLE@@QEBAIII@Z
pub unsafe fn DYN_BINDNAME_TABLE_IndexNextOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x4bb84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryProtocol@DYN_TYPEBIND@@UEAAPEAXPEBG@Z
pub unsafe fn DYN_TYPEBIND_QueryProtocol(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4bbc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEBIND_Read(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4bc0c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@DYN_TYPEBIND@@UEAAXXZ
pub unsafe fn DYN_TYPEBIND_Release(this: *mut DYN_TYPEBIND) -> () {
    let address = crate::resolve(0x4bda0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_TYPEBIND@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEBIND_Write(this: *mut DYN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4bdb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEBIND, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadSz@STREAM@@QEAAJPEAPEAG@Z
pub unsafe fn STREAM_ReadSz(this: *mut STREAM, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4bf54);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut STREAM, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddFuncDesc@TYPE_DATA@@QEAAJIPEAUtagFUNCDESC@@PEAI@Z
pub unsafe fn TYPE_DATA_AddFuncDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c008);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AddImplType@TYPE_DATA@@QEAAJIK@Z
pub unsafe fn TYPE_DATA_AddImplType(this: *mut TYPE_DATA, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4c60c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@TYPE_DATA@@QEAAJIPEAUtagVARDESC@@PEAI@Z
pub unsafe fn TYPE_DATA_AddVarDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4c6f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocConstValOfVariant@TYPE_DATA@@AEAAJPEAUtagVARIANT@@I@Z
pub unsafe fn TYPE_DATA_AllocConstValOfVariant(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x4ca3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocTypeDefnOfTypeDesc@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@IPEAGHPEAH@Z
pub unsafe fn TYPE_DATA_AllocTypeDefnOfTypeDesc(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: i32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4cd30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocTypeDescOfTypeDefn@TYPE_DATA@@QEAAJIHPEAUtagTYPEDESC@@@Z
pub unsafe fn TYPE_DATA_AllocTypeDescOfTypeDefn(this: *mut TYPE_DATA, p0: u32, p1: i32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d1b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CArgsOpt@FUNC_TYPE_DEFN@@QEBAHXZ
pub unsafe fn FUNC_TYPE_DEFN_CArgsOpt(this: *const FUNC_TYPE_DEFN) -> i32 {
    let address = crate::resolve(0x4d45c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_TYPE_DEFN) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?EquivTypeDefnsIgnoreByRef@@YAJPEAVTYPE_DATA@@HG0HGGPEAHH@Z
pub unsafe fn EquivTypeDefnsIgnoreByRef(p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: i32, p5: u16, p6: u16, p7: *mut ::core::ffi::c_void, p8: i32) -> i32 {
    let address = crate::resolve(0x4d488);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, i32, u16, u16, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@TYPE_DATA@@QEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn TYPE_DATA_GetDocumentation(this: *mut TYPE_DATA, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDynTypeBindOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAVDYN_TYPEBIND@@PEAI@Z
pub unsafe fn TYPE_DATA_GetDynTypeBindOfHvdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d7e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetEncodedHelpContext@TYPE_DATA@@QEAAJKPEAG@Z
pub unsafe fn TYPE_DATA_GetEncodedHelpContext(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4d8c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDefnForDoc@TYPE_DATA@@QEAAII@Z
pub unsafe fn TYPE_DATA_GetFuncDefnForDoc(this: *mut TYPE_DATA, p0: u32) -> u32 {
    let address = crate::resolve(0x4d960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn TYPE_DATA_GetFuncDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4da44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDescOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn TYPE_DATA_GetFuncDescOfHfdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4daa8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@TYPE_DATA@@QEAAJJPEAPEAGIPEAI@Z
pub unsafe fn TYPE_DATA_GetNames(this: *mut TYPE_DATA, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4dd64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@TYPE_DATA@@QEAAJIPEAK@Z
pub unsafe fn TYPE_DATA_GetRefTypeOfImplType(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4df68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUITypeInfo@@PEAI@Z
pub unsafe fn TYPE_DATA_GetTypeInfoOfHvdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4dff8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn TYPE_DATA_GetVarDesc(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDescOfHvdefn@TYPE_DATA@@QEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn TYPE_DATA_GetVarDescOfHvdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e1c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HchunkConstMbrVal@MBR_VAR_DEFN@@QEBAIXZ
pub unsafe fn MBR_VAR_DEFN_HchunkConstMbrVal(this: *const MBR_VAR_DEFN) -> u32 {
    let address = crate::resolve(0x4e600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const MBR_VAR_DEFN) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?HchunkOfString@TYPE_DATA@@AEAAJPEADPEAI@Z
pub unsafe fn TYPE_DATA_HchunkOfString(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e634);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HfdefnNextOfHlnam@TYPE_DATA@@QEAAIIIPEAW4tagINVOKEKIND@@@Z
pub unsafe fn TYPE_DATA_HfdefnNextOfHlnam(this: *mut TYPE_DATA, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4e690);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HfdefnOfIndex@TYPE_DATA@@QEAAJIPEAI@Z
pub unsafe fn TYPE_DATA_HfdefnOfIndex(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e6d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HmvdefnOfIndex@TYPE_DATA@@AEAAII@Z
pub unsafe fn TYPE_DATA_HmvdefnOfIndex(this: *mut TYPE_DATA, p0: u32) -> u32 {
    let address = crate::resolve(0x4e708);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HvdefnOfHlnam@TYPE_DATA@@QEAAII@Z
pub unsafe fn TYPE_DATA_HvdefnOfHlnam(this: *mut TYPE_DATA, p0: u32) -> u32 {
    let address = crate::resolve(0x4e728);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsSub@FUNC_DEFN@@QEBAHXZ
pub unsafe fn FUNC_DEFN_IsSub(this: *const FUNC_DEFN) -> i32 {
    let address = crate::resolve(0x4e75c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_DEFN) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?PbConstVal@@YAPEAEPEAVTYPE_DATA@@PEAVVAR_DEFN@@@Z
pub unsafe fn PbConstVal(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4e798);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QtdefnOfHvdefn@TYPE_DATA@@QEBAPEAVTYPE_DEFN@@II@Z
pub unsafe fn TYPE_DATA_QtdefnOfHvdefn(this: *const TYPE_DATA, p0: u32, p1: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4e7dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const TYPE_DATA, u32, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncAndParamNamesOfHfdefn@TYPE_DATA@@QEAAJIPEAPEAGI@Z
pub unsafe fn TYPE_DATA_SetFuncAndParamNamesOfHfdefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x4e814);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@TYPE_DATA@@QEAAJIPEAD@Z
pub unsafe fn TYPE_DATA_SetFuncDocString(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4e9a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@TYPE_DATA@@QEAAJIK@Z
pub unsafe fn TYPE_DATA_SetFuncHelpContext(this: *mut TYPE_DATA, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4ea10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDefnAlias@TYPE_DATA@@QEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn TYPE_DATA_SetTypeDefnAlias(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ea78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@TYPE_DATA@@QEAAJIPEAD@Z
pub unsafe fn TYPE_DATA_SetVarDocString(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4eacc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@TYPE_DATA@@QEAAJIK@Z
pub unsafe fn TYPE_DATA_SetVarHelpContext(this: *mut TYPE_DATA, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x4eb38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@TYPE_DATA@@QEAAJIPEAD@Z
pub unsafe fn TYPE_DATA_SetVarName(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4eba4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?StringOfHchunk@TYPE_DATA@@QEAAJIPEAPEAD@Z
pub unsafe fn TYPE_DATA_StringOfHchunk(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ec5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?UHelpContextOfEncoding@TYPE_DATA@@QEAAKG@Z
pub unsafe fn TYPE_DATA_UHelpContextOfEncoding(this: *mut TYPE_DATA, p0: u16) -> u32 {
    let address = crate::resolve(0x4ecd8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u16) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateADocString@TYPE_DATA@@QEAAJPEAVDOCSTR_MGR@@IPEAI@Z
pub unsafe fn TYPE_DATA_UpdateADocString(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4ed18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateDocStrings@TYPE_DATA@@QEAAJXZ
pub unsafe fn TYPE_DATA_UpdateDocStrings(this: *mut TYPE_DATA) -> i32 {
    let address = crate::resolve(0x4edac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1IMPMGR@@QEAA@XZ
pub unsafe fn IMPMGR_IMPMGR(this: *mut IMPMGR) -> () {
    let address = crate::resolve(0x4f188);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CheckRemainingDep@IMPMGR@@QEAAJPEAW4DEPEND_KIND@@@Z
pub unsafe fn IMPMGR_CheckRemainingDep(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHimptypeIfExists@IMPMGR@@QEAAIPEAUITypeInfo@@@Z
pub unsafe fn IMPMGR_GetHimptypeIfExists(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x4f4d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HimptypeAlloc@IMPMGR@@AEAAJPEAG@Z
pub unsafe fn IMPMGR_HimptypeAlloc(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f578);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HimptypeNext@IMPMGR@@QEBAII@Z
pub unsafe fn IMPMGR_HimptypeNext(this: *const IMPMGR, p0: u32) -> u32 {
    let address = crate::resolve(0x4f69c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const IMPMGR, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@IMPMGR@@QEAAJPEAVSHEAP_MGR@@PEAVBLK_DESC@@1PEAVDYN_TYPEROOT@@@Z
pub unsafe fn IMPMGR_Init(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f6bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?NewEntry@IMPMGR@@AEAAJPEAPEAVUB_IMPTYPE@@PEAG@Z
pub unsafe fn IMPMGR_NewEntry(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@IMPMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn IMPMGR_Read(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f7c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RegisterDeclRefDep@IMPMGR@@QEAAJPEAUITypeInfo@@@Z
pub unsafe fn IMPMGR_RegisterDeclRefDep(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4f954);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleasePtinfo@IMPMGR@@AEAAXI@Z
pub unsafe fn IMPMGR_ReleasePtinfo(this: *mut IMPMGR, p0: u32) -> () {
    let address = crate::resolve(0x4f9c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveInternalRefs@IMPMGR@@QEAAXXZ
pub unsafe fn IMPMGR_RemoveInternalRefs(this: *mut IMPMGR) -> () {
    let address = crate::resolve(0x4fa5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetPtinfo@IMPMGR@@AEAAJIPEAUITypeInfo@@H@Z
pub unsafe fn IMPMGR_SetPtinfo(this: *mut IMPMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x4fab8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, u32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@IMPMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn IMPMGR_Write(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4fbec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?WriteLayoutEntries@IMPMGR@@QEAAJPEAVSTREAM@@H@Z
pub unsafe fn IMPMGR_WriteLayoutEntries(this: *mut IMPMGR, p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x4fd44);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut IMPMGR, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?QueryProtocol@DEFN_TYPEBIND@@UEAAPEAXPEBG@Z
pub unsafe fn DEFN_TYPEBIND_QueryProtocol(this: *mut DEFN_TYPEBIND, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x4fdf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DEFN_TYPEBIND, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0DYN_TYPEMEMBERS@@QEAA@XZ
pub unsafe fn DYN_TYPEMEMBERS_DYN_TYPEMEMBERS() -> () {
    let address = crate::resolve(0x4fe50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> () = ::core::mem::transmute(address);
    f()
}

/// Dtor | PDB Internal | ABI __cdecl | ??1DYN_TYPEMEMBERS@@IEAA@XZ
pub unsafe fn DYN_TYPEMEMBERS_DYN_TYPEMEMBERS_2(this: *mut DYN_TYPEMEMBERS) -> () {
    let address = crate::resolve(0x4ff60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1PROPERTY_NODE@@QEAA@XZ
pub unsafe fn PROPERTY_NODE_PROPERTY_NODE(this: *mut PROPERTY_NODE) -> () {
    let address = crate::resolve(0x4ff98);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut PROPERTY_NODE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@DYN_TYPEMEMBERS@@UEAAXXZ
pub unsafe fn DYN_TYPEMEMBERS_AddRef(this: *mut DYN_TYPEMEMBERS) -> () {
    let address = crate::resolve(0x4ffd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocHmembers@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_AllocHmembers(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x50048);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildBindNameTable@DYN_TYPEMEMBERS@@QEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_BuildBindNameTable(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x5038c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BuildNameCache@DYN_TYPEMEMBERS@@QEAAJI@Z
pub unsafe fn DYN_TYPEMEMBERS_BuildNameCache(this: *mut DYN_TYPEMEMBERS, p0: u32) -> i32 {
    let address = crate::resolve(0x5047c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?GenerateOverrides@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_GenerateOverrides(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x5071c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSize@DYN_TYPEMEMBERS@@UEAAIXZ
pub unsafe fn DYN_TYPEMEMBERS_GetSize(this: *mut DYN_TYPEMEMBERS) -> u32 {
    let address = crate::resolve(0x507e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetSizeAlignmentOfHtdefnUdt@DYN_TYPEMEMBERS@@QEAAJIPEAI0@Z
pub unsafe fn DYN_TYPEMEMBERS_GetSizeAlignmentOfHtdefnUdt(this: *mut DYN_TYPEMEMBERS, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@DYN_TYPEMEMBERS@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
pub unsafe fn DYN_TYPEMEMBERS_Init(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x50cdc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsHresultSub@FUNC_DEFN@@QEBAHXZ
pub unsafe fn FUNC_DEFN_IsHresultSub(this: *const FUNC_DEFN) -> i32 {
    let address = crate::resolve(0x50dc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const FUNC_DEFN) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Layout@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_Layout(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x50e08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?LayoutMembers@DYN_TYPEMEMBERS@@IEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_LayoutMembers(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x510d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeLaidOut@DYN_TYPEMEMBERS@@UEAAJXZ
pub unsafe fn DYN_TYPEMEMBERS_MakeLaidOut(this: *mut DYN_TYPEMEMBERS) -> i32 {
    let address = crate::resolve(0x513c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PnodeOfHlnam@PROPERTY_NODE@@QEAAPEAU1@I@Z
pub unsafe fn PROPERTY_NODE_PnodeOfHlnam(this: *mut PROPERTY_NODE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5141c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut PROPERTY_NODE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEMEMBERS_Read(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5143c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@DYN_TYPEMEMBERS@@UEAAXXZ
pub unsafe fn DYN_TYPEMEMBERS_Release(this: *mut DYN_TYPEMEMBERS) -> () {
    let address = crate::resolve(0x514c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateBinderOptimization@DYN_TYPEMEMBERS@@IEAAJIIH@Z
pub unsafe fn DYN_TYPEMEMBERS_UpdateBinderOptimization(this: *mut DYN_TYPEMEMBERS, p0: u32, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x514d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, u32, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateNameCacheOfBaseClass@DYN_TYPEMEMBERS@@IEAAJPEAUITypeInfo@@I@Z
pub unsafe fn DYN_TYPEMEMBERS_UpdateNameCacheOfBaseClass(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x5167c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VerifyProperties@@YAJPEAVDYN_TYPEROOT@@PEAUPROPERTY_NODE@@@Z
pub unsafe fn VerifyProperties(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x51b20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_TYPEMEMBERS@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_TYPEMEMBERS_Write(this: *mut DYN_TYPEMEMBERS, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52168);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_TYPEMEMBERS, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1TYPE_DATA@@QEAA@XZ
pub unsafe fn TYPE_DATA_TYPE_DATA(this: *mut TYPE_DATA) -> () {
    let address = crate::resolve(0x521f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocArrayDescriptor@TYPE_DATA@@AEAAJIPEAG@Z
pub unsafe fn TYPE_DATA_AllocArrayDescriptor(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52224);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z
pub unsafe fn TYPE_DATA_AllocFuncDefn(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x522b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocMbrVarDefn@TYPE_DATA@@AEAAJPEAGI@Z
pub unsafe fn TYPE_DATA_AllocMbrVarDefn(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x52348);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocTypeDefn@TYPE_DATA@@AEAAJIQEAW4TYPEDESCKIND@@PEAG@Z
pub unsafe fn TYPE_DATA_AllocTypeDefn(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x523c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocVardefnPredeclared@TYPE_DATA@@QEAAJXZ
pub unsafe fn TYPE_DATA_AllocVardefnPredeclared(this: *mut TYPE_DATA) -> i32 {
    let address = crate::resolve(0x52448);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocVirtualFuncDefn@TYPE_DATA@@AEAAJPEAGI@Z
pub unsafe fn TYPE_DATA_AllocVirtualFuncDefn(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x52618);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AppendMbrVarDefn@TYPE_DATA@@AEAAXI@Z
pub unsafe fn TYPE_DATA_AppendMbrVarDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x526bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DefnSize@TYPE_DEFN@@QEAAIXZ
pub unsafe fn TYPE_DEFN_DefnSize(this: *mut TYPE_DEFN) -> u32 {
    let address = crate::resolve(0x5273c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DEFN) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeArrayDescriptor@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeArrayDescriptor(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x527a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeFuncDefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeFuncDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x527dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeMbrVarDefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeMbrVarDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x52960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeTypeDefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeTypeDefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x52a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FreeTypeDefnResources@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_FreeTypeDefnResources(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x52a88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HdefnOfHmember@TYPE_DATA@@QEAAIKPEAI@Z
pub unsafe fn TYPE_DATA_HdefnOfHmember(this: *mut TYPE_DATA, p0: u32, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x52b40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?HfdefnOfHmember@TYPE_DATA@@QEBAIKI@Z
pub unsafe fn TYPE_DATA_HfdefnOfHmember(this: *const TYPE_DATA, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x52bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const TYPE_DATA, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@TYPE_DATA@@QEAAJPEAVSHEAP_MGR@@PEAVDYN_TYPEROOT@@@Z
pub unsafe fn TYPE_DATA_Init(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52c10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn TYPE_DATA_Read(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x52ca4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseDllentrydefn@TYPE_DATA@@QEAAXI@Z
pub unsafe fn TYPE_DATA_ReleaseDllentrydefn(this: *mut TYPE_DATA, p0: u32) -> () {
    let address = crate::resolve(0x52f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SizeofConstVal@TYPE_DATA@@QEAAIPEAVVAR_DEFN@@I@Z
pub unsafe fn TYPE_DATA_SizeofConstVal(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x52fc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@TYPE_DATA@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn TYPE_DATA_Write(this: *mut TYPE_DATA, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53030);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut TYPE_DATA, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocDllentrydefn@ENTRYMGR@@AEAAJPEAIIH@Z
pub unsafe fn ENTRYMGR_AllocDllentrydefn(this: *mut ENTRYMGR, p0: *mut ::core::ffi::c_void, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x53324);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, *mut ::core::ffi::c_void, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DllEntryNameOfHchunk@ENTRYMGR@@QEAAJIPEADI@Z
pub unsafe fn ENTRYMGR_DllEntryNameOfHchunk(this: *mut ENTRYMGR, p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x533b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAddressOfDllentry@ENTRYMGR@@QEAAJIPEAPEAX@Z
pub unsafe fn ENTRYMGR_GetAddressOfDllentry(this: *mut ENTRYMGR, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53404);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn ENTRYMGR_Read(this: *mut ENTRYMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5362c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@ENTRYMGR@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn ENTRYMGR_Write(this: *mut ENTRYMGR, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x53700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ENTRYMGR, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@GEN_DTINFO@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn GEN_DTINFO_GetIDsOfNames(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x537c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetInvokeArgs@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagVARIANT@@PEAXPEAPEAUINVOKEARGS@@PEAIH@Z
pub unsafe fn GEN_DTINFO_GetInvokeArgs(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void, p8: i32) -> i32 {
    let address = crate::resolve(0x53ce8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@GEN_DTINFO@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn GEN_DTINFO_Invoke(this: *mut GEN_DTINFO, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x543c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?VariantVtOfHtdefn@GEN_DTINFO@@QEAAJIPEAVTYPE_DATA@@HPEAGPEAU_GUID@@PEAPEAUIRecordInfo@@1@Z
pub unsafe fn GEN_DTINFO_VariantVtOfHtdefn(this: *mut GEN_DTINFO, p0: u32, p1: *mut ::core::ffi::c_void, p2: i32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54da8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_DTINFO, u32, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_EDYN_BINDNAME_TABLE@@UEAAPEAXI@Z
pub unsafe fn DYN_BINDNAME_TABLE_vector_deleting_destructor(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x54e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GDYN_BINDNAME_TABLE@@UEAAPEAXI@Z
pub unsafe fn DYN_BINDNAME_TABLE_scalar_deleting_destructor(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x54e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddHdefn@DYN_BINDNAME_TABLE@@QEAAXI@Z
pub unsafe fn DYN_BINDNAME_TABLE_AddHdefn(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> () {
    let address = crate::resolve(0x54e64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindIndexOfHlnam@DYN_BINDNAME_TABLE@@IEBAIII@Z
pub unsafe fn DYN_BINDNAME_TABLE_FindIndexOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32, p1: u32) -> u32 {
    let address = crate::resolve(0x54ecc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBucketOfHlnam@DYN_BINDNAME_TABLE@@IEBAII@Z
pub unsafe fn DYN_BINDNAME_TABLE_GetBucketOfHlnam(this: *const DYN_BINDNAME_TABLE, p0: u32) -> u32 {
    let address = crate::resolve(0x54f38);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*const DYN_BINDNAME_TABLE, u32) -> u32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_BINDNAME_TABLE_Read(this: *mut DYN_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x54f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTable@DYN_BINDNAME_TABLE@@QEAAXXZ
pub unsafe fn DYN_BINDNAME_TABLE_ReleaseTable(this: *mut DYN_BINDNAME_TABLE) -> () {
    let address = crate::resolve(0x54ff4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTableSize@DYN_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn DYN_BINDNAME_TABLE_SetTableSize(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x5502c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?TraverseDefnList@DYN_BINDNAME_TABLE@@IEAAJI@Z
pub unsafe fn DYN_BINDNAME_TABLE_TraverseDefnList(this: *mut DYN_BINDNAME_TABLE, p0: u32) -> i32 {
    let address = crate::resolve(0x550c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@DYN_BINDNAME_TABLE@@QEAAJPEAVSTREAM@@@Z
pub unsafe fn DYN_BINDNAME_TABLE_Write(this: *mut DYN_BINDNAME_TABLE, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55244);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut DYN_BINDNAME_TABLE, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetItemCustomData@CTypeLib2@@QEAAJKPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeLib2_GetItemCustomData(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x555c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCTypeLib2@@QEAAPEAXI@Z
pub unsafe fn CTypeLib2_scalar_deleting_destructor(this: *mut CTypeLib2, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x5582c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReadInfoRefs@CTypeLib2@@QEAAJXZ
pub unsafe fn CTypeLib2_ReadInfoRefs(this: *mut CTypeLib2) -> i32 {
    let address = crate::resolve(0x55858);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ULongMult@@YAJKKPEAK@Z
pub unsafe fn ULongMult(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5588c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Unload@ElemInfoTable@@QEAAXXZ
pub unsafe fn ElemInfoTable_Unload(this: *mut ElemInfoTable) -> () {
    let address = crate::resolve(0x558b8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable) -> () = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseOutParamResources@@YAJPEAUtagVARIANT@@@Z
pub unsafe fn ReleaseOutParamResources(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55918);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?AddChunkToFreeList@HEAP@@AEAAXKK@Z
pub unsafe fn HEAP_AddChunkToFreeList(this: *mut HEAP, p0: u32, p1: u32) -> () {
    let address = crate::resolve(0x559ec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HEAP, u32, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDesc@CTypeInfo2@@UEAAJIPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_AddVarDesc(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AddressOfModuleFunc@CTypeInfo2@@QEAAJPEAVInfoDef@@PEAUtagFuncDescr@@PEAPEAX@Z
pub unsafe fn CTypeInfo2_AddressOfModuleFunc(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x55e88);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocVardescPredeclared@CTypeInfo2@@QEAAJPEAPEAUtagVARDESC@@@Z
pub unsafe fn CTypeInfo2_AllocVardescPredeclared(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x561e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CTypeInfo2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeInfo2_Bind(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindHname@CTypeInfo2@@QEAAJPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeInfo2_BindHname(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: u16, p4: i32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, u32, u16, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Method | PDB Internal | ABI __cdecl | ?BindHnameBase@CTypeInfo2@@QEAAJPEAVInfoDef@@HPEAGKKGHPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeInfo2_BindHnameBase(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: u32, p4: u32, p5: u16, p6: i32, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void, p9: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56648);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, u32, u32, u16, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CTypeInfo2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CTypeInfo2_BindType(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56840);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CTypeInfo2@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CTypeInfo2_CreateInstance(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DefineFuncAsDllEntry@CTypeInfo2@@UEAAJIPEAG0@Z
pub unsafe fn CTypeInfo2_DefineFuncAsDllEntry(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x569c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteFuncDesc@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_DeleteFuncDesc(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x56bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteImplType@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_DeleteImplType(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x56cd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteVarDesc@CTypeInfo2@@UEAAJI@Z
pub unsafe fn CTypeInfo2_DeleteVarDesc(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x56db0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteVarDescByMemId@CTypeInfo2@@UEAAJJ@Z
pub unsafe fn CTypeInfo2_DeleteVarDescByMemId(this: *mut CTypeInfo2, p0: i32) -> i32 {
    let address = crate::resolve(0x56e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CTypeInfo2@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllCustData(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllFuncCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllFuncCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllImplTypeCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllImplTypeCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56f30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllParamCustData@CTypeInfo2@@UEAAJIIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllParamCustData(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllVarCustData@CTypeInfo2@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetAllVarCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x56fd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CTypeInfo2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetCustData(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CTypeInfo2@@UEAAJJKPEAPEAGPEAK0@Z
pub unsafe fn CTypeInfo2_GetDocumentation2(this: *mut CTypeInfo2, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57230);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetFuncCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57490);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustDataInternal@CTypeInfo2@@QEAAJIKIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetFuncCustDataInternal(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x574d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetImplTypeCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57640);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetImplTypeCustDataInternal(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57670);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetParamCustData(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CTypeInfo2@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CTypeInfo2_GetTypeComp(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x577a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFlags@CTypeInfo2@@UEAAJPEAK@Z
pub unsafe fn CTypeInfo2_GetTypeFlags(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x577f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeKind@CTypeInfo2@@UEAAJPEAW4tagTYPEKIND@@@Z
pub unsafe fn CTypeInfo2_GetTypeKind(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_GetVarCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustDataInternal@CTypeInfo2@@QEAAJIPEBU_GUID@@PEAUtagVARIANT@@PEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeInfo2_GetVarCustDataInternal(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemId@CTypeInfo2@@UEAAJJPEAI@Z
pub unsafe fn CTypeInfo2_GetVarIndexOfMemId(this: *mut CTypeInfo2, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57950);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invalidate@CTypeInfo2@@UEAAJXZ
pub unsafe fn CTypeInfo2_Invalidate(this: *mut CTypeInfo2) -> i32 {
    let address = crate::resolve(0x579d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsNameHname@CTypeInfo2@@QEAAJPEAGKKHPEAPEAUNameEntry@@PEAJ@Z
pub unsafe fn CTypeInfo2_IsNameHname(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: i32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57a04);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void, u32, u32, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAlignment@CTypeInfo2@@UEAAJG@Z
pub unsafe fn CTypeInfo2_SetAlignment(this: *mut CTypeInfo2, p0: u16) -> i32 {
    let address = crate::resolve(0x57bf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u16) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetDocString@CTypeInfo2@@UEAAJPEAG@Z
pub unsafe fn CTypeInfo2_SetDocString(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57c90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetFuncCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57d10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncDocString@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetFuncDocString(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x57e30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetFuncHelpContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x57f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetFuncHelpStringContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetFuncHelpStringContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x58040);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpContext@CTypeInfo2@@UEAAJK@Z
pub unsafe fn CTypeInfo2_SetHelpContext(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x58140);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpStringContext@CTypeInfo2@@UEAAJK@Z
pub unsafe fn CTypeInfo2_SetHelpStringContext(this: *mut CTypeInfo2, p0: u32) -> i32 {
    let address = crate::resolve(0x581b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetImplTypeCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetImplTypeCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58220);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetName@CTypeInfo2@@UEAAJPEAG@Z
pub unsafe fn CTypeInfo2_SetName(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58300);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetParamCustData@CTypeInfo2@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetParamCustData(this: *mut CTypeInfo2, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetTypeDescAlias@CTypeInfo2@@UEAAJPEAUtagTYPEDESC@@@Z
pub unsafe fn CTypeInfo2_SetTypeDescAlias(this: *mut CTypeInfo2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58550);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarCustData@CTypeInfo2@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeInfo2_SetVarCustData(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarDocString@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetVarDocString(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x586e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetVarHelpContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x587c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarHelpStringContext@CTypeInfo2@@UEAAJIK@Z
pub unsafe fn CTypeInfo2_SetVarHelpStringContext(this: *mut CTypeInfo2, p0: u32, p1: u32) -> i32 {
    let address = crate::resolve(0x58880);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetVarName@CTypeInfo2@@UEAAJIPEAG@Z
pub unsafe fn CTypeInfo2_SetVarName(this: *mut CTypeInfo2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeInfo2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CTypeLib2@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CTypeLib2_Bind(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58a80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CTypeLib2_BindType(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x58fc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteTypeInfo@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_DeleteTypeInfo(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x590c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindAllNamesSlowly@CTypeLib2@@QEAAJPEAGKKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn CTypeLib2_FindAllNamesSlowly(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59278);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@CTypeLib2@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn CTypeLib2_FindName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59470);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CTypeLib2@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CTypeLib2_GetAllCustData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x596c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CTypeLib2@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CTypeLib2_GetCustData(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59700);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CTypeLib2@@UEAAJHKPEAPEAGPEAK0@Z
pub unsafe fn CTypeLib2_GetDocumentation2(this: *mut CTypeLib2, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2Helper@CTypeLib2@@QEAAJKKKKPEAPEAGPEAK0@Z
pub unsafe fn CTypeLib2_GetDocumentation2Helper(this: *mut CTypeLib2, p0: u32, p1: u32, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x597f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, u32, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetHelpFile@CTypeLib2@@QEAAJKPEAPEAG@Z
pub unsafe fn CTypeLib2_GetHelpFile(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59c10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibStatistics@CTypeLib2@@UEAAJPEAK0@Z
pub unsafe fn CTypeLib2_GetLibStatistics(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CTypeLib2@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CTypeLib2_GetTypeComp(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59df0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReleaseDesc@@YAXPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn ReleaseDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59e28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetAFileName@CTypeLib2@@QEAAJPEAGI@Z
pub unsafe fn CTypeLib2_SetAFileName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x59e84);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpFileName@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetHelpFileName(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59f50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetHelpStringDll@CTypeLib2@@UEAAJPEAG@Z
pub unsafe fn CTypeLib2_SetHelpStringDll(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x59f70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?SetLibFlags@CTypeLib2@@UEAAJI@Z
pub unsafe fn CTypeLib2_SetLibFlags(this: *mut CTypeLib2, p0: u32) -> i32 {
    let address = crate::resolve(0x59f90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?UpdateNameBindingInfo@CTypeLib2@@QEAAXKPEAUNameEntry@@@Z
pub unsafe fn CTypeLib2_UpdateNameBindingInfo(this: *mut CTypeLib2, p0: u32, p1: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x59fb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPtlibStdole2@CTypeLib2@@QEAAJPEAPEAUITypeLib@@@Z
pub unsafe fn CTypeLib2_GetPtlibStdole2(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a06c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrAIfExistsWithHashVal@CTypeLib2@@QEAAKPEADKPEAI@Z
pub unsafe fn CTypeLib2_HnameOfStrAIfExistsWithHashVal(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x5a0fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?HnameOfStrWIfExists@CTypeLib2@@QEAAJPEAGKPEAK@Z
pub unsafe fn CTypeLib2_HnameOfStrWIfExists(this: *mut CTypeLib2, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a1a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CTypeLib2, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?AddVarDescr@ElemInfoTable@@QEAAJIPEAK@Z
pub unsafe fn ElemInfoTable_AddVarDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a2b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?AdjustElemDescrs@ElemInfoTable@@QEAAXKIH@Z
pub unsafe fn ElemInfoTable_AdjustElemDescrs(this: *mut ElemInfoTable, p0: u32, p1: u32, p2: i32) -> () {
    let address = crate::resolve(0x5a338);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, u32, i32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteAllNames@ElemInfoTable@@QEAAXPEAVCTypeLib2@@@Z
pub unsafe fn ElemInfoTable_DeleteAllNames(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x5a4bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteElemDescr@ElemInfoTable@@QEAAXPEAVCTypeLib2@@I@Z
pub unsafe fn ElemInfoTable_DeleteElemDescr(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x5a544);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteFuncDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z
pub unsafe fn ElemInfoTable_DeleteFuncDescr(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x5a60c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?DeleteVarDescr@ElemInfoTable@@QEAAJPEAVCTypeLib2@@I@Z
pub unsafe fn ElemInfoTable_DeleteVarDescr(this: *mut ElemInfoTable, p0: *mut ::core::ffi::c_void, p1: u32) -> i32 {
    let address = crate::resolve(0x5a698);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ExpandFuncDescr@ElemInfoTable@@QEAAJKPEAPEAUtagFuncDescr@@@Z
pub unsafe fn ElemInfoTable_ExpandFuncDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a6dc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?ExpandVarDescr@ElemInfoTable@@QEAAJKPEAPEAUtagVarDescr@@@Z
pub unsafe fn ElemInfoTable_ExpandVarDescr(this: *mut ElemInfoTable, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a888);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemid@ElemInfoTable@@QEAAJJPEAI@Z
pub unsafe fn ElemInfoTable_GetVarIndexOfMemid(this: *mut ElemInfoTable, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5a968);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ElemInfoTable, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetBstr@@YAJAEAPEAG0PEAUtagVARIANT@@@Z
pub unsafe fn GetBstr(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x5b67c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Div128By96@@YAKPEAK0@Z
pub unsafe fn Div128By96(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x605c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FullDiv64By32@@YAKPEA_KK@Z
pub unsafe fn FullDiv64By32(p0: *mut ::core::ffi::c_void, p1: u32) -> u32 {
    let address = crate::resolve(0x607c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SearchScale@@YAHKKH@Z
pub unsafe fn SearchScale(p0: u32, p1: u32, p2: i32) -> i32 {
    let address = crate::resolve(0x60854);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?BRECORD_GetCbRec@@YAXPEAKPEAE0@Z
pub unsafe fn BRECORD_GetCbRec(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x618f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ULongAdd_RpcRaiseIfFailed@@YAXKKPEAK@Z
pub unsafe fn ULongAdd_RpcRaiseIfFailed(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x63d18);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?nls_number_to_bstr@@YAJKKPEAGPEAPEAGH@Z
pub unsafe fn nls_number_to_bstr(p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x66f48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?AllocInvokeArgs@CDispTypeInfo@@AEAAJIPEAPEAUtagINVOKEARGS@@@Z
pub unsafe fn CDispTypeInfo_AllocInvokeArgs(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6922c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CDispTypeInfo@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn CDispTypeInfo_GetDocumentation(this: *mut CDispTypeInfo, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x693c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CDispTypeInfo@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn CDispTypeInfo_GetFuncDesc(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69430);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CDispTypeInfo@@UEAAJPEAPEAGIPEAJ@Z
pub unsafe fn CDispTypeInfo_GetIDsOfNames(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x695d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetInvokeArgs@CDispTypeInfo@@AEAAJPEAUtagMETHODDATA@@GPEAUtagDISPPARAMS@@PEAPEAUtagINVOKEARGS@@PEAI@Z
pub unsafe fn CDispTypeInfo_GetInvokeArgs(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: u16, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69714);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CDispTypeInfo@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn CDispTypeInfo_GetNames(this: *mut CDispTypeInfo, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69960);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CDispTypeInfo@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CDispTypeInfo_GetRefTypeInfo(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CDispTypeInfo@@UEAAJIPEAK@Z
pub unsafe fn CDispTypeInfo_GetRefTypeOfImplType(this: *mut CDispTypeInfo, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69ab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CDispTypeInfo@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn CDispTypeInfo_GetTypeAttr(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CDispTypeInfo@@UEAAJPEAXJGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CDispTypeInfo_Invoke(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: i32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69ba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, i32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Method | PDB Internal | ABI __cdecl | ?PmdataOfDispid@CDispTypeInfo@@AEAAJJGPEAPEAUtagMETHODDATA@@@Z
pub unsafe fn CDispTypeInfo_PmdataOfDispid(this: *mut CDispTypeInfo, p0: i32, p1: u16, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69e1c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, i32, u16, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CDispTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDispTypeInfo_QueryInterface(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x69e60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDispTypeInfo@@UEAAKXZ
pub unsafe fn CDispTypeInfo_Release(this: *mut CDispTypeInfo) -> u32 {
    let address = crate::resolve(0x69ec0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@CDispTypeInfo@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn CDispTypeInfo_ReleaseFuncDesc(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x69ef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseInvokeArgs@CDispTypeInfo@@AEAAXPEAUtagINVOKEARGS@@@Z
pub unsafe fn CDispTypeInfo_ReleaseInvokeArgs(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x69f20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@CDispTypeInfo@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn CDispTypeInfo_ReleaseTypeAttr(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x69fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?StrICmp@CDispTypeInfo@@QEAAHPEAGH0H@Z
pub unsafe fn CDispTypeInfo_StrICmp(this: *mut CDispTypeInfo, p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32) -> i32 {
    let address = crate::resolve(0x69fc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispTypeInfo, *mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CStdDisp@@UEAAKXZ
pub unsafe fn CStdDisp_AddRef(this: *mut CStdDisp) -> u32 {
    let address = crate::resolve(0x6a0a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStdDisp@@SAJPEAUIUnknown@@PEAXPEAUITypeInfo@@PEAPEAU2@@Z
pub unsafe fn CStdDisp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a0c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CStdDisp@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z
pub unsafe fn CStdDisp_GetIDsOfNames(this: *mut CStdDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CStdDisp@@UEAAJIKPEAPEAUITypeInfo@@@Z
pub unsafe fn CStdDisp_GetTypeInfo(this: *mut CStdDisp, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a200);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CStdDisp@@UEAAJPEAI@Z
pub unsafe fn CStdDisp_GetTypeInfoCount(this: *mut CStdDisp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a250);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStdDisp@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CStdDisp_Invoke(this: *mut CStdDisp, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: u16, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp, i32, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStdDispUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStdDispUnkImpl_QueryInterface(this: *mut CStdDispUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDispUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStdDisp@@UEAAKXZ
pub unsafe fn CStdDisp_Release(this: *mut CStdDisp) -> u32 {
    let address = crate::resolve(0x6a380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStdDispUnkImpl@@UEAAKXZ
pub unsafe fn CStdDispUnkImpl_Release(this: *mut CStdDispUnkImpl) -> u32 {
    let address = crate::resolve(0x6a3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStdDispUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@COleAutomationPSFactory@@SAPEAUIPSFactoryBuffer@@XZ
pub unsafe fn COleAutomationPSFactory_Create() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6a4f8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?CreateProxy@COleAutomationPSFactory@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcProxyBuffer@@PEAPEAX@Z
pub unsafe fn COleAutomationPSFactory_CreateProxy(this: *mut COleAutomationPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a530);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateStub@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn COleAutomationPSFactory_CreateStub(this: *mut COleAutomationPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6a800);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@COleAutomationPSFactory@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn COleAutomationPSFactory_QueryInterface(this: *mut COleAutomationPSFactory, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6aa60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@COleAutomationPSFactory@@UEAAKXZ
pub unsafe fn COleAutomationPSFactory_Release(this: *mut COleAutomationPSFactory) -> u32 {
    let address = crate::resolve(0x6aac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut COleAutomationPSFactory) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ActualSize@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAKPEAG@Z
pub unsafe fn CRecordInfo_ActualSize(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6b9a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CopyTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAVCRecordInfo@@1H@Z
pub unsafe fn CopyTypeDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: i32) -> i32 {
    let address = crate::resolve(0x6c188);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CStubRecordInfoCF@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfoCF_CreateInstance(this: *mut CStubRecordInfoCF, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfoCF, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DispUDT@@YAHPEAUITypeInfo@@@Z
pub unsafe fn DispUDT(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c44c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FieldCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXK1@Z
pub unsafe fn CRecordInfo_FieldCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c6a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Free@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_Free(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6c970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetField@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_GetField(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6ca20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFieldNames@CRecordInfo@@UEAAJPEAKPEAPEAG@Z
pub unsafe fn CRecordInfo_GetFieldNames(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6cac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFieldNoCopy@CRecordInfo@@UEAAJPEAXPEBGPEAUtagVARIANT@@PEAPEAX@Z
pub unsafe fn CRecordInfo_GetFieldNoCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6cbd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetName@CRecordInfo@@UEAAJPEAPEAG@Z
pub unsafe fn CRecordInfo_GetName(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6cc80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRpcTypeMarshal@@YAJPEAUITypeInfo@@PEAPEAUITypeMarshal@@@Z
pub unsafe fn GetRpcTypeMarshal(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6cccc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CRecordInfo@@UEAAJPEAPEAUITypeInfo@@@Z
pub unsafe fn CRecordInfo_GetTypeInfo(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6cd80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?GrowByChunk@?$LinearCookieSegManager@$0BN@@@AEAAHXZ
pub unsafe fn LinearCookieSegManager_29_GrowByChunk(this: *mut LinearCookieSegManager_29) -> i32 {
    let address = crate::resolve(0x6cdc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?GrowByOne@?$LinearCookieSegManager@$0BN@@@AEAAHXZ
pub unsafe fn LinearCookieSegManager_29_GrowByOne(this: *mut LinearCookieSegManager_29) -> i32 {
    let address = crate::resolve(0x6ce94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut LinearCookieSegManager_29) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?IndexOfField@CRecordInfo@@UEAAJPEBGPEAK@Z
pub unsafe fn CRecordInfo_IndexOfField(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6cf00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsMatchingType@CRecordInfo@@UEAAHPEAUIRecordInfo@@@Z
pub unsafe fn CRecordInfo_IsMatchingType(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6d0e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsTrusted@CRecordInfo@@SAHPEAUIRecordInfo@@@Z
pub unsafe fn CRecordInfo_IsTrusted(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6d14c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_MakeVar(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6d1d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?MakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAPEAUtagSAFEARRAY@@PEAXKPEAUtagVARIANT@@PEAPEAX@Z
pub unsafe fn CRecordInfo_MakeVarNoCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6d8a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?Marshal@CRecordInfo@@UEAAJPEAXK0KPEAEPEAK@Z
pub unsafe fn CRecordInfo_Marshal(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6dd30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?MarshalInterface@CRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAXK2K@Z
pub unsafe fn CRecordInfo_MarshalInterface(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32, p4: *mut ::core::ffi::c_void, p5: u32) -> i32 {
    let address = crate::resolve(0x6de20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?PutField@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_PutField(this: *mut CRecordInfo, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6df60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?PutFieldNoCopy@CRecordInfo@@UEAAJKPEAXPEBGPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_PutFieldNoCopy(this: *mut CRecordInfo, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubRecordInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfo_QueryInterface(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e0c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordCreate@CRecordInfo@@UEAAPEAXXZ
pub unsafe fn CRecordInfo_RecordCreate(this: *mut CRecordInfo) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordCreateCopy@CRecordInfo@@UEAAJPEAXPEAPEAX@Z
pub unsafe fn CRecordInfo_RecordCreateCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e170);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordDestroy@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_RecordDestroy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e2b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RecordInit@CRecordInfo@@UEAAJPEAX@Z
pub unsafe fn CRecordInfo_RecordInit(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e2f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Remove@HashTable@@QEAAPEAVCRecordInfo@@AEBU_GUID@@@Z
pub unsafe fn HashTable_Remove(this: *mut HashTable, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x6e320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut HashTable, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?RemoveInd@@YAXPEAUtagVARIANT@@@Z
pub unsafe fn RemoveInd(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x6e3e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Size@CRecordInfo@@UEAAJPEAXK0PEAK@Z
pub unsafe fn CRecordInfo_Size(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e4f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVar@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVar(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6e5c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVarNoCopy@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVarNoCopy(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6ecd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVarNoCopyRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVarNoCopyRef(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f180);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?TakeVarRef@CRecordInfo@@UEAAJPEAUtagTYPEDESC@@PEAXKPEAUtagVARIANT@@@Z
pub unsafe fn CRecordInfo_TakeVarRef(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Unmarshal@CRecordInfo@@UEAAJPEAXKKPEAEPEAK@Z
pub unsafe fn CRecordInfo_Unmarshal(this: *mut CRecordInfo, p0: *mut ::core::ffi::c_void, p1: u32, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f4c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CRecordInfo, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Method | PDB Internal | ABI __cdecl | ?UnmarshalInterface@CStubRecordInfo@@UEAAJPEAUIStream@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubRecordInfo_UnmarshalInterface(this: *mut CStubRecordInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f5a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubRecordInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VtTdescToVar@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z
pub unsafe fn VtTdescToVar(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x6f788);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?_SafeArrayReleaseData@@YAXPEAX_NK@Z
pub unsafe fn SafeArrayReleaseData(p0: *mut ::core::ffi::c_void, p1: bool, p2: u32) -> () {
    let address = crate::resolve(0x708d4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, bool, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DuplicateString@@YAPEAGPEAG@Z
pub unsafe fn DuplicateString(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x72304);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetUserInfo@@YAXPEAPEAD@Z
pub unsafe fn GetUserInfo(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7237c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?IntOfString@@YAJKPEAGPEAH1@Z
pub unsafe fn IntOfString(p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x724e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIntOverflow@@YAHHH@Z
pub unsafe fn IsIntOverflow(p0: i32, p1: i32) -> i32 {
    let address = crate::resolve(0x730b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsPrefix@@YAIPEBGI0PEBUtagDATEINFO@@@Z
pub unsafe fn IsPrefix(p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> u32 {
    let address = crate::resolve(0x730e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsSameUser@@YAHPEAD0@Z
pub unsafe fn IsSameUser(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x73468);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ResizeExtraPool@@YAJPEAUtagDATEINFO@@H@Z
pub unsafe fn ResizeExtraPool(p0: *mut ::core::ffi::c_void, p1: i32) -> i32 {
    let address = crate::resolve(0x738cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?FormatVarToNum@@YAJPEAUtagVARIANT@@0K@Z
pub unsafe fn FormatVarToNum(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> i32 {
    let address = crate::resolve(0x755a4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetMediumDateFormat@@YAXAEAPEAEK@Z
pub unsafe fn GetMediumDateFormat(p0: *mut ::core::ffi::c_void, p1: u32) -> () {
    let address = crate::resolve(0x7578c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNlsFormat@@YAXKAEAPEAEK@Z
pub unsafe fn GetNlsFormat(p0: u32, p1: *mut ::core::ffi::c_void, p2: u32) -> () {
    let address = crate::resolve(0x75878);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(u32, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ParseFormatString@@YAJPEAGHPEAEHHHK@Z
pub unsafe fn ParseFormatString(p0: *mut ::core::ffi::c_void, p1: i32, p2: *mut ::core::ffi::c_void, p3: i32, p4: i32, p5: i32, p6: u32) -> i32 {
    let address = crate::resolve(0x75a40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, *mut ::core::ffi::c_void, i32, i32, i32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?TokenizeNumericFormat@@YAJPEAEHHHHHHI@Z
pub unsafe fn TokenizeNumericFormat(p0: *mut ::core::ffi::c_void, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: u32) -> i32 {
    let address = crate::resolve(0x7682c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32, i32, i32, i32, i32, u32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsValidDate@@YAJN@Z
pub unsafe fn IsValidDate(p0: f64) -> i32 {
    let address = crate::resolve(0x795d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(f64) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProxUniv@@QEAA@XZ
pub unsafe fn CProxUniv_CProxUniv(this: *mut CProxUniv) -> () {
    let address = crate::resolve(0x79600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCProxUniv@@QEAAPEAXI@Z
pub unsafe fn CProxUniv_scalar_deleting_destructor(this: *mut CProxUniv, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x796d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCStreamOnBuffer@@QEAAPEAXI@Z
pub unsafe fn CStreamOnBuffer_scalar_deleting_destructor(this: *mut CStreamOnBuffer, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x796fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CacheFuncDescs@CProxUniv@@QEAAJPEAUITypeInfo@@@Z
pub unsafe fn CProxUniv_CacheFuncDescs(this: *mut CProxUniv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79728);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?CanWeRemoteIt@@YAJPEAUITypeInfo@@PEAPEAU1@PEAGPEAH@Z
pub unsafe fn CanWeRemoteIt(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x798f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPriv@CProxUniv@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CProxUniv_CPriv_Connect(this: *mut CProxUniv_CPriv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79af0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubUniv@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubUniv_Connect(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79b60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubUniv@@UEAAKXZ
pub unsafe fn CStubUniv_CountRefs(this: *mut CStubUniv) -> u32 {
    let address = crate::resolve(0x79bd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAU2@@Z
pub unsafe fn CProxUniv_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79bec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubUniv@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubUniv_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x79db4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPriv@CProxUniv@@UEAAXXZ
pub unsafe fn CProxUniv_CPriv_Disconnect(this: *mut CProxUniv_CPriv) -> () {
    let address = crate::resolve(0x79e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubUniv@@UEAAXXZ
pub unsafe fn CStubUniv_Disconnect(this: *mut CStubUniv) -> () {
    let address = crate::resolve(0x79ee0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DispatchMethod@CStubUniv@@QEAAJH@Z
pub unsafe fn CStubUniv_DispatchMethod(this: *mut CStubUniv, p0: i32) -> i32 {
    let address = crate::resolve(0x79f40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, i32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVtableSize@CVtableSizeCache@@SAJAEBU_GUID@@PEAK@Z
pub unsafe fn CVtableSizeCache_GetVtableSize(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a3c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubUniv_Invoke(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7a5c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubUniv@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubUniv_IsIIDSupported(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7a740);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Lookup@CVtableSizeCache@@CAPEAUVtableSize@1@AEBU_GUID@@PEAH@Z
pub unsafe fn CVtableSizeCache_Lookup(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7a76c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?PSInit@CProxUniv@@QEAAJXZ
pub unsafe fn CProxUniv_PSInit(this: *mut CProxUniv) -> i32 {
    let address = crate::resolve(0x7a7fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?PSInit@CStubUniv@@QEAAJXZ
pub unsafe fn CStubUniv_PSInit(this: *mut CStubUniv) -> i32 {
    let address = crate::resolve(0x7a9a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPriv@CProxUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CProxUniv_CPriv_QueryInterface(this: *mut CProxUniv_CPriv, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7aac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubUniv@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubUniv_QueryInterface(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ab80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPriv@CProxUniv@@UEAAKXZ
pub unsafe fn CProxUniv_CPriv_Release(this: *mut CProxUniv_CPriv) -> u32 {
    let address = crate::resolve(0x7ac20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubUniv@@UEAAKXZ
pub unsafe fn CStubUniv_Release(this: *mut CStubUniv) -> u32 {
    let address = crate::resolve(0x7ac60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalBuffer@CPriv@CProxUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z
pub unsafe fn CProxUniv_CPriv_ReleaseMarshalBuffer(this: *mut CProxUniv_CPriv, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7acc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv_CPriv, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalBuffer@CProxUniv@@QEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z
pub unsafe fn CProxUniv_ReleaseMarshalBuffer(this: *mut CProxUniv, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7acd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxUniv, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseMarshalBuffer@CStubUniv@@UEAAJPEAUtagRPCOLEMESSAGE@@KPEAUIUnknown@@@Z
pub unsafe fn CStubUniv_ReleaseMarshalBuffer(this: *mut CStubUniv, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ae40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubUniv, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?TryInvokeCall@@YAJPEAVCProxUniv@@PEAUIStream@@J@Z
pub unsafe fn TryInvokeCall(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x7b0c8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VarVtOfIface@@YAJPEAUITypeInfo@@PEAUtagTYPEATTR@@PEAGPEAU_GUID@@@Z
pub unsafe fn VarVtOfIface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VarVtOfTypeDesc@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z
pub unsafe fn VarVtOfTypeDesc(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?VarVtOfUDT@@YAJPEAUITypeInfo@@PEAUtagTYPEDESC@@PEAGPEAU_GUID@@@Z
pub unsafe fn VarVtOfUDT(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7b33c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?BRECORD_ValidateBuffer@@YAXPEAKPEAEIH@Z
pub unsafe fn BRECORD_ValidateBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: i32) -> () {
    let address = crate::resolve(0x7bac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, i32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SafeArray_RetrieveRecordSize@@YAIPEAKAEAVSafeBuffer@@H@Z
pub unsafe fn SafeArray_RetrieveRecordSize(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> u32 {
    let address = crate::resolve(0x7bcc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> u32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPDDispImpl@@QEAA@XZ
pub unsafe fn CPDDispImpl_CPDDispImpl(this: *mut CPDDispImpl) -> () {
    let address = crate::resolve(0x7be2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPDProxImpl@@QEAA@XZ
pub unsafe fn CPDProxImpl_CPDProxImpl(this: *mut CPDProxImpl) -> () {
    let address = crate::resolve(0x7be68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProxDisp@@AEAA@XZ
pub unsafe fn CProxDisp_CProxDisp(this: *mut CProxDisp) -> () {
    let address = crate::resolve(0x7beb8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxDisp) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPDDispImpl@@UEAAKXZ
pub unsafe fn CPDDispImpl_AddRef(this: *mut CPDDispImpl) -> u32 {
    let address = crate::resolve(0x7bef0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPDProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPDProxImpl_Connect(this: *mut CPDProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7bf20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxDisp@@SAPEAUIUnknown@@PEAU2@AEBU_GUID@@@Z
pub unsafe fn CProxDisp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7bf80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPDProxImpl@@UEAAXXZ
pub unsafe fn CPDProxImpl_Disconnect(this: *mut CPDProxImpl) -> () {
    let address = crate::resolve(0x7c010);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetIDsOfNames@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAGIKPEAJ@Z
pub unsafe fn CPDDispImpl_GetIDsOfNames(this: *mut CPDDispImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: u32, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CPDDispImpl@@UEAAJIKPEAPEAUITypeInfo@@@Z
pub unsafe fn CPDDispImpl_GetTypeInfo(this: *mut CPDDispImpl, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c0b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CPDDispImpl@@UEAAJPEAI@Z
pub unsafe fn CPDDispImpl_GetTypeInfoCount(this: *mut CPDDispImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c0f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CPDDispImpl@@UEAAJJAEBU_GUID@@KGPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAUtagEXCEPINFO@@PEAI@Z
pub unsafe fn CPDDispImpl_Invoke(this: *mut CPDDispImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: u16, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void, p7: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7c110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, i32, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6, p7)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPDDispImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPDDispImpl_QueryInterface(this: *mut CPDDispImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7cde0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPDProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPDProxImpl_QueryInterface(this: *mut CPDProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ce10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPDUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPDUnkImpl_QueryInterface(this: *mut CPDUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ce30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPDDispImpl@@UEAAKXZ
pub unsafe fn CPDDispImpl_Release(this: *mut CPDDispImpl) -> u32 {
    let address = crate::resolve(0x7cf10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPDProxImpl@@UEAAKXZ
pub unsafe fn CPDProxImpl_Release(this: *mut CPDProxImpl) -> u32 {
    let address = crate::resolve(0x7cf40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPDUnkImpl@@UEAAKXZ
pub unsafe fn CPDUnkImpl_Release(this: *mut CPDUnkImpl) -> u32 {
    let address = crate::resolve(0x7cf60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CPDDispImpl@@UEAAJXZ
pub unsafe fn CPDDispImpl_SysKind(this: *mut CPDDispImpl) -> i32 {
    let address = crate::resolve(0x7cfb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPDDispImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPEVProxImpl@@QEAA@XZ
pub unsafe fn CPEVProxImpl_CPEVProxImpl(this: *mut CPEVProxImpl) -> () {
    let address = crate::resolve(0x7d0d8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPEVEnumVARIANTImpl@@UEAAKXZ
pub unsafe fn CPEVEnumVARIANTImpl_AddRef(this: *mut CPEVEnumVARIANTImpl) -> u32 {
    let address = crate::resolve(0x7d120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPSupErrSupImpl@@UEAAKXZ
pub unsafe fn CPSupErrSupImpl_AddRef(this: *mut CPSupErrSupImpl) -> u32 {
    let address = crate::resolve(0x7d120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTITypeInfoImpl@@UEAAKXZ
pub unsafe fn CPTITypeInfoImpl_AddRef(this: *mut CPTITypeInfoImpl) -> u32 {
    let address = crate::resolve(0x7d120);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Clone@CPEVEnumVARIANTImpl@@UEAAJPEAPEAUIEnumVARIANT@@@Z
pub unsafe fn CPEVEnumVARIANTImpl_Clone(this: *mut CPEVEnumVARIANTImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d150);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPEVProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPEVProxImpl_Connect(this: *mut CPEVProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPSupErrProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPSupErrProxImpl_Connect(this: *mut CPSupErrProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPTIProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPTIProxImpl_Connect(this: *mut CPTIProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d260);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxEnumVARIANT@@SAPEAUIUnknown@@PEAU2@@Z
pub unsafe fn CProxEnumVARIANT_Create(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7d2b4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPEVProxImpl@@UEAAXXZ
pub unsafe fn CPEVProxImpl_Disconnect(this: *mut CPEVProxImpl) -> () {
    let address = crate::resolve(0x7d320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPSupErrProxImpl@@UEAAXXZ
pub unsafe fn CPSupErrProxImpl_Disconnect(this: *mut CPSupErrProxImpl) -> () {
    let address = crate::resolve(0x7d320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPTIProxImpl@@UEAAXXZ
pub unsafe fn CPTIProxImpl_Disconnect(this: *mut CPTIProxImpl) -> () {
    let address = crate::resolve(0x7d320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Next@CPEVEnumVARIANTImpl@@UEAAJKPEAUtagVARIANT@@PEAK@Z
pub unsafe fn CPEVEnumVARIANTImpl_Next(this: *mut CPEVEnumVARIANTImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPEVEnumVARIANTImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPEVEnumVARIANTImpl_QueryInterface(this: *mut CPEVEnumVARIANTImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d5d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSupErrSupImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSupErrSupImpl_QueryInterface(this: *mut CPSupErrSupImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d5d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTITypeInfoImpl_QueryInterface(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d5d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPEVProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPEVProxImpl_QueryInterface(this: *mut CPEVProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d600);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPEVUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPEVUnkImpl_QueryInterface(this: *mut CPEVUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7d620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPEVEnumVARIANTImpl@@UEAAKXZ
pub unsafe fn CPEVEnumVARIANTImpl_Release(this: *mut CPEVEnumVARIANTImpl) -> u32 {
    let address = crate::resolve(0x7d6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSupErrSupImpl@@UEAAKXZ
pub unsafe fn CPSupErrSupImpl_Release(this: *mut CPSupErrSupImpl) -> u32 {
    let address = crate::resolve(0x7d6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTITypeInfoImpl@@UEAAKXZ
pub unsafe fn CPTITypeInfoImpl_Release(this: *mut CPTITypeInfoImpl) -> u32 {
    let address = crate::resolve(0x7d6e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPEVProxImpl@@UEAAKXZ
pub unsafe fn CPEVProxImpl_Release(this: *mut CPEVProxImpl) -> u32 {
    let address = crate::resolve(0x7d710);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPEVUnkImpl@@UEAAKXZ
pub unsafe fn CPEVUnkImpl_Release(this: *mut CPEVUnkImpl) -> u32 {
    let address = crate::resolve(0x7d730);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Reset@CPEVEnumVARIANTImpl@@UEAAJXZ
pub unsafe fn CPEVEnumVARIANTImpl_Reset(this: *mut CPEVEnumVARIANTImpl) -> i32 {
    let address = crate::resolve(0x7d780);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Skip@CPEVEnumVARIANTImpl@@UEAAJK@Z
pub unsafe fn CPEVEnumVARIANTImpl_Skip(this: *mut CPEVEnumVARIANTImpl, p0: u32) -> i32 {
    let address = crate::resolve(0x7d860);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPEVEnumVARIANTImpl, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPTIProxImpl@@QEAA@XZ
pub unsafe fn CPTIProxImpl_CPTIProxImpl(this: *mut CPTIProxImpl) -> () {
    let address = crate::resolve(0x7d96c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxTypeInfo@@SAPEAUIUnknown@@PEAU2@H@Z
pub unsafe fn CProxTypeInfo_Create(p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x7d9ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CPTITypeInfoImpl@@UEAAJPEAUIUnknown@@AEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTITypeInfoImpl_CreateInstance(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7da30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseDanglingParamDesc@@YAXPEAUtagPARAMDESC@@@Z
pub unsafe fn DoReleaseDanglingParamDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7db94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseDanglingTypeDesc@@YAXPEAUtagTYPEDESC@@@Z
pub unsafe fn DoReleaseDanglingTypeDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7dbcc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseFuncDesc@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn DoReleaseFuncDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7dc64);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DoReleaseVarDesc@@YAXPEAUtagVARDESC@@@Z
pub unsafe fn DoReleaseVarDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x7dcf8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CPTITypeInfoImpl@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllCustData(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllFuncCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllFuncCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e0c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllImplTypeCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllImplTypeCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllParamCustData@CPTITypeInfoImpl@@UEAAJIIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllParamCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e160);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllVarCustData@CPTITypeInfoImpl@@UEAAJIPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTITypeInfoImpl_GetAllVarCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e1c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeLib@@PEAI@Z
pub unsafe fn CPTITypeInfoImpl_GetContainingTypeLib(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CPTITypeInfoImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetCustData(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e3b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustDataProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@KPEAUtagCUSTDATA@@@Z
pub unsafe fn GetCustDataProxy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CPTITypeInfoImpl@@UEAAJJKPEAPEAGPEAK0@Z
pub unsafe fn CPTITypeInfoImpl_GetDocumentation2(this: *mut CPTITypeInfoImpl, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e9a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CPTITypeInfoImpl@@UEAAJJPEAPEAG0PEAK0@Z
pub unsafe fn CPTITypeInfoImpl_GetDocumentation(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7e9e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentationX@CPTITypeInfoImpl@@EEAAJJPEAPEAG0PEAK0KK@Z
pub unsafe fn CPTITypeInfoImpl_GetDocumentationX(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let address = crate::resolve(0x7ea20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetFuncCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ee00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagFUNCDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_GetFuncDesc(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7ee60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetImplTypeCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CPTITypeInfoImpl@@UEAAJIPEAH@Z
pub unsafe fn CPTITypeInfoImpl_GetImplTypeFlags(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CPTITypeInfoImpl@@UEAAJJPEAPEAGIPEAI@Z
pub unsafe fn CPTITypeInfoImpl_GetNames(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParamCustData@CPTITypeInfoImpl@@UEAAJIIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetParamCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f6f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CPTITypeInfoImpl@@UEAAJKPEAPEAUITypeInfo@@@Z
pub unsafe fn CPTITypeInfoImpl_GetRefTypeInfo(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f760);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CPTITypeInfoImpl@@UEAAJIPEAK@Z
pub unsafe fn CPTITypeInfoImpl_GetRefTypeOfImplType(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7f8c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CPTITypeInfoImpl@@UEAAJPEAPEAUtagTYPEATTR@@@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeAttr(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7fa50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CPTITypeInfoImpl@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeComp(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7fc20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFlags@CPTITypeInfoImpl@@UEAAJPEAK@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeFlags(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7fd40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeKind@CPTITypeInfoImpl@@UEAAJPEAW4tagTYPEKIND@@@Z
pub unsafe fn CPTITypeInfoImpl_GetTypeKind(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x7feb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustData@CPTITypeInfoImpl@@UEAAJIAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTITypeInfoImpl_GetVarCustData(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80020);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CPTITypeInfoImpl@@UEAAJIPEAPEAUtagVARDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_GetVarDesc(this: *mut CPTITypeInfoImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80080);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemId@CPTITypeInfoImpl@@UEAAJJPEAI@Z
pub unsafe fn CPTITypeInfoImpl_GetVarIndexOfMemId(this: *mut CPTITypeInfoImpl, p0: i32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, i32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVariantProxy@@YAJPEAK0AEBU_GUID@@PEAUIRpcChannelBuffer@@K1PEAUtagVARIANT@@@Z
pub unsafe fn GetVariantProxy(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x80400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTIProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTIProxImpl_QueryInterface(this: *mut CPTIProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x808d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTIUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTIUnkImpl_QueryInterface(this: *mut CPTIUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x808f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTIProxImpl@@UEAAKXZ
pub unsafe fn CPTIProxImpl_Release(this: *mut CPTIProxImpl) -> u32 {
    let address = crate::resolve(0x809e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTIUnkImpl@@UEAAKXZ
pub unsafe fn CPTIUnkImpl_Release(this: *mut CPTIUnkImpl) -> u32 {
    let address = crate::resolve(0x80a00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTIUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseFuncDesc@CPTITypeInfoImpl@@UEAAXPEAUtagFUNCDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_ReleaseFuncDesc(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x80a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTypeAttr@CPTITypeInfoImpl@@UEAAXPEAUtagTYPEATTR@@@Z
pub unsafe fn CPTITypeInfoImpl_ReleaseTypeAttr(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x80a60);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseVarDesc@CPTITypeInfoImpl@@UEAAXPEAUtagVARDESC@@@Z
pub unsafe fn CPTITypeInfoImpl_ReleaseVarDesc(this: *mut CPTITypeInfoImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x80a70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTITypeInfoImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPTLibProxImpl@@QEAA@XZ
pub unsafe fn CPTLibProxImpl_CPTLibProxImpl(this: *mut CPTLibProxImpl) -> () {
    let address = crate::resolve(0x81194);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTCompTypeCompImpl@@UEAAKXZ
pub unsafe fn CPTCompTypeCompImpl_AddRef(this: *mut CPTCompTypeCompImpl) -> u32 {
    let address = crate::resolve(0x811e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CPTLibTypeLibImpl@@UEAAKXZ
pub unsafe fn CPTLibTypeLibImpl_AddRef(this: *mut CPTLibTypeLibImpl) -> u32 {
    let address = crate::resolve(0x811e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPTLibProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPTLibProxImpl_Connect(this: *mut CPTLibProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxTypeLib@@SAPEAUIUnknown@@PEAU2@H@Z
pub unsafe fn CProxTypeLib_Create(p0: *mut ::core::ffi::c_void, p1: i32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x81270);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, i32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPTCompProxImpl@@UEAAXXZ
pub unsafe fn CPTCompProxImpl_Disconnect(this: *mut CPTCompProxImpl) -> () {
    let address = crate::resolve(0x812f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CPTLibProxImpl@@UEAAXXZ
pub unsafe fn CPTLibProxImpl_Disconnect(this: *mut CPTLibProxImpl) -> () {
    let address = crate::resolve(0x812f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DoGetTypeInfoCount@CPTLibTypeLibImpl@@QEAAJPEAI@Z
pub unsafe fn CPTLibTypeLibImpl_DoGetTypeInfoCount(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81334);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAJ0@Z
pub unsafe fn CPTLibTypeLibImpl_FindName(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CPTLibTypeLibImpl@@UEAAJPEAUtagCUSTDATA@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetAllCustData(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAUtagVARIANT@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetCustData(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation2@CPTLibTypeLibImpl@@UEAAJHKPEAPEAGPEAK0@Z
pub unsafe fn CPTLibTypeLibImpl_GetDocumentation2(this: *mut CPTLibTypeLibImpl, p0: i32, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x818c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, i32, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CPTLibTypeLibImpl@@UEAAJHPEAPEAG0PEAK0@Z
pub unsafe fn CPTLibTypeLibImpl_GetDocumentation(this: *mut CPTLibTypeLibImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81900);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentationX@CPTLibTypeLibImpl@@EEAAJHPEAPEAG0PEAK0KK@Z
pub unsafe fn CPTLibTypeLibImpl_GetDocumentationX(this: *mut CPTLibTypeLibImpl, p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: u32, p6: u32) -> i32 {
    let address = crate::resolve(0x81940);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5, p6)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@CPTLibTypeLibImpl@@UEAAJPEAPEAUtagTLIBATTR@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetLibAttr(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81d50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibStatistics@CPTLibTypeLibImpl@@UEAAJPEAK0@Z
pub unsafe fn CPTLibTypeLibImpl_GetLibStatistics(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x81eb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CPTLibTypeLibImpl@@UEAAJPEAPEAUITypeComp@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeComp(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82070);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CPTLibTypeLibImpl@@UEAAJIPEAPEAUITypeInfo@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfo(this: *mut CPTLibTypeLibImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82190);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CPTLibTypeLibImpl@@UEAAIXZ
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfoCount(this: *mut CPTLibTypeLibImpl) -> u32 {
    let address = crate::resolve(0x822f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAUITypeInfo@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfoOfGuid(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82320);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@CPTLibTypeLibImpl@@UEAAJIPEAW4tagTYPEKIND@@@Z
pub unsafe fn CPTLibTypeLibImpl_GetTypeInfoType(this: *mut CPTLibTypeLibImpl, p0: u32, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82480);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@CPTLibTypeLibImpl@@UEAAJPEAGKPEAH@Z
pub unsafe fn CPTLibTypeLibImpl_IsName(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82610);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTLibProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTLibProxImpl_QueryInterface(this: *mut CPTLibProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82850);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTCompTypeCompImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTCompTypeCompImpl_QueryInterface(this: *mut CPTCompTypeCompImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTLibTypeLibImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTLibTypeLibImpl_QueryInterface(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTLibUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTLibUnkImpl_QueryInterface(this: *mut CPTLibUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x828a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?ReadLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z
pub unsafe fn ReadLibAttr(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82978);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTLibProxImpl@@UEAAKXZ
pub unsafe fn CPTLibProxImpl_Release(this: *mut CPTLibProxImpl) -> u32 {
    let address = crate::resolve(0x82b00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTCompTypeCompImpl@@UEAAKXZ
pub unsafe fn CPTCompTypeCompImpl_Release(this: *mut CPTCompTypeCompImpl) -> u32 {
    let address = crate::resolve(0x82b20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTLibTypeLibImpl@@UEAAKXZ
pub unsafe fn CPTLibTypeLibImpl_Release(this: *mut CPTLibTypeLibImpl) -> u32 {
    let address = crate::resolve(0x82b20);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTLibUnkImpl@@UEAAKXZ
pub unsafe fn CPTLibUnkImpl_Release(this: *mut CPTLibUnkImpl) -> u32 {
    let address = crate::resolve(0x82b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ReleaseTLibAttr@CPTLibTypeLibImpl@@UEAAXPEAUtagTLIBATTR@@@Z
pub unsafe fn CPTLibTypeLibImpl_ReleaseTLibAttr(this: *mut CPTLibTypeLibImpl, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x82ba0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CPTLibTypeLibImpl@@QEAAJXZ
pub unsafe fn CPTLibTypeLibImpl_SysKind(this: *mut CPTLibTypeLibImpl) -> i32 {
    let address = crate::resolve(0x82bc8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTLibTypeLibImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?WriteLibAttr@@YAJPEAUIStream@@PEAUtagTLIBATTR@@@Z
pub unsafe fn WriteLibAttr(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82d28);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPTCompProxImpl@@QEAA@XZ
pub unsafe fn CPTCompProxImpl_CPTCompProxImpl(this: *mut CPTCompProxImpl) -> () {
    let address = crate::resolve(0x82e5c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CPTCompTypeCompImpl@@UEAAJPEAGKGPEAPEAUITypeInfo@@PEAW4tagDESCKIND@@PEATtagBINDPTR@@@Z
pub unsafe fn CPTCompTypeCompImpl_Bind(this: *mut CPTCompTypeCompImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: u16, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x82ea0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl, *mut ::core::ffi::c_void, u32, u16, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3, p4, p5)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CPTCompTypeCompImpl@@UEAAJPEAGKPEAPEAUITypeInfo@@PEAPEAUITypeComp@@@Z
pub unsafe fn CPTCompTypeCompImpl_BindType(this: *mut CPTCompTypeCompImpl, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x831f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2, p3)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CPTCompProxImpl@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CPTCompProxImpl_Connect(this: *mut CPTCompProxImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83400);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxTypeComp@@SAPEAUIUnknown@@PEAU2@@Z
pub unsafe fn CProxTypeComp_Create(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x83460);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTCompProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTCompProxImpl_QueryInterface(this: *mut CPTCompProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x834d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPTCompUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPTCompUnkImpl_QueryInterface(this: *mut CPTCompUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x834f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTCompProxImpl@@UEAAKXZ
pub unsafe fn CPTCompProxImpl_Release(this: *mut CPTCompProxImpl) -> u32 {
    let address = crate::resolve(0x835a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPTCompUnkImpl@@UEAAKXZ
pub unsafe fn CPTCompUnkImpl_Release(this: *mut CPTCompUnkImpl) -> u32 {
    let address = crate::resolve(0x835c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CPTCompTypeCompImpl@@QEAAJXZ
pub unsafe fn CPTCompTypeCompImpl_SysKind(this: *mut CPTCompTypeCompImpl) -> i32 {
    let address = crate::resolve(0x8360c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPTCompTypeCompImpl) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CPSupErrProxImpl@@QEAA@XZ
pub unsafe fn CPSupErrProxImpl_CPSupErrProxImpl(this: *mut CPSupErrProxImpl) -> () {
    let address = crate::resolve(0x8376c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CProxSupportErrorInfo@@SAPEAUIUnknown@@PEAU2@@Z
pub unsafe fn CProxSupportErrorInfo_Create(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x837ac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(p0)
}

/// Method | PDB Internal | ABI __cdecl | ?InterfaceSupportsErrorInfo@CPSupErrSupImpl@@UEAAJAEBU_GUID@@@Z
pub unsafe fn CPSupErrSupImpl_InterfaceSupportsErrorInfo(this: *mut CPSupErrSupImpl, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrSupImpl, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSupErrProxImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSupErrProxImpl_QueryInterface(this: *mut CPSupErrProxImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83970);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CPSupErrUnkImpl@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CPSupErrUnkImpl_QueryInterface(this: *mut CPSupErrUnkImpl, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83990);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrUnkImpl, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSupErrProxImpl@@UEAAKXZ
pub unsafe fn CPSupErrProxImpl_Release(this: *mut CPSupErrProxImpl) -> u32 {
    let address = crate::resolve(0x83a50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrProxImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CPSupErrUnkImpl@@UEAAKXZ
pub unsafe fn CPSupErrUnkImpl_Release(this: *mut CPSupErrUnkImpl) -> u32 {
    let address = crate::resolve(0x83a70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CPSupErrUnkImpl) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubDisp@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubDisp_Connect(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83ac0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubDisp@@UEAAKXZ
pub unsafe fn CStubDisp_CountRefs(this: *mut CStubDisp) -> u32 {
    let address = crate::resolve(0x83b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubEnumVARIANT@@UEAAKXZ
pub unsafe fn CStubEnumVARIANT_CountRefs(this: *mut CStubEnumVARIANT) -> u32 {
    let address = crate::resolve(0x83b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubSupportErrorInfo@@UEAAKXZ
pub unsafe fn CStubSupportErrorInfo_CountRefs(this: *mut CStubSupportErrorInfo) -> u32 {
    let address = crate::resolve(0x83b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubTypeComp@@UEAAKXZ
pub unsafe fn CStubTypeComp_CountRefs(this: *mut CStubTypeComp) -> u32 {
    let address = crate::resolve(0x83b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubTypeInfo@@UEAAKXZ
pub unsafe fn CStubTypeInfo_CountRefs(this: *mut CStubTypeInfo) -> u32 {
    let address = crate::resolve(0x83b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubTypeLib@@UEAAKXZ
pub unsafe fn CStubTypeLib_CountRefs(this: *mut CStubTypeLib) -> u32 {
    let address = crate::resolve(0x83b30);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubDisp@@SAJPEAUIUnknown@@AEBU_GUID@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubDisp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83b4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubDisp@@UEAAXXZ
pub unsafe fn CStubDisp_Disconnect(this: *mut CStubDisp) -> () {
    let address = crate::resolve(0x83be0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubEnumVARIANT@@UEAAXXZ
pub unsafe fn CStubEnumVARIANT_Disconnect(this: *mut CStubEnumVARIANT) -> () {
    let address = crate::resolve(0x83be0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubSupportErrorInfo@@UEAAXXZ
pub unsafe fn CStubSupportErrorInfo_Disconnect(this: *mut CStubSupportErrorInfo) -> () {
    let address = crate::resolve(0x83be0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubTypeComp@@UEAAXXZ
pub unsafe fn CStubTypeComp_Disconnect(this: *mut CStubTypeComp) -> () {
    let address = crate::resolve(0x83be0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubTypeInfo@@UEAAXXZ
pub unsafe fn CStubTypeInfo_Disconnect(this: *mut CStubTypeInfo) -> () {
    let address = crate::resolve(0x83be0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CStubTypeLib@@UEAAXXZ
pub unsafe fn CStubTypeLib_Disconnect(this: *mut CStubTypeLib) -> () {
    let address = crate::resolve(0x83be0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubDisp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubDisp_Invoke(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83ca0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubDisp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubDisp_IsIIDSupported(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x83da0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubDisp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubDisp_QueryInterface(this: *mut CStubDisp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubEnumVARIANT@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubEnumVARIANT_QueryInterface(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubSupportErrorInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubSupportErrorInfo_QueryInterface(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubTypeComp@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubTypeComp_QueryInterface(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubTypeInfo@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubTypeInfo_QueryInterface(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStubTypeLib@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStubTypeLib_QueryInterface(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83de0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubDisp@@UEAAKXZ
pub unsafe fn CStubDisp_Release(this: *mut CStubDisp) -> u32 {
    let address = crate::resolve(0x83e40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubDisp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubGetIDsOfNames@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubGetIDsOfNames(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x83e90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubGetTypeInfo@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubGetTypeInfo(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x84370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubGetTypeInfoCount@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubGetTypeInfoCount(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x844b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// CFunc | PDB Internal | ABI __cdecl | ?StubInvoke@@YAJPEAUIDispatch@@PEAUIStream@@@Z
pub unsafe fn StubInvoke(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x8454c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubEnumVARIANT@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubEnumVARIANT_Connect(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x84ad0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubEnumVARIANT@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubEnumVARIANT_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x84b3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubEnumVARIANT@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubEnumVARIANT_Invoke(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x84fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubEnumVARIANT@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubEnumVARIANT_IsIIDSupported(this: *mut CStubEnumVARIANT, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x850a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubEnumVARIANT@@UEAAKXZ
pub unsafe fn CStubEnumVARIANT_Release(this: *mut CStubEnumVARIANT) -> u32 {
    let address = crate::resolve(0x850e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubEnumVARIANT) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubTypeInfo@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubTypeInfo_Connect(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x85130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubTypeInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z
pub unsafe fn CStubTypeInfo_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x851c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?CreateInstance@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_CreateInstance(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x85240);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetContainingTypeLib@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetContainingTypeLib(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x8536c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x85454);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustDataStub@CStubTypeInfo@@QEAAJK@Z
pub unsafe fn CStubTypeInfo_GetCustDataStub(this: *mut CStubTypeInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x85584);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDllEntry@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetDllEntry(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x8589c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CStubTypeInfo@@QEAAJK@Z
pub unsafe fn CStubTypeInfo_GetDocumentation(this: *mut CStubTypeInfo, p0: u32) -> i32 {
    let address = crate::resolve(0x85aac);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetFuncCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x85db4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncDesc@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetFuncDesc(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x85f24);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetFuncIndexOfMemId@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetFuncIndexOfMemId(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x86094);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetImplTypeCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x861bc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetImplTypeFlags@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetImplTypeFlags(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x8632c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetNames@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetNames(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x86410);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetParamCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetParamCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x86668);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeInfo@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetRefTypeInfo(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x86820);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetRefTypeOfImplType@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetRefTypeOfImplType(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x86924);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeAttr@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeAttr(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x869fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeComp(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x86b2c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeFlags@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeFlags(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x86be0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeKind@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetTypeKind(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x86c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarCustData@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetVarCustData(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x86d08);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarDesc@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetVarDesc(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x86e78);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetVarIndexOfMemId@CStubTypeInfo@@QEAAJXZ
pub unsafe fn CStubTypeInfo_GetVarIndexOfMemId(this: *mut CStubTypeInfo) -> i32 {
    let address = crate::resolve(0x86fe8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubTypeInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubTypeInfo_Invoke(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x870d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubTypeInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubTypeInfo_IsIIDSupported(this: *mut CStubTypeInfo, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x87370);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubTypeInfo@@UEAAKXZ
pub unsafe fn CStubTypeInfo_Release(this: *mut CStubTypeInfo) -> u32 {
    let address = crate::resolve(0x873d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubTypeLib@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubTypeLib_Connect(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x87420);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubTypeLib@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@H@Z
pub unsafe fn CStubTypeLib_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: i32) -> i32 {
    let address = crate::resolve(0x874b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, i32) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?FindName@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_FindName(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x87534);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetAllCustData@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetAllCustData(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x87810);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetCustData@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetCustData(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x87938);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetDocumentation@CStubTypeLib@@QEAAJK@Z
pub unsafe fn CStubTypeLib_GetDocumentation(this: *mut CStubTypeLib, p0: u32) -> i32 {
    let address = crate::resolve(0x87a68);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibAttr@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetLibAttr(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x87dc0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetLibStatistics@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetLibStatistics(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x87e74);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeComp@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeComp(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x87f48);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfo@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfo(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x88000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoCount@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfoCount(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x880f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoOfGuid@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfoOfGuid(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x88158);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetTypeInfoType@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_GetTypeInfoType(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x88274);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubTypeLib@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubTypeLib_Invoke(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x88360);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubTypeLib@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubTypeLib_IsIIDSupported(this: *mut CStubTypeLib, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x88500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsName@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_IsName(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x88554);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubTypeLib@@UEAAKXZ
pub unsafe fn CStubTypeLib_Release(this: *mut CStubTypeLib) -> u32 {
    let address = crate::resolve(0x886a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CStubTypeComp@@QEAAJXZ
pub unsafe fn CStubTypeComp_SysKind(this: *mut CStubTypeComp) -> i32 {
    let address = crate::resolve(0x886f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?SysKind@CStubTypeLib@@QEAAJXZ
pub unsafe fn CStubTypeLib_SysKind(this: *mut CStubTypeLib) -> i32 {
    let address = crate::resolve(0x886f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeLib) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Bind@CStubTypeComp@@QEAAJXZ
pub unsafe fn CStubTypeComp_Bind(this: *mut CStubTypeComp) -> i32 {
    let address = crate::resolve(0x8879c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?BindType@CStubTypeComp@@QEAAJXZ
pub unsafe fn CStubTypeComp_BindType(this: *mut CStubTypeComp) -> i32 {
    let address = crate::resolve(0x88a4c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubTypeComp@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubTypeComp_Connect(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x88b90);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubTypeComp@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubTypeComp_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x88bfc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubTypeComp@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubTypeComp_Invoke(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x88c70);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubTypeComp@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubTypeComp_IsIIDSupported(this: *mut CStubTypeComp, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x88d40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubTypeComp@@UEAAKXZ
pub unsafe fn CStubTypeComp_Release(this: *mut CStubTypeComp) -> u32 {
    let address = crate::resolve(0x88d80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubTypeComp) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CStubSupportErrorInfo@@UEAAJPEAUIUnknown@@@Z
pub unsafe fn CStubSupportErrorInfo_Connect(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x88dd0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@CStubSupportErrorInfo@@SAJPEAUIUnknown@@PEAPEAUIRpcStubBuffer@@@Z
pub unsafe fn CStubSupportErrorInfo_Create(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x88e3c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CStubSupportErrorInfo@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CStubSupportErrorInfo_Invoke(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x88fb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubSupportErrorInfo@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubSupportErrorInfo_IsIIDSupported(this: *mut CStubSupportErrorInfo, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x89060);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStubSupportErrorInfo@@UEAAKXZ
pub unsafe fn CStubSupportErrorInfo_Release(this: *mut CStubSupportErrorInfo) -> u32 {
    let address = crate::resolve(0x890a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubSupportErrorInfo) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UITypeInfo@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_ITypeInfo_ComPtr_struct_ITypeInfo(this: *mut Microsoft_WRL_ComPtr_struct_ITypeInfo) -> () {
    let address = crate::resolve(0x896e4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_ITypeInfo) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_ECDispStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CDispStubWrapper_vector_deleting_destructor(this: *mut CDispStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x89750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCDispStubWrapper@@UEAAPEAXI@Z
pub unsafe fn CDispStubWrapper_scalar_deleting_destructor(this: *mut CDispStubWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x89750);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?CountRefs@CStubWrapper@@UEAAKXZ
pub unsafe fn CStubWrapper_CountRefs(this: *mut CStubWrapper) -> u32 {
    let address = crate::resolve(0x897c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerQueryInterface@CStubWrapper@@UEAAJPEAPEAX@Z
pub unsafe fn CStubWrapper_DebugServerQueryInterface(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x89830);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?DebugServerRelease@CStubWrapper@@UEAAXPEAX@Z
pub unsafe fn CStubWrapper_DebugServerRelease(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x89870);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Invoke@CDispStubWrapper@@UEAAJPEAUtagRPCOLEMESSAGE@@PEAUIRpcChannelBuffer@@@Z
pub unsafe fn CDispStubWrapper_Invoke(this: *mut CDispStubWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x898b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Accessor | PDB Internal | ABI __cdecl | ?IsIIDSupported@CStubWrapper@@UEAAPEAUIRpcStubBuffer@@AEBU_GUID@@@Z
pub unsafe fn CStubWrapper_IsIIDSupported(this: *mut CStubWrapper, p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x89b00);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStubWrapper, *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CDispWrapper@CDispStubWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CDispStubWrapper_CDispWrapper_QueryInterface(this: *mut CDispStubWrapper_CDispWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x89b50);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper_CDispWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CDispWrapper@CDispStubWrapper@@UEAAKXZ
pub unsafe fn CDispStubWrapper_CDispWrapper_Release(this: *mut CDispStubWrapper_CDispWrapper) -> u32 {
    let address = crate::resolve(0x89bb0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CDispStubWrapper_CDispWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// CFunc | PDB Internal | ABI __cdecl | ?DispUnmarshalInterfaceAndRelease@@YAJPEAUIStream@@@Z
pub unsafe fn DispUnmarshalInterfaceAndRelease(p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9a168);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Win16ScodeFromWin32Scode@@YAJJ@Z
pub unsafe fn Win16ScodeFromWin32Scode(p0: i32) -> i32 {
    let address = crate::resolve(0x9cc58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?Win32ScodeFromWin16Scode@@YAJJ@Z
pub unsafe fn Win32ScodeFromWin16Scode(p0: i32) -> i32 {
    let address = crate::resolve(0x9ccf0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32) -> i32 = ::core::mem::transmute(address);
    f(p0)
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CStreamOnBuffer@@QEAA@PEAUIRpcChannelBuffer@@PEAUtagRPCOLEMESSAGE@@AEBU_GUID@@K@Z
pub unsafe fn CStreamOnBuffer_CStreamOnBuffer(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: u32) -> () {
    let address = crate::resolve(0x9cf10);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2, p3)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CStreamOnBuffer@@QEAA@XZ
pub unsafe fn CStreamOnBuffer_CStreamOnBuffer_2(this: *mut CStreamOnBuffer) -> () {
    let address = crate::resolve(0x9cfb4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Call@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_Call(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x9d000);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CStreamOnBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CStreamOnBuffer_QueryInterface(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9d0d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?Read@CStreamOnBuffer@@UEAAJPEAXKPEAK@Z
pub unsafe fn CStreamOnBuffer_Read(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9d130);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CStreamOnBuffer@@UEAAKXZ
pub unsafe fn CStreamOnBuffer_Release(this: *mut CStreamOnBuffer) -> u32 {
    let address = crate::resolve(0x9d1b0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ResetBuffer@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_ResetBuffer(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x9d210);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?ResizeBuffer@CStreamOnBuffer@@UEAAJK@Z
pub unsafe fn CStreamOnBuffer_ResizeBuffer(this: *mut CStreamOnBuffer, p0: u32) -> i32 {
    let address = crate::resolve(0x9d290);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?RewindBuffer@CStreamOnBuffer@@UEAAJXZ
pub unsafe fn CStreamOnBuffer_RewindBuffer(this: *mut CStreamOnBuffer) -> i32 {
    let address = crate::resolve(0x9d330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer) -> i32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Write@CStreamOnBuffer@@UEAAJPEBXKPEAK@Z
pub unsafe fn CStreamOnBuffer_Write(this: *mut CStreamOnBuffer, p0: *mut ::core::ffi::c_void, p1: u32, p2: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9d3f0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CStreamOnBuffer, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1, p2)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetPrimaryInterface@@YAJPEAUITypeInfo@@PEAPEAU1@@Z
pub unsafe fn GetPrimaryInterface(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9d4a8);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CCritSecLock@ATL@@QEAA@XZ
pub unsafe fn ATL_CCritSecLock_CCritSecLock(this: *mut ATL_CCritSecLock) -> () {
    let address = crate::resolve(0x9dab0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL_CCritSecLock) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?AtlThrowImpl@ATL@@YAXJ@Z
pub unsafe fn ATL_AtlThrowImpl(this: *mut ATL, p0: i32) -> () {
    let address = crate::resolve(0x9db9c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ATL, i32) -> () = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@?$RefCountMap@PEAUtagSAFEARRAY@@@@QEAAJPEAUtagSAFEARRAY@@@Z
pub unsafe fn RefCountMap_struct_tagSAFEARRAY_Increment(this: *mut RefCountMap_struct_tagSAFEARRAY, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9dbc4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_struct_tagSAFEARRAY, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Increment@?$RefCountMap@PEAX@@QEAAJPEAX@Z
pub unsafe fn RefCountMap_void_Increment(this: *mut RefCountMap_void, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9dd58);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut RefCountMap_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Create@GDTINFO_CP@@SAPEAV1@XZ
pub unsafe fn GDTINFO_CP_Create() -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x9e42c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn() -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f()
}

/// Method | PDB Internal | ABI __cdecl | ?EnumConnectionPoints@GEN_CPCONTAINER@@UEAAJPEAPEAUIEnumConnectionPoints@@@Z
pub unsafe fn GEN_CPCONTAINER_EnumConnectionPoints(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9e480);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?EnumConnections@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIEnumConnections@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_EnumConnections(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9e4a0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetConnectionInterface@GEN_CONNECTIONPOINT@@UEAAJPEAU_GUID@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_GetConnectionInterface(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9e4c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Accessor | PDB Internal | ABI __cdecl | ?GetConnectionPointContainer@GEN_CONNECTIONPOINT@@UEAAJPEAPEAUIConnectionPointContainer@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_GetConnectionPointContainer(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9e4e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Method | PDB Internal | ABI __cdecl | ?Init@GEN_CONNECTIONPOINT@@QEAAJPEAVGEN_CPCONTAINER@@AEBU_GUID@@@Z
pub unsafe fn GEN_CONNECTIONPOINT_Init(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9e51c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GEN_CONNECTIONPOINT@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_CONNECTIONPOINT_QueryInterface(this: *mut GEN_CONNECTIONPOINT, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9e620);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CONNECTIONPOINT, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@GEN_CPCONTAINER@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn GEN_CPCONTAINER_QueryInterface(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9e6c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?RemoveConnectionPoint@GEN_CPCONTAINER@@QEAAJPEAVGEN_CONNECTIONPOINT@@@Z
pub unsafe fn GEN_CPCONTAINER_RemoveConnectionPoint(this: *mut GEN_CPCONTAINER, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9e73c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut GEN_CPCONTAINER, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeProxyPreCheck@@YAJPEAKPEAUtagDISPPARAMS@@PEAUtagVARIANT@@PEAIPEAPEAIPEAPEAU2@5@Z
pub unsafe fn InvokeProxyPreCheck(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9f78c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeStubPostCheck@@YAJJPEAUtagDISPPARAMS@@PEAUtagEXCEPINFO@@PEAGIPEAIPEAUtagVARIANT@@@Z
pub unsafe fn InvokeStubPostCheck(p0: i32, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void, p4: u32, p5: *mut ::core::ffi::c_void, p6: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9f8fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(i32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6)
}

/// CFunc | PDB Internal | ABI __cdecl | ?InvokeStubPreCheck@@YAJPEAUtagDISPPARAMS@@PEAPEAGKPEAPEAUtagVARIANT@@PEAPEAUtagEXCEPINFO@@PEAPEAIIPEAIPEAU2@@Z
pub unsafe fn InvokeStubPreCheck(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void, p5: *mut ::core::ffi::c_void, p6: u32, p7: *mut ::core::ffi::c_void, p8: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x9f9f4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

/// CFunc | PDB Internal | ABI __cdecl | ?SecureFuncDesc@@YAXPEAUtagFUNCDESC@@@Z
pub unsafe fn SecureFuncDesc(p0: *mut ::core::ffi::c_void) -> () {
    let address = crate::resolve(0x9fb94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void) -> () = ::core::mem::transmute(address);
    f(p0)
}

