#![allow(non_snake_case, non_camel_case_types)]
#![allow(clippy::upper_case_acronyms)]

use std::ffi::c_void;
use std::thread::sleep;
use std::time::{Duration, Instant};

type COLORREF = u32;
type HBRUSH = *mut c_void;
type HCURSOR = *mut c_void;
type HICON = *mut c_void;
type HINSTANCE = *mut c_void;
type HWND = *mut c_void;
type LRESULT = isize;

// const COLOR_WINDOW: usize = 0x5;
const IDC_ARROW: usize = 0x7F00;
const PM_REMOVE: u32 = 0x1;
const SW_SHOW: i32 = 0x5;
const WM_CLOSE: u32 = 0x10; // Просьба закрыть окно
const WM_DESTROY: u32 = 0x2; // Окно уже уничтожается
const WM_QUIT: u32 = 0x12;
const WS_OVERLAPPEDWINDOW: u32 = 0xCF0000; // Готовая комбинация стандартных стилей окна

// Color constants

const fn rgb(r: u32, g: u32, b: u32) -> COLORREF {
    r | (g << 8) | (b << 16)
}

// const RGB_RED: COLORREF = rgb(0xFF, 0x00, 0x00);
// const RGB_GREEN: COLORREF = rgb(0x00, 0xFF, 0x00);
// const RGB_BLUE: COLORREF = rgb(0x00, 0x00, 0xFF);
// const RGB_BLACK: COLORREF = rgb(0x00, 0x00, 0x00);
// const RGB_WHITE: COLORREF = rgb(0xFF, 0xFF, 0xFF);
const RGB_BEIGE: COLORREF = rgb(0xFF, 0xE6, 0xC8);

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
        hMenu: *mut c_void,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    fn ShowWindow(hwnd: HWND, nCmdShow: i32) -> i32;
    // fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: u32, wMsgFilterMax: u32) -> i32;
    fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    fn TranslateMessage(lpMsg: *const MSG) -> i32;
    fn PostQuitMessage(nExitCode: i32);
    fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    fn PeekMessageW(
        lpMsg: *mut MSG,
        hWnd: HWND,
        wMsgFilterMin: u32,
        wMsgFilterMax: u32,
        wRemoveMsg: u32,
    ) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE; // Получаем дескриптор текущей программы
    fn GetLastError() -> u32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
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
        eprintln!("Window is closing...");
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
    let brush: HBRUSH = unsafe { CreateSolidBrush(RGB_BEIGE) };

    let window_class = WNDCLASSW {
        style: 0,
        lpfnWndProc: Some(window_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: h_instance,
        hIcon: std::ptr::null_mut(),
        hCursor: unsafe { LoadCursorW(std::ptr::null_mut(), IDC_ARROW as *const u16) },
        hbrBackground: brush,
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

    unsafe {
        ShowWindow(hwnd, SW_SHOW);
    }

    let mut msg: MSG = unsafe { std::mem::zeroed() };
    let mut previous_frame = Instant::now();
    let target_frame_time = Duration::from_secs_f32(1.0 / 144.0);

    // --- Подсчет FPS ---
    let mut frame_count: u32 = 0; // Сколько кадров с последнего вывода
    let mut fps_timer = Instant::now();

    loop {
        // 1. Delta и сброс - в одной точке, до всей работы
        let now = Instant::now();
        let delta_seconds = (now - previous_frame).as_secs_f32();
        previous_frame = now;

        // 2. Сообщения
        while unsafe { PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
            if msg.message == WM_QUIT {
                return;
            }

            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        // 3. Логика
        // update(delta_seconds);

        // 4. Рендер

        // 5. Считывание кадра и вывод FPS
        frame_count += 1;
        let fps_elapsed = fps_timer.elapsed();

        if fps_elapsed >= Duration::from_secs(1) {
            let fps = frame_count as f32 / fps_elapsed.as_secs_f32();
            println!("FPS: {:.2}", fps);
            frame_count = 0;
            fps_timer = Instant::now();
        }

        // 6. Оганичение FPS
        let frame_time = previous_frame.elapsed();
        if frame_time < target_frame_time {
            sleep(target_frame_time - frame_time);
        }
        previous_frame = Instant::now();
    }
}
