use anyhow::{Context, anyhow};
use fork::{Fork, fork, waitpid};
use std::{
    ffi::{CStr, CString},
    os::{
        raw,
        unix::{ffi::OsStrExt, process::CommandExt},
    },
    process::Command,
    ptr, thread,
};

use crate::{profile::Profile, proxy::HttpProxy};

pub struct Sandbox {
    profile: Profile,
}

impl Sandbox {
    pub fn new(profile: Profile) -> Self {
        Self { profile }
    }

    pub fn spawn(mut self, mut command: Command) -> anyhow::Result<()> {
        if let Some(proxy) = self.profile.proxy.take() {
            let proxy_url = format!("http://localhost:{}", proxy.port());
            command
                .env("HTTP_PROXY", &proxy_url)
                .env("http_proxy", &proxy_url);
            thread::Builder::new()
                .name("proxy".to_string())
                .spawn(move || {
                    if let Err(err) = spawn_proxy(proxy) {
                        eprintln!("Failed to start proxy: {err:?}");
                    }
                })?;
        };
        match fork() {
            Ok(Fork::Parent(child)) => {
                waitpid(child).map_err(|err| anyhow!("waitpid failed: {err}"))
            }
            Ok(Fork::Child) => self.exec(command),
            Err(code) => Err(anyhow!("fork failed: {code}")),
        }
    }

    fn exec(self, mut command: Command) -> anyhow::Result<()> {
        let profile: CString = self.profile.try_into()?;
        let mut error = ptr::null_mut::<raw::c_char>();
        let home_path = CString::new(
            std::env::home_dir()
                .unwrap_or_default()
                .as_os_str()
                .as_bytes(),
        )
        .unwrap_or(c"".into());
        let parameters = [
            c"HOME".as_ptr(),
            home_path.as_ptr(),
            c"SBX_LOG_SUFFIX".as_ptr(),
            c"SBX".as_ptr(),
            c"SBX_LOG_ALLOW".as_ptr(),
            c"TRUE".as_ptr(), //XXX make configurable
            ptr::null_mut::<raw::c_char>(),
        ];
        let result = unsafe {
            sandbox_init_with_parameters(profile.as_ptr(), 0, parameters.as_ptr(), &mut error)
        };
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

#[tokio::main]
async fn spawn_proxy(proxy: HttpProxy) -> anyhow::Result<()> {
    proxy.serve().await
}

unsafe extern "C" {
    // fn sandbox_init(
    //     profile: *const raw::c_char,
    //     flags: u64,
    //     errorbuf: *mut *mut raw::c_char,
    // ) -> raw::c_int;
    fn sandbox_init_with_parameters(
        profile: *const raw::c_char,
        flags: u64,
        parameters: *const *const raw::c_char,
        errorbuf: *mut *mut raw::c_char,
    ) -> raw::c_int;
    fn sandbox_free_error(errorbuf: *mut raw::c_char);
}
