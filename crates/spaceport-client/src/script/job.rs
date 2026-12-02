//! A Windows job object the script child and every descendant it starts
//! belong to.
//!
//! Windows has no process group, so ending a child reaches that child alone. A
//! script that leaves a process behind is then still holding the output pipes
//! the runner reads, and a step that has already ended waits on a read that
//! never ends. A job object is the only thing that owns descendants too, and
//! ending one terminates every process in it, which closes the pipes.
//!
//! No maintained safe wrapper offers this without a runtime, and the calls are
//! four, so they are made here and nowhere else: create a job, ask it to kill
//! its members when it closes, add the child, and end it. Everything outside
//! this module holds only [`Job`], whose drop ends it.
#![allow(unsafe_code)]

use std::{
    io, mem,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    process::Child,
    ptr,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject, TerminateJobObject,
};

/// The job a script child leads.
///
/// Held for as long as the script runs: a job that kills its members on close
/// would end the child as soon as the last handle to it closed, so this handle
/// is the one that keeps it alive until the run is over.
pub(crate) struct Job {
    handle: OwnedHandle,
}

impl Job {
    /// Confines `child` to a new job.
    ///
    /// The child is already running, so a process it started before the
    /// assignment is not a member. A script's child is a launcher (`ssh.exe`,
    /// `wsl.exe`) that has to connect before it runs anything else, so nothing
    /// it starts is missed in practice. The two routes that would close the
    /// window entirely — spawning suspended through stable `creation_flags`,
    /// which never exposes the thread handle needed to resume without unsafe,
    /// and a `PROC_THREAD_ATTRIBUTE_JOB_LIST` in an unsafe `STARTUPINFOEX` —
    /// cost more unsafe than this whole module holds, so they stay unused.
    ///
    /// Fails when the host already confines this process to a job that cannot
    /// nest. A caller must then still run the script: only the descendants
    /// lose their containment, and the step itself works as it did without
    /// one.
    pub(crate) fn assign(child: &Child) -> io::Result<Self> {
        // SAFETY: both arguments are null, which asks for the default security
        // attributes and an unnamed job. A non-null handle is this process's
        // own to close, and is closed exactly once, by the `OwnedHandle` below.
        let handle = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the handle came from `CreateJobObjectW` above and was not
        // duplicated, so taking ownership of it is correct.
        let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
        let job = Self { handle };
        job.kill_members_on_close()?;
        // SAFETY: both handles are open for this call, and neither is
        // transferred: the job keeps no reference to the process handle.
        let assigned = unsafe {
            AssignProcessToJobObject(job.handle.as_raw_handle(), child.as_raw_handle()) != 0
        };
        if !assigned {
            return Err(io::Error::last_os_error());
        }
        Ok(job)
    }

    /// Asks the job to terminate its members when its last handle closes, so a
    /// failure that drops this without ending the job still leaves no process
    /// behind.
    fn kill_members_on_close(&self) -> io::Result<()> {
        // SAFETY: every field of the structure is a plain integer, so all-zero
        // bits are a valid value.
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { mem::zeroed() };
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let size = size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>();
        // SAFETY: the information is the structure the named class expects, of
        // the size passed with it, and outlives the call.
        let set = unsafe {
            SetInformationJobObject(
                self.handle.as_raw_handle(),
                JobObjectExtendedLimitInformation,
                ptr::from_ref(&limits).cast(),
                u32::try_from(size).unwrap_or(u32::MAX),
            ) != 0
        };
        if set {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }

    /// Terminates every process in the job, the child included, and returns
    /// without waiting for any of them.
    ///
    /// A child that has already exited keeps its own status, so the caller
    /// still reaps and reads the status it would have read without a job.
    pub(crate) fn terminate(&self) {
        // SAFETY: the job handle is open for this call, and the exit code is
        // the one Windows gives the members it ends. A failure leaves a member
        // alive to hold the pipes — the hang this module exists to end — so it
        // is not silent.
        let ended = unsafe { TerminateJobObject(self.handle.as_raw_handle(), 1) };
        if ended == 0 {
            let error = io::Error::last_os_error();
            tracing::warn!(
                ?error,
                "terminating a script's job object failed; a descendant may hold the pipe"
            );
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.terminate();
    }
}
