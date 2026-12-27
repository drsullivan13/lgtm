fn main() {
    lgtm::start();
}

/// Rune's photo picker names this class only so that the linker keeps PhotosUI, and loading PhotosUI took about three
/// seconds of every launch in the simulator. This app never picks a photo, so it defines the name itself, and `build.rs`
/// has the linker leave PhotosUI out. Remove this before using Rune's photo picker.
#[cfg(target_os = "ios")]
#[used]
#[unsafe(export_name = "OBJC_CLASS_$_PHPickerConfiguration")]
static NO_PHOTO_PICKER: usize = 0;
