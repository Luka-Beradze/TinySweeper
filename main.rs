#![cfg_attr(all(not(test), not(debug_assertions)), no_std, no_main)]
#![windows_subsystem = "windows"]
#![allow(non_snake_case)]
include!("game.rs");
#[cfg(not(test))]
mod ui {
    use super::*;
    type H = isize;
    #[repr(C)]
    struct Class {
        style: u32,
        proc: unsafe extern "system" fn(H, u32, usize, isize) -> H,
        extra: i64,
        instance: H,
        icon: H,
        cursor: H,
        bg: H,
        menu: H,
        name: *const u8,
    }
    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassA(c: &Class) -> u16;
        fn LoadCursorA(h: H, id: usize) -> H;
        fn AdjustWindowRect(r: &mut [i32; 4], style: u32, menu: i32) -> i32;
        fn CreateWindowExA(
            ex: u32,
            class: *const u8,
            title: *const u8,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            parent: H,
            menu: H,
            inst: H,
            param: H,
        ) -> H;
        fn DefWindowProcA(w: H, m: u32, a: usize, b: H) -> H;
        fn GetMessageA(msg: *mut usize, w: H, lo: u32, hi: u32) -> i32;
        fn DispatchMessageA(msg: *const usize) -> H;
        fn BeginPaint(w: H, p: *mut usize) -> H;
        fn EndPaint(w: H, p: *const usize) -> i32;
        fn InvalidateRect(w: H, r: H, erase: i32) -> i32;
        fn FillRect(dc: H, r: &[i32; 4], brush: H) -> i32;
        fn DrawTextA(dc: H, s: *const u8, n: i32, r: &mut [i32; 4], fmt: u32) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleA(name: H) -> H;
        fn QueryPerformanceCounter(t: &mut i64) -> i32;
        pub fn ExitProcess(code: u32) -> !;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn GetStockObject(id: i32) -> H;
        fn SelectObject(dc: H, obj: H) -> H;
        fn SetDCBrushColor(dc: H, c: u32) -> u32;
        fn SetTextColor(dc: H, c: u32) -> u32;
        fn SetBkMode(dc: H, m: i32) -> i32;
        fn CreateFontA(
            height: i32,
            width: i32,
            e: i32,
            o: i32,
            weight: i32,
            i: u32,
            u: u32,
            s: u32,
            charset: u32,
            out: u32,
            clip: u32,
            q: u32,
            p: u32,
            name: *const u8,
        ) -> H;
    }
    const W: i32 = 384;
    const HEIGHT: i32 = 440;
    const BG: u32 = 0x211911;
    const MINT: u32 = 0xb6ef64;
    const RED: u32 = 0x778aff;
    static mut GAME: Game = Game::NEW;
    static mut FONT: H = 0;
    unsafe fn rect(dc: H, x: i32, y: i32, w: i32, h: i32, color: u32) {
        SetDCBrushColor(dc, color);
        FillRect(dc, &[x, y, x + w, y + h], GetStockObject(18));
    }
    unsafe fn label(dc: H, x: i32, y: i32, w: i32, s: &[u8], color: u32) {
        SetTextColor(dc, color);
        DrawTextA(
            dc,
            s.as_ptr(),
            s.len() as i32,
            &mut [x, y, x + w, y + 38],
            37,
        );
    }
    unsafe fn draw(dc: H, g: &Game) {
        SelectObject(dc, FONT);
        SetBkMode(dc, 1);
        rect(dc, 0, 0, W, HEIGHT, BG);
        let n = 10 - g.flags;
        let count = [48 + n / 10, 48 + n % 10, b' ', b'M', b'I', b'N', b'E', b'S'];
        let (status, color): (&[u8], _) = match g.phase {
            Phase::Won => (b"CLEARED!", MINT),
            Phase::Lost => (b"BOOM!", RED),
            _ => (&count, 0xffffff),
        };
        label(dc, 12, 15, 130, status, color);
        rect(dc, 232, 15, 139, 38, MINT);
        label(dc, 232, 15, 139, b"New game", BG);
        for (i, &c) in g.cells.iter().enumerate() {
            let x = 13 + i as i32 % 9 * 40;
            let y = 69 + i as i32 / 9 * 40;
            let mine = c & MINE != 0;
            let open = c & OPEN != 0;
            let lost = g.phase == Phase::Lost;
            let flag = c & FLAG != 0;
            rect(
                dc,
                x,
                y,
                38,
                38,
                if open && mine {
                    RED
                } else if open {
                    0x302419
                } else {
                    0x59412e
                },
            );
            if lost && mine {
                label(dc, x, y, 38, b"*", if open { BG } else { RED });
            } else if flag && lost {
                label(dc, x, y, 38, b"X", RED)
            } else if flag || mine && g.phase == Phase::Won {
                rect(dc, x + 13, y + 9, 2, 21, 0xffffff);
                rect(dc, x + 10, y + 28, 11, 2, 0xffffff);
                rect(dc, x + 15, y + 9, 13, 10, MINT);
            } else if open && c != OPEN {
                let digit = c & 15;
                let colors = [
                    0, 0xffc072, MINT, RED, 0xffaeba, 0x79beff, 0xeee571, 0xffffff, 0xaaaaaa,
                ];
                label(dc, x, y, 38, &[48 + digit], colors[digit as usize]);
            }
        }
    }
    unsafe extern "system" fn proc(w: H, m: u32, a: usize, b: H) -> H {
        match m {
            2 => ExitProcess(0),
            15 => {
                let mut p = [0usize; 12];
                let dc = BeginPaint(w, p.as_mut_ptr());
                draw(dc, &*(&raw const GAME));
                EndPaint(w, p.as_ptr());
            }
            0x100 | 0x201 | 0x204 => {
                let x = b as i16 as i32;
                let y = (b >> 16) as i16 as i32;
                if (m == 0x100 && a == 113)
                    || (m == 0x201 && (232..371).contains(&x) && (15..53).contains(&y))
                {
                    GAME = Game::NEW
                } else if m != 0x100 && (12..372).contains(&x) && (68..428).contains(&y) {
                    let mut t = 0;
                    QueryPerformanceCounter(&mut t);
                    // Only the window thread owns the board. No Win32 calls during mutation.
                    (*(&raw mut GAME)).click(
                        ((y - 68) / 40 * 9 + (x - 12) / 40) as usize,
                        m == 0x204,
                        t as u32,
                    );
                } else {
                    return DefWindowProcA(w, m, a, b);
                }
                InvalidateRect(w, 0, 0);
            }
            _ => return DefWindowProcA(w, m, a, b),
        }
        0
    }
    #[no_mangle]
    pub unsafe extern "system" fn start() -> ! {
        let name = b"TinySweeper\0".as_ptr();
        let instance = GetModuleHandleA(0);
        FONT = CreateFontA(
            -21,
            0,
            0,
            0,
            700,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            b"Segoe UI\0".as_ptr(),
        );
        let class = Class {
            style: 0,
            proc,
            extra: 0,
            instance,
            icon: 0,
            cursor: LoadCursorA(0, 32512),
            bg: 0,
            menu: 0,
            name,
        };
        let style = 0x10ca0000;
        let mut r = [0, 0, W, HEIGHT];
        AdjustWindowRect(&mut r, style, 0);
        if RegisterClassA(&class) == 0
            || CreateWindowExA(
                0,
                name,
                name,
                style,
                i32::MIN,
                i32::MIN,
                r[2] - r[0],
                r[3] - r[1],
                0,
                0,
                instance,
                0,
            ) == 0
        {
            ExitProcess(1)
        }
        let mut msg = [0usize; 6];
        while GetMessageA(msg.as_mut_ptr(), 0, 0, 0) > 0 {
            DispatchMessageA(msg.as_ptr());
        }
        ExitProcess(0)
    }
}
#[cfg(all(not(test), debug_assertions))]
fn main() {
    unsafe { ui::start() }
}
#[cfg(all(not(test), not(debug_assertions)))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    unsafe { ui::ExitProcess(2) }
}
