//! Best-effort native startup placement. Do not change the OS display mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Display {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    primary: bool,
}

fn select_display(displays: &[Display]) -> Option<usize> {
    let valid = || displays.iter().enumerate().filter(|(_, d)| d.width > 0 && d.height > 0);
    // Compare current physical pixels, not logical/DPI-adjusted dimensions.
    // The topmost display breaks ties when two screens share the same left edge.
    let key = |(i, d): &(usize, &Display)| (d.x, d.y, *i);
    valid()
        .filter(|(_, d)| d.width == 1920 && d.height == 1080)
        .min_by_key(key)
        .or_else(|| valid().filter(|(_, d)| d.primary).min_by_key(key))
        .or_else(|| valid().min_by_key(key))
        .map(|(i, _)| i)
}

fn centered_position(display: Display, outer_width: u32, outer_height: u32) -> (i32, i32) {
    // Stay on the target display even if the normal window is larger than it.
    let dx = (display.width.saturating_sub(outer_width) / 2) as i32;
    let dy = (display.height.saturating_sub(outer_height) / 2) as i32;
    (display.x.saturating_add(dx), display.y.saturating_add(dy))
}

pub(crate) fn place_and_maximize(cc: &eframe::CreationContext<'_>) {
    let Some(window) = cc.winit_window() else { return; };
    let monitors: Vec<_> = window.available_monitors().collect();
    let primary = window.primary_monitor();
    let displays: Vec<_> = monitors.iter().map(|monitor| {
        let position = monitor.position();
        let size = monitor.size();
        Display {
            x: position.x,
            y: position.y,
            width: size.width,
            height: size.height,
            primary: primary.as_ref() == Some(monitor),
        }
    }).collect();
    if let Some(index) = select_display(&displays) {
        let size = window.outer_size();
        let (x, y) = centered_position(displays[index], size.width, size.height);
        let mut position = monitors[index].position();
        position.x = x;
        position.y = y;
        window.set_outer_position(position);
    }
    // Maximize after placement, not before. The compositor may override placement.
    window.set_maximized(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn display(x: i32, y: i32, width: u32, height: u32, primary: bool) -> Display {
        Display { x, y, width, height, primary }
    }

    #[test]
    fn prefers_leftmost_full_hd_not_enumeration_or_primary_order() {
        let displays = [
            display(1920, 0, 1920, 1080, false),
            display(0, 0, 1920, 1080, true),
            display(-1920, 0, 1920, 1080, false),
            display(-4480, 0, 2560, 1440, false),
        ];
        assert_eq!(select_display(&displays), Some(2));
    }

    #[test]
    fn excludes_portrait_and_prefers_topmost_when_left_edges_match() {
        let displays = [
            display(-3000, 0, 1080, 1920, false),
            display(-1920, 1080, 1920, 1080, false),
            display(-1920, 0, 1920, 1080, false),
        ];
        assert_eq!(select_display(&displays), Some(2));
    }

    #[test]
    fn falls_back_to_primary_then_leftmost_valid() {
        let mut displays = [
            display(-1280, 0, 1280, 720, false),
            display(0, 0, 2560, 1440, true),
        ];
        assert_eq!(select_display(&displays), Some(1));
        displays[1].primary = false;
        assert_eq!(select_display(&displays), Some(0));
        assert_eq!(select_display(&[display(0, 0, 0, 1080, true)]), None);
        assert_eq!(select_display(&[]), None);
    }

    #[test]
    fn centers_in_physical_coordinates_and_handles_oversized_windows() {
        let d = display(-1920, -1080, 1920, 1080, false);
        assert_eq!(centered_position(d, 1000, 700), (-1460, -890));
        assert_eq!(centered_position(d, 2000, 1200), (-1920, -1080));
    }
}
