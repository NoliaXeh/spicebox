#[repr(C)] pub struct salt_client { _priv: [u8;0] }

#[no_mangle] pub extern "C" fn salt_abi_version() -> u32 { 1 }
#[no_mangle] pub extern "C" fn salt_free(_p: *mut core::ffi::c_void) {}
