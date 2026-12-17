//! 위젯을 어디에 놓을지 계산한다. 창을 건드리지 않는 순수 계산이라 모니터 없이 시험할 수 있다.
//! 좌표는 모두 화면 픽셀(가상 화면 기준), 높이만 배율 1 기준 크기다.

use serde::{Deserialize, Serialize};

/// 위젯 폭 (배율 1 기준). 배경 그림이 이 폭에 맞춰져 있어 바꾸지 않는다.
pub const WIDTH: f64 = 360.0;
pub const DEFAULT_HEIGHT: f64 = 700.0;
pub const MIN_HEIGHT: f64 = 360.0;
pub const MAX_HEIGHT: f64 = 960.0;

/// 처음 실행할 때 화면 가장자리와 띄우는 거리.
const MARGIN: f64 = 8.0;
/// 잡아서 끌 수 있을 만큼은 화면 안에 보여야 한다: 위쪽 머리글 중 이만큼.
const GRIP_W: f64 = 80.0;
const GRIP_H: f64 = 40.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    fn overlap(&self, o: &Rect) -> (i32, i32) {
        let w = (self.x + self.w).min(o.x + o.w) - self.x.max(o.x);
        let h = (self.y + self.h).min(o.y + o.h) - self.y.max(o.y);
        (w.max(0), h.max(0))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
    pub name: String,
    pub bounds: Rect,
    /// 작업 표시줄을 뺀 영역.
    pub work: Rect,
    pub scale: f64,
    pub primary: bool,
}

/// 저장하는 자리. 같은 모니터 구성이면 그대로, 달라졌으면 모니터 안에서의 위치로 옮겨 쓴다.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub height: f64,
    pub monitor: String,
    pub bounds: Rect,
    pub scale: f64,
}

impl Placement {
    pub fn new(window: Rect, monitor: &Monitor) -> Self {
        Self {
            x: window.x,
            y: window.y,
            height: f64::from(window.h) / monitor.scale,
            monitor: monitor.name.clone(),
            bounds: monitor.bounds,
            scale: monitor.scale,
        }
    }
}

/// 창이 가장 많이 걸쳐 있는 모니터. 어디에도 없으면 주 모니터.
pub fn monitor_of<'a>(window: &Rect, monitors: &'a [Monitor]) -> Option<&'a Monitor> {
    let area = |m: &Monitor| {
        let (w, h) = window.overlap(&m.bounds);
        i64::from(w) * i64::from(h)
    };
    monitors
        .iter()
        .filter(|m| area(m) > 0)
        .max_by_key(|m| area(m))
        .or_else(|| primary(monitors))
}

/// 위젯을 놓을 자리(화면 픽셀). 모니터가 하나도 없으면 None.
pub fn resolve(saved: Option<&Placement>, monitors: &[Monitor]) -> Option<Rect> {
    let Some(p) = saved else {
        let m = primary(monitors)?;
        let (w, h) = size(DEFAULT_HEIGHT, m);
        let gap = px(MARGIN, m.scale);
        return Some(clamp(
            Rect::new(m.work.x + m.work.w - w - gap, m.work.y + gap, w, h),
            &m.work,
        ));
    };

    // 이름(\\.\DISPLAY1)은 연결 순서에 따라 바뀔 수 있으므로 위치·크기·배율이 같은 모니터를 먼저 찾는다.
    let same = monitors
        .iter()
        .find(|m| m.bounds == p.bounds && m.scale == p.scale);
    if let Some(m) = same {
        let (w, h) = size(p.height, m);
        let rect = Rect::new(p.x, p.y, w, h);
        // 일부러 화면 끝에 걸쳐 둔 자리는 그대로 둔다. 잡을 수 없는 자리일 때만 안으로 옮긴다.
        return Some(if reachable(&rect, monitors) { rect } else { clamp(rect, &m.work) });
    }

    // 해상도·배율이 바뀌었거나 모니터가 없어졌다. 모니터 안에서의 위치를 배율에 맞춰 옮긴다.
    let m = monitors
        .iter()
        .find(|m| m.name == p.monitor)
        .or_else(|| primary(monitors))?;
    let ratio = m.scale / p.scale.max(0.1);
    let offset = |v: i32, origin: i32| (f64::from(v - origin) * ratio).round() as i32;
    let (w, h) = size(p.height, m);
    Some(clamp(
        Rect::new(
            m.bounds.x + offset(p.x, p.bounds.x),
            m.bounds.y + offset(p.y, p.bounds.y),
            w,
            h,
        ),
        &m.work,
    ))
}

/// 위쪽은 그대로 두고 높이만 바꾼다. 작업 표시줄 아래로는 늘어나지 않는다.
pub fn with_height(window: Rect, height: f64, m: &Monitor) -> Rect {
    let room = (m.work.y + m.work.h - window.y).max(px(MIN_HEIGHT, m.scale));
    Rect { h: size(height, m).1.min(room), ..window }
}

fn primary(monitors: &[Monitor]) -> Option<&Monitor> {
    monitors.iter().find(|m| m.primary).or(monitors.first())
}

fn px(v: f64, scale: f64) -> i32 {
    (v * scale).round() as i32
}

/// 화면 픽셀 크기. 작은 화면에서는 작업 영역 높이까지만.
fn size(height: f64, m: &Monitor) -> (i32, i32) {
    let h = if height.is_finite() { height } else { DEFAULT_HEIGHT };
    let h = px(h.clamp(MIN_HEIGHT, MAX_HEIGHT), m.scale);
    (px(WIDTH, m.scale), h.min(m.work.h))
}

/// 영역 안으로 밀어 넣는다. 영역보다 크면 왼쪽 위를 맞춘다.
fn clamp(r: Rect, area: &Rect) -> Rect {
    Rect {
        x: r.x.min(area.x + area.w - r.w).max(area.x),
        y: r.y.min(area.y + area.h - r.h).max(area.y),
        ..r
    }
}

/// 머리글을 마우스로 잡을 수 있는 자리인지.
fn reachable(r: &Rect, monitors: &[Monitor]) -> bool {
    monitors.iter().any(|m| {
        let header = Rect::new(r.x, r.y, r.w, px(GRIP_H, m.scale));
        let (w, h) = header.overlap(&m.work);
        w >= px(GRIP_W, m.scale) && h >= px(GRIP_H, m.scale) / 2
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor(name: &str, x: i32, y: i32, w: i32, h: i32, scale: f64, primary: bool) -> Monitor {
        Monitor {
            name: name.into(),
            bounds: Rect::new(x, y, w, h),
            work: Rect::new(x, y, w, h - px(48.0, scale)),
            scale,
            primary,
        }
    }
    fn laptop() -> Monitor {
        monitor("D1", 0, 0, 1920, 1080, 1.25, true)
    }
    /// 왼쪽에 놓인 4K 모니터 (음수 좌표, 배율 다름).
    fn external() -> Monitor {
        monitor("D2", -3840, -500, 3840, 2160, 1.5, false)
    }
    fn saved(x: i32, y: i32, m: &Monitor) -> Placement {
        let (w, h) = size(DEFAULT_HEIGHT, m);
        Placement::new(Rect::new(x, y, w, h), m)
    }
    fn inside(r: &Rect, m: &Monitor) -> bool {
        r.overlap(&m.work) == (r.w, r.h)
    }

    #[test]
    fn same_setup_restores_exactly() {
        let monitors = [laptop(), external()];
        for (x, y, m) in [(700, 30, laptop()), (-3000, -420, external())] {
            let r = resolve(Some(&saved(x, y, &m)), &monitors).unwrap();
            assert_eq!((r.x, r.y), (x, y));
            assert_eq!((r.w, r.h), (px(360.0, m.scale), px(700.0, m.scale)));
        }
    }

    #[test]
    fn keeps_a_spot_hanging_off_the_edge_but_not_an_unreachable_one() {
        let m = [laptop()];
        let r = resolve(Some(&saved(1700, 300, &m[0])), &m).unwrap();
        assert_eq!((r.x, r.y), (1700, 300), "머리글을 잡을 수 있으면 그대로");
        for (x, y) in [(1900, 300), (-440, 10), (500, 1060), (500, -60)] {
            let r = resolve(Some(&saved(x, y, &m[0])), &m).unwrap();
            assert!(inside(&r, &m[0]), "({x},{y}) -> {r:?}");
        }
    }

    #[test]
    fn missing_monitor_falls_back_to_primary() {
        let r = resolve(Some(&saved(-400, 1000, &external())), &[laptop()]).unwrap();
        assert!(inside(&r, &laptop()), "{r:?}");
        assert_eq!((r.w, r.h), (450, 875), "옮겨 간 모니터의 배율");
        // 다시 연결하면 원래 자리.
        let r = resolve(Some(&saved(-1000, 100, &external())), &[laptop(), external()]).unwrap();
        assert_eq!((r.x, r.y), (-1000, 100));
    }

    #[test]
    fn renamed_monitor_is_found_by_geometry() {
        let renamed = Monitor { name: "D7".into(), ..external() };
        let r = resolve(Some(&saved(-1000, 100, &external())), &[laptop(), renamed]).unwrap();
        assert_eq!((r.x, r.y), (-1000, 100));
    }

    #[test]
    fn scale_or_resolution_change_keeps_relative_spot() {
        let now = monitor("D1", 0, 0, 1920, 1080, 1.0, true);
        let r = resolve(Some(&saved(1000, 50, &laptop())), std::slice::from_ref(&now)).unwrap();
        assert_eq!(r, Rect::new(800, 40, 360, 700));
        // 작은 화면에서는 높이를 줄여서라도 다 보이게.
        let small = monitor("D1", 0, 0, 1366, 768, 1.25, true);
        let r = resolve(Some(&saved(1400, 50, &laptop())), std::slice::from_ref(&small)).unwrap();
        assert!(inside(&r, &small), "{r:?}");
        assert_eq!(r.h, small.work.h);
    }

    #[test]
    fn first_run_is_top_right_of_primary() {
        let r = resolve(None, &[external(), laptop()]).unwrap();
        assert_eq!(r, Rect::new(1920 - 450 - 10, 10, 450, 875));
        assert_eq!(resolve(None, &[]), None);
    }

    #[test]
    fn bad_numbers_in_the_file_do_not_break_it() {
        let mut p = saved(100, 50, &laptop());
        p.height = -5.0;
        p.scale = 0.0;
        let r = resolve(Some(&p), &[laptop()]).unwrap();
        assert_eq!(r.h, px(MIN_HEIGHT, 1.25));
        assert!(inside(&r, &laptop()));
    }

    #[test]
    fn height_stays_between_limits_and_above_the_taskbar() {
        let m = laptop();
        let at = |y, height| with_height(Rect::new(0, y, 450, 875), height, &m).h;
        assert_eq!(at(0, 500.0), 625);
        assert_eq!(at(0, 10.0), px(MIN_HEIGHT, 1.25));
        assert_eq!(at(0, 5000.0), m.work.h);
        assert_eq!(at(200, 5000.0), m.work.h - 200);
        assert_eq!(at(900, 5000.0), px(MIN_HEIGHT, 1.25), "화면 아래에 걸쳐 있어도 최소 높이");
    }

    #[test]
    fn picks_the_monitor_holding_most_of_the_window() {
        let monitors = [laptop(), external()];
        let at = |x| monitor_of(&Rect::new(x, 100, 450, 875), &monitors).unwrap().name.clone();
        assert_eq!(at(-100), "D1");
        assert_eq!(at(-400), "D2");
        assert_eq!(at(9000), "D1", "화면 밖이면 주 모니터");
    }
}
