//! BW-A for Ubuntu: the window, the tabs and the address box are drawn by this program, and the pages are
//! rendered by WebKitGTK, the engine Ubuntu already ships. Nothing here is a web page wrapped in a frame.
use gtk::prelude::*;
use gtk::{cairo, glib, pango, Application, ApplicationWindow, Box as GtkBox, DrawingArea, Orientation};
use webkit2gtk::{WebView, WebViewExt};

/// Colours and sizes of the chrome, kept together so the port can follow the Windows look exactly.
struct Look {
    bar: (f64, f64, f64),
    field: (f64, f64, f64),
    text: (f64, f64, f64),
    dim: (f64, f64, f64),
    accent_a: (f64, f64, f64),
    accent_b: (f64, f64, f64),
    chrome_h: f64,
}

impl Default for Look {
    fn default() -> Self {
        // The Windows build's dark palette.
        Self {
            bar: (0.13, 0.11, 0.17),
            field: (0.19, 0.17, 0.24),
            text: (0.95, 0.94, 0.97),
            dim: (0.62, 0.60, 0.68),
            accent_a: (0.88, 0.20, 0.33),
            accent_b: (1.0, 0.65, 0.23),
            chrome_h: 88.0,
        }
    }
}

fn main() -> glib::ExitCode {
    let app = Application::builder().application_id("com.anir.bwa").build();
    app.connect_activate(|app| {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("BW-A")
            .default_width(1100)
            .default_height(720)
            .build();

        let look = Look::default();
        let column = GtkBox::new(Orientation::Vertical, 0);

        // The chrome: drawn here, pixel by pixel, like the Windows version.
        let chrome = DrawingArea::new();
        chrome.set_size_request(-1, look.chrome_h as i32);
        let l = look;
        chrome.connect_draw(move |area, cr| {
            let (w, h) = (f64::from(area.allocated_width()), f64::from(area.allocated_height()));
            draw_chrome(cr, w, h, &l);
            gtk::Inhibit(false)
        });

        // The page: WebKitGTK, the engine Ubuntu already has, the way Windows uses WebView2.
        let web = WebView::new();
        web.load_uri("https://ar.wikipedia.org/wiki/%D8%A7%D9%84%D9%82%D8%A7%D9%87%D8%B1%D8%A9");

        column.pack_start(&chrome, false, false, 0);
        column.pack_start(&web, true, true, 0);
        window.set_child(Some(&column));
        window.present();
    });
    app.run()
}

fn rgb(c: (f64, f64, f64)) -> (f64, f64, f64) {
    c
}

fn draw_chrome(cr: &cairo::Context, w: f64, h: f64, look: &Look) {
    let (r, g, b) = rgb(look.bar);
    cr.set_source_rgb(r, g, b);
    cr.rectangle(0.0, 0.0, w, h);
    let _ = cr.fill();

    // The gradient ribbon on the right, where the tab sits in the Windows build.
    let grad = cairo::LinearGradient::new(0.0, 0.0, w, 0.0);
    let (ar, ag, ab) = look.accent_a;
    let (br, bg, bb) = look.accent_b;
    grad.add_color_stop_rgb(0.0, ar, ag, ab);
    grad.add_color_stop_rgb(1.0, br, bg, bb);
    cr.set_source(&grad).ok();
    rounded(cr, w - 260.0, 10.0, 250.0, 34.0, 12.0);
    let _ = cr.fill();

    // The address box.
    let (fr, fg, fb) = look.field;
    cr.set_source_rgb(fr, fg, fb);
    rounded(cr, 40.0, 52.0, w - 80.0, 28.0, 14.0);
    let _ = cr.fill();

    // Arabic, right to left, through Pango, which shapes it correctly.
    text(cr, "BW-A", w - 250.0, 14.0, 230.0, 26.0, 16.0, (1.0, 1.0, 1.0), pango::Alignment::Left);
    text(cr, "madify://home", 56.0, 56.0, w - 120.0, 20.0, 12.0, look.dim, pango::Alignment::Right);
    text(cr, "علامة جديدة", 8.0, 56.0, 30.0, 20.0, 12.0, look.text, pango::Alignment::Center);
}

fn rounded(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0);
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -std::f64::consts::FRAC_PI_2, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, std::f64::consts::FRAC_PI_2);
    cr.arc(x + r, y + h - r, r, std::f64::consts::FRAC_PI_2, std::f64::consts::PI);
    cr.arc(x + r, y + r, r, std::f64::consts::PI, 1.5 * std::f64::consts::PI);
    cr.close_path();
}

#[allow(clippy::too_many_arguments)]
fn text(cr: &cairo::Context, s: &str, x: f64, y: f64, w: f64, h: f64, size: f64, color: (f64, f64, f64), align: pango::Alignment) {
    let layout = pangocairo::functions::create_layout(cr);
    let mut desc = pango::FontDescription::from_string("Noto Sans Arabic");
    desc.set_absolute_size(size * f64::from(pango::SCALE));
    layout.set_font_description(Some(&desc));
    layout.set_text(s);
    layout.set_width((w * f64::from(pango::SCALE)) as i32);
    layout.set_alignment(align);
    cr.set_source_rgb(color.0, color.1, color.2);
    cr.move_to(x, y);
    pangocairo::functions::show_layout(cr, &layout);
}
