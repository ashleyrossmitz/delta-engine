// Создание функции для работы с окном
#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(
        hwnd: *mut std::ffi::c_void,
        text: *const u16,
        caption: *const u16,
        kind: u32,
    ) -> i32;
}

// ----- основной цикл -----

pub fn create_dialog_box() {
    let text: String = String::from("This is my game engine!");
    let caption: String = String::from("Game Engine");

    let mut utf16_text: Vec<u16> = text.encode_utf16().collect();
    utf16_text.push(0);
    let mut utf16_caption: Vec<u16> = caption.encode_utf16().collect();
    utf16_caption.push(0);

    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            utf16_text.as_ptr(),
            utf16_caption.as_ptr(),
            0,
        );
    }
}
