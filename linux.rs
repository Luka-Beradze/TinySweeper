// Xlib's 64-bit ABI. The display owns the window and graphics context.
use super::*;
include!("icon.rs");
type H = usize;
#[link(name = "X11")]
extern "C" {
    fn XOpenDisplay(name: H) -> H;
    fn XDefaultRootWindow(d: H) -> H;
    fn XCreateSimpleWindow(
        d: H,
        parent: H,
        x: i32,
        y: i32,
        w: u32,
        h: u32,
        border: u32,
        edge: H,
        bg: H,
    ) -> H;
    fn XStoreName(d: H, w: H, name: *const u8) -> i32;
    fn XCreateGC(d: H, w: H, mask: H, values: H) -> H;
    fn XSetForeground(d: H, gc: H, color: H) -> i32;
    fn XFillRectangle(d: H, w: H, gc: H, x: i32, y: i32, width: u32, height: u32) -> i32;
    fn XDrawString(d: H, w: H, gc: H, x: i32, y: i32, text: *const u8, len: i32) -> i32;
    fn XSelectInput(d: H, w: H, mask: H) -> i32;
    fn XMapWindow(d: H, w: H) -> i32;
    fn XNextEvent(d: H, event: *mut H) -> i32;
    fn XLookupKeysym(event: *mut H, index: i32) -> H;
    fn XInternAtom(d: H, name: *const u8, only: i32) -> H;
    fn XSetWMProtocols(d: H, w: H, atoms: *mut H, n: i32) -> i32;
    fn XChangeProperty(
        d: H,
        w: H,
        property: H,
        kind: H,
        format: i32,
        mode: i32,
        data: *const H,
        n: i32,
    ) -> i32;
    fn XSetWMNormalHints(d: H, w: H, hints: *const i32);
}
#[link(name = "c")]
extern "C" {
    #[link_name = "exit"]
    pub fn ExitProcess(code: i32) -> !;
    fn puts(s: *const u8) -> i32;
}
const BG: H = 0x111921;
const MINT: H = 0x64efb6;
const RED: H = 0xff8a77;
struct Canvas(H, H, H);
impl Canvas {
    unsafe fn rect(&self, x: i32, y: i32, w: u32, h: u32, c: H) {
        XSetForeground(self.0, self.2, c);
        XFillRectangle(self.0, self.1, self.2, x, y, w, h);
    }
    unsafe fn text(&self, x: i32, y: i32, s: &[u8], color: H) {
        XSetForeground(self.0, self.2, color);
        XDrawString(self.0, self.1, self.2, x, y, s.as_ptr(), s.len() as i32);
    }
    unsafe fn draw(&self, g: &Game) {
        self.rect(12, 15, 150, 38, BG);
        let n = 10 - g.flags;
        let count = [48 + n / 10, 48 + n % 10, b' ', b'M', b'I', b'N', b'E', b'S'];
        match g.phase {
            Phase::Won => self.text(26, 39, b"CLEARED!", MINT),
            Phase::Lost => self.text(26, 39, b"BOOM!", RED),
            _ => self.text(26, 39, &count, 0xffffff),
        }
        self.rect(232, 15, 139, 38, MINT);
        self.text(277, 39, b"New game", BG);
        for (i, &c) in g.cells.iter().enumerate() {
            let x = 13 + (i % 9) as i32 * 40;
            let y = 69 + (i / 9) as i32 * 40;
            let mine = c & MINE != 0;
            let flag = c & FLAG != 0;
            let open = c & OPEN != 0;
            self.rect(
                x,
                y,
                38,
                38,
                if open && mine {
                    RED
                } else if open {
                    0x192430
                } else {
                    0x2e4159
                },
            );
            if mine && g.phase == Phase::Lost {
                let ink = if open { BG } else { RED };
                self.rect(x + 12, y + 12, 14, 14, ink);
                self.rect(x + 17, y + 7, 4, 24, ink);
                self.rect(x + 7, y + 17, 24, 4, ink);
            } else if flag && g.phase == Phase::Lost {
                self.text(x + 16, y + 23, b"X", RED)
            } else if flag || mine && g.phase == Phase::Won {
                self.rect(x + 13, y + 9, 2, 21, 0xffffff);
                self.rect(x + 10, y + 28, 11, 2, 0xffffff);
                self.rect(x + 15, y + 9, 13, 10, MINT);
            } else if open && c != OPEN {
                let num = (c & 15) as usize;
                let colors = [
                    0, 0x72c0ff, MINT, RED, 0xbaaeff, 0xffbe79, 0x71e5ee, 0xffffff, 0xaaaaaa,
                ];
                // 3 x 5 pixel digits keep clues readable without a font library.
                let bits = [
                    0u16, 0o26227, 0o71747, 0o71717, 0o55711, 0o74717, 0o74757, 0o71111, 0o75757,
                ][num];
                for k in 0..15 {
                    if bits & (1 << (14 - k)) != 0 {
                        self.rect(x + 13 + k % 3 * 4, y + 9 + k / 3 * 4, 4, 4, colors[num]);
                    }
                }
            }
        }
    }
}
#[cfg(not(debug_assertions))]
#[export_name = "main"]
pub unsafe extern "C" fn entry() -> i32 {
    start()
}
pub unsafe fn start() -> ! {
    let d = XOpenDisplay(0);
    if d == 0 {
        puts(b"TinySweeper requires X11 or XWayland. Check DISPLAY.\0".as_ptr());
        ExitProcess(1)
    }
    let w = XCreateSimpleWindow(d, XDefaultRootWindow(d), 0, 0, 384, 440, 0, 0, BG);
    let canvas = Canvas(d, w, XCreateGC(d, w, 0, 0));
    XStoreName(d, w, b"TinySweeper\0".as_ptr());
    let mut close = XInternAtom(d, b"WM_DELETE_WINDOW\0".as_ptr(), 0);
    XSetWMProtocols(d, w, &mut close, 1);
    let mut hints = [0i32; 20];
    hints[0] = 48;
    hints[6..10].copy_from_slice(&[384, 440, 384, 440]);
    XSetWMNormalHints(d, w, hints.as_ptr());
    let mut icon = [16usize; 258];
    for i in 0..256 {
        icon[i + 2] = PALETTE[((PIXELS[i / 16] >> (60 - 4 * (i % 16))) & 15) as usize] as usize
    }
    XChangeProperty(
        d,
        w,
        XInternAtom(d, b"_NET_WM_ICON\0".as_ptr(), 0),
        6,
        32,
        0,
        icon.as_ptr(),
        258,
    );
    XSelectInput(d, w, 1 | 4 | 32768);
    XMapWindow(d, w);
    let mut g = Game::NEW;
    // XEvent is a union padded to 24 longs on LP64.
    let mut e = [0usize; 24];
    loop {
        XNextEvent(d, e.as_mut_ptr());
        match e[0] as u32 {
            33 if e[7] == close => ExitProcess(0),
            2 if XLookupKeysym(e.as_mut_ptr(), 0) == 0xffbf => g = Game::NEW,
            4 => {
                let x = e[8] as i32;
                let y = (e[8] >> 32) as i32;
                let button = e[10] >> 32;
                if button == 1 && (232..371).contains(&x) && (15..53).contains(&y) {
                    g = Game::NEW
                } else if matches!(button, 1 | 3)
                    && (12..372).contains(&x)
                    && (68..428).contains(&y)
                {
                    g.click(
                        ((y - 68) / 40 * 9 + (x - 12) / 40) as usize,
                        button == 3,
                        e[7] as u32,
                    )
                }
            }
            12 => (),
            _ => continue,
        }
        canvas.draw(&g);
    }
}
