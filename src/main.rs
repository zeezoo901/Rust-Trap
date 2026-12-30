#![cfg_attr(windows, windows_subsystem = "windows")]
mod cover;
mod changes;
mod history;
mod macros;
mod native;
mod session;
mod profiles;
mod framerate;
mod sky;
mod store;

use eframe::egui::{self, Color32, RichText};
use std::{collections::{HashMap, VecDeque}, path::PathBuf, sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc}, time::{Instant, SystemTime, UNIX_EPOCH}};

const NAME: &str = "Rust Trap without Froststrap";
const GITHUB_URL: &str = "https://github.com/zeezoo901/Rust-Trap";
const LOGO: &[u8] = include_bytes!("../assets/logo.png");

fn logo_image() -> egui::ColorImage {
    let img = image::load_from_memory(LOGO).expect("bundled logo").to_rgba8();
    egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw())
}
fn main() -> eframe::Result<()> {
    let Some(_instance) = native::Instance::acquire() else { return Ok(()); };
    let image = logo_image();
    let icon = egui::IconData { rgba: image.pixels.iter().flat_map(|c| c.to_array()).collect(), width: 256, height: 256 };
    let viewport = egui::ViewportBuilder::default().with_title(NAME)
        .with_app_id("RustTrapIndependentLab").with_inner_size([460.0, 300.0])
        .with_min_inner_size([420.0, 280.0]).with_decorations(false).with_icon(icon);
    eframe::run_native(NAME, eframe::NativeOptions { viewport, ..Default::default() },
        Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[derive(Clone, Copy, PartialEq)]
enum Page { Launch, Library, Performance, Flags, Mods, Macros, Settings, Activity, About }
impl Page {
    const ALL: [Self; 9] = [Self::Launch, Self::Library, Self::Performance, Self::Flags, Self::Mods, Self::Macros, Self::Settings, Self::Activity, Self::About];
    fn label(self) -> &'static str {
        match self { Self::Launch => "Launch", Self::Library => "Library", Self::Performance => "Performance",
            Self::Flags => "FastFlags", Self::Mods => "Mods", Self::Macros => "Macros", Self::Settings => "Settings",
            Self::Activity => "Activity", Self::About => "About" }
    }
}
fn accent(theme: usize) -> Color32 {
    match theme { 1 => Color32::from_rgb(91, 180, 255), 2 => Color32::from_rgb(189, 143, 255),
        3 => Color32::from_rgb(182, 192, 203), 4 => Color32::from_rgb(255, 99, 120),
        5 => Color32::from_rgb(122, 222, 229),
        _ => Color32::from_rgb(255, 147, 76) }
}
fn base(theme: usize) -> Color32 {
    match theme {
        1 => Color32::from_rgb(25, 29, 33), 2 => Color32::from_rgb(29, 27, 33),
        3 => Color32::from_rgb(26, 27, 29), 4 => Color32::from_rgb(33, 26, 29),
        5 => Color32::from_rgb(25, 32, 35), _ => Color32::from_rgb(29, 27, 25),
    }
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 * (1.0-t) + y as f32 * t) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

fn page_icon(p: &egui::Painter, r: egui::Rect, page: Page, color: Color32) {
    let c = r.center();
    let point = |x: f32, y: f32| c + egui::vec2(x, y);
    let stroke = egui::Stroke::new(1.7_f32, color);
    let line = |points: &[(f32, f32)]| {
        p.add(egui::Shape::line(points.iter().map(|&(x,y)| point(x,y)).collect(), stroke));
    };
    match page {
        Page::Launch => { p.add(egui::Shape::convex_polygon(vec![point(-5.,-7.), point(7.,0.), point(-5.,7.)], color, egui::Stroke::NONE)); }
        Page::Library => { for y in [-5., 3.] { p.rect_stroke(egui::Rect::from_min_max(point(-7.,y), point(7.,y+5.)), 2, stroke, egui::StrokeKind::Inside); } }
        Page::Performance => { line(&[(-7.,5.),(-3.,0.),(0.,3.),(7.,-6.)]); line(&[(2.,-6.),(7.,-6.),(7.,-1.)]); }
        Page::Flags => { line(&[(2.,-8.),(-6.,1.),(-1.,1.),(-3.,8.),(7.,-3.),(2.,-3.),(2.,-8.)]); }
        Page::Mods => { p.rect_stroke(egui::Rect::from_min_max(point(-7.,-7.),point(7.,7.)), 3, stroke, egui::StrokeKind::Inside); line(&[(-7.,-1.),(7.,-1.)]); }
        Page::Macros => { p.rect_stroke(egui::Rect::from_min_max(point(-8.,-6.),point(8.,6.)), 3, stroke, egui::StrokeKind::Inside); for x in [-4.,0.,4.] { p.circle_filled(point(x,-2.),1.,color); } line(&[(-4.,3.),(4.,3.)]); }
        Page::Settings => { p.circle_stroke(c, 6., stroke); p.circle_stroke(c, 2., stroke); }
        Page::Activity => { line(&[(-8.,1.),(-4.,1.),(-2.,-6.),(2.,6.),(4.,0.),(8.,0.)]); }
        Page::About => { p.circle_stroke(c, 7., stroke); line(&[(0.,-1.),(0.,4.)]); p.circle_filled(point(0.,-4.),1.,color); }
    }
}

fn search_icon(p: &egui::Painter, center: egui::Pos2, color: Color32) {
    let stroke = egui::Stroke::new(1.7_f32, color);
    p.circle_stroke(center - egui::vec2(1.5, 1.5), 5., stroke);
    p.line_segment([center + egui::vec2(2., 2.), center + egui::vec2(7., 7.)], stroke);
}

#[derive(Clone,Copy)]
enum MiniIcon { Play, Settings, Github }
fn mini_action(ui:&mut egui::Ui, size:egui::Vec2, label:&str, icon:MiniIcon, theme:usize, enabled:bool) -> bool {
    let (rect,response)=ui.allocate_exact_size(size,if enabled {egui::Sense::click()} else {egui::Sense::hover()});
    response.widget_info(||egui::WidgetInfo::labeled(egui::WidgetType::Button,enabled,label));
    let primary=matches!(icon,MiniIcon::Play);
    let bg=if primary {mix(base(theme),accent(theme),if response.hovered() {0.54} else {0.40})}
        else {mix(Color32::from_rgb(43,46,51),accent(theme),if response.hovered() {0.14} else {0.035})};
    let p=ui.painter();
    p.rect_filled(rect,10,bg);
    p.rect_stroke(rect,10,egui::Stroke::new(1_f32,if primary {mix(bg,accent(theme),0.55)}
        else {Color32::from_gray(66)}),egui::StrokeKind::Inside);
    let color=if enabled {Color32::from_gray(239)} else {Color32::from_gray(110)};
    let center=rect.left_center()+egui::vec2(21.,0.);
    match icon {
        MiniIcon::Play=>page_icon(p,egui::Rect::from_center_size(center,egui::vec2(18.,18.)),Page::Launch,color),
        MiniIcon::Settings=>{
            let stroke=egui::Stroke::new(1.5_f32,color);
            p.circle_stroke(center,5.3,stroke);
            p.circle_stroke(center,2.,stroke);
            for i in 0..8 {
                let a=i as f32*std::f32::consts::TAU/8.;
                let d=egui::vec2(a.cos(),a.sin());
                p.line_segment([center+d*5.4,center+d*8.],stroke);
            }
        }
        MiniIcon::Github=>{
            let stroke=egui::Stroke::new(1.6_f32,color);
            let a=center+egui::vec2(-5.,-6.);
            let b=center+egui::vec2(-5.,6.);
            let c=center+egui::vec2(5.,-6.);
            p.line_segment([a,b],stroke);
            p.add(egui::Shape::line(vec![c,center+egui::vec2(5.,0.),center+egui::vec2(-5.,3.)],stroke));
            for point in [a,b,c] { p.circle_filled(point,2.8,bg); p.circle_stroke(point,2.8,stroke); }
        }
    }
    p.text(rect.left_center()+egui::vec2(39.,0.),egui::Align2::LEFT_CENTER,label,
        egui::FontId::proportional(if primary {17.} else {15.}),color);
    if enabled { response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() } else { false }
}

fn loading_indicator(ui:&mut egui::Ui, elapsed:std::time::Duration, theme:usize, logo:egui::TextureId) {
    let (card,_)=ui.allocate_exact_size(egui::vec2(ui.available_width(),48.),egui::Sense::hover());
    let p=ui.painter();
    let tint=accent(theme);
    let bg=mix(Color32::from_rgb(35,38,43),tint,0.07);
    p.rect_filled(card,9,bg);
    p.rect_stroke(card,9,egui::Stroke::new(1_f32,mix(bg,tint,0.26)),egui::StrokeKind::Inside);
    let icon=egui::Rect::from_center_size(card.left_center()+egui::vec2(24.,-4.),egui::vec2(30.,30.));
    p.rect_filled(icon,7,mix(bg,tint,0.16));
    p.image(logo,icon.shrink(3.),egui::Rect::from_min_max(egui::Pos2::ZERO,egui::pos2(1.,1.)),Color32::WHITE);
    let text=card.left_top()+egui::vec2(46.,6.);
    p.text(text,egui::Align2::LEFT_TOP,"Opening Roblox",egui::FontId::proportional(15.),Color32::from_gray(240));
    p.text(text+egui::vec2(0.,17.),egui::Align2::LEFT_TOP,"Waiting for game window",
        egui::FontId::proportional(11.),Color32::from_gray(166));
    let bar=egui::Rect::from_min_max(card.left_bottom()+egui::vec2(9.,-7.),card.right_bottom()+egui::vec2(-9.,-4.));
    p.rect_filled(bar,2,mix(bg,tint,0.19));
    let phase=(elapsed.as_secs_f32()*0.65).rem_euclid(1.4)-0.2;
    for i in 0..24 {
        let u=(i as f32+0.5)/24.;
        let glow=(1.-((u-phase)/0.22).abs()).clamp(0.,1.);
        if glow>0. {
            let segment=egui::Rect::from_min_max(egui::pos2(bar.left()+bar.width()*i as f32/24.,bar.top()),
                egui::pos2(bar.left()+bar.width()*(i+1) as f32/24.,bar.bottom()));
            p.rect_filled(segment,0,mix(tint,Color32::WHITE,glow*0.35));
        }
    }
}

fn draw_background(ui: &egui::Ui, theme: usize, time: f32) {
    let rect = ui.max_rect().expand(26.);
    if !rect.is_positive() { return; }
    let p = ui.painter().with_clip_rect(rect);
    let bg = mix(base(theme),Color32::from_rgb(27,29,32),0.55);
    let tint = accent(theme);
    p.rect_filled(rect, 0, mix(bg,tint,0.025));
    // Stable per-flake values keep snowfall smooth across repaints.
    let random = |seed: u32| -> f32 {
        let mut n = seed.wrapping_add(0x9e3779b9);
        n = (n ^ (n >> 16)).wrapping_mul(0x85ebca6b);
        n = (n ^ (n >> 13)).wrapping_mul(0xc2b2ae35);
        ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.
    };
    let count = ((rect.width()*rect.height()/8500.) as u32).clamp(20,90);
    for i in 0..count {
        let seed = i * 9;
        let depth = random(seed+1);
        let phase = random(seed+2) * std::f32::consts::TAU;
        let speed = 12. + depth*32.;
        let y = (random(seed+3)*rect.height() + time*speed)
            .rem_euclid(rect.height());
        let drift = (time*(0.55+depth*0.4)+phase).sin()*(5.+depth*17.);
        let x = (random(seed+4)*rect.width()+drift).rem_euclid(rect.width());
        let pos = egui::pos2(rect.left()+x,rect.top()+y);
        let color = mix(bg,mix(tint,Color32::WHITE,0.48),0.17+depth*0.43);
        let radius = 0.65+depth*1.65;
        if depth > 0.83 {
            let stroke = egui::Stroke::new(0.8_f32,color);
            for arm in 0..3 {
                let angle = phase + arm as f32*std::f32::consts::PI/3.;
                let dir = egui::vec2(angle.cos(),angle.sin())*(radius+1.);
                p.line_segment([pos-dir,pos+dir],stroke);
            }
        } else {
            p.circle_filled(pos,radius,color);
        }
    }
}

fn panel_card(ui: &mut egui::Ui, theme: usize, contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new().fill(mix(base(theme),Color32::from_rgb(43,46,51),0.70))
        .stroke(egui::Stroke::new(1_f32,Color32::from_gray(61)))
        .corner_radius(12).inner_margin(16).show(ui, |ui| {
            ui.set_width(ui.available_width());
            contents(ui);
        });
    ui.add_space(9.);
}
fn page_heading(ui: &mut egui::Ui, theme: usize, title: &str, description: &str) {
    ui.label(RichText::new("WORKSPACE").size(11.).strong().color(accent(theme)));
    ui.heading(RichText::new(title).size(30.).strong());
    ui.label(RichText::new(description).size(15.).color(Color32::from_gray(165)));
    ui.add_space(16.);
}
struct App {
    prefs: store::Preferences,
    center_pending: bool,
    startup: bool,
    startup_started: Option<Instant>,
    history_rx: mpsc::Receiver<Vec<store::Place>>,
    history_tx: mpsc::Sender<Vec<store::Place>>,
    page: Page,
    logo: egui::TextureHandle,
    covers: HashMap<u64, egui::TextureHandle>,
    cover_tx: mpsc::Sender<cover::Cover>,
    cover_rx: mpsc::Receiver<cover::Cover>,
    tray: Option<native::Tray>,
    input: String,
    title: String,
    activity: VecDeque<String>,
    message: String,
    mod_path: String,
    job_tx: mpsc::Sender<JobResult>,
    job_rx: mpsc::Receiver<JobResult>,
    busy: bool,
    restore_confirm: Option<PathBuf>,
    game_tx: mpsc::Sender<(String, bool)>,
    game_rx: mpsc::Receiver<(String, bool)>,
    game_running: bool,
    loading: Option<Instant>,
    client_alive: Arc<AtomicBool>,
    auto_hidden: Arc<AtomicBool>,
    main_window: isize,
    recent_only: bool,
    library_query: String,
    flag_query: String,
    palette_open: bool,
    palette_focus: bool,
    palette_query: String,
    palette_index: usize,
    fps_cap: u16,
    fps_current: Option<u16>,
    session_apps: Vec<String>,
    rename: Option<(u64, String)>,
    macro_runner: macros::Runner,
    preset_confirm: Option<profiles::Preset>,
    sky_previews: Vec<egui::TextureHandle>,
    sky_support: Option<(bool,bool)>,
}
struct JobResult { label: String, result: Result<usize, String>, restored: Option<PathBuf> }
impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_zoom_factor(1.0);
        let prefs = store::load();
        let logo = cc.egui_ctx.load_texture("rust-trap-logo", logo_image(), egui::TextureOptions::LINEAR);
        let (cover_tx, cover_rx) = mpsc::channel();
        let tray = native::Tray::new(cc, cc.egui_ctx.clone());
        let (job_tx, job_rx) = mpsc::channel();
        let (game_tx, game_rx) = mpsc::channel();
        let (history_tx, history_rx) = mpsc::channel();
        Self { prefs, page: Page::Launch, logo, covers: HashMap::new(), cover_tx, cover_rx, tray,
            startup: true, startup_started: None, history_tx, history_rx, center_pending: true,
            input: String::new(), title: String::new(), activity: VecDeque::new(), message: String::new(),
            mod_path: String::new(), job_tx, job_rx, busy: false, restore_confirm: None,
            game_tx, game_rx, game_running: false, loading: None, client_alive: Arc::new(AtomicBool::new(false)),
            auto_hidden: Arc::new(AtomicBool::new(false)),
            main_window: native::window_handle(cc), recent_only: true, library_query: String::new(), flag_query: String::new(),
            palette_open: false, palette_focus: false, palette_query: String::new(), palette_index: 0,
            fps_cap: 240, fps_current: framerate::current(), session_apps: Vec::new(), rename: None,
            macro_runner: macros::Runner::new(), preset_confirm: None, sky_previews: Vec::new(), sky_support: None }
    }
    fn finish_startup(&mut self, page:Page, ctx:&egui::Context) {
        if !self.startup { return; }
        self.startup=false;
        self.center_pending=true;
        self.page=page;
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1100.,720.)));
        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(850.,540.)));
        ctx.request_repaint();
        for place in &self.prefs.places { cover::fetch(place.id,self.cover_tx.clone(),ctx.clone()); }
        if self.prefs.discover_history {
            let tx=self.history_tx.clone();
            let repaint=ctx.clone();
            std::thread::spawn(move || {
                let mut found=store::Preferences::default();
                history::sync(&mut found);
                let _=tx.send(found.places);
                repaint.request_repaint();
            });
        }
    }
    fn startup_window(&mut self, ctx:&egui::Context) {
        let elapsed=self.startup_started.get_or_insert_with(Instant::now).elapsed();
        let theme=self.prefs.theme;
        let mut launch=false;
        let mut settings=false;
        egui::CentralPanel::default().frame(egui::Frame::new()
            .fill(mix(base(theme),Color32::from_rgb(28,30,34),0.65))
            .inner_margin(18)).show(ctx,|ui| {
            let area=ui.clip_rect();
            let t=if self.prefs.animate_background && !self.prefs.low_power && !self.game_running { elapsed.as_secs_f32() } else { 0. };
            for i in 0..14u32 {
                let x=((i.wrapping_mul(73)+19)%101) as f32/101.;
                let y=((i.wrapping_mul(47)+11)%103) as f32/103.;
                let depth=((i*7)%11) as f32/11.;
                let pos=egui::pos2(area.left()+x*area.width(),
                    area.top()+(y*area.height()+t*(8.+depth*12.)).rem_euclid(area.height().max(1.)));
                ui.painter().circle_filled(pos,0.7+depth*0.9,
                    mix(base(theme),mix(accent(theme),Color32::WHITE,0.55),0.28+depth*0.20));
            }
            let (bar,_)=ui.allocate_exact_size(egui::vec2(ui.available_width(),26.),egui::Sense::hover());
            let drag=ui.interact(egui::Rect::from_min_max(bar.min,egui::pos2(bar.right()-65.,bar.bottom())),
                ui.id().with("startup-drag"),egui::Sense::drag());
            if drag.drag_started() { ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag); }
            let p=ui.painter().clone();
            p.text(bar.left_center(),egui::Align2::LEFT_CENTER,"Rusttrap  /  Launcher",
                egui::FontId::proportional(13.),Color32::from_gray(170));
            for (i,label) in ["−","×"].iter().enumerate() {
                let rect=egui::Rect::from_center_size(egui::pos2(bar.right()-48.+i as f32*30.,bar.center().y),egui::vec2(27.,25.));
                let control=ui.interact(rect,ui.id().with(("startup-control",i)),egui::Sense::click());
                if control.hovered() { p.rect_filled(rect,6,if i==1 {Color32::from_rgb(145,52,58)} else {Color32::from_gray(56)}); }
                if control.clicked() {
                    if i==0 { ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)); }
                    else { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                }
                p.text(rect.center(),egui::Align2::CENTER_CENTER,*label,egui::FontId::proportional(18.),Color32::from_gray(195));
            }
            ui.add_space(7.);
            egui::Frame::new().fill(mix(Color32::from_rgb(35,38,43),accent(theme),0.055))
                .stroke(egui::Stroke::new(1_f32,Color32::from_gray(59))).corner_radius(13).inner_margin(12)
                .show(ui,|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (rect,_)=ui.allocate_exact_size(egui::vec2(54.,54.),egui::Sense::hover());
                    ui.painter().image(self.logo.id(),rect,egui::Rect::from_min_max(egui::Pos2::ZERO,egui::pos2(1.,1.)),Color32::WHITE);
                    ui.add_space(8.);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Rusttrap").size(26.).strong());
                        ui.label(RichText::new("Independent launcher").size(13.).color(Color32::from_gray(172)));
                    });
                });
            });
            ui.add_space(10.);
            let width=ui.available_width();
            if let Some(started)=self.loading {
                ui.allocate_ui_with_layout(egui::vec2(width,46.),egui::Layout::top_down(egui::Align::Min),|ui| {
                    loading_indicator(ui,started.elapsed(),theme,self.logo.id());
                });
            } else if mini_action(ui,egui::vec2(width,46.),"Launch Roblox",MiniIcon::Play,theme,
                !self.game_running && !self.busy) { launch=true; }
            ui.add_space(7.);
            ui.horizontal(|ui| {
                let size=egui::vec2((width-ui.spacing().item_spacing.x)*0.5,40.);
                if mini_action(ui,size,"Settings",MiniIcon::Settings,theme,true) { settings=true; }
                if mini_action(ui,size,"GitHub",MiniIcon::Github,theme,true)
                    && !native::open_url(GITHUB_URL) {
                    self.message="Could not open GitHub.".into();
                }
            });
            ui.add_space(8.);
            ui.label(RichText::new(if self.message.is_empty() {"Rusttrap launcher"} else {&self.message})
                .size(12.).color(Color32::from_gray(150)));
        });
        if settings { self.finish_startup(Page::Settings,ctx); }
        else if launch { self.launch(false,ctx); }
        if self.prefs.animate_background && !self.prefs.low_power && !self.game_running {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
    fn save(&mut self) {
        if let Err(e) = store::save(&self.prefs) { self.message = format!("Could not save settings: {e}"); }
    }
    fn set_preset(&mut self, preset: profiles::Preset) {
        let sky_guard=self.prefs.graphics.sky_guard;
        self.prefs.graphics = preset.graphics();
        if sky_guard { self.prefs.graphics.protect_sky(); }
        self.prefs.preset = Some(preset);
        self.preset_confirm = None;
        self.save();
        self.log(format!("{} preset selected. Apply graphics to Player to write it.",preset.label()));
    }
    fn request_preset(&mut self, preset: profiles::Preset) {
        if self.prefs.preset.is_none() && self.prefs.graphics.flags().map_or(true,|f| !f.is_empty()) {
            self.preset_confirm = Some(preset);
        } else { self.set_preset(preset); }
    }
    fn open_palette(&mut self) {
        self.palette_open = true;
        self.palette_focus = true;
        self.palette_query.clear();
        self.palette_index = 0;
    }
    fn log(&mut self, message: String) {
        self.activity.push_front(message.clone());
        self.activity.truncate(100);
        self.message = message;
    }
    fn hide(&self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(if self.tray.is_some() { egui::ViewportCommand::Visible(false) }
            else { egui::ViewportCommand::Minimized(true) });
    }
    fn poll_loading(&mut self, ctx:&egui::Context) {
        let Some(started)=self.loading else { return; };
        if !self.client_alive.load(Ordering::SeqCst) {
            self.loading=None;
            return;
        }
        let elapsed=started.elapsed();
        if elapsed>=std::time::Duration::from_millis(800) && framerate::client_open() {
            self.loading=None;
            if self.prefs.minimize_on_launch {
                self.auto_hidden.store(true,Ordering::SeqCst);
                self.hide(ctx);
            }
        } else if elapsed>=std::time::Duration::from_secs(20) {
            self.loading=None;
            self.message="Roblox is still starting. The launcher remains open.".into();
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
    fn launch(&mut self, studio: bool, ctx: &egui::Context) {
        if self.game_running || self.busy { self.message = "A client or file operation is already running.".into(); return; }
        if !studio && self.prefs.apply_graphics_on_launch {
            let root = match store::player_root(&self.prefs.player_path) {
                Ok(root) => root, Err(e) => { self.log(e); return; }
            };
            self.remember_root(&root);
            if let Err(e) = self.prefs.graphics.apply(&root) { self.log(e); return; }
        }
        let path = if studio { &self.prefs.studio_path } else { &self.prefs.player_path };
        match store::launch(studio, path) {
            Ok(mut child) => {
                if !studio {
                    let count=session::close(&self.prefs.game_close_apps);
                    if count>0 { self.log(format!("Asked {count} selected app windows to close.")); }
                }
                self.log(if studio { "Roblox Studio started".into() } else { "Roblox Player started".into() });
                self.game_running = true;
                self.client_alive.store(true,Ordering::SeqCst);
                if !studio { self.loading=Some(Instant::now()); }
                let hide = studio && self.prefs.minimize_on_launch;
                self.auto_hidden.store(hide, Ordering::SeqCst);
                if hide { self.hide(ctx); }
                let tx = self.game_tx.clone();
                let hidden = self.auto_hidden.clone();
                let window = self.main_window;
                let repaint = ctx.clone();
                let alive = self.client_alive.clone();
                std::thread::spawn(move || {
                    let status = child.wait().map(|s| s.to_string()).unwrap_or_else(|e| e.to_string());
                    alive.store(false,Ordering::SeqCst);
                    let restore = hidden.swap(false, Ordering::SeqCst);
                    if restore { native::show_window(window); }
                    let _ = tx.send((format!("Client closed · {status}"), restore));
                    repaint.request_repaint();
                });
            }
            Err(e) => self.log(e),
        }
    }
    fn remember_root(&mut self, root: &std::path::Path) {
        let path = root.to_string_lossy().into_owned();
        if !self.prefs.change_roots.contains(&path) {
            self.prefs.change_roots.push(path);
            self.save();
        }
    }
    fn job(&mut self, ctx: &egui::Context, label: &str, restored: Option<PathBuf>,
        work: impl FnOnce() -> Result<usize, String> + Send + 'static) {
        if self.busy { return; }
        self.busy = true;
        self.message = format!("{label}…");
        let tx = self.job_tx.clone();
        let label = label.to_owned();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = work();
            let _ = tx.send(JobResult { label, result, restored });
            ctx.request_repaint();
        });
    }
    fn apply_graphics(&mut self, ctx: &egui::Context) {
        let root = match store::player_root(&self.prefs.player_path) {
            Ok(root) => root, Err(e) => { self.message = e; return; }
        };
        if let Err(e) = self.prefs.graphics.flags() { self.message = e; return; }
        self.remember_root(&root);
        let graphics = self.prefs.graphics.clone();
        self.job(ctx, "Apply graphics", None, move || graphics.apply(&root));
    }
    fn select_sky(&mut self, selection:usize, ctx:&egui::Context) {
        if self.busy { return; }
        self.prefs.sky_selection=selection;
        self.prefs.graphics.protect_sky();
        self.prefs.preset=None;
        self.save();
        let root=match store::player_root(&self.prefs.player_path) {
            Ok(root)=>root, Err(e)=>{ self.message=e; return; }
        };
        self.remember_root(&root);
        let graphics=self.prefs.graphics.clone();
        let pack=sky::Pack::ALL.get(selection).copied();
        let folder=PathBuf::from(&self.prefs.sky_folder);
        let apply_sky=sky::local_support(&root).0 && (pack.is_some() || folder.is_dir());
        self.job(ctx,"Protect custom sky",None,move || {
            let mut count=graphics.apply(&root)?;
            if apply_sky { count+=sky::apply(&root,pack,&folder)?; }
            Ok(count)
        });
    }
    fn add_place(&mut self, ctx: &egui::Context) {
        let Some(id) = store::place_id(&self.input) else {
            self.message = "Enter a valid Roblox game link or place ID.".into(); return;
        };
        if self.prefs.places.iter().any(|p| p.id == id) {
            self.message = "This place is already in your library.".into(); return;
        }
        let name = if self.title.trim().is_empty() { format!("Place {id}") } else { self.title.trim().to_owned() };
        self.prefs.places.push(store::Place { id, name, last_opened: 0, pinned: false });
        self.recent_only = false;
        cover::fetch(id, self.cover_tx.clone(), ctx.clone());
        self.input.clear(); self.title.clear(); self.save();
        self.log(format!("Added place {id}"));
    }
    fn open_place(&mut self, id: u64) {
        let url = format!("https://www.roblox.com/games/{id}");
        if native::open_url(&url) {
            if let Some(p) = self.prefs.places.iter_mut().find(|p| p.id == id) {
                p.last_opened = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
            }
            self.save();
            self.log(format!("Opened game page {id}"));
        } else { self.message = "Could not open the browser.".into(); }
    }
    fn header(&mut self, ctx: &egui::Context) {
        let theme = self.prefs.theme;
        let bg = mix(base(theme), Color32::from_rgb(48, 50, 54), 0.48);
        egui::TopBottomPanel::top("header").exact_height(66.0)
            .frame(egui::Frame::new().fill(bg))
            .show(ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 66.), egui::Sense::hover());
                // Keep window dragging separate from search and window buttons.
                let drag_rect = egui::Rect::from_min_max(r.min, egui::pos2(r.left()+205.,r.bottom()));
                let drag = ui.interact(drag_rect,ui.id().with("header-drag"),egui::Sense::click_and_drag());
                let p = ui.painter().clone();
                for x in (0..r.width() as usize).step_by(19) {
                    for y in [10., 29., 48., 67.] {
                        p.circle_filled(egui::pos2(r.left()+x as f32, r.top()+y), 0.85, mix(bg, Color32::WHITE, 0.085));
                    }
                }
                p.line_segment([r.left_bottom(),r.right_bottom()], egui::Stroke::new(1_f32, Color32::from_black_alpha(95)));
                if drag.drag_started() { ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag); }
                if drag.double_clicked() {
                    let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
                }
                let cy = r.center().y;
                p.text(egui::pos2(r.left()+28.,cy), egui::Align2::LEFT_CENTER, "Workspace", egui::FontId::proportional(16.), Color32::from_gray(164));
                p.text(egui::pos2(r.left()+118.,cy), egui::Align2::CENTER_CENTER, "/", egui::FontId::proportional(16.), Color32::from_gray(105));
                p.text(egui::pos2(r.left()+132.,cy), egui::Align2::LEFT_CENTER, self.page.label(), egui::FontId::proportional(17.), Color32::from_gray(237));
                if r.width() > 550. {
                    let search = egui::Rect::from_center_size(egui::pos2(r.center().x+12., cy), egui::vec2((r.width()*0.32).clamp(190., 300.), 39.));
                    let hit = ui.interact(search, ui.id().with("page-search"), egui::Sense::click());
                    p.rect_filled(search, 10, mix(bg, Color32::BLACK, if hit.hovered() {0.20} else {0.30}));
                    p.rect_stroke(search, 10, egui::Stroke::new(1_f32,mix(bg, Color32::WHITE, 0.12)), egui::StrokeKind::Inside);
                    search_icon(&p, search.left_center()+egui::vec2(19.,0.), Color32::from_gray(160));
                    p.text(search.left_center()+egui::vec2(35.,0.), egui::Align2::LEFT_CENTER, if search.width() > 250. {"Search settings and pages..."} else {"Search pages..."}, egui::FontId::proportional(13.), Color32::from_gray(157));
                    let key = egui::Rect::from_center_size(search.right_center()-egui::vec2(27.,0.),egui::vec2(42.,23.));
                    p.rect_stroke(key, 6, egui::Stroke::new(1_f32,Color32::from_gray(76)), egui::StrokeKind::Inside);
                    p.text(key.center(),egui::Align2::CENTER_CENTER,"Ctrl K",egui::FontId::proportional(11.),Color32::from_gray(180));
                    if hit.clicked() { self.open_palette(); }
                }
                let mut x = r.right()-12.;
                for (index, tip) in ["Close","Maximize or restore","Minimize to tray"].iter().enumerate() {
                    x -= 36.;
                    let button = egui::Rect::from_center_size(egui::pos2(x+18.,cy),egui::vec2(32.,32.));
                    let hit = ui.interact(button, ui.id().with(("window-control",index)), egui::Sense::click()).on_hover_text(*tip);
                    if hit.hovered() { p.rect_filled(button,7,if index == 0 {Color32::from_rgb(151,54,54)} else {mix(bg,Color32::WHITE,0.10)}); }
                    let c = button.center();
                    let stroke = egui::Stroke::new(1.6_f32,Color32::from_gray(215));
                    match index {
                        0 => { p.line_segment([c-egui::vec2(5.,5.),c+egui::vec2(5.,5.)],stroke); p.line_segment([c+egui::vec2(-5.,5.),c+egui::vec2(5.,-5.)],stroke); }
                        1 => { p.rect_stroke(egui::Rect::from_center_size(c,egui::vec2(10.,10.)),1,stroke,egui::StrokeKind::Inside); }
                        _ => { p.line_segment([c-egui::vec2(6.,0.),c+egui::vec2(6.,0.)],stroke); }
                    }
                    if hit.clicked() {
                        match index {
                            0 => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                            1 => { let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false)); ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max)); }
                            _ => { self.auto_hidden.store(false, Ordering::SeqCst); self.hide(ctx); }
                        }
                    }
                }
                if r.width() > 740. {
                    let badge = egui::Rect::from_center_size(egui::pos2(x-45.,cy),egui::vec2(70.,27.));
                    p.rect_filled(badge, 14, mix(bg,Color32::WHITE,0.08));
                    p.text(badge.center(),egui::Align2::CENTER_CENTER,"v0.2.1",egui::FontId::proportional(13.),Color32::from_gray(180));
                }
            });
    }
    fn sidebar(&mut self, ctx: &egui::Context) {
        let theme = self.prefs.theme;
        let side = mix(base(theme), Color32::from_rgb(33,35,38), 0.76);
        egui::SidePanel::left("nav").exact_width(236.).resizable(false)
            .frame(egui::Frame::new().fill(side))
            .show(ctx, |ui| {
                let compact = ui.available_height() < 650.;
                let (brand, drag) = ui.allocate_exact_size(egui::vec2(236.,66.), egui::Sense::click_and_drag());
                if drag.drag_started() { ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag); }
                let logo = egui::Rect::from_min_size(brand.min+egui::vec2(18.,12.),egui::vec2(42.,42.));
                ui.painter().rect_filled(logo, 12, mix(side,Color32::BLACK,0.36));
                ui.painter().image(self.logo.id(), logo.shrink(5.), egui::Rect::from_min_max(egui::Pos2::ZERO,egui::pos2(1.,1.)),mix(Color32::WHITE,accent(theme),0.48));
                ui.painter().text(brand.min+egui::vec2(72.,24.),egui::Align2::LEFT_CENTER,"Rusttrap",egui::FontId::proportional(21.),Color32::from_gray(242));
                ui.painter().text(brand.min+egui::vec2(73.,44.),egui::Align2::LEFT_CENTER,"L A U N C H E R",egui::FontId::proportional(10.),Color32::from_gray(164));
                ui.painter().line_segment([brand.left_bottom(),brand.right_bottom()],egui::Stroke::new(1_f32,Color32::from_black_alpha(65)));
                ui.add_space(if compact {10.} else {22.});
                for page in Page::ALL {
                    if page == Page::Launch || page == Page::Settings {
                        if page == Page::Settings { ui.add_space(if compact {5.} else {14.}); }
                        ui.horizontal(|ui| {
                            ui.add_space(23.);
                            ui.label(RichText::new(if page == Page::Launch {"WORKSPACE"} else {"APPLICATION"}).size(11.).strong().color(Color32::from_gray(137)));
                        });
                        ui.add_space(6.);
                    }
                    ui.horizontal(|ui| {
                        ui.add_space(10.);
                    let (r, response) = ui.allocate_exact_size(egui::vec2(216.,if compact {32.} else {38.}),egui::Sense::click());
                        let selected = self.page == page;
                        let p = ui.painter();
                        if selected {
                            p.rect_filled(r,9,mix(side,Color32::WHITE,0.075));
                            p.rect_filled(egui::Rect::from_min_size(r.left_center()-egui::vec2(0.,12.),egui::vec2(3.,24.)),2,accent(theme));
                        } else if response.hovered() { p.rect_filled(r,10,mix(side,Color32::WHITE,0.06)); }
                        let color = if selected { accent(theme) } else { Color32::from_gray(166) };
                        page_icon(p,egui::Rect::from_center_size(r.left_center()+egui::vec2(23.,0.),egui::vec2(20.,20.)),page,color);
                        p.text(r.left_center()+egui::vec2(46.,0.),egui::Align2::LEFT_CENTER,page.label(),egui::FontId::proportional(16.),if selected { Color32::from_gray(242) } else { color });
                        if page == Page::Launch && selected {
                            let dot = r.right_center()-egui::vec2(15.,0.);
                            p.circle_filled(dot,4.,Color32::from_rgb(89,190,133));
                        }
                        if response.clicked() { self.page = page; }
                    });
                    ui.add_space(if compact {2.} else {4.});
                }
                ui.add_space((ui.available_height()-54.).max(12.));
                ui.horizontal(|ui| {
                    ui.add_space(22.);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Rusttrap Launcher").size(13.).color(Color32::from_gray(177)));
                        ui.label(RichText::new("Independent build").size(11.).color(Color32::from_gray(120)));
                    });
                });
            });
    }
    fn launch_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let theme = self.prefs.theme;
        let accent_color = accent(theme);
        page_heading(ui,theme,"Launch Roblox","Start Roblox or open a saved game.");
        ui.label(RichText::new("Roblox clients").size(21.).strong().color(Color32::from_gray(237)));
        ui.add_space(8.);
        for studio in [false, true] {
            let title = if studio { "Roblox Studio" } else { "Roblox Player" };
            let description = if studio { "Create and edit experiences" } else { "Play Roblox experiences" };
            let path = store::find_client(studio, if studio { &self.prefs.studio_path } else { &self.prefs.player_path });
            egui::Frame::new().fill(mix(base(theme),Color32::from_rgb(49,52,57),0.70))
                .stroke(egui::Stroke::new(1_f32,Color32::from_gray(63))).corner_radius(12).inner_margin(16)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (r,_) = ui.allocate_exact_size(egui::vec2(48.,48.),egui::Sense::hover());
                        ui.painter().rect_filled(r,11,mix(base(theme),accent_color,0.17));
                        page_icon(ui.painter(),r,if studio { Page::Mods } else { Page::Launch },accent_color);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(title).size(19.).strong().color(Color32::from_gray(238)));
                            ui.label(RichText::new(description).size(13.).color(Color32::from_gray(158)));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add_sized([82.,34.],egui::Button::new(RichText::new("Launch").strong().color(Color32::WHITE)).fill(mix(base(theme),accent_color,0.55))).clicked() { self.launch(studio, ctx); }
                            ui.add_space(8.);
                            let (dot,_) = ui.allocate_exact_size(egui::vec2(10.,10.),egui::Sense::hover());
                            ui.painter().circle_filled(dot.center(),4.,if path.is_some() {Color32::from_rgb(100,201,143)} else {Color32::from_gray(110)});
                            ui.label(RichText::new(if path.is_some() {"Installed"} else {"Not found"}).size(12.).color(Color32::from_gray(165)));
                        });
                    });
                });
            ui.add_space(10.);
        }
        ui.add_space(12.);
        ui.label(RichText::new("Quick access").size(21.).strong().color(Color32::from_gray(237)));
        ui.add_space(8.);
        let width = ((ui.available_width()-20.)/3.).max(120.);
        ui.horizontal(|ui| {
            for (page, description) in [(Page::Library,"Recent games"),(Page::Performance,"Graphics controls"),(Page::Macros,"Keyboard sequences")] {
                let (r, hit) = ui.allocate_exact_size(egui::vec2(width,65.),egui::Sense::click());
                let p = ui.painter();
                let fill = mix(base(theme),Color32::from_rgb(45,48,53),if hit.hovered() {0.9} else {0.65});
                p.rect_filled(r,11,fill);
                p.rect_stroke(r,11,egui::Stroke::new(1_f32,Color32::from_gray(60)),egui::StrokeKind::Inside);
                page_icon(p,egui::Rect::from_center_size(r.left_center()+egui::vec2(19.,0.),egui::vec2(18.,18.)),page,accent_color);
                p.text(r.left_center()+egui::vec2(36.,-9.),egui::Align2::LEFT_CENTER,page.label(),egui::FontId::proportional(15.),Color32::from_gray(225));
                p.text(r.left_center()+egui::vec2(36.,10.),egui::Align2::LEFT_CENTER,description,egui::FontId::proportional(11.),Color32::from_gray(150));
                if hit.clicked() { self.page = page; }
            }
        });
    }
    fn library_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let theme = self.prefs.theme;
        ui.label(RichText::new("WORKSPACE").size(11.).strong().color(accent(theme)));
        ui.heading(RichText::new("Game library").size(30.).strong());
        ui.label(RichText::new("Recent Roblox experiences and saved games.").size(15.).color(Color32::from_gray(165)));
        ui.add_space(14.);
        ui.horizontal(|ui| {
            if ui.selectable_label(self.recent_only, "Recent 10").clicked() { self.recent_only = true; }
            if ui.selectable_label(!self.recent_only, "All saved").clicked() { self.recent_only = false; }
            if ui.button("Scan Roblox logs").clicked() {
                let n = history::sync(&mut self.prefs);
                for p in &self.prefs.places {
                    if !self.covers.contains_key(&p.id) || p.name == format!("Place {}",p.id) {
                        cover::fetch(p.id,self.cover_tx.clone(),ctx.clone());
                    }
                }
                self.save();
                self.log(format!("Found {n} new places"));
            }
        });
        ui.add_space(8.);
        ui.add(egui::TextEdit::singleline(&mut self.library_query).hint_text("Search library").desired_width(240.));
        ui.add_space(5.);
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.input).hint_text("Game link or ID").desired_width(190.));
            ui.add(egui::TextEdit::singleline(&mut self.title).hint_text("Name (optional)").desired_width(135.));
            if ui.button("Add game").clicked() { self.add_place(ctx); }
        });
        ui.add_space(16.);
        ui.separator();
        ui.add_space(12.);
        let mut places = self.prefs.places.clone();
        if self.recent_only { places.retain(|p| p.last_opened > 0); }
        if self.recent_only {
            places.sort_by_key(|p| std::cmp::Reverse(p.last_opened));
            places.truncate(10);
        } else {
            places.sort_by_key(|p| (std::cmp::Reverse(p.pinned),std::cmp::Reverse(p.last_opened)));
        }
        let query = self.library_query.trim().to_ascii_lowercase();
        places.retain(|p| p.name.to_ascii_lowercase().contains(&query) || p.id.to_string().contains(&query));
        if places.is_empty() {
            egui::Frame::new().fill(mix(base(theme),Color32::from_rgb(43,46,51),0.65)).corner_radius(12).inner_margin(20)
                .show(ui, |ui| {
                    ui.label(RichText::new("No games to display").size(18.).strong());
                    ui.label(RichText::new("Scan local logs or add a Roblox game link above.").color(Color32::from_gray(162)));
                });
        }
        let columns = if ui.available_width() >= 800. {4} else if ui.available_width() >= 540. {3} else {2};
        let width = (ui.available_width() - (columns-1) as f32 * 8.) / columns as f32;
        let mut remove = None;
        for row in places.chunks(columns) {
            ui.horizontal_top(|ui| {
                for place in row {
                    egui::Frame::new().fill(mix(base(theme),Color32::from_rgb(43,46,51),0.70))
                        .stroke(egui::Stroke::new(1_f32,Color32::from_gray(61))).corner_radius(12).inner_margin(10)
                        .show(ui, |ui| {
                          ui.vertical(|ui| {
                            ui.set_width((width-22.).max(100.));
                            let size = egui::vec2(ui.available_width(),(width-22.).min(150.));
                            if let Some(tex) = self.covers.get(&place.id) {
                                ui.add(egui::Image::new((tex.id(),size)).corner_radius(7).fit_to_exact_size(size));
                            } else {
                                let (r,_) = ui.allocate_exact_size(size,egui::Sense::hover());
                                ui.painter().rect_filled(r,7,Color32::from_rgb(36,39,44));
                                page_icon(ui.painter(),egui::Rect::from_center_size(r.center(),egui::vec2(20.,20.)),Page::Library,Color32::from_gray(125));
                            }
                            ui.add_space(5.);
                            ui.add(egui::Label::new(RichText::new(&place.name).size(16.).strong()).truncate());
                            ui.label(RichText::new(format!("Place {}",place.id)).size(11.).color(Color32::from_gray(145)));
                            ui.horizontal(|ui| {
                                if ui.button("Open").clicked() { self.open_place(place.id); }
                                ui.menu_button("More", |ui| {
                                    if ui.button(if place.pinned {"Unpin"} else {"Pin"}).clicked() {
                                        if let Some(p) = self.prefs.places.iter_mut().find(|p| p.id == place.id) { p.pinned = !p.pinned; }
                                        self.save(); ui.close();
                                    }
                                    if ui.button("Rename").clicked() { self.rename = Some((place.id,place.name.clone())); ui.close(); }
                                    if ui.button("Remove").clicked() { remove = Some(place.id); ui.close(); }
                                });
                            });
                          });
                        });
                }
            });
            ui.add_space(8.);
        }
        if let Some(id) = remove { self.prefs.places.retain(|p| p.id != id); self.save(); }
    }
    fn preset_controls(&mut self, ui: &mut egui::Ui) {
        let theme=self.prefs.theme;
        panel_card(ui,theme,|ui| {
            ui.label(RichText::new("Performance presets").size(20.).strong());
            ui.label(RichText::new("Choose a profile, then apply it to Player from Performance or FastFlags.")
                .size(14.).color(Color32::from_gray(163)));
            let current=self.prefs.preset.or_else(||self.prefs.graphics.flags().ok()
                .filter(|f|f.is_empty()).map(|_|profiles::Preset::Normal));
            ui.add_space(8.);
            ui.horizontal_wrapped(|ui| {
                for preset in profiles::Preset::ALL {
                    if ui.add_sized([99.,34.],egui::Button::new(RichText::new(preset.label()).strong())
                        .selected(current==Some(preset))).clicked() && current!=Some(preset) {
                        self.request_preset(preset);
                    }
                }
            });
            ui.add_space(6.);
            ui.label(RichText::new(current.map(|p|format!("{}  ·  {}",p.label(),p.description()))
                .unwrap_or_else(||"Custom graphics settings".into())).size(14.).color(accent(theme)));
            ui.label(RichText::new("Normal removes Rusttrap's overrides when applied. Some flags may be ignored by Roblox.")
                .size(12.).color(Color32::from_gray(150)));
        });
    }
    fn performance_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let theme = self.prefs.theme;
        page_heading(ui,theme,"Graphics performance","Adjust each graphics setting independently.");
        self.preset_controls(ui);
        if self.prefs.graphics.sky_guard {
            ui.label(RichText::new("Custom sky protection is on. Conflicting graphics overrides are disabled.")
                .size(13.).color(accent(theme)));
        }
        panel_card(ui,theme,|ui| {
            ui.label(RichText::new("Frame rate limit").size(20.).strong());
            ui.label(RichText::new("Set Roblox's local Maximum Frame Rate preference. Close Roblox before applying.")
                .size(14.).color(Color32::from_gray(165)));
            ui.label(RichText::new(self.fps_current.map(|n|format!("Saved in Roblox  ·  {n} FPS"))
                .unwrap_or_else(||"Roblox frame-rate setting not found".into())).size(13.).color(accent(theme)));
            ui.add_space(8.);
            ui.horizontal_wrapped(|ui| {
                for cap in framerate::CAPS {
                    if ui.add_sized([64.,32.],egui::Button::new(format!("{cap}")).selected(self.fps_cap==cap)).clicked() {
                        self.fps_cap=cap;
                    }
                }
                if ui.add(egui::Button::new(RichText::new("Unlimited").strong())
                    .selected(self.fps_cap==framerate::UNLIMITED)).clicked() {
                    self.fps_cap=framerate::UNLIMITED;
                }
            });
            ui.add_space(6.);
            ui.horizontal_wrapped(|ui| {
                let cap=self.fps_cap;
                if ui.add_enabled(!self.busy && !self.game_running,
                    egui::Button::new(RichText::new(if cap==framerate::UNLIMITED {"Apply Unlimited".into()} else {format!("Apply {cap} FPS")}).strong())
                        .fill(mix(base(theme),accent(theme),0.45))).clicked() {
                    self.job(ctx,"Frame rate",None,move || framerate::apply(cap,false));
                }
                if ui.add_enabled(!self.busy && !self.game_running,egui::Button::new("Restore previous")).clicked() {
                    self.job(ctx,"Frame rate",None,|| framerate::apply(0,true));
                }
            });
            ui.label(RichText::new("Unlimited is experimental and requests a 9999 FPS cap. Roblox may ignore or reset it. Actual FPS depends on the device and experience.")
                .size(12.).color(Color32::from_gray(150)));
        });
        let mut changed = false;
        let g = &mut self.prefs.graphics;
        ui.horizontal(|ui| {
            if ui.button("Low graphics").clicked() {
                g.texture_enabled = true; g.texture = 0; g.msaa_enabled = true; g.msaa = 0;
                g.grass_enabled = true; g.grass_distance = 0; g.quality_enabled = true; g.quality = 1;
                changed = true;
            }
            if ui.button("Reset controls").clicked() {
                let sky_guard = g.sky_guard;
                let options = std::mem::take(&mut g.options);
                let custom_json = std::mem::replace(&mut g.custom_json,"{}".into());
                *g = profiles::Graphics { options, custom_json, ..Default::default() };
                if sky_guard { g.protect_sky(); }
                changed = true;
            }
        });
        ui.add_space(10.);
        panel_card(ui,theme,|ui| {
            ui.label(RichText::new("Textures and edges").size(18.).strong());
            changed |= ui.add_enabled(!g.sky_guard,egui::Checkbox::new(&mut g.texture_enabled,"Texture quality override")).changed();
            changed |= ui.add_enabled(g.texture_enabled,egui::Slider::new(&mut g.texture,0..=3).text("Texture level")).changed();
            changed |= ui.checkbox(&mut g.msaa_enabled,"Antialiasing override").changed();
            ui.horizontal(|ui| {
                for n in [0,2,4] {
                    if ui.add_enabled(g.msaa_enabled,egui::Button::new(format!("{n} samples")).selected(g.msaa == n)).clicked() {
                        g.msaa = n; changed = true;
                    }
                }
            });
        });
        panel_card(ui,theme,|ui| {
            ui.label(RichText::new("World rendering").size(18.).strong());
            changed |= ui.checkbox(&mut g.grass_enabled,"Grass distance override").changed();
            changed |= ui.add_enabled(g.grass_enabled,egui::Slider::new(&mut g.grass_distance,0..=500).text("Distance")).changed();
            changed |= ui.add_enabled(!g.sky_guard,egui::Checkbox::new(&mut g.sky_gray,"Gray sky")).changed();
            changed |= ui.add_enabled(!g.sky_guard,egui::Checkbox::new(&mut g.quality_enabled,"Rendering quality override")).changed();
            changed |= ui.add_enabled(g.quality_enabled,egui::Slider::new(&mut g.quality,1..=10).text("Quality")).changed();
        });
        if ui.checkbox(&mut self.prefs.apply_graphics_on_launch,"Apply graphics before launching Player").changed() { self.save(); }
        if changed {
            if self.prefs.graphics.sky_guard { self.prefs.graphics.protect_sky(); }
            self.prefs.preset = None; self.save();
        }
        ui.add_space(8.);
        if ui.add_enabled(!self.busy,egui::Button::new(RichText::new("Apply graphics to Player").strong())
            .fill(mix(base(theme),accent(theme),0.48))).clicked() { self.apply_graphics(ctx); }
        ui.label(RichText::new("Individual FastFlags take priority over matching graphics controls.").size(12.).color(Color32::from_gray(155)));
        self.restore_controls(ui);
    }
    fn macros_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let theme = self.prefs.theme;
        ui.label(RichText::new("AUTOMATION").size(11.).strong().color(accent(theme)));
        ui.heading(RichText::new("Keyboard macros").size(30.).strong());
        ui.label(RichText::new("Run a saved sequence while Roblox is focused.").color(Color32::from_gray(165)));
        ui.add_space(18.);
        let running = self.macro_runner.running();
        let mut changed = false;
        egui::Frame::new().fill(mix(base(theme),Color32::from_rgb(49,52,57),0.70))
            .stroke(egui::Stroke::new(1_f32,Color32::from_gray(63))).corner_radius(12).inner_margin(18)
            .show(ui, |ui| {
                ui.label(RichText::new("Sequence").size(18.).strong());
                ui.label(RichText::new("Choose keys below or type them with spaces.").size(14.).color(Color32::from_gray(162)));
                ui.add_space(8.);
                changed |= ui.add_enabled(!running,egui::TextEdit::singleline(&mut self.prefs.macro_config.sequence)
                    .desired_width(ui.available_width()).hint_text("W SPACE LEFT")).changed();
                ui.add_space(8.);
                let tokens: Vec<String> = self.prefs.macro_config.sequence.split_whitespace().map(str::to_owned).collect();
                let mut edit_step = None;
                ui.label(RichText::new("Steps").strong());
                if tokens.is_empty() { ui.label("Add a key below to create the first step."); }
                ui.vertical(|ui| {
                    for (i,key) in tokens.iter().enumerate() {
                        egui::Frame::new().fill(mix(base(theme),accent(theme),0.12))
                            .corner_radius(7).inner_margin(5).show(ui,|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("{:02}",i+1)).color(accent(theme)).monospace());
                                    ui.label(RichText::new(key).strong().monospace());
                                    if ui.add_enabled(!running && i>0,egui::Button::new("Up")).clicked() { edit_step=Some((i,-1)); }
                                    if ui.add_enabled(!running && i+1<tokens.len(),egui::Button::new("Down")).clicked() { edit_step=Some((i,1)); }
                                    if ui.add_enabled(!running,egui::Button::new("Remove")).clicked() { edit_step=Some((i,0)); }
                                });
                            });
                    }
                });
                if let Some((i,action))=edit_step {
                    let mut keys=tokens.clone();
                    match action { -1=>keys.swap(i,i-1), 1=>keys.swap(i,i+1), _=>{ keys.remove(i); } }
                    self.prefs.macro_config.sequence=keys.join(" "); changed=true;
                }
                ui.add_space(8.);
                ui.label(RichText::new("Add a key").strong());
                ui.horizontal_wrapped(|ui| {
                    for key in ["W","A","S","D","SPACE","E","ENTER","UP","DOWN","LEFT","RIGHT","SHIFT","CTRL"] {
                        if ui.add_enabled(!running && tokens.len()<32,egui::Button::new(key)).clicked() {
                            let sequence=&mut self.prefs.macro_config.sequence;
                            if !sequence.trim().is_empty() { sequence.push(' '); }
                            sequence.push_str(key); changed=true;
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(!running,egui::Button::new("Clear")).clicked() {
                        self.prefs.macro_config.sequence.clear(); changed=true;
                    }
                    for (name,sequence) in [("Jump","SPACE"),("Forward","W"),("Interact","E")] {
                        if ui.add_enabled(!running,egui::Button::new(name)).clicked() {
                            self.prefs.macro_config.sequence=sequence.into(); changed=true;
                        }
                    }
                });
                ui.separator();
                ui.add_space(12.);
                ui.horizontal(|ui| {
                    ui.label("Delay between keys");
                    changed |= ui.add_enabled(!running,egui::DragValue::new(&mut self.prefs.macro_config.interval_ms).range(50..=10000).suffix(" ms")).changed();
                    ui.add_space(16.);
                    ui.label("Repeats");
                    changed |= ui.add_enabled(!running,egui::DragValue::new(&mut self.prefs.macro_config.repeats).range(1..=100)).changed();
                });
                ui.add_space(12.);
                match macros::parse(&self.prefs.macro_config) {
                    Ok(keys) => {
                        ui.label(RichText::new(format!("{} keys per cycle · {} total presses",keys.len(),keys.len()*self.prefs.macro_config.repeats as usize)).size(13.).color(Color32::from_gray(170)));
                        ui.horizontal_wrapped(|ui| {
                            for key in self.prefs.macro_config.sequence.split_whitespace().take(16) {
                                ui.label(RichText::new(key.to_ascii_uppercase()).monospace().size(12.).background_color(mix(base(theme),accent(theme),0.19)));
                            }
                        });
                    }
                    Err(e) => { ui.colored_label(Color32::LIGHT_RED,e); }
                }
                ui.add_space(14.);
                ui.horizontal(|ui| {
                    if ui.add_enabled(!running && macros::parse(&self.prefs.macro_config).is_ok(),
                        egui::Button::new(RichText::new("Start in 5 seconds").strong().color(Color32::WHITE)).fill(mix(base(theme),accent(theme),0.55))).clicked() {
                        match self.macro_runner.start(&self.prefs.macro_config,ctx.clone()) {
                            Ok(()) => self.log("Macro starting in 5 seconds. Focus Roblox.".into()),
                            Err(e) => self.log(e),
                        }
                    }
                    if ui.add_enabled(running,egui::Button::new("Stop · F8")).clicked() { self.macro_runner.stop(); }
                    if running { ui.colored_label(accent(theme),"Running"); }
                });
            });
        if changed { self.save(); }
        ui.add_space(14.);
        ui.label(RichText::new("Supported keys").strong());
        ui.label(RichText::new("A–Z, 0–9, SPACE, ENTER, TAB, ESC, arrows, SHIFT, CTRL, BACKSPACE, F1–F12 except F8.").size(13.).color(Color32::from_gray(160)));
        ui.label(RichText::new("F8 stops playback. Playback stops if Roblox loses focus. Check the experience rules before using macros.").size(13.).color(Color32::from_gray(160)));
    }
    fn flags_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let theme = self.prefs.theme;
        ui.label(RichText::new("WORKSPACE").size(11.).strong().color(accent(theme)));
        ui.heading(RichText::new("FastFlags").size(30.).strong());
        ui.label(RichText::new("Configure individual flags from the linked guide.").size(15.).color(Color32::from_gray(165)));
        ui.label(RichText::new("Roblox may ignore flags outside its published allowlist.").size(13.).color(Color32::from_gray(150)));
        ui.add_space(12.);
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.flag_query).hint_text("Search flags or categories").desired_width(235.));
            if ui.add_enabled(!self.busy,egui::Button::new(RichText::new("Apply to Player").strong())
                .fill(mix(base(theme),accent(theme),0.48))).clicked() { self.apply_graphics(ctx); }
            if ui.button("Clear selections").clicked() {
                self.prefs.graphics.options.clear();
                self.prefs.preset = None;
                self.save();
            }
        });
        ui.add_space(8.);
        ui.label(RichText::new(format!("{} selected",self.prefs.graphics.options.len())).size(13.).color(accent(theme)));
        let query = self.flag_query.trim().to_ascii_lowercase();
        let mut changed = false;
        for group in ["Lighting","Textures","Geometry","Performance","Latency","Graphics API"] {
            let specs: Vec<_> = profiles::FLAG_OPTIONS.iter().filter(|s| profiles::visible(s) && s.group == group &&
                (query.is_empty() || format!("{} {} {}",s.name,s.label,s.group).to_ascii_lowercase().contains(&query))).collect();
            if specs.is_empty() { continue; }
            ui.add_space(5.);
            egui::CollapsingHeader::new(RichText::new(group).size(17.).strong())
                .id_salt(("flag-group",group)).default_open(group == "Lighting" || !query.is_empty())
                .open(if query.is_empty() { None } else { Some(true) })
                .show(ui, |ui| {
                    for spec in specs {
                        let options = &mut self.prefs.graphics.options;
                        egui::Frame::new().fill(mix(base(theme),Color32::from_rgb(43,46,51),0.65))
                            .corner_radius(8).inner_margin(9).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.push_id(spec.name, |ui| {
                                    let mut enabled = options.contains_key(spec.name);
                                    let allowed=!(self.prefs.graphics.sky_guard && profiles::Graphics::sky_conflict(spec.name));
                                    if ui.add_enabled(allowed,egui::Checkbox::new(&mut enabled,RichText::new(spec.label).strong())).changed() {
                                        if enabled {
                                            let value = if spec.range.is_some() { serde_json::json!(spec.default) } else { serde_json::json!(spec.default != 0) };
                                            if profiles::RENDERERS.contains(&spec.name) {
                                                for other in profiles::RENDERERS { options.remove(*other); }
                                            }
                                            options.insert(spec.name.into(),value);
                                        } else { options.remove(spec.name); }
                                        changed = true;
                                    }
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(RichText::new(spec.name).monospace().size(11.).color(Color32::from_gray(155)));
                                        ui.label(RichText::new(if profiles::published(spec.name) {"Published list"} else {"May be ignored"})
                                            .size(11.).color(if profiles::published(spec.name) {Color32::from_rgb(110,190,146)} else {Color32::from_rgb(202,159,100)}));
                                    });
                                    ui.label(RichText::new(profiles::explanation(spec.name)).size(13.).color(Color32::from_gray(174)));
                                    if enabled {
                                        if let Some((min,max)) = spec.range {
                                            let mut value = options.get(spec.name).and_then(|v| v.as_i64()).unwrap_or(spec.default).clamp(min,max);
                                            if ui.add(egui::Slider::new(&mut value,min..=max).text("Value")).changed() {
                                                options.insert(spec.name.into(),serde_json::json!(value)); changed = true;
                                            }
                                        } else {
                                            let mut value = options.get(spec.name).and_then(|v| v.as_bool()).unwrap_or(true);
                                            if ui.checkbox(&mut value,"Flag value").changed() {
                                                if value && profiles::RENDERERS.contains(&spec.name) {
                                                    for other in profiles::RENDERERS { options.remove(*other); }
                                                }
                                                options.insert(spec.name.into(),serde_json::json!(value)); changed = true;
                                            }
                                        }
                                    }
                                });
                            });
                        ui.add_space(3.);
                    }
                });
        }
        if changed { self.prefs.preset = None; self.save(); }
        ui.add_space(12.);
        ui.collapsing("Advanced JSON", |ui| {
            ui.label("Manual options above take priority over matching JSON keys.");
            if ui.add(egui::TextEdit::multiline(&mut self.prefs.graphics.custom_json)
                .code_editor().desired_rows(8).desired_width(f32::INFINITY)).changed() { self.prefs.preset = None; self.save(); }
        });
        if let Err(e) = self.prefs.graphics.flags() { ui.colored_label(Color32::LIGHT_RED,e); }
        self.restore_controls(ui);
    }
    fn sky_controls(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let theme=self.prefs.theme;
        if self.sky_previews.is_empty() && !self.game_running {
            for (i,pack) in sky::Pack::ALL.into_iter().enumerate() {
                let (size,rgba)=sky::preview(pack);
                self.sky_previews.push(ctx.load_texture(format!("sky-preview-{i}"),
                    egui::ColorImage::from_rgba_unmultiplied(size,&rgba),egui::TextureOptions::LINEAR));
            }
        }
        if self.sky_support.is_none() {
            self.sky_support=Some(store::player_root(&self.prefs.player_path)
                .map(|root|sky::local_support(&root)).unwrap_or((false,false)));
        }
        let (has_box,has_lights)=self.sky_support.unwrap_or((false,false));
        panel_card(ui,theme,|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Sky studio").size(22.).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Refresh support").clicked() { self.sky_support=None; }
                });
            });
            ui.label(RichText::new("Preview original sky artwork and choose how to use it.")
                .size(14.).color(Color32::from_gray(164)));
            ui.label(RichText::new("Selecting a sky automatically disables conflicting graphics overrides.")
                .size(13.).color(accent(theme)));
            if self.sky_previews.is_empty() && self.game_running {
                ui.label("Sky previews are paused during the game session.");
            }
            ui.add_space(10.);
            if let Some(tex)=self.sky_previews.get(self.prefs.sky_selection) {
                let width=ui.available_width();
                let height=(width*0.26).clamp(130.,205.);
                let image=egui::Image::new((tex.id(),egui::vec2(width,height))).corner_radius(10)
                    .uv(egui::Rect::from_min_max(egui::pos2(0.,0.24),egui::pos2(1.,0.76)));
                let response=ui.add(image);
                let r=response.rect;
                let tag=egui::Rect::from_min_size(r.left_bottom()+egui::vec2(10.,-34.),egui::vec2(112.,24.));
                ui.painter().rect_filled(tag,6,Color32::from_black_alpha(170));
                ui.painter().text(tag.center(),egui::Align2::CENTER_CENTER,"Skybox preview",
                    egui::FontId::proportional(12.),Color32::WHITE);
            }
            if let Some(pack)=sky::Pack::ALL.get(self.prefs.sky_selection).copied() {
                ui.label(RichText::new(format!("{} · {}",pack.name(),pack.description())).size(15.).strong());
            }
            ui.add_space(8.);
            let columns=if ui.available_width()>560. {4} else {2};
            let width=(ui.available_width()-(columns-1) as f32*8.)/columns as f32;
            for row in (0..4).collect::<Vec<_>>().chunks(columns) {
                ui.horizontal_top(|ui| {
                    for &i in row {
                        let selected=self.prefs.sky_selection==i;
                        egui::Frame::new().fill(mix(base(theme),Color32::from_gray(47),0.55))
                            .stroke(egui::Stroke::new(1_f32,if selected {accent(theme)} else {Color32::from_gray(60)}))
                            .corner_radius(8).inner_margin(5).show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width((width-12.).max(80.));
                                    if let Some(tex)=self.sky_previews.get(i) {
                                        if ui.add(egui::Image::new((tex.id(),egui::vec2(ui.available_width(),42.)))
                                            .corner_radius(4).sense(egui::Sense::click())).clicked() {
                                            self.select_sky(i,ctx);
                                        }
                                    }
                                    if ui.selectable_label(selected,sky::Pack::ALL[i].name()).clicked() {
                                        self.select_sky(i,ctx);
                                    }
                                });
                            });
                    }
                });
                ui.add_space(4.);
            }
            if ui.selectable_label(self.prefs.sky_selection==4,"Custom six-face folder").clicked() {
                self.select_sky(4,ctx);
            }
            if self.prefs.sky_selection==4 {
                ui.horizontal(|ui| {
                    let folder_edit=ui.add(egui::TextEdit::singleline(&mut self.prefs.sky_folder)
                        .hint_text("Folder with bk, dn, ft, lf, rt, up images").desired_width(300.));
                    if folder_edit.changed() { self.save(); }
                    if folder_edit.lost_focus() && PathBuf::from(&self.prefs.sky_folder).is_dir() {
                        self.select_sky(4,ctx);
                    }
                    if ui.button("Browse").clicked() {
                        if let Some(path)=native::choose_folder(self.main_window) {
                            self.prefs.sky_folder=path.display().to_string(); self.select_sky(4,ctx);
                        }
                    }
                });
            }
            ui.add_space(8.);
            ui.separator();
            ui.label(RichText::new(if has_box {"Local skybox faces found"} else {"Local skybox faces unavailable"})
                .size(14.).color(if has_box {Color32::from_rgb(110,190,146)} else {Color32::from_rgb(204,164,110)}));
            ui.label(RichText::new(if has_box {
                "This client has matching skybox images."
            } else {
                "This client cannot replace the full sky locally. Export the six faces for Roblox Studio."
            }).size(13.).color(Color32::from_gray(162)));
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(has_box && !self.busy,egui::Button::new("Apply skybox")).clicked() {
                    self.select_sky(self.prefs.sky_selection,ctx);
                }
                if let Some(pack)=sky::Pack::ALL.get(self.prefs.sky_selection).copied() {
                    if ui.add_enabled(has_lights && !self.busy,egui::Button::new("Tint sun & moon")).clicked() {
                        if let Ok(root)=store::player_root(&self.prefs.player_path) {
                            self.remember_root(&root);
                            self.job(ctx,"Tint sun and moon",None,move || sky::apply_celestial(&root,pack));
                        }
                    }
                    if ui.add_enabled(!self.busy,egui::Button::new("Export six faces")).clicked() {
                        self.job(ctx,"Export sky pack",None,move || sky::export(pack));
                    }
                    if ui.button("Open exports").clicked() {
                        let dir=sky::export_dir(pack);
                        if dir.is_dir() { native::open_url(&dir.to_string_lossy()); }
                        else { self.message="Export the pack first.".into(); }
                    }
                }
            });
            ui.label(RichText::new("Sun and moon tint affects those images only. Game-defined skies may remain unchanged.")
                .size(13.).color(Color32::from_gray(156)));
        });
        panel_card(ui,theme,|ui| {
            ui.label(RichText::new("Sky visibility").size(18.).strong());
            let mut guard=self.prefs.graphics.sky_guard;
            if ui.checkbox(&mut guard,"Automatically protect custom sky").changed() {
                if guard { self.prefs.graphics.protect_sky(); }
                else { self.prefs.graphics.sky_guard=false; }
                self.save();
                if guard { self.apply_graphics(ctx); }
            }
            ui.label(RichText::new("Gray sky is a separate flag. Low rendering or texture overrides can also change the view.")
                .size(13.).color(Color32::from_gray(165)));
            let gray=self.prefs.graphics.sky_gray || self.prefs.graphics.options.get("FFlagDebugSkyGray")
                .and_then(|v|v.as_bool()).unwrap_or(false);
            ui.label(RichText::new(format!("Gray sky: {}  ·  Rendering override: {}",
                if gray {"On"} else {"Off"},if self.prefs.graphics.quality_enabled {"On"} else {"Off"}))
                .size(13.).color(accent(theme)));
            if ui.add_enabled(!self.busy,egui::Button::new("Restore sky visibility")).clicked() {
                match store::player_root(&self.prefs.player_path) {
                    Ok(_) => {
                        self.prefs.graphics.protect_sky();
                        self.prefs.preset=None;
                        self.save();
                        self.apply_graphics(ctx);
                    }
                    Err(e)=>self.message=e,
                }
            }
            ui.label(RichText::new("Removes Rusttrap's gray-sky, texture and rendering-quality overrides, then applies the remaining profile.")
                .size(12.).color(Color32::from_gray(148)));
        });
    }
    fn mods_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        page_heading(ui,self.prefs.theme,"Content mods","Manage sky packs and local content folders.");
        self.sky_controls(ui,ctx);
        ui.label(RichText::new("Mod folders").size(20.).strong());
        ui.label("Add a folder containing content, PlatformContent or ExtraContent assets.");
        ui.small("Apply overlays files into the installed Player. Originals are backed up first.");
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.mod_path).hint_text("Full path to mod folder").desired_width(360.0));
            if ui.button("Browse").clicked() {
                if let Some(path) = native::choose_folder(self.main_window) { self.mod_path = path.display().to_string(); }
            }
            if ui.button("Add folder").clicked() {
                let path = PathBuf::from(self.mod_path.trim());
                if path.is_dir() {
                    let path = path.to_string_lossy().into_owned();
                    if !self.prefs.mod_folders.contains(&path) { self.prefs.mod_folders.push(path); self.save(); }
                    self.mod_path.clear();
                } else { self.message = "Folder does not exist.".into(); }
            }
        });
        ui.add_space(12.0);
        let mut remove = None;
        for (i, folder) in self.prefs.mod_folders.clone().into_iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(&folder);
                if ui.add_enabled(!self.busy, egui::Button::new("Apply")).clicked() {
                    match store::player_root(&self.prefs.player_path) {
                        Ok(root) => {
                            self.remember_root(&root);
                            self.job(ctx, "Apply mod", None, move || changes::apply_mod(&root, &PathBuf::from(folder)));
                        }
                        Err(e) => self.message = e,
                    }
                }
                if ui.small_button("Remove from list").clicked() { remove = Some(i); }
            });
        }
        if let Some(i) = remove { self.prefs.mod_folders.remove(i); self.save(); }
        self.restore_controls(ui);
    }
    fn restore_controls(&mut self, ui: &mut egui::Ui) {
        ui.add_space(18.0);
        ui.separator();
        ui.label("Restore original files");
        for root in self.prefs.change_roots.clone() {
            ui.horizontal(|ui| {
                ui.small(&root);
                if ui.add_enabled(!self.busy, egui::Button::new("Restore")).clicked() {
                    self.restore_confirm = Some(PathBuf::from(&root));
                }
            });
        }
        if self.prefs.change_roots.is_empty() { ui.small("No recorded changes."); }
    }
    fn settings_page(&mut self, ui: &mut egui::Ui) {
        let theme=self.prefs.theme;
        page_heading(ui,theme,"Settings","Customize the launcher appearance and behavior.");
        let mut changed=false;
        panel_card(ui,theme,|ui| {
            ui.label(RichText::new("Appearance").size(20.).strong());
            ui.label(RichText::new("Theme and background").size(13.).color(Color32::from_gray(160)));
            ui.add_space(6.);
            ui.horizontal_wrapped(|ui| {
                for (i,name) in ["Ember","Ocean","Violet","Graphite","Crimson","Glass"].iter().enumerate() {
                    if ui.add_sized([82.,30.],egui::Button::new(RichText::new(*name).color(accent(i)))
                        .selected(theme==i)).clicked() { self.prefs.theme=i; changed=true; }
                }
            });
            changed |= ui.checkbox(&mut self.prefs.animate_background,"Animate snowfall").changed();
            changed |= ui.checkbox(&mut self.prefs.low_power,"Low power mode").changed();
        });
        panel_card(ui,theme,|ui| {
            ui.label(RichText::new("Launcher behavior").size(20.).strong());
            changed |= ui.checkbox(&mut self.prefs.minimize_on_launch,"Minimize when Roblox starts").changed();
            changed |= ui.checkbox(&mut self.prefs.discover_history,"Scan Roblox history on startup").changed();
        });
        panel_card(ui,theme,|ui| {
            ui.label(RichText::new("Game session").size(20.).strong());
            ui.label(RichText::new("Snowfall and animations pause while Roblox runs. The launcher returns when the client closes.")
                .size(14.).color(Color32::from_gray(165)));
            ui.label(RichText::new("Optionally select apps to close when launching Player. Save your work first. Apps may ask for confirmation.")
                .size(13.).color(Color32::from_gray(165)));
            if ui.button("Refresh open apps").clicked() { self.session_apps=session::apps(); }
            let apps=self.session_apps.clone();
            for path in apps {
                let mut selected=session::selected(&self.prefs.game_close_apps,&path);
                let name=std::path::Path::new(&path).file_name().and_then(|s|s.to_str()).unwrap_or(&path);
                if ui.checkbox(&mut selected,name).on_hover_text(&path).changed() {
                    if selected { self.prefs.game_close_apps.push(path); }
                    else { self.prefs.game_close_apps.retain(|p| !p.eq_ignore_ascii_case(&path)); }
                    changed=true;
                }
            }
            ui.label(format!("{} apps selected",self.prefs.game_close_apps.len()));
            if ui.button("Clear selected apps").clicked() {
                self.prefs.game_close_apps.clear(); changed=true;
            }
        });
        panel_card(ui,theme,|ui| {
            ui.label(RichText::new("Client locations").size(20.).strong());
            ui.label(RichText::new("Optional paths for nonstandard installations.").size(13.).color(Color32::from_gray(160)));
            changed |= ui.add(egui::TextEdit::singleline(&mut self.prefs.player_path)
                .hint_text("RobloxPlayerBeta.exe").desired_width(ui.available_width())).changed();
            changed |= ui.add(egui::TextEdit::singleline(&mut self.prefs.studio_path)
                .hint_text("RobloxStudioBeta.exe").desired_width(ui.available_width())).changed();
            ui.label(RichText::new(store::file().display().to_string()).size(11.).color(Color32::from_gray(138)));
        });
        if changed { self.save(); }
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.poll_loading(ctx);
        if self.center_pending {
            self.center_pending=false;
            native::center_window(self.main_window);
        }
        if self.startup {
            if let Some(tray)=&self.tray {
                while let Ok(exit)=tray.events.try_recv() {
                    if exit { ctx.send_viewport_cmd(egui::ViewportCommand::Close); return; }
                    self.auto_hidden.store(false,Ordering::SeqCst);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
            }
            while let Ok((message,restore))=self.game_rx.try_recv() {
                self.game_running=false;
                self.log(message);
                if restore {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
            }
            self.startup_window(ctx);
            return;
        }
        while let Ok(found)=self.history_rx.try_recv() {
            let mut changed=false;
            for place in found {
                if let Some(existing)=self.prefs.places.iter_mut().find(|p|p.id==place.id) {
                    if place.last_opened>existing.last_opened { existing.last_opened=place.last_opened; changed=true; }
                } else {
                    cover::fetch(place.id,self.cover_tx.clone(),ctx.clone());
                    self.prefs.places.push(place); changed=true;
                }
            }
            if changed { self.save(); }
        }
        while let Ok(message) = self.macro_runner.events.try_recv() { self.log(message); }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
            if self.palette_open { self.palette_open = false; } else { self.open_palette(); }
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.palette_open = false;
        }
        if let Some(tray) = &self.tray {
            while let Ok(exit) = tray.events.try_recv() {
                if exit { ctx.send_viewport_cmd(egui::ViewportCommand::Close); return; }
                self.auto_hidden.store(false, Ordering::SeqCst);
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }
        while let Ok((message, restore)) = self.game_rx.try_recv() {
            self.game_running = false;
            self.log(message);
            if restore {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            if self.prefs.discover_history {
                history::sync(&mut self.prefs);
                self.save();
                for p in &self.prefs.places {
                    if !self.covers.contains_key(&p.id) { cover::fetch(p.id, self.cover_tx.clone(), ctx.clone()); }
                }
            }
        }
        while let Ok(job) = self.job_rx.try_recv() {
            self.busy = false;
            match job.result {
                Ok(n) => {
                    if job.label == "Frame rate" { self.fps_current = framerate::current(); }
                    if let Some(root) = job.restored {
                        let path = root.to_string_lossy();
                        self.prefs.change_roots.retain(|p| p != path.as_ref());
                        self.save();
                    }
                    self.log(format!("{} · {n} files", job.label));
                }
                Err(e) => self.log(format!("{} failed: {e}", job.label)),
            }
        }
        while let Ok(c) = self.cover_rx.try_recv() {
            if let Some((size,rgba)) = c.image {
                let img = egui::ColorImage::from_rgba_unmultiplied(size, &rgba);
                self.covers.insert(c.id, ctx.load_texture(format!("cover-{}", c.id), img, egui::TextureOptions::LINEAR));
            }
            if let Some(name) = c.name {
                if let Some(place) = self.prefs.places.iter_mut().find(|p| p.id == c.id) {
                    if place.name == format!("Place {}",c.id) {
                        place.name = name;
                        self.save();
                    }
                }
            }
        }
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::from_rgb(20, 22, 26);
        visuals.window_fill = Color32::from_rgb(28, 30, 35);
        visuals.selection.bg_fill = mix(Color32::from_gray(48),accent(self.prefs.theme),0.27);
        visuals.selection.stroke = egui::Stroke::new(1_f32,mix(Color32::from_gray(95),accent(self.prefs.theme),0.45));
        for widget in [&mut visuals.widgets.inactive, &mut visuals.widgets.hovered, &mut visuals.widgets.active] {
            widget.corner_radius = egui::CornerRadius::same(8);
            widget.bg_stroke = egui::Stroke::new(1_f32,Color32::from_gray(65));
        }
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(47,49,54);
        visuals.widgets.hovered.bg_fill = mix(Color32::from_rgb(47,49,54),accent(self.prefs.theme),0.16);
        visuals.widgets.active.bg_fill = mix(Color32::from_rgb(47,49,54),accent(self.prefs.theme),0.30);
        ctx.set_visuals(visuals);
        ctx.style_mut(|style| {
            style.animation_time = if self.prefs.low_power || self.game_running { 0.0 } else { 0.12 };
            style.spacing.button_padding = egui::vec2(11.,6.);
            style.spacing.interact_size.y = 28.;
            style.spacing.icon_width = 17.;
            style.spacing.icon_width_inner = 11.;
            style.spacing.item_spacing = egui::vec2(8.,6.);
        });
        self.sidebar(ctx);
        self.header(ctx);
        let margin = ((ctx.available_rect().width()-780.)/2.).clamp(22.,120.) as i8;
        egui::CentralPanel::default().frame(egui::Frame::new().fill(mix(base(self.prefs.theme), Color32::from_rgb(32,33,35), 0.55)).inner_margin(egui::Margin::symmetric(margin,22)))
            .show(ctx, |ui| {
                let animate = self.prefs.animate_background && !self.prefs.low_power && !self.game_running;
                let time = if animate { ctx.input(|i| i.time) as f32 } else { 0. };
                draw_background(ui,self.prefs.theme,time);
                if animate && ctx.input(|i| i.viewport().focused.unwrap_or(true)) {
                    ctx.request_repaint_after(std::time::Duration::from_millis(65));
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    match self.page {
                        Page::Launch => self.launch_page(ui, ctx),
                        Page::Library => self.library_page(ui, ctx),
                        Page::Performance => self.performance_page(ui, ctx),
                        Page::Flags => self.flags_page(ui, ctx),
                        Page::Mods => self.mods_page(ui, ctx),
                        Page::Macros => self.macros_page(ui, ctx),
                        Page::Settings => self.settings_page(ui),
                        Page::Activity => {
                            ui.heading("Activity");
                            if self.activity.is_empty() { ui.label("No activity in this session."); }
                            for entry in &self.activity { ui.label(entry); }
                        }
                        Page::About => {
                            page_heading(ui,self.prefs.theme,"About","Rusttrap Launcher");
                            panel_card(ui,self.prefs.theme,|ui| {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(12.);
                                    ui.image((self.logo.id(),egui::vec2(68.,68.)));
                                    ui.label(RichText::new("Rusttrap").size(24.).strong());
                                    ui.label(RichText::new("Independent Windows launcher").size(13.).color(Color32::from_gray(160)));
                                    ui.add_space(12.);
                                    ui.separator();
                                    ui.add_space(8.);
                                    ui.label("Manage Roblox clients, graphics, sky packs, mods and keyboard macros.");
                                    ui.label(RichText::new("Built with Rust and egui").size(12.).color(Color32::from_gray(150)));
                                    ui.add_space(12.);
                                });
                            });
                        }
                    }
                    if !self.message.is_empty() {
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            ui.label(&self.message);
                            if ui.small_button("Dismiss").clicked() { self.message.clear(); }
                        });
                    }
                });
            });
        if let Some(started)=self.loading {
            egui::Window::new("Launch status").title_bar(false).collapsible(false).resizable(false)
                .anchor(egui::Align2::CENTER_CENTER,[0.,0.]).default_width(280.)
                .show(ctx,|ui| {
                    ui.add_space(5.);
                    loading_indicator(ui,started.elapsed(),self.prefs.theme,self.logo.id());
                });
        }
        if self.palette_open {
            let mut selected = None;
            let mut close = false;
            egui::Window::new("Search pages").title_bar(false).collapsible(false).resizable(false)
                .default_width(400.).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Search workspace").size(21.).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Esc").clicked() { close = true; }
                        });
                    });
                    ui.add_space(5.);
                    let edit = ui.add(egui::TextEdit::singleline(&mut self.palette_query)
                        .hint_text("Find a page…").desired_width(f32::INFINITY));
                    if self.palette_focus { edit.request_focus(); self.palette_focus = false; }
                    if edit.changed() { self.palette_index = 0; }
                    let pages: Vec<_> = Page::ALL.into_iter().filter(|page|
                        page.label().to_ascii_lowercase().contains(&self.palette_query.to_ascii_lowercase())).collect();
                    if !pages.is_empty() {
                        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE,egui::Key::ArrowDown)) {
                            self.palette_index = (self.palette_index+1)%pages.len();
                        }
                        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE,egui::Key::ArrowUp)) {
                            self.palette_index = (self.palette_index+pages.len()-1)%pages.len();
                        }
                        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE,egui::Key::Enter)) {
                            selected = pages.get(self.palette_index).copied();
                        }
                    }
                    ui.add_space(7.);
                    ui.separator();
                    if pages.is_empty() { ui.label("No matching pages."); }
                    for (index,page) in pages.into_iter().enumerate() {
                        if ui.add_sized([ui.available_width(),30.],
                            egui::Button::new(page.label()).selected(index == self.palette_index)).clicked() {
                            selected = Some(page);
                        }
                    }
                    ui.label(RichText::new("↑ ↓  Navigate     Enter  Open     Esc  Close")
                        .size(12.).color(Color32::from_gray(155)));
                });
            if let Some(page) = selected { self.page = page; close = true; }
            if close { self.palette_open = false; }
        }
        if let Some((id, mut name)) = self.rename.clone() {
            let mut save = false;
            let mut cancel = false;
            egui::Window::new("Rename place").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.text_edit_singleline(&mut name);
                    ui.horizontal(|ui| {
                        if ui.add_enabled(!name.trim().is_empty(), egui::Button::new("Save")).clicked() { save = true; }
                        if ui.button("Cancel").clicked() { cancel = true; }
                    });
                });
            self.rename = Some((id, name.clone()));
            if save {
                if let Some(p) = self.prefs.places.iter_mut().find(|p| p.id == id) { p.name = name.trim().to_owned(); }
                self.rename = None; self.save();
            } else if cancel { self.rename = None; }
        }
        if let Some(root) = self.restore_confirm.clone() {
            let mut confirm = false;
            let mut cancel = false;
            egui::Window::new("Restore original files").collapsible(false).resizable(false).show(ctx, |ui| {
                ui.label("Restore all files changed by Rust Trap in this client?");
                ui.small(root.display().to_string());
                ui.horizontal(|ui| {
                    if ui.button("Restore").clicked() { confirm = true; }
                    if ui.button("Cancel").clicked() { cancel = true; }
                });
            });
            if confirm {
                self.restore_confirm = None;
                let target = root.clone();
                self.job(ctx, "Restore originals", Some(root), move || changes::restore(&target));
            } else if cancel { self.restore_confirm = None; }
        }
        if let Some(preset) = self.preset_confirm {
            let mut confirm = false;
            let mut cancel = false;
            egui::Window::new("Replace custom graphics settings?").collapsible(false).resizable(false)
                .anchor(egui::Align2::CENTER_CENTER,[0.,0.]).show(ctx, |ui| {
                    ui.label(format!("The {} preset will replace your saved graphics controls and FastFlags.",preset.label()));
                    ui.label("Nothing is written to Roblox until you apply the profile.");
                    ui.add_space(8.);
                    ui.horizontal(|ui| {
                        if ui.button("Use preset").clicked() { confirm = true; }
                        if ui.button("Cancel").clicked() { cancel = true; }
                    });
                });
            if confirm { self.set_preset(preset); } else if cancel { self.preset_confirm = None; }
        }
    }
}
