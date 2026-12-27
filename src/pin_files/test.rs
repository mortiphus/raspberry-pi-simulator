use super::*;
use crate::gpio::PinMode;

fn temp_folder(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("pi-sim-pins-{}-{name}", std::process::id()))
}

fn pin(number: u32, level: PinLevel) -> VirtualPin {
    VirtualPin {
        number,
        mode: PinMode::Output,
        level,
    }
}

fn read_pin(folder: &Path, number: u32) -> String {
    std::fs::read_to_string(pin_file_path(folder, number)).unwrap()
}

#[test]
fn writes_one_file_per_pin() {
    let folder = temp_folder("one-file");
    let pins = [pin(17, PinLevel::High), pin(22, PinLevel::Low)];

    write_changed_pins(&folder, &pins, &mut HashMap::new()).unwrap();

    assert_eq!(read_pin(&folder, 17), "1");
    assert_eq!(read_pin(&folder, 22), "0");
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn only_changed_pins_are_rewritten() {
    let folder = temp_folder("changed");
    let mut written = HashMap::new();
    write_changed_pins(&folder, &[pin(17, PinLevel::Low)], &mut written).unwrap();

    // Edit the file by hand. An unchanged pin must not overwrite it.
    std::fs::write(pin_file_path(&folder, 17), "edited").unwrap();
    write_changed_pins(&folder, &[pin(17, PinLevel::Low)], &mut written).unwrap();
    assert_eq!(read_pin(&folder, 17), "edited");

    write_changed_pins(&folder, &[pin(17, PinLevel::High)], &mut written).unwrap();
    assert_eq!(read_pin(&folder, 17), "1");
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn folder_that_cannot_be_made_is_an_error() {
    // A file is in the way, so a folder cannot be created at that path.
    let blocker = temp_folder("blocker");
    std::fs::write(&blocker, "x").unwrap();

    let result = write_changed_pins(&blocker, &[pin(1, PinLevel::Low)], &mut HashMap::new());

    assert!(result.is_err());
    std::fs::remove_file(&blocker).unwrap();
}

#[tokio::test]
async fn writer_follows_the_pins() {
    let folder = temp_folder("writer");
    let controller = Arc::new(Mutex::new(GpioController::default()));
    controller
        .lock()
        .unwrap()
        .register_pin(pin(5, PinLevel::Low))
        .unwrap();
    let (errors, mut error_lines) = mpsc::unbounded_channel();
    let _writer = PinFileWriter::start(Arc::clone(&controller), folder.clone(), errors);

    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(read_pin(&folder, 5), "0");

    controller
        .lock()
        .unwrap()
        .set_pin_level(5, PinLevel::High)
        .unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(read_pin(&folder, 5), "1");
    assert!(error_lines.try_recv().is_err());
    std::fs::remove_dir_all(&folder).unwrap();
}
