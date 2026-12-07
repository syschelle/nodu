//! Small vector icons; independent of font and theme glyph availability.
use eframe::egui::{self, Color32, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};

pub const ACTION_BLUE: Color32 = Color32::from_rgb(0, 108, 182);

fn point(rect: Rect, x: f32, y: f32) -> Pos2 {
    Pos2::new(rect.left() + x * rect.width() / 16.0, rect.top() + y * rect.height() / 16.0)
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

// Native vector stars do not depend on the platform's installed font glyphs.
pub fn paint_favorite(ui: &Ui, rect: Rect, favorite: bool) {
    let center = rect.center();
    let radius = (rect.width().min(rect.height()) * 0.43).min(9.0);
    let vertices: Vec<_> = (0_usize..10).map(|i| {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let r = if i.is_multiple_of(2) { radius } else { radius * 0.44 };
        center + Vec2::new(angle.cos(),angle.sin()) * r
    }).collect();
    let color = if favorite {
        if ui.visuals().dark_mode { Color32::from_rgb(240,185,52) } else { Color32::from_rgb(168,111,0) }
    } else { ui.visuals().text_color() };
    if favorite {
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(center, color);
        for &vertex in &vertices { mesh.colored_vertex(vertex, color); }
        for i in 0..10_u32 { mesh.add_triangle(0, i + 1, (i + 1) % 10 + 1); }
        ui.painter().add(Shape::mesh(mesh));
    }
    ui.painter().add(Shape::closed_line(vertices, Stroke::new(1.25,color)));
}

pub fn favorite_star(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
    paint_favorite(ui, rect, true);
}

pub fn favorite_button(ui: &mut Ui, favorite: bool) -> Response {
    let response = ui.add_sized([22.0, 22.0], egui::Button::new("").frame(false));
    paint_favorite(ui, response.rect, favorite);
    response
}

// Each icon is rasterized once as a union of rounded strokes. A single alpha mask
// prevents bright dots at overlapping endpoints, unlike layered translucent shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SexSymbol { Male, Female, Diverse, Unknown }

impl SexSymbol {
    fn from_code(sex: &str) -> Self {
        match sex {
            "m" | "M" => Self::Male,
            "w" | "f" | "F" => Self::Female,
            "d" | "D" => Self::Diverse,
            _ => Self::Unknown,
        }
    }
    fn texture_name(self) -> &'static str {
        match self {
            Self::Male => "nodu_sex_male_v2",
            Self::Female => "nodu_sex_female_v2",
            Self::Diverse => "nodu_sex_diverse_v2",
            Self::Unknown => "nodu_sex_unknown_v2",
        }
    }
    // Normalized 32-point drawing canvas. Smaller rings and longer attachments,
    // with an upper-left transverse bar for the diverse reference silhouette.
    fn geometry(self) -> ((f32, f32, f32), &'static [Segment]) {
        match self {
            Self::Male => ((10.0, 22.0, 6.0), &[
                ((14.24,17.76),(27.5,4.5)),
                ((18.5,4.5),(27.5,4.5)),
                ((27.5,4.5),(27.5,13.5)),
            ]),
            Self::Female => ((16.0,8.5,6.0), &[
                ((16.0,14.5),(16.0,29.0)),
                ((9.5,23.5),(22.5,23.5)),
            ]),
            Self::Diverse => ((16.0,15.5,5.5), &[
                ((19.89,11.61),(28.0,3.5)),
                ((20.0,3.5),(28.0,3.5)),
                ((28.0,3.5),(28.0,11.5)),
                ((12.11,11.61),(4.5,4.0)),
                ((1.8,6.7),(7.2,1.3)),
                ((16.0,21.0),(16.0,30.0)),
                ((10.0,26.0),(22.0,26.0)),
            ]),
            Self::Unknown => ((16.0,16.0,6.0), &[]),
        }
    }
}

type Segment = ((f32, f32), (f32, f32));

fn segment_distance(p: egui::Vec2, segment: Segment) -> f32 {
    let (a,b) = segment;
    let a = egui::vec2(a.0,a.1);
    let b = egui::vec2(b.0,b.1);
    let d = b-a;
    let t = ((p-a).dot(d) / d.length_sq()).clamp(0.0,1.0);
    (p-(a+d*t)).length()
}

fn symbol_distance(symbol: SexSymbol, p: egui::Vec2) -> f32 {
    let ((x,y,r), segments) = symbol.geometry();
    let ring = ((p-egui::vec2(x,y)).length()-r).abs();
    segments.iter().fold(ring, |distance, &segment| distance.min(segment_distance(p,segment)))
}

const MASK_SIZE: usize = 96;
fn symbol_mask(symbol: SexSymbol) -> egui::ColorImage {
    let mut rgba = Vec::with_capacity(MASK_SIZE * MASK_SIZE * 4);
    for y in 0..MASK_SIZE {
        for x in 0..MASK_SIZE {
            let p = egui::vec2((x as f32+0.5)*32.0/MASK_SIZE as f32,
                (y as f32+0.5)*32.0/MASK_SIZE as f32);
            // Rounded stroke union, gently antialiased edge. One opacity per pixel.
            let alpha = ((1.75-symbol_distance(symbol,p))/0.75).clamp(0.0,1.0);
            rgba.extend_from_slice(&[255,255,255,(alpha*255.0).round() as u8]);
        }
    }
    egui::ColorImage::from_rgba_unmultiplied([MASK_SIZE,MASK_SIZE],&rgba)
}

fn symbol_texture(ctx: &egui::Context, symbol: SexSymbol) -> egui::TextureHandle {
    let id = egui::Id::unique(symbol.texture_name());
    if let Some(texture) = ctx.data_mut(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return texture;
    }
    let texture = ctx.load_texture(symbol.texture_name(),symbol_mask(symbol),egui::TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id,texture.clone()));
    texture
}

pub fn sex_watermark(ui: &Ui, cell: Rect, sex: &str) {
    let size = (cell.height() - 8.0).min(cell.width() - 8.0).clamp(0.0,32.0);
    if size < 12.0 { return; }
    let rect = Rect::from_center_size(Pos2::new(cell.right() - size*0.65,cell.center().y),Vec2::splat(size));
    // Match the study glyph and expand/collapse arrow exactly, in either theme.
    let tint = ui.visuals().hyperlink_color;
    let texture = symbol_texture(ui.ctx(),SexSymbol::from_code(sex));
    ui.painter().with_clip_rect(cell).image(texture.id(),rect,
        Rect::from_min_max(Pos2::ZERO,Pos2::new(1.0,1.0)),tint);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sex_masks_have_clear_ring_centers_and_long_attachments() {
        for symbol in [SexSymbol::Male,SexSymbol::Female,SexSymbol::Diverse] {
            let ((x,y,r),_) = symbol.geometry();
            assert!(r <= 6.0);
            assert!(symbol_distance(symbol,egui::vec2(x,y)) > 1.75);
            assert!(symbol_distance(symbol,egui::vec2(x+r,y)) < 0.01);
            let image = symbol_mask(symbol);
            assert_eq!(image.size,[MASK_SIZE,MASK_SIZE]);
            assert_eq!(image.pixels[0].a(),0);
            assert!(image.pixels.iter().any(|pixel| pixel.a()==255));
        }
        assert!(symbol_distance(SexSymbol::Male,egui::vec2(23.0,9.0)) < 0.01);
        assert!(symbol_distance(SexSymbol::Female,egui::vec2(16.0,28.0)) < 0.01);
        assert!(symbol_distance(SexSymbol::Diverse,egui::vec2(25.0,3.5)) < 0.01);
        assert!(symbol_distance(SexSymbol::Diverse,egui::vec2(3.0,5.5)) < 0.01);
    }

    #[test]
    fn connection_palette_distinguishes_states() {
        assert_ne!(connection_color(false,false), connection_color(false,true));
        assert_ne!(connection_color(false,true), connection_color(true,false));
        assert_ne!(connection_color(false,false), connection_color(true,false));
    }
}
