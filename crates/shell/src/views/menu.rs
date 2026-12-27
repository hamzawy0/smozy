//! Right-click menus.
use crate::search;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::i18n::tr;
use smooth_core::rect;
use smooth_core::removal::{self, Remove};
use smooth_core::stash::StashKind;

struct Item {
    glyph: char,
    label: String,
    act: Act,
    bad: bool,
}
const ROW: f32 = 34.0;
const GAP: f32 = 9.0;
/// Marks a line that only says something.
const QUESTION: char = ' ';
/// Leaves the place of the icon empty.
const NONE: char = '\0';

/// Names what the uninstaller belongs to, which may be more than the app that was clicked.
pub fn question(st: &State, id: &str) -> String {
    let name = match st.app(id).map(|a| &a.remove) {
        Some(Remove::Entry(e)) => removal::title(&st.app_name(id), e),
        _ => st.app_name(id),
    };
    tr("Uninstall {}?").replace("{}", &name)
}
fn items(st: &State, monitor: isize, m: &Menu) -> Vec<Option<Item>> {
    let i = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: false });
    let bad = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: true });
    match m {
        Menu::App(id) => {
            let t = st.tasks.iter().find(|t| t.id == *id);
            let windows = st.windows_on(id, monitor).len();
            let open = windows > 0;
            let game = id.starts_with("steam:");
            let mut v = vec![];
            if open && !game {
                v.push(i(g::ADD, tr("New window"), Act::NewWindow(id.clone())));
            } else if !open {
                v.push(i(g::WINDOW, tr("Open"), Act::Launch(id.clone())));
            }
            if !game {
                v.push(i(g::SHIELD, tr("Run as administrator"), Act::Admin(id.clone())));
            }
            v.extend(search::place(st, id).map(|(glyph, label, act)| i(glyph, label, act)));
            if windows > 1 {
                // The way to them without a mouse to hover with.
                v.push(i(g::APPS, tr("All windows"), Act::Windows(id.clone())));
            }
            v.push(None);
            v.push(if t.is_some_and(|t| t.pinned) { i(g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.clone())) } else { i(g::PIN, tr("Pin to the bar"), Act::Pin(id.clone())) });
            v.push(if st.cfg.bar.icons.contains_key(id) { i(g::RESTART, tr("Original icon"), Act::ResetIcon(id.clone())) } else { i(g::PICTURE, tr("Change icon…"), Act::ChooseIcon(id.clone())) });
            v.push(i(g::HIDE, tr("Hide from the bar"), Act::HideApp(id.clone())));
            if open {
                v.push(None);
                v.push(i(g::CLOSE, if windows > 1 { tr("Close all windows") } else { tr("Close") }, Act::CloseApp(id.clone())));
                // Explorer is also the desktop.
                if !id.eq_ignore_ascii_case(smooth_core::tasks::EXPLORER) {
                    v.push(bad(g::STOP, tr("End task"), Act::EndTask(id.clone())));
                }
            }
            v
        }
        Menu::StartApp(id) => {
            let [run, pins, gone] = search::with_app(st, id);
            let mut v = vec![i(g::WINDOW, tr("Open"), Act::Launch(id.clone()))];
            v.extend(run.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            v.push(None);
            v.extend(pins.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            if !gone.is_empty() {
                v.push(None);
                v.extend(gone.into_iter().map(|(glyph, label, act)| bad(glyph, label, act)));
            }
            v
        }
        Menu::Uninstall(id) => {
            // The question comes first, right under the pointer, so a second click hits nothing.
            let first = Item { glyph: QUESTION, label: question(st, id), act: Act::None, bad: false };
            vec![Some(first), None, bad(g::DELETE, tr("Uninstall"), Act::Uninstall(id.clone())), i(g::CLOSE, tr("Cancel"), Act::None)]
        }
        Menu::File(path) => {
            vec![i(g::WINDOW, tr("Open"), Act::Url(path.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(path.clone())), i(g::COPY, tr("Copy the path"), Act::Copy(path.clone()))]
        }
        Menu::Bar => {
            let mut v = vec![];
            if st.update.newer().is_some() {
                v = vec![i(g::DOWNLOAD, tr("Update Smooth"), Act::Open(What::Update)), None];
            }
            v.extend([
                i(g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General))),
                i(g::APPS, tr("What is on the bar"), Act::Open(What::Settings(Page::Bar))),
                None,
                i(g::SPEED, tr("Task Manager"), Act::Url("taskmgr.exe".into())),
                i(g::RESTART, tr("Restart Explorer"), Act::RestartExplorer),
                None,
                i(g::CLOSE, tr("Quit"), Act::Quit),
            ]);
            v
        }
        Menu::Island(isl) => {
            use smooth_core::config::{Align3, Config, DiskShows, Island, Side};
            let chk = |on: bool, label: &str, act: Act| i(if on { g::CHECK } else { NONE }, label, act);
            let set = |f: fn(&mut Config)| Act::Set(std::rc::Rc::new(f));
            match isl {
                Island::Pill => vec![
                    chk(st.cfg.bar.show_stats_in_pill, "المعالج والرامات في الجزيرة", set(|c| c.bar.show_stats_in_pill ^= true)),
                    chk(st.cfg.prayer.enabled, "الصلاة القادمة في الجزيرة", set(|c| c.prayer.enabled ^= true)),
                    chk(st.cfg.bar.show_net_speed, "سرعة الإنترنت في الجزيرة", set(|c| c.bar.show_net_speed ^= true)),
                    chk(st.cfg.rates.enabled, "أسعار الذهب والعملات", set(|c| c.rates.enabled ^= true)),
                    chk(st.cfg.bar.show_weather_in_pill, "الطقس في الجزيرة", set(|c| c.bar.show_weather_in_pill ^= true)),
                    None,
                    chk(st.cfg.dhikr.enabled, "الأذكار الدورية", set(|c| c.dhikr.enabled ^= true)),
                    chk(st.cfg.prayer.adhan_alert, "تنبيه الأذان", set(|c| c.prayer.adhan_alert ^= true)),
                    None,
                    chk(st.cfg.bar.slide_seconds == 3, "تبديل كل 3 ثوانٍ", set(|c| c.bar.slide_seconds = 3)),
                    chk(st.cfg.bar.slide_seconds == 5, "تبديل كل 5 ثوانٍ", set(|c| c.bar.slide_seconds = 5)),
                    chk(st.cfg.bar.slide_seconds == 10, "تبديل كل 10 ثوانٍ", set(|c| c.bar.slide_seconds = 10)),
                    chk(st.cfg.bar.slide_seconds == 15, "تبديل كل 15 ثانية", set(|c| c.bar.slide_seconds = 15)),
                    None,
                    i(g::SETTINGS, "إعدادات الصلاة والأذكار", Act::Open(What::Settings(Page::Home))),
                    i(g::APPS, "إعدادات الشريط والأدوات", Act::Open(What::Settings(Page::Bar))),
                ],
                Island::Status => vec![
                    chk(st.cfg.bar.clock_side == Side::Left, "مكان الساعة: يسار", set(|c| c.bar.clock_side = Side::Left)),
                    chk(st.cfg.bar.clock_side == Side::Right, "مكان الساعة: يمين", set(|c| c.bar.clock_side = Side::Right)),
                    chk(st.cfg.bar.clock_side == Side::Free, "مكان الساعة: حر / سحب", set(|c| c.bar.clock_side = Side::Free)),
                    None,
                    chk(st.cfg.bar.show_clock, "الساعة والتاريخ", set(|c| c.bar.show_clock ^= true)),
                    chk(st.cfg.bar.show_hijri_on_bar, "التاريخ الهجري على الشريط", set(|c| c.bar.show_hijri_on_bar ^= true)),
                    chk(st.cfg.bar.show_weather, "الطقس", set(|c| c.bar.show_weather ^= true)),
                    chk(st.cfg.bar.show_bluetooth, "البلوتوث", set(|c| c.bar.show_bluetooth ^= true)),
                    chk(st.cfg.bar.show_volume_bar, "شريط الصوت التفاعلي", set(|c| c.bar.show_volume_bar ^= true)),
                    chk(st.cfg.bar.show_input_lang, "لغة الكتابة (ع / en)", set(|c| c.bar.show_input_lang ^= true)),
                    chk(st.cfg.bar.show_wifi, "الواي فاي", set(|c| c.bar.show_wifi ^= true)),
                    chk(st.cfg.bar.show_battery, "البطارية", set(|c| c.bar.show_battery ^= true)),
                    chk(st.cfg.bar.show_tray_arrow, "سهم البرامج المخفية", set(|c| c.bar.show_tray_arrow ^= true)),
                    None,
                    i(g::SETTINGS, "إعدادات الشريط", Act::Open(What::Settings(Page::Bar))),
                ],
                Island::Apps => vec![
                    chk(st.cfg.bar.apps_align == Align3::Left, "مكان البرامج: يسار", set(|c| c.bar.apps_align = Align3::Left)),
                    chk(st.cfg.bar.apps_align == Align3::Center, "مكان البرامج: الوسط", set(|c| c.bar.apps_align = Align3::Center)),
                    chk(st.cfg.bar.apps_align == Align3::Right, "مكان البرامج: يمين", set(|c| c.bar.apps_align = Align3::Right)),
                    chk(st.cfg.bar.apps_align == Align3::Free, "مكان البرامج: حر / سحب", set(|c| c.bar.apps_align = Align3::Free)),
                    None,
                    chk(st.cfg.bar.magnify, "تكبير الأيقونات", set(|c| c.bar.magnify ^= true)),
                    chk(st.cfg.bar.middle_click_closes, "إغلاق بالزر الأوسط", set(|c| c.bar.middle_click_closes ^= true)),
                    None,
                    i(g::SETTINGS, "إعدادات البرامج", Act::Open(What::Settings(Page::Bar))),
                ],
                other => {
                    let target = *other;
                    let mut v = vec![
                        i(g::HIDE, "إخفاء هذه الجزيرة", Act::Set(std::rc::Rc::new(move |c| c.bar.order.retain(|x| *x != target)))),
                    ];
                    if target == Island::Disk {
                        v.push(chk(st.cfg.bar.disk == DiskShows::Free, "عرض المساحة الحرة", set(|c| c.bar.disk = DiskShows::Free)));
                        v.push(chk(st.cfg.bar.disk == DiskShows::Activity, "عرض نشاط القرص", set(|c| c.bar.disk = DiskShows::Activity)));
                    }
                    v.push(None);
                    v.push(i(g::SPEED, tr("Task Manager"), Act::Url("taskmgr.exe".into())));
                    v.push(i(g::SETTINGS, "إعدادات الشريط", Act::Open(What::Settings(Page::Bar))));
                    v
                }
            }
        }
        Menu::Language => {
            let now = st.cfg.general.language.as_str();
            let line = |code: &str, label: &str| {
                let chosen = code.to_string();
                let act = Act::Set(std::rc::Rc::new(move |c: &mut smooth_core::config::Config| c.general.language = chosen.clone()));
                i(if now == code { g::CHECK } else { NONE }, label, act)
            };
            let mut v = vec![line(smooth_core::i18n::AUTO, tr("Auto"))];
            v.extend(smooth_core::i18n::locales().iter().map(|l| line(l.code, l.name())));
            v
        }
        Menu::Power => vec![
            i(g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
            i(g::MOON, tr("Sleep"), Act::Session(Session::Sleep)),
            i(g::SIGN_OUT, tr("Sign out"), Act::Session(Session::SignOut)),
            None,
            i(g::RESTART, tr("Restart"), Act::Session(Session::Restart)),
            i(g::POWER, tr("Shut down"), Act::Session(Session::ShutDown)),
        ],
        Menu::Tray(pid, key) => {
            let (glyph, label) = if st.cfg.bar.tray_pins.contains(key) { (g::UNPIN, tr("Unpin from the bar")) } else { (g::PIN, tr("Pin to the bar")) };
            let mut rows = vec![i(glyph, label, super::quick::toggle_pin(key.clone()))];
            if let Some(pid) = pid {
                rows.push(bad(g::STOP, tr("End task"), Act::EndProcess(*pid)));
            }
            rows
        }
        Menu::Stash(id) => {
            let Some(x) = st.stash.items.iter().find(|i| i.id == *id) else { return vec![] };
            let mut v = vec![
                i(g::PASTE, tr("Paste"), Act::Paste(*id)),
                i(g::COPY, tr("Copy"), Act::StashCopy(*id)),
                i(if x.pinned { g::UNPIN } else { g::PIN }, if x.pinned { tr("Unpin") } else { tr("Keep") }, Act::StashPin(*id)),
                None,
            ];
            match &x.kind {
                StashKind::Files(f) => {
                    if let Some(f) = f.first() {
                        v.push(i(g::WINDOW, tr("Open"), Act::Url(f.clone())));
                        v.push(i(g::FOLDER, tr("Show in folder"), Act::Reveal(f.clone())));
                    }
                }
                StashKind::Text(_) if x.link().is_some() => v.extend(x.link().map(|l| i(g::GLOBE, tr("Open link"), Act::Url(l.into())))),
                StashKind::Image(p) => {
                    v.extend([i(g::WINDOW, tr("Open"), Act::Url(p.clone())), i(g::EDIT, tr("Draw on it"), Act::Edit(p.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()))])
                }
                _ => {}
            }
            if v.last().is_some_and(|l| l.is_some()) {
                v.push(None);
            }
            v.push(bad(g::DELETE, tr("Delete"), Act::StashDelete(*id)));
            v
        }
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, m: &Menu) -> (f32, f32) {
    let v = items(st, ctx.monitor, m);
    let w = v.iter().flatten().map(|i| sh.measure(&i.label, 13.0, if i.glyph == QUESTION { 600 } else { 400 }, None).0 - if i.glyph == QUESTION { 28.0 } else { 0.0 });
    let w = w.fold(120.0, f32::max).min(320.0);
    (w.ceil() + 68.0, v.iter().map(|i| if i.is_some() { ROW } else { GAP }).sum::<f32>() + 14.0)
}

pub fn draw(ui: &mut Ui, m: &Menu) {
    let c = ui.c;
    let mut a = ui.p.area().inset(7.0, 7.0);
    for i in items(ui.st, ui.ctx.monitor, m) {
        let Some(i) = i else {
            let r = a.cut_top(GAP);
            ui.p.fill(rect(r.x + 8.0, r.cy() - 0.5, r.w - 16.0, 1.0), 0.0, c.line);
            continue;
        };
        let r = a.cut_top(ROW);
        if i.glyph == QUESTION {
            ui.text(&i.label, r.inset(11.0, 0.0), 13.0, 600, c.text);
            continue;
        }
        ui.spot(r, &i.label, 11.0, i.act);
        let mut q = r.inset(11.0, 0.0);
        let col = if i.bad { c.bad } else { c.text };
        let place = q.cut_left(16.0);
        if i.glyph != NONE {
            ui.p.icon(i.glyph, place, 14.0, if i.bad { c.bad } else { c.dim });
        }
        q.cut_left(12.0);
        ui.text(&i.label, q, 13.0, 400, col);
    }
}
