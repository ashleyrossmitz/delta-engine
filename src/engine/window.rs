#![allow(non_snake_case, non_camel_case_types)]
#![allow(clippy::upper_case_acronyms)]

const WM_CLOSE: u32 = 0x10; // Просьба закрыть окно
const WM_DESTROY: u32 = 0x2; // Окно уже уничтожается
const WS_OVERLAPPEDWINDOW: u32 = 0xCF0000; // Готовая комбинация стандартных стилей окна
const COLOR_WINDOW: usize = 0x5;
const IDC_ARROW: usize = 0x7F00;

type HBRUSH = *mut std::ffi::c_void;
type HCURSOR = *mut std::ffi::c_void;
type HICON = *mut std::ffi::c_void;
type HINSTANCE = *mut std::ffi::c_void;
type HWND = *mut std::ffi::c_void;
type LRESULT = isize;

#[repr(C)]
struct WNDCLASSW {
    style: u32,
    lpfnWndProc: Option<
        unsafe extern "system" fn(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> LRESULT,
    >,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: HINSTANCE,
    hIcon: HICON,
    hCursor: HCURSOR,
    hbrBackground: HBRUSH,
    lpszMenuName: *const u16,
    lpszClassName: *const u16,
}

#[repr(C)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: u32,
    wParam: usize,
    lParam: isize,
    time: u32,
    pt: POINT,
}

// Объявление функций Windows API
#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(lpWndClass: *const WNDCLASSW) -> u16;
    fn DefWindowProcW(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> LRESULT; // Windows обрабатывает событие
    fn CreateWindowExW(
        dwExStyle: u32,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: u32,
        x: i32,
        y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: *mut std::ffi::c_void,
        hInstance: HINSTANCE,
        lpParam: *mut std::ffi::c_void,
    ) -> HWND;
    fn ShowWindow(hwnd: HWND, nCmdShow: i32) -> i32;
    fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: u32, wMsgFilterMax: u32) -> i32;
    fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    fn TranslateMessage(lpMsg: *const MSG) -> i32;
    fn PostQuitMessage(nExitCode: i32);
    fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE; // Получаем дескриптор текущей программы
    fn GetLastError() -> u32;
}

// Объявление функции, которая будет обрабатывать сообщения Windows
unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> LRESULT {
    // Если произошло событие "нажатия на крестик", то пишет "Window is closing!"
    if msg == WM_CLOSE {
        eprintln!("Window is closing.");
    }

    if msg == WM_DESTROY {
        unsafe {
            PostQuitMessage(0);
        }
        return 0;
    }

    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

pub fn register_window_class() {
    let class_name: Vec<u16> = "WindowClass"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    let window_name: Vec<u16> = "Game Engine"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    // Получение значения дескриптора текущей программы
    let h_instance = unsafe { GetModuleHandleW(std::ptr::null()) };

    let window_class = WNDCLASSW {
        style: 0,
        lpfnWndProc: Some(window_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: h_instance,
        hIcon: std::ptr::null_mut(),
        hCursor: unsafe { LoadCursorW(std::ptr::null_mut(), IDC_ARROW as *const u16) },
        hbrBackground: (COLOR_WINDOW + 1) as HBRUSH,
        lpszMenuName: std::ptr::null(),
        lpszClassName: class_name.as_ptr(),
    };

    let atom = unsafe { RegisterClassW(&window_class) };

    if atom == 0 {
        let err = unsafe { GetLastError() };
        eprintln!("RegisterClassW failed, GetLastError = {}", err);
        return;
    }

    let hwnd = unsafe {
        CreateWindowExW(
            0,
            class_name.as_ptr(),
            window_name.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            550,
            200,
            800,
            600,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            h_instance,
            std::ptr::null_mut(),
        )
    };

    if hwnd.is_null() {
        eprintln!("Failed to create window");
        return;
    }

    const SW_SHOW: i32 = 5;

    unsafe {
        ShowWindow(hwnd, SW_SHOW);
    }

    let mut msg: MSG = unsafe { std::mem::zeroed() };

    while unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } > 0 {
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
