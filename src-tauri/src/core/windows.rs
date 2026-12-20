use std::{
    ffi::c_void,
    hash::{DefaultHasher, Hash, Hasher},
    io::{self, ErrorKind},
    mem::size_of,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    path::Path,
    ptr::{null_mut, NonNull},
};
use tokio::net::windows::named_pipe::{
    ClientOptions, NamedPipeClient, NamedPipeServer, ServerOptions,
};
use windows_sys::Win32::{
    Foundation::{LocalFree, ERROR_PIPE_BUSY, ERROR_SUCCESS},
    Security::{
        Authorization::{
            ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
            GetSecurityInfo, SDDL_REVISION_1, SE_KERNEL_OBJECT,
        },
        GetTokenInformation, TokenUser, OWNER_SECURITY_INFORMATION, PSID, SECURITY_ATTRIBUTES,
        TOKEN_QUERY, TOKEN_USER,
    },
    Storage::FileSystem::SECURITY_IDENTIFICATION,
    System::Threading::{GetCurrentProcess, OpenProcessToken},
};

struct WinAllocation(NonNull<c_void>);

impl WinAllocation {
    fn new(ptr: *mut c_void) -> io::Result<Self> {
        NonNull::new(ptr)
            .map(Self)
            .ok_or_else(|| io::Error::other("Empty Windows security result"))
    }
}

impl Drop for WinAllocation {
    fn drop(&mut self) {
        // SAFETY: callers supply allocations returned by APIs that require LocalFree.
        unsafe {
            LocalFree(self.0.as_ptr());
        }
    }
}

fn sid_string(sid: PSID) -> io::Result<String> {
    let mut buffer = null_mut();
    // SAFETY: callers provide a live SID owned by a Windows token or descriptor.
    if unsafe { ConvertSidToStringSidW(sid, &mut buffer) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let _memory = WinAllocation::new(buffer.cast())?;
    // SAFETY: ConvertSidToStringSidW returns a NUL-terminated UTF-16 string.
    let len = (0..184)
        .find(|i| unsafe { *buffer.add(*i) == 0 })
        .ok_or_else(|| io::Error::other("Invalid Windows SID string length"))?;
    String::from_utf16(unsafe { std::slice::from_raw_parts(buffer, len) })
        .map_err(|error| io::Error::new(ErrorKind::InvalidData, error))
}

pub(super) fn current_sid() -> io::Result<String> {
    let mut raw = null_mut();
    // SAFETY: GetCurrentProcess returns a process pseudohandle and raw receives an owned token.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut raw) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let token = unsafe { OwnedHandle::from_raw_handle(raw.cast()) };
    let mut size = 0;
    unsafe {
        GetTokenInformation(
            token.as_raw_handle().cast(),
            TokenUser,
            null_mut(),
            0,
            &mut size,
        );
    }
    if size < size_of::<TOKEN_USER>() as u32 || size > 65536 {
        return Err(io::Error::other("Could not size the Windows user token"));
    }
    // Word alignment covers TOKEN_USER, which contains a pointer into this buffer.
    let mut data = vec![0usize; (size as usize).div_ceil(size_of::<usize>())];
    if unsafe {
        GetTokenInformation(
            token.as_raw_handle().cast(),
            TokenUser,
            data.as_mut_ptr().cast(),
            size,
            &mut size,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let user = unsafe { &*data.as_ptr().cast::<TOKEN_USER>() };
    sid_string(user.User.Sid)
}

pub struct Endpoint {
    name: String,
    sid: String,
}

impl Endpoint {
    pub fn new(dir: &Path) -> io::Result<Self> {
        let sid = current_sid()?;
        let mut profile = DefaultHasher::new();
        dir.hash(&mut profile);
        // The hash disambiguates local profiles. Only the OS SID authorizes access.
        let name = format!(r"\\.\pipe\AEGIS-Core-v1-{sid}-{:016x}", profile.finish());
        Ok(Self { name, sid })
    }

    pub async fn connect(&self) -> io::Result<NamedPipeClient> {
        let client = loop {
            match ClientOptions::new()
                .security_qos_flags(SECURITY_IDENTIFICATION)
                .open(&self.name)
            {
                Ok(client) => break client,
                Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY as i32) => {
                    tokio::time::sleep(std::time::Duration::from_millis(25)).await
                }
                Err(error) => return Err(error),
            }
        };
        let mut owner = null_mut();
        let mut descriptor = null_mut();
        // SAFETY: the live client handle and both mutable output pointers are valid.
        let result = unsafe {
            GetSecurityInfo(
                client.as_raw_handle().cast(),
                SE_KERNEL_OBJECT,
                OWNER_SECURITY_INFORMATION,
                &mut owner,
                null_mut(),
                null_mut(),
                null_mut(),
                &mut descriptor,
            )
        };
        if result != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(result as i32));
        }
        let _memory = WinAllocation::new(descriptor.cast())?;
        if owner.is_null() || sid_string(owner)? != self.sid {
            return Err(io::Error::new(
                ErrorKind::PermissionDenied,
                "Core pipe has a different owner",
            ));
        }
        Ok(client)
    }

    pub fn bind(&self) -> io::Result<Server> {
        // The owner and sole access entry are the current account, not the default pipe ACL.
        let sddl: Vec<u16> = format!("O:{}D:P(A;;GA;;;{})", self.sid, self.sid)
            .encode_utf16()
            .chain([0])
            .collect();
        let mut descriptor = null_mut();
        // SAFETY: the SDDL string is NUL-terminated and the output pointer is valid.
        if unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                null_mut(),
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        let _memory = WinAllocation::new(descriptor.cast())?;
        let mut attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor,
            bInheritHandle: 0,
        };
        // SAFETY: attributes and its descriptor remain live for the duration of CreateNamedPipe.
        let pipe = unsafe {
            ServerOptions::new()
                .first_pipe_instance(true)
                .reject_remote_clients(true)
                .create_with_security_attributes_raw(
                    &self.name,
                    (&mut attributes as *mut SECURITY_ATTRIBUTES).cast(),
                )
        }?;
        Ok(Server(pipe))
    }
}

pub struct Server(NamedPipeServer);

impl Server {
    pub async fn accept(&mut self) -> io::Result<&mut NamedPipeServer> {
        self.0.connect().await?;
        Ok(&mut self.0)
    }

    pub fn finish(&mut self) {
        let _ = self.0.disconnect();
    }
}
