// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use windows::core::{Interface, Result};
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Foundation::{HMODULE, HWND, POINT, RECT};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D, D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

/// A part of a picture: blue-green-red-alpha rows.
#[derive(Clone, Debug, Default)]
pub struct Bgra {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

/// The video card's device the window's pictures arrive on, and the texture a part of one is read back through.
struct Card {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    staging: Option<(ID3D11Texture2D, u32, u32)>,
}

impl Card {
    fn open() -> Result<Card> {
        let (mut device, mut context) = (None, None);
        unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
        }
        Ok(Card { device: device.ok_or_else(windows::core::Error::empty)?, context: context.ok_or_else(windows::core::Error::empty)?, staging: None })
    }

    /// A part of a texture (left, top, width, height) copied into memory.
    fn read(&mut self, texture: &ID3D11Texture2D, (left, top, width, height): (u32, u32, u32, u32), into: &mut Bgra) -> Result<()> {
        unsafe {
            if !matches!(&self.staging, Some((_, w, h)) if (*w, *h) == (width, height)) {
                let desc = D3D11_TEXTURE2D_DESC {
                    Width: width,
                    Height: height,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_STAGING,
                    BindFlags: 0,
                    CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                    MiscFlags: 0,
                };
                let mut made = None;
                self.device.CreateTexture2D(&desc, None, Some(&mut made))?;
                self.staging = Some((made.ok_or_else(windows::core::Error::empty)?, width, height));
            }
            let Some((staging, ..)) = &self.staging else {
                return Err(windows::core::Error::empty());
            };
            let part = D3D11_BOX { left, top, front: 0, right: left + width, bottom: top + height, back: 1 };
            self.context.CopySubresourceRegion(staging, 0, 0, 0, 0, texture, 0, Some(&part));
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.context.Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            let (row, pitch) = (width as usize * 4, mapped.RowPitch as usize);
            (into.w, into.h) = (width as usize, height as usize);
            into.px.resize(row * height as usize, 0);
            let from = std::slice::from_raw_parts(mapped.pData as *const u8, pitch * (height as usize - 1) + row);
            for y in 0..height as usize {
                into.px[y * row..(y + 1) * row].copy_from_slice(&from[y * pitch..y * pitch + row]);
            }
            self.context.Unmap(staging, 0);
        }
        Ok(())
    }
}

/// Where a window's own area lies in the picture the system takes of the window (without its title and borders), and
/// its corner on the screen.
fn client_part(window: HWND) -> Option<((u32, u32), (i32, i32))> {
    unsafe {
        let (mut bounds, mut client, mut corner) = (RECT::default(), RECT::default(), POINT::default());
        DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS, &mut bounds as *mut _ as *mut _, size_of::<RECT>() as u32).ok()?;
        GetClientRect(window, &mut client).ok()?;
        let _ = ClientToScreen(window, &mut corner);
        Some((((corner.x - bounds.left).max(0) as u32, (corner.y - bounds.top).max(0) as u32), (corner.x, corner.y)))
    }
}

/// The pictures a window shows, one after another as it shows them.
pub struct Stream {
    card: Card,
    window: HWND,
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    arrived: Receiver<()>,
    size: (i32, i32),
    device: IDirect3DDevice,
}

impl Stream {
    pub fn open(window: HWND) -> Result<Stream> {
        let card = Card::open()?;
        let device: IDirect3DDevice = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&card.device.cast::<IDXGIDevice>()?)?.cast()? };
        let item: GraphicsCaptureItem = unsafe { windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?.CreateForWindow(window)? };
        let size = item.Size()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&device, DirectXPixelFormat::B8G8R8A8UIntNormalized, 1, size)?;
        let (tell, arrived) = channel();
        pool.FrameArrived(&TypedEventHandler::new(move |_, _| {
            let _ = tell.send(());
            Ok(())
        }))?;
        let session = pool.CreateCaptureSession(&item)?;
        // (neither the pointer nor the coloured border the system draws round a window being taken)
        let _ = session.SetIsCursorCaptureEnabled(false);
        let _ = session.SetIsBorderRequired(false);
        session.StartCapture()?;
        Ok(Stream { card, window, pool, session, arrived, size: (size.Width, size.Height), device })
    }

    /// Which window this takes.
    pub fn window(&self) -> HWND {
        self.window
    }

    /// The next picture the window shows (not one that waited), its part `square` (left, top, side on the screen) in
    /// memory, waited for no longer than `wait`: false when the window showed nothing new or the part is not in it.
    pub fn take(&mut self, wait: Duration, (left, top, side): (i32, i32, i32), into: &mut Bgra) -> Result<bool> {
        let until = Instant::now() + wait;
        if let Ok(waiting) = self.pool.TryGetNextFrame() {
            waiting.Close()?;
        }
        while self.arrived.try_recv().is_ok() {}
        let frame = loop {
            match self.pool.TryGetNextFrame() {
                Ok(frame) => break frame,
                Err(none) if none.code().is_ok() => {}
                Err(failed) => return Err(failed),
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() || self.arrived.recv_timeout(left).is_err() {
                return Ok(false);
            }
        };
        let content = frame.ContentSize()?;
        let texture: ID3D11Texture2D = unsafe { frame.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()? };
        let (wide, tall) = (content.Width.max(1) as u32, content.Height.max(1) as u32);
        let part = client_part(self.window).and_then(|((cx, cy), (sx, sy))| {
            let (x, y) = (cx as i64 + (left - sx) as i64, cy as i64 + (top - sy) as i64);
            (x >= 0 && y >= 0 && side > 0 && x + side as i64 <= wide as i64 && y + side as i64 <= tall as i64).then_some((x as u32, y as u32, side as u32, side as u32))
        });
        let read = part.map(|p| self.card.read(&texture, p, into));
        frame.Close()?;
        // (a window that changed its size is taken at the new size from the next picture on)
        if (content.Width, content.Height) != self.size {
            self.size = (content.Width, content.Height);
            self.pool.Recreate(&self.device, DirectXPixelFormat::B8G8R8A8UIntNormalized, 1, content)?;
        }
        read.transpose().map(|r| r.is_some())
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

/// The one ask a thread that looks waits for (`cover`, `mapscreen`): a newer one in place of one not taken yet. Ended,
/// its thread ends too, and the window's pictures with it (DECISIONS §768).
pub struct Asks<A> {
    waiting: Mutex<(Option<A>, bool)>,
    wake: Condvar,
}

/// What the thread does next: a look asked for, the pictures let go as none was asked for a while, or its end.
pub enum Next<A> {
    Look(A),
    LetGo,
    End,
}

impl<A> Asks<A> {
    pub fn new() -> Arc<Asks<A>> {
        Arc::new(Asks { waiting: Mutex::new((None, false)), wake: Condvar::new() })
    }

    pub fn put(&self, ask: A) {
        if let Ok(mut w) = self.waiting.lock() {
            w.0 = Some(ask);
            self.wake.notify_one();
        }
    }

    pub fn end(&self) {
        if let Ok(mut w) = self.waiting.lock() {
            *w = (None, true);
            self.wake.notify_one();
        }
    }

    /// The next ask, waited for no longer than `idle`.
    pub fn next(&self, idle: Duration) -> Next<A> {
        let Ok(waiting) = self.waiting.lock() else { return Next::End };
        let Ok((mut waiting, _)) = self.wake.wait_timeout_while(waiting, idle, |(ask, ended)| ask.is_none() && !*ended) else {
            return Next::End;
        };
        match (waiting.1, waiting.0.take()) {
            (true, _) => Next::End,
            (false, Some(ask)) => Next::Look(ask),
            (false, None) => Next::LetGo,
        }
    }
}
