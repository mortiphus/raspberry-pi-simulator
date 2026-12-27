//! Writes each pin's level to a text file, so another program can read it.
//!
//! Pin 17 becomes `pin17.txt` holding `1` (high) or `0` (low). A background
//! task watches the pins and rewrites a file only when its level changed.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use crate::gpio::{GpioController, PinLevel, VirtualPin};

/// How often the pins are checked for changes.
const CHECK_EVERY: Duration = Duration::from_millis(20);

/// The text written to a pin's file.
pub fn level_text(level: PinLevel) -> &'static str {
    match level {
        PinLevel::High => "1",
        PinLevel::Low => "0",
    }
}

/// The file that holds one pin's level.
pub fn pin_file_path(folder: &Path, number: u32) -> PathBuf {
    folder.join(format!("pin{number}.txt"))
}

/// Writes a file for every pin whose level differs from the last one written.
///
/// `written` remembers the levels already on disk. It is only updated after
/// a file was written successfully, so a failed write is tried again.
pub fn write_changed_pins(
    folder: &Path,
    pins: &[VirtualPin],
    written: &mut HashMap<u32, PinLevel>,
) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    for pin in pins {
        if written.get(&pin.number) == Some(&pin.level) {
            continue;
        }
        write_pin_file(folder, pin)?;
        written.insert(pin.number, pin.level);
    }
    Ok(())
}

// A reader must never see a half-written file, so write a temporary file
// first and then rename it over the real one.
fn write_pin_file(folder: &Path, pin: &VirtualPin) -> std::io::Result<()> {
    let path = pin_file_path(folder, pin.number);
    let temporary = path.with_extension("txt.tmp");
    std::fs::write(&temporary, level_text(pin.level))?;
    std::fs::rename(&temporary, &path)
}

/// The background task that keeps the pin files up to date.
/// Dropping it stops the task.
pub struct PinFileWriter {
    task: JoinHandle<()>,
}

impl PinFileWriter {
    /// Starts writing. If a write fails, the reason is sent to `errors` and
    /// the writer stops, so the user is told once instead of every 20 ms.
    pub fn start(
        controller: Arc<Mutex<GpioController>>,
        folder: PathBuf,
        errors: mpsc::UnboundedSender<String>,
    ) -> Self {
        let task = tokio::spawn(async move {
            let mut written = HashMap::new();
            loop {
                let pins = copy_pins(&controller);
                if let Err(error) = write_changed_pins(&folder, &pins, &mut written) {
                    let message = format!("error: cannot write pin files: {error}");
                    let _ = errors.send(message);
                    return;
                }
                tokio::time::sleep(CHECK_EVERY).await;
            }
        });
        PinFileWriter { task }
    }
}

impl Drop for PinFileWriter {
    fn drop(&mut self) {
        self.task.abort();
    }
}

fn copy_pins(controller: &Mutex<GpioController>) -> Vec<VirtualPin> {
    match controller.lock() {
        Ok(controller) => controller.get_pins().copied().collect(),
        Err(_) => Vec::new(),
    }
}

#[cfg(test)]
mod test;
