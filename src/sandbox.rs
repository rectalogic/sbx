use std::{
    ffi::{CStr, CString},
    os::unix::process::CommandExt,
    process::Command,
    ptr,
};

use anyhow::{Context, anyhow};

use crate::profile::Profile;

pub struct Sandbox {
    profile: Profile,
}

impl Sandbox {
    pub fn new(profile: Profile) -> Self {
        Self { profile }
    }

    pub fn exec(self, mut command: Command) -> anyhow::Result<()> {
        let profile: CString = self.profile.try_into()?;
        let mut error = ptr::null_mut();
        let result = unsafe { sandbox_init(profile.as_ptr(), 0, &mut error) };
        if result == 0 {
            Err(command.exec().into())
        } else {
            unsafe {
                let error_text = CStr::from_ptr(error)
                    .to_str()
                    .context("sandbox_init failed")?
                    .to_owned();
                sandbox_free_error(error);
                Err(anyhow!("sandbox profile error: {error_text}"))
            }
        }
    }
}

unsafe extern "C" {
    fn sandbox_init(profile: *const i8, flags: u64, errorbuf: *mut *mut i8) -> i32;
    fn sandbox_free_error(errorbuf: *mut i8);
}
