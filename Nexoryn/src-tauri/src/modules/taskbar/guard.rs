//! Independent process. Never change auto-hide preferences or work area.
mod bars;
use windows::Win32::{
    Foundation::{CloseHandle, WAIT_TIMEOUT},
    System::Threading::*,
};

struct Recovery(Vec<bars::Bar>);
impl Drop for Recovery {
    fn drop(&mut self) {
        bars::restore(&self.0)
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pid = std::env::args()
        .nth(1)
        .ok_or("missing owner")?
        .parse::<u32>()?;
    unsafe {
        let owner = OpenProcess(PROCESS_SYNCHRONIZE, false, pid)?;
        let stop = OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, false, bars::RESTORE)?;
        let mut snapshot = Recovery(bars::enumerate());
        if snapshot.0.is_empty() {
            return Err("no taskbar".into());
        }
        let mut timeout = 0;
        while WaitForMultipleObjects(&[owner, stop], false, timeout) == WAIT_TIMEOUT {
            bars::conceal(&mut snapshot.0);
            timeout = 120;
        }
        drop(snapshot);
        let _ = CloseHandle(stop);
        let _ = CloseHandle(owner);
    }
    Ok(())
}
