use crate::shm::SharedMap;
use std::ffi::CString;
use std::fs;
use std::io;
use std::ptr;
use std::thread;
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitKind {
    Ok,
    Crash(i32),
    Timeout,
}

pub struct Executor {
    map: SharedMap,
    input_path: String,
    argv: Vec<CString>,
    envp: Vec<CString>,
    dev_null: i32,
}

impl Executor {
    pub fn new(cmd: &[String]) -> io::Result<Executor> {
        let map = SharedMap::new()?;
        let input_path = format!("/dev/shm/minifuzz_{}", std::process::id());

        let argv = cmd
            .iter()
            .map(|a| if a == "@@" { input_path.clone() } else { a.clone() })
            .map(|a| CString::new(a).unwrap())
            .collect();

        let envp = vec![
            CString::new(format!("MINIFUZZ_SHM_ID={}", map.id())).unwrap(),
            CString::new("ASAN_OPTIONS=abort_on_error=1:symbolize=0:detect_leaks=0").unwrap(),
        ];

        let dev_null = unsafe { libc::open(c"/dev/null".as_ptr(), libc::O_RDWR) };
        if dev_null < 0 {
            return Err(io::Error::last_os_error());
        }

        Ok(Executor { map, input_path, argv, envp, dev_null })
    }

    pub fn run(&mut self, input: &[u8]) -> io::Result<ExitKind> {
        fs::write(&self.input_path, input)?;
        self.map.clear();

        let mut argv_ptrs: Vec<*const libc::c_char> = self.argv.iter().map(|s| s.as_ptr()).collect();
        argv_ptrs.push(ptr::null());
        let mut envp_ptrs: Vec<*const libc::c_char> = self.envp.iter().map(|s| s.as_ptr()).collect();
        envp_ptrs.push(ptr::null());

        let pid = unsafe { libc::fork() };
        if pid < 0 {
            return Err(io::Error::last_os_error());
        }

        if pid == 0 {
            unsafe {
                libc::dup2(self.dev_null, 0);
                libc::dup2(self.dev_null, 1);
                libc::dup2(self.dev_null, 2);
                libc::execve(argv_ptrs[0], argv_ptrs.as_ptr(), envp_ptrs.as_ptr());
                libc::_exit(127);
            }
        }

        self.wait_child(pid)
    }

    pub fn map(&self) -> &[u8] {
        self.map.as_slice()
    }

    fn wait_child(&self, pid: libc::pid_t) -> io::Result<ExitKind> {
        let start = Instant::now();
        let mut status: libc::c_int = 0;
        loop {
            let r = unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) };
            if r == pid {
                break;
            }
            if r < 0 {
                return Err(io::Error::last_os_error());
            }
            if start.elapsed() > TIMEOUT {
                unsafe {
                    libc::kill(pid, libc::SIGKILL);
                    libc::waitpid(pid, &mut status, 0);
                }
                return Ok(ExitKind::Timeout);
            }
            thread::sleep(Duration::from_micros(100));
        }

        if libc::WIFSIGNALED(status) {
            Ok(ExitKind::Crash(libc::WTERMSIG(status)))
        } else {
            Ok(ExitKind::Ok)
        }
    }
}
