// SPDX-License-Identifier: AGPL-3.0-or-later
//! Xiaomi 12X RAM-only bring-up. Use the real device parser, app, KMS scanout,
//! event decoder, fonts and widgets. No recovery service, action dispatch,
//! Android services or access to physical partitions during the first test.
#[path = "../input.rs"]
mod input;

use anyhow::{Context, Result, ensure};
use input::{Event, Inputs};
use skyward_config::DeviceConfig;
use skyward_info::DeviceInfo;
use skyward_ui::app::{Action, Key, Screen, Touch};
use skyward_ui::surface::kms::KmsSurface;
use skyward_ui::{App, Canvas, Fonts, Lang, Rgba, Surface};
use std::fs;
use std::time::Instant;

const W: u32 = 1080;
const H: u32 = 2400;
const SECONDS: u64 = 120;
const VIEW: u32 = 1930;
const INK: Rgba = Rgba::rgb(22, 32, 48);
const MUTED: Rgba = Rgba::rgb(80, 100, 124);
const BLUE: Rgba = Rgba::rgb(25, 96, 222);
const WHITE: Rgba = Rgba::rgb(255, 255, 255);
const LIGHT: Rgba = Rgba::rgb(228, 238, 255);
const GREEN: Rgba = Rgba::rgb(5, 123, 96);
const POINTS: [(f32, f32); 5] = [(161., 772.), (919., 772.), (540., 1110.), (161., 1448.), (919., 1448.)];

#[derive(Default)]
struct Trial {
    panel: bool,
    checked: [bool; 5],
    keys: [bool; 3],
    pos: Option<(f32, f32)>,
    fingers: [bool; 10],
    preview: bool,
    page: Option<App>,
}

// Limit discovery to sizes associated with the two startup partitions.
// No block device is ever opened, including in the emulator.
fn readings() -> Vec<(&'static str, String)> {
    let cmd = fs::read_to_string("/proc/cmdline").unwrap_or_default();
    let slot = cmd
        .split_whitespace()
        .find_map(|s| s.strip_prefix("androidboot.slot_suffix="))
        .filter(|v| matches!(*v, "_a" | "_b"));
    let mut values = vec![(
        "启动槽位",
        slot.map_or_else(|| "未检测到".to_owned(), |s| s[1..].to_ascii_uppercase()),
    )];
    if let Some(suffix) = slot {
        for base in ["boot", "vendor_boot"] {
            let name = format!("PARTNAME={base}{suffix}");
            let size = fs::read_dir("/sys/class/block")
                .into_iter()
                .flatten()
                .flatten()
                .find_map(|e| {
                    let dir = e.path();
                    if !e.file_name().to_string_lossy().starts_with("sd")
                        || !fs::read_to_string(dir.join("uevent")).ok()?.lines().any(|v| v == name)
                    {
                        return None;
                    }
                    let blocks = fs::read_to_string(dir.join("size")).ok()?.trim().parse::<u64>().ok()?;
                    Some(format!("{} MiB", blocks / 2048))
                });
            values.push((base, size.unwrap_or_else(|| "未检测到".to_owned())));
        }
    }
    values.push(("显示模式", "1080 × 2400 · 60 Hz".into()));
    values
}

impl Trial {
    fn dispatch(&mut self, event: Event, f: &Fonts, info: &DeviceInfo) {
        if self.preview
            && let Event::Touch(t, stamp) = &event
            && let Some(app) = self.page.as_mut()
            && !matches!(t,Touch::Down(_,_,y) if *y>=VIEW as f32)
        {
            app.frame(f, info);
            // Never dispatch external effects. Navigation and theme state
            // live entirely inside the app and only last for this boot.
            let _ = app.touch(*t, f, *stamp);
        }
        self.accept(event);
    }

    fn accept(&mut self, event: Event) {
        match event {
            Event::Touch(t, _at) => {
                let index = t.finger() as usize;
                if index >= self.fingers.len() {
                    return;
                }
                match t {
                    Touch::Down(_, x, y) | Touch::Move(_, x, y) => {
                        let first = matches!(t, Touch::Down(..));
                        self.fingers[index] = true;
                        self.pos = Some((x.clamp(0., 1079.), y.clamp(0., 2399.)));
                        if first && y >= 2000. && y <= 2180. && (65.0..=1015.0).contains(&x) {
                            self.preview = !self.preview;
                        } else if !self.preview {
                            for (i, &(px, py)) in POINTS.iter().enumerate() {
                                if (x - px).hypot(y - py) <= 92. {
                                    self.checked[i] = true;
                                }
                            }
                        }
                    }
                    Touch::Up(_) => self.fingers[index] = false,
                }
            }
            Event::Key(key, true) => match key {
                Key::Power => self.keys[0] = true,
                Key::VolumeDown => {
                    self.keys[1] = true;
                    self.preview = false;
                }
                Key::VolumeUp => {
                    self.keys[2] = true;
                    self.preview = true;
                }
                Key::Back => self.preview = false,
            },
            Event::Key(_, false) => {}
        }
    }

    fn draw(&mut self, f: &Fonts, cfg: &DeviceConfig, info: &DeviceInfo, left: u64) -> Canvas {
        let mut c = Canvas::filled(W, H, Rgba::rgb(242, 246, 252));
        if self.preview {
            let now = input::monotonic_ms();
            let page = self.page.get_or_insert_with(|| {
                let mut app = App::new(Screen::Home, W, VIEW, cfg.display.density as f32 / 160.);
                app.set_screen_corners(cfg.display.corner_radius as f32);
                app.state.ram_test = Some(readings());
                app.state.adb = false;
                app.state.file_transfer = false;
                app.state.vibrate = false;
                app.take_settings(None, Some(Lang::Hans));
                app.frame(f, info);
                app
            });
            let _ = page.tick(now);
            let mut top = Canvas::new(W, VIEW);
            page.compose(&mut top, f, info, "TEST", now);
            c.data[..top.data.len()].copy_from_slice(&top.data);
            c.fill_rect(0., VIEW as f32, W as f32, (H - VIEW) as f32, INK);
        } else {
            c.text_vc(&f.strong, "Skyward", 68., 186., 91., INK, None);
            c.fill_round_rect(759., 132., 253., 102., 51., LIGHT);
            c.text_center(&f.label, "硬件测试", 885., 183., 40., BLUE);
            c.text_vc(&f.body, "Xiaomi 12X   /   psyche   ·   0.6.1", 72., 292., 42., MUTED, None);
            c.fill_round_rect(48., 384., 984., 1224., 62., WHITE);
            c.text_vc(&f.heading, "触摸定位", 99., 484., 51., INK, None);
            let n = self.checked.iter().filter(|&&v| v).count();
            c.text_center(
                &f.strong,
                &format!("{n} / 5"),
                900.,
                484.,
                51.,
                if n == 5 { GREEN } else { BLUE },
            );
            let msg = if !self.panel {
                "正在等待触摸设备，音量键可切换页面"
            } else if n == 5 {
                "五个位置均有响应"
            } else {
                "依次轻触下方五个圆点"
            };
            c.text_vc(&f.body, msg, 99., 574., 39., MUTED, None);
            for &(x, y) in &[POINTS[0], POINTS[1], POINTS[3], POINTS[4]] {
                c.line(x, y, 540., 1110., 4., LIGHT);
            }
            for (i, &(x, y)) in POINTS.iter().enumerate() {
                let color = if self.checked[i] { GREEN } else { BLUE };
                c.fill_circle(x, y, 80., if self.checked[i] { Rgba::rgb(223, 247, 237) } else { LIGHT });
                c.stroke_circle(x, y, 68., 4., color);
                if self.checked[i] {
                    c.line(x - 27., y, x - 6., y + 22., 8., color);
                    c.line(x - 6., y + 22., x + 31., y - 21., 8., color);
                } else {
                    c.text_center(&f.strong, &format!("{}", i + 1), x, y, 52., color);
                }
            }
            let location = match self.pos {
                Some((x, y)) => format!(
                    "X {:04.0}     Y {:04.0}     {} 指",
                    x,
                    y,
                    self.fingers.iter().filter(|&&v| v).count()
                ),
                None => "1080 × 2400    ·    60 Hz".to_owned(),
            };
            c.text_center(&f.value, &location, 540., 1515., 38., MUTED);
            for (i, name) in ["电源键", "音量 −", "音量 +"].iter().enumerate() {
                let x = 48. + i as f32 * 334.;
                c.fill_round_rect(x, 1664., 316., 134., 46., if self.keys[i] { GREEN } else { WHITE });
                c.text_center(&f.label, name, x + 158., 1731., 43., if self.keys[i] { WHITE } else { INK });
            }
            c.text_center(&f.body, "短按测试按键，音量键可切换页面", 540., 1882., 39., MUTED);
            c.text_center(&f.body, "仅在内存中运行，不挂载手机分区", 540., 1946., 37., MUTED);
        }
        c.fill_round_rect(64., 2000., 952., 180., 75., BLUE);
        c.text_center(
            &f.label,
            if self.preview {
                "返回硬件测试"
            } else {
                "打开 Skyward 只读首页"
            },
            540.,
            2090.,
            50.,
            WHITE,
        );
        c.text_center(
            &f.body,
            &format!("{left} 秒后自动重启"),
            540.,
            2260.,
            40.,
            if self.preview { WHITE } else { MUTED },
        );
        if !self.preview
            && self.fingers.iter().any(|v| *v)
            && let Some((x, y)) = self.pos
        {
            c.stroke_circle(x, y, 47., 6., Rgba::rgb(244, 130, 31));
        }
        c
    }
}

fn test_vm(f: &Fonts, cfg: &DeviceConfig, info: &DeviceInfo) -> Result<()> {
    use skyward_ui::slots::Slots;
    let mut t = Trial {
        panel: true,
        ..Trial::default()
    };
    ensure!(std::path::Path::new("/first_stage_ramdisk/fstab.qcom").is_file());
    for path in [
        "/dev/block",
        "/data",
        "/metadata",
        "/system/bin/adbd",
        "/system/bin/recovery",
        "/sbin",
        "/twres",
    ] {
        ensure!(!std::path::Path::new(path).exists(), "unexpected path: {path}");
    }
    println!("PASS combined vendor archive + no block nodes / data / metadata / adbd");
    let save = |name: &str, c: Canvas| -> Result<()> {
        let mut bytes = Vec::new();
        c.write_png(&mut bytes)?;
        println!("BEGIN_{name} {}", bytes.len());
        for data in bytes.chunks(256) {
            println!("{}", hex::encode(data));
        }
        println!("END_{name}");
        Ok(())
    };
    save("START", t.draw(f, cfg, info, 120))?;
    let mut slots = Slots::new(10);
    let scale = |x: i32, y: i32| (x as f32 / 10799. * W as f32, y as f32 / 23999. * H as f32);
    for (i, (x, y)) in POINTS.into_iter().enumerate() {
        slots.select(i);
        slots.contact(40 + i as i32);
        slots.x((x * 10.) as i32);
        slots.y((y * 10.) as i32);
        for e in slots.report(scale) {
            t.accept(Event::Touch(e, 0));
        }
    }
    ensure!(t.checked == [true; 5] && t.fingers.iter().filter(|&&v| v).count() == 5);
    for e in slots.lift_all() {
        t.accept(Event::Touch(e, 0));
    }
    ensure!(!t.fingers.iter().any(|v| *v));
    t.accept(Event::Key(Key::Power, true));
    t.accept(Event::Key(Key::VolumeUp, true));
    ensure!(t.preview);
    save("HOME", t.draw(f, cfg, info, 90))?;
    let app = t.page.as_mut().context("home not active")?;
    ensure!(
        app.frame(f, info)
            .hits
            .iter()
            .all(|h| matches!(h.action, Action::Open(Screen::About | Screen::Specs) | Action::Theme { .. }))
    );
    println!("PASS home only offers information and theme controls");
    let tap = |trial: &mut Trial, action: Action| -> Result<()> {
        let app = trial.page.as_mut().context("no page")?;
        let target = app
            .frame(f, info)
            .hits
            .iter()
            .find(|h| h.action == action)
            .context("no matching row")?;
        let (x, y) = target.rect.centre();
        ensure!(y < VIEW as f32);
        let at = input::monotonic_ms();
        trial.dispatch(Event::Touch(Touch::Down(0, x, y), at), f, info);
        trial.dispatch(Event::Touch(Touch::Up(0), at), f, info);
        Ok(())
    };
    tap(&mut t, Action::Theme { dark: true })?;
    ensure!(t.page.as_ref().unwrap().state.dark);
    tap(&mut t, Action::Open(Screen::Specs))?;
    ensure!(t.page.as_ref().unwrap().screen() == Screen::Specs);
    let _ = t.draw(f, cfg, info, 86);
    std::thread::sleep(std::time::Duration::from_millis(800));
    save("DETAIL", t.draw(f, cfg, info, 85))?;
    println!("PASS read-only navigation + dark theme + specs");
    let (x, y) = skyward_ui::widgets::back_rect(&t.page.as_ref().unwrap().theme()).centre();
    let at = input::monotonic_ms();
    t.dispatch(Event::Touch(Touch::Down(0, x, y), at), f, info);
    t.dispatch(Event::Touch(Touch::Up(0), at), f, info);
    ensure!(t.page.as_ref().unwrap().screen() == Screen::Home, "did not return from specs");
    tap(&mut t, Action::Open(Screen::About))?;
    ensure!(t.page.as_ref().unwrap().screen() == Screen::About);
    let _ = t.draw(f, cfg, info, 81);
    std::thread::sleep(std::time::Duration::from_millis(810));
    save("CREDITS", t.draw(f, cfg, info, 80))?;
    println!("PASS device credits on Skyward About");
    t.accept(Event::Key(Key::VolumeDown, true));
    ensure!(t.keys == [true; 3] && !t.preview);
    t.accept(Event::Touch(Touch::Down(0, 540., 2090.), 0));
    ensure!(t.preview);
    println!("PASS config + 5 points + multi-touch + 3 keys + home + return");
    Ok(())
}

// Retain only high-level diagnostics in the kernel console. No raw inputs,
// screenshots, command line, identifiers or credentials enter the log.
fn mark(event: &str) {
    let _ = fs::write("/dev/kmsg", format!("<3>skyward-psyche: {event}\n"));
}

fn main() -> Result<()> {
    run().inspect_err(|err| mark(&format!("failed {err:#}")))
}

fn run() -> Result<()> {
    let cfg = DeviceConfig::load("/skyward/device.toml")?;
    ensure!(
        cfg.device.codename == "psyche"
            && cfg.device.ab
            && (cfg.display.width, cfg.display.height, cfg.display.density) == (W, H, 440)
    );
    ensure!(cfg.touch.writes.is_empty() && cfg.services.is_empty() && cfg.modules.load.is_empty());
    let f = Fonts::load("/skyward/MiSansVF.ttf", 0, "/skyward/KirkMono-Regular.ttf")?;
    let mut info = DeviceInfo::of_config(&cfg, skyward_info::battery_now().ok().flatten());
    let mode = std::env::args().nth(1).context("missing mode")?;
    ensure!(!std::path::Path::new("/dev/block").exists());
    if mode == "--vm" {
        return test_vm(&f, &cfg, &info);
    }
    ensure!(mode == "--display" && unsafe { libc::getppid() } == 1);
    info.kernel = fs::read_to_string("/proc/sys/kernel/osrelease")
        .ok()
        .map(|v| v.trim().to_owned());
    info.ram_kib = fs::read_to_string("/proc/meminfo").ok().and_then(|v| {
        v.lines()
            .find(|l| l.starts_with("MemTotal:"))?
            .split_whitespace()
            .nth(1)?
            .parse()
            .ok()
    });
    let cmd = fs::read_to_string("/proc/cmdline").unwrap_or_default();
    info.boot.unlocked = cmd.split_whitespace().find_map(|s| match s {
        "androidboot.flash.locked=0" => Some(true),
        "androidboot.flash.locked=1" => Some(false),
        _ => None,
    });
    let _ = fs::write("/dev/skyward-state", "SKYWARDINIT");
    mark("UI starting");
    let mut kms = KmsSurface::open_psyche("/dev/dri/card0")?;
    ensure!(kms.size() == (W, H));
    let _ = fs::write("/dev/skyward-state", "SKYWARDKMS");
    mark(kms.describe());
    let backlight = "/sys/class/backlight/panel0-backlight";
    let mut t = Trial::default();
    let mut keys = Inputs::open(W, H, vec![]).map_err(|e| eprintln!("input: {e:#}")).ok();
    let start = Instant::now();
    let mut old = 0;
    let mut previous = None;
    let mut contact = false;
    let mut lit = false;
    let mut home_seen = false;
    while start.elapsed().as_secs() < SECONDS {
        let left = SECONDS.saturating_sub(start.elapsed().as_secs());
        let mut dirty = old != left;
        if let Some(input) = keys.as_mut() {
            match input.read() {
                Ok(events) => {
                    for event in events {
                        if matches!(&event, Event::Touch(Touch::Down(..), _)) {
                            contact = true;
                        }
                        t.dispatch(event, &f, &info);
                        dirty = true;
                    }
                    t.panel = input.has_panel();
                }
                Err(e) => {
                    mark(&format!("input stopped: {e:#}"));
                    t.panel = false;
                    keys = None;
                }
            }
        }
        let moving = t.preview
            && t.page.as_ref().is_some_and(|app| {
                let now = input::monotonic_ms();
                app.deadline(now).is_some_and(|d| d <= now)
            });
        if dirty || moving {
            kms.present(&t.draw(&f, &cfg, &info, left))?;
            if old == 0 {
                kms.settle()?;
                // The L3A panel has none of the three normal-brightness properties
                // Skyward usually reads. Use a low, fixed level during the trial.
                if fs::read_to_string(format!("{backlight}/max_brightness")).is_ok_and(|v| v.trim() == "4095") {
                    if fs::write(format!("{backlight}/brightness"), "640").is_ok() {
                        mark("backlight set");
                        lit = true;
                    }
                }
                mark("first frame presented");
            }
            let current = (
                t.panel,
                contact,
                t.checked.iter().filter(|&&yes| yes).count(),
                t.keys,
                t.preview,
            );
            if previous != Some(current) {
                home_seen |= t.preview;
                // Only these fixed-size counters go into the descriptor.
                let state = format!(
                    "SKYWARD12XF1B{}P{}T{}N{}K{}{}{}H{}",
                    lit as u8,
                    t.panel as u8,
                    contact as u8,
                    current.2,
                    t.keys[0] as u8,
                    t.keys[1] as u8,
                    t.keys[2] as u8,
                    home_seen as u8
                );
                let _ = fs::write("/dev/skyward-state", state);
                mark(&format!(
                    "input={} touch={} targets={} keys={:?} home={}",
                    current.0, current.1, current.2, current.3, current.4
                ));
                previous = Some(current);
            }
            old = left;
        }
        let mut p = libc::pollfd {
            fd: keys.as_ref().map_or(-1, Inputs::fd),
            events: libc::POLLIN,
            revents: 0,
        };
        unsafe {
            libc::poll(&mut p, 1, if t.preview { 16 } else { 140 });
        }
    }
    mark("finished 120s");
    Ok(())
}
