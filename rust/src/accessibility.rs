//! FFI bindings for `accessibility`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "oleaut32", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Method | PDB Internal | ABI __cdecl | ?Disconnect@CProxyWrapper@@UEAAXXZ
pub unsafe fn CProxyWrapper_Disconnect(this: *mut CProxyWrapper) -> () {
    let address = crate::resolve(0x4330);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxyWrapper) -> () = ::core::mem::transmute(address);
    f(this)
}

/// Method | PDB Internal | ABI __cdecl | ?Connect@CProxyWrapper@@UEAAJPEAUIRpcChannelBuffer@@@Z
pub unsafe fn CProxyWrapper_Connect(this: *mut CProxyWrapper, p0: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x4380);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxyWrapper, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

/// Refcount | PDB Internal | ABI __cdecl | ?Release@CProxyWrapper@@UEAAKXZ
pub unsafe fn CProxyWrapper_Release(this: *mut CProxyWrapper) -> u32 {
    let address = crate::resolve(0x4440);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxyWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?QueryInterface@CProxyWrapper@@UEAAJAEBU_GUID@@PEAPEAX@Z
pub unsafe fn CProxyWrapper_QueryInterface(this: *mut CProxyWrapper, p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> i32 {
    let address = crate::resolve(0x44c0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxyWrapper, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> i32 = ::core::mem::transmute(address);
    f(this, p0, p1)
}

/// Method | PDB Internal | ABI __cdecl | ?InternalRelease@?$ComPtr@UIPackagedComProxyStubCatalogInternal@@@WRL@Microsoft@@IEAAKXZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IPackagedComProxyStubCatalogInternal_InternalRelease(this: *mut Microsoft_WRL_ComPtr_struct_IPackagedComProxyStubCatalogInternal) -> u32 {
    let address = crate::resolve(0x17614);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IPackagedComProxyStubCatalogInternal) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Refcount | PDB Internal | ABI __cdecl | ?AddRef@CProxyWrapper@@UEAAKXZ
pub unsafe fn CProxyWrapper_AddRef(this: *mut CProxyWrapper) -> u32 {
    let address = crate::resolve(0x180e0);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxyWrapper) -> u32 = ::core::mem::transmute(address);
    f(this)
}

/// Dtor | PDB Internal | ABI __cdecl | ??_GCProxyWrapper@@QEAAPEAXI@Z
pub unsafe fn CProxyWrapper_scalar_deleting_destructor(this: *mut CProxyWrapper, p0: u32) -> *mut ::core::ffi::c_void {
    let address = crate::resolve(0x2f7cc);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CProxyWrapper, u32) -> *mut ::core::ffi::c_void = ::core::mem::transmute(address);
    f(this, p0)
}

/// Dtor | PDB Internal | ABI __cdecl | ??1?$ComPtr@UIPackagedComProxyStubCatalogInternal@@@WRL@Microsoft@@QEAA@XZ
pub unsafe fn Microsoft_WRL_ComPtr_struct_IPackagedComProxyStubCatalogInternal_ComPtr_struct_IPackagedComProxyStubCatalogInternal(this: *mut Microsoft_WRL_ComPtr_struct_IPackagedComProxyStubCatalogInternal) -> () {
    let address = crate::resolve(0x2fb94);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut Microsoft_WRL_ComPtr_struct_IPackagedComProxyStubCatalogInternal) -> () = ::core::mem::transmute(address);
    f(this)
}

