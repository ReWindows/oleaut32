//! FFI bindings for `accessibility`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "oleaut32", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Ctor | PDB Internal | ABI __cdecl | ??0CProxyWrapper@@QEAA@PEAUIUnknown@@AEBU_GUID@@K@Z
pub unsafe fn CProxyWrapper_CProxyWrapper(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: u32) -> () {
    let address = crate::resolve(0x1cdec);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void, u32) -> () = ::core::mem::transmute(address);
    f(p0, p1, p2)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIPackagedComProxyStubCatalogInternal@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IPackagedComProxyStubCatalogInternal_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IPackagedComProxyStubCatalogInternal) -> u32 {
    let address = crate::resolve(0x1d9c4);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IPackagedComProxyStubCatalogInternal) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CProxyWrapper@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CProxyWrapper_Connect(this: *mut CProxyWrapper, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x1f110);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxyWrapper, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CProxyWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CProxyWrapper_QueryInterface(this: *mut CProxyWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x36b80);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxyWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CProxyWrapper@@UEAAKXZ
pub unsafe fn CProxyWrapper_Release(this: *mut CProxyWrapper) -> u32 {
    let address = crate::resolve(0x372d0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxyWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCProxyWrapper@@QEAAPEAXI@Z
pub unsafe fn CProxyWrapper_scalar_deleting_destructor(this: *mut CProxyWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x372fc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxyWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1CProxyWrapper@@QEAA@XZ
pub unsafe fn CProxyWrapper_CProxyWrapper_2(this: *mut CProxyWrapper) -> () {
    let address = crate::resolve(0x37328);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxyWrapper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CProxyWrapper@@UEAAXXZ
pub unsafe fn CProxyWrapper_Disconnect(this: *mut CProxyWrapper) -> () {
    let address = crate::resolve(0x37500);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxyWrapper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CProxyWrapper@@UEAAKXZ
pub unsafe fn CProxyWrapper_AddRef(this: *mut CProxyWrapper) -> u32 {
    let address = crate::resolve(0x4db40);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxyWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

