use std::io;
use std::ptr;

pub const MAP_SIZE: usize = 1 << 16;

pub struct SharedMap {
    id: i32,
    ptr: *mut u8,
}

impl SharedMap {
    pub fn new() -> io::Result<SharedMap> {
        unsafe {
            let id = libc::shmget(libc::IPC_PRIVATE, MAP_SIZE, libc::IPC_CREAT | 0o600);
            if id < 0 {
                return Err(io::Error::last_os_error());
            }

            let addr = libc::shmat(id, ptr::null(), 0);
            if addr as isize == -1 {
                let err = io::Error::last_os_error();
                libc::shmctl(id, libc::IPC_RMID, ptr::null_mut());
                return Err(err);
            }

            libc::shmctl(id, libc::IPC_RMID, ptr::null_mut());

            Ok(SharedMap { id, ptr: addr as *mut u8 })
        }
    }

    pub fn id(&self) -> i32 {
        self.id
    }

    pub fn as_slice(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.ptr, MAP_SIZE) }
    }

    pub fn clear(&mut self) {
        unsafe { ptr::write_bytes(self.ptr, 0, MAP_SIZE) }
    }
}

impl Drop for SharedMap {
    fn drop(&mut self) {
        unsafe {
            libc::shmdt(self.ptr as *const libc::c_void);
        }
    }
}
