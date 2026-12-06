//! Small vector icons; independent of font and theme glyph availability.
use eframe::egui::{self, Color32, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};

pub const ACTION_BLUE: Color32 = Color32::from_rgb(0, 108, 182);

fn point(rect: Rect, x: f32, y: f32) -> Pos2 {
    Pos2::new(rect.left() + x * rect.width() / 16.0, rect.top() + y * rect.height() / 16.0)
}

fn line(ui: &Ui, rect: Rect, a: (f32,f32), b: (f32,f32), stroke: Stroke) {
    ui.painter().line_segment([point(rect,a.0,a.1),point(rect,b.0,b.1)],stroke);
}

pub fn settings_button(ui: &mut Ui) -> Response {
    let response = ui.add_sized([30.0, 28.0], egui::Button::new(""));
    let rect = Rect::from_center_size(response.rect.center(), Vec2::splat(18.0));
    let color = ui.visuals().text_color();
    let stroke = Stroke::new(1.7, color);
    let center = rect.center();
    let outline: Vec<_> = (0..32).map(|i| {
        let angle = std::f32::consts::TAU * i as f32 / 32.0;
        let radius = if i % 4 == 1 || i % 4 == 2 { 8.0 } else { 6.0 };
        center + Vec2::new(angle.cos(), angle.sin()) * radius
    }).collect();
    ui.painter().add(Shape::closed_line(outline, stroke));
    ui.painter().circle_stroke(center, 2.8, stroke);
    response
}

pub fn chevron_button(ui: &mut Ui, open: bool) -> Response {
    let response = ui.add_sized([25.0, 25.0], egui::Button::new(""));
    let rect = Rect::from_center_size(response.rect.center(), Vec2::splat(12.0));
    let stroke = Stroke::new(1.8, ui.visuals().text_color());
    let points = if open { [(3.0,6.0),(8.0,11.0),(13.0,6.0)] } else { [(6.0,3.0),(11.0,8.0),(6.0,13.0)] };
    ui.painter().add(Shape::line(points.map(|(x,y)| point(rect,x,y)).to_vec(), stroke));
    response
}

fn connection_color(connected: bool, connecting: bool) -> Color32 {
    if connected { Color32::from_rgb(28, 155, 73) }
    else if connecting { Color32::from_rgb(224, 166, 0) }
    else { Color32::from_rgb(215, 48, 48) }
}

pub fn connection_dot(ui: &mut Ui, connected: bool, connecting: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.5, connection_color(connected,connecting));
    response
}

pub fn favorite_star(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
    let vertices: Vec<_> = (0_usize..10).map(|i| {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let r = if i.is_multiple_of(2) {6.1} else {2.7};
        rect.center() + Vec2::new(angle.cos(),angle.sin()) * r
    }).collect();
    let color = if ui.visuals().dark_mode { Color32::from_rgb(240,185,52) } else { Color32::from_rgb(168,111,0) };
    ui.painter().add(Shape::closed_line(vertices, Stroke::new(1.7,color)));
}

pub fn sex_watermark(ui: &Ui, cell: Rect, sex: &str) {
    // Draw before text, within the cell, without allocating space or creating a badge.
    let size = (cell.height() - 8.0).clamp(16.0, 30.0);
    let rect = Rect::from_center_size(Pos2::new(cell.right() - size * 0.65, cell.center().y), Vec2::splat(size));
    let gray = if ui.visuals().dark_mode { 210 } else { 35 };
    // Two low-alpha outer passes soften the contour without a GPU blur dependency.
    for (width, alpha) in [(5.0, 5), (3.8, 8), (2.5, 36)] {
        let stroke = Stroke::new(width, Color32::from_rgba_unmultiplied(gray, gray, gray, alpha));
        match sex {
        "w" | "f" | "F" => {
            ui.painter().circle_stroke(point(rect,8.0,5.1),size * 0.216,stroke);
            line(ui,rect,(8.0,8.8),(8.0,14.3),stroke);
            line(ui,rect,(4.8,11.4),(11.2,11.4),stroke);
        }
        "m" | "M" => {
            ui.painter().circle_stroke(point(rect,5.6,10.2),size * 0.233,stroke);
            line(ui,rect,(8.4,7.3),(14.0,1.8),stroke);
            line(ui,rect,(8.8,1.8),(14.0,1.8),stroke);
            line(ui,rect,(14.0,1.8),(14.0,7.0),stroke);
        }
        "d" | "D" => {
            ui.painter().circle_stroke(point(rect,8.0,8.6),size * 0.20,stroke);
            line(ui,rect,(8.0,11.8),(8.0,15.0),stroke);
            line(ui,rect,(5.4,13.5),(10.6,13.5),stroke);
            line(ui,rect,(10.6,6.0),(14.0,1.6),stroke);
            line(ui,rect,(10.0,1.6),(14.0,1.6),stroke);
            line(ui,rect,(14.0,1.6),(14.0,5.5),stroke);
            line(ui,rect,(5.4,6.0),(2.0,1.6),stroke);
            line(ui,rect,(2.0,1.6),(6.0,1.6),stroke);
            line(ui,rect,(2.0,1.6),(2.0,5.5),stroke);
        }
        _ => {
            ui.painter().circle_stroke(rect.center(),size * 0.24,stroke);
        }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn connection_palette_distinguishes_states() {
        assert_ne!(connection_color(false,false), connection_color(false,true));
        assert_ne!(connection_color(false,true), connection_color(true,false));
        assert_ne!(connection_color(false,false), connection_color(true,false));
    }
}
