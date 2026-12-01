//! FFI bindings for `controls`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use crate::handles::*;

#[cfg_attr(target_os = "windows", link(name = "oleaut32", kind = "raw-dylib"))]
unsafe extern "C" {
}

/// Method | PDB Internal | ABI __cdecl | ?Allocate@CAllowedOutOfProcIIDList@@QEAAHK@Z
pub unsafe fn CAllowedOutOfProcIIDList_Allocate(this: *mut CAllowedOutOfProcIIDList, p0: u32) -> i32 {
    let address = crate::resolve(0x8808c);
    assert!(!address.is_null(), "target module is unavailable, mismatched, or RVA is out of bounds");
    let f: unsafe extern "C" fn(*mut CAllowedOutOfProcIIDList, u32) -> i32 = ::core::mem::transmute(address);
    f(this, p0)
}

