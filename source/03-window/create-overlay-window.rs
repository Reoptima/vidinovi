// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

// The window class name is replaced with a neutral one.
unsafe extern "system" fn part_window(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

pub struct Layer {
    hwnd: HWND,
    /// Where the window stands and its size while it is shown.
    at: Option<(i32, i32, i32, i32)>,
    /// The part's box in it (its panel without the shadow's room), on the screen: what the edit over the game frames.
    boxed: Option<(i32, i32, i32, i32)>,
}

impl Layer {
    pub fn new() -> windows::core::Result<Layer> {
        unsafe {
            let instance = GetModuleHandleW(None)?;
            let class = w!("OverlayWindowClass");
            let wc = WNDCLASSW { lpfnWndProc: Some(part_window), hInstance: instance.into(), lpszClassName: class, ..Default::default() };
            // (a second registration of the class fails, and the class stays)
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class,
                w!("Vidinovi overlay"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(instance.into()),
                None,
            )?;
            Ok(Layer { hwnd, at: None, boxed: None })
        }
    }

    /// The picture put on the screen, its corner at `(x, y)`; whether the window came or moved or changed its size.
    pub fn show(&mut self, picture: &Picture, x: i32, y: i32) -> bool {
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        unsafe {
            let _ = UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&POINT { x, y }),
                Some(&SIZE { cx: picture.w, cy: picture.h }),
                Some(picture.dc),
                Some(&POINT { x: 0, y: 0 }),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
            if self.at.is_none() {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
        self.boxed = Some((x + picture.box_left, y + picture.box_top, picture.w - 2 * picture.box_left, picture.box_bottom - picture.box_top));
        let at = Some((x, y, picture.w, picture.h));
        std::mem::replace(&mut self.at, at) != at
    }

    /// The window off the screen; whether it was on it.
    /// Where the window stands and its size while it is shown.
    pub fn at(&self) -> Option<(i32, i32, i32, i32)> {
        self.at
    }

    pub fn hide(&mut self) -> bool {
        self.boxed = None;
        let shown = self.at.take().is_some();
        if shown {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
        }
        shown
    }
}

impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
