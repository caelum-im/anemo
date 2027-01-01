//! Caelum: draws the glyphs of fonts with a COLR table of version 1, the
//! layers and gradients that swash does not know. Noto Color Emoji has them on
//! Fedora and on Android 13 and later.

use skrifa::{
    FontRef, GlyphId, MetadataProvider as _,
    color::{
        Brush, ColorGlyphFormat, ColorPainter, ColorPalettes, ColorStop, CompositeMode, Extend,
    },
    instance::{LocationRef, Size},
    outline::{DrawSettings, OutlinePen},
    raw::types::BoundingBox,
};
use swash::{
    scale::{
        Source,
        image::{Content, Image},
    },
    zeno::{Placement, Vector},
};
use tiny_skia::{
    BlendMode, Color, FillRule, GradientStop, LinearGradient, Mask, Paint, Path, PathBuilder,
    Pixmap, PixmapPaint, Point, RadialGradient, Rect, Shader, SpreadMode, SweepGradient, Transform,
};

/// The most pixels a side of a picture may have.
const MAX_SIDE: f32 = 4096.0;

/// Draws a glyph `size` pixels per em, moved by `offset` (y points up).
/// `None` if the font has no such glyph in COLR version 1.
pub(crate) fn render(
    data: &[u8],
    index: u32,
    glyph: u16,
    size: f32,
    offset: Vector,
) -> Option<Image> {
    let font = FontRef::from_index(data, index).ok()?;
    let color_glyph = font
        .color_glyphs()
        .get_with_format(GlyphId::from(glyph), ColorGlyphFormat::ColrV1)?;
    let units = f32::from(
        font.metrics(Size::unscaled(), LocationRef::default())
            .units_per_em,
    );
    let scale = size / units;
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    // The font says how large the picture is, or it is taken to be no larger
    // than this. What stays empty is cut off below.
    let area = color_glyph
        .bounding_box(LocationRef::default(), Size::unscaled())
        .unwrap_or(BoundingBox {
            x_min: -0.5 * units,
            y_min: -units,
            x_max: 2.0 * units,
            y_max: 1.5 * units,
        });
    let left = (area.x_min * scale + offset.x).floor();
    let right = (area.x_max * scale + offset.x).ceil();
    let bottom = (area.y_min * scale + offset.y).floor();
    let top = (area.y_max * scale + offset.y).ceil();
    let (width, height) = (right - left, top - bottom);
    if !(1.0..=MAX_SIDE).contains(&width) || !(1.0..=MAX_SIDE).contains(&height) {
        return None;
    }

    let mut painter = Painter {
        colors: ColorPalettes::new(&font)
            .get(0)
            .map(|palette| {
                let colors = palette.colors().iter();
                colors
                    .map(|c| Color::from_rgba8(c.red, c.green, c.blue, c.alpha))
                    .collect()
            })
            .unwrap_or_default(),
        font,
        transforms: vec![Transform::from_row(
            scale,
            0.0,
            0.0,
            -scale,
            offset.x - left,
            top - offset.y,
        )],
        layers: vec![Layer {
            pixels: Pixmap::new(width as u32, height as u32)?,
            blend: BlendMode::SourceOver,
            clips: Vec::new(),
        }],
    };
    if let Err(error) = color_glyph.paint(LocationRef::default(), &mut painter) {
        log::warn!("cannot draw glyph {glyph} in color: {error}");
        return None;
    }
    Some(cut_out(
        painter.layers.swap_remove(0).pixels,
        left as i32,
        top as i32,
    ))
}

/// The part of `pixels` that is not empty, whose upper left corner is at
/// `left` and `top` from the glyph's origin.
fn cut_out(pixels: Pixmap, left: i32, top: i32) -> Image {
    let width = pixels.width() as usize;
    let (mut x0, mut x1, mut y0, mut y1) = (usize::MAX, 0, usize::MAX, 0);
    for (at, pixel) in pixels.pixels().iter().enumerate() {
        if pixel.alpha() != 0 {
            let (x, y) = (at % width, at / width);
            (x0, x1) = (x0.min(x), x1.max(x + 1));
            (y0, y1) = (y0.min(y), y1.max(y + 1));
        }
    }
    let mut image = Image::new();
    image.source = Source::ColorOutline(0);
    image.content = Content::Color;
    if x0 < x1 {
        image.placement = Placement {
            left: left + x0 as i32,
            top: top - y0 as i32,
            width: (x1 - x0) as u32,
            height: (y1 - y0) as u32,
        };
        // swash does not multiply colors with their alpha either.
        let data = pixels.take_demultiplied();
        image.data = data
            .chunks_exact(width * 4)
            .take(y1)
            .skip(y0)
            .flat_map(|row| &row[x0 * 4..x1 * 4])
            .copied()
            .collect();
    }
    image
}

/// What is drawn on its own and then put onto the layer below.
struct Layer {
    pixels: Pixmap,
    blend: BlendMode,
    /// What may be drawn on: each is within the one before. `None` is all.
    clips: Vec<Option<Mask>>,
}

struct Painter<'a> {
    font: FontRef<'a>,
    colors: Vec<Color>,
    /// From the font's units to pixels, each with those before it.
    transforms: Vec<Transform>,
    layers: Vec<Layer>,
}

impl Painter<'_> {
    fn transform(&self) -> Transform {
        self.transforms.last().copied().unwrap_or_default()
    }

    fn layer(&mut self) -> &mut Layer {
        self.layers.last_mut().expect("the first layer stays")
    }

    fn outline(&self, glyph: GlyphId) -> Option<Path> {
        let mut pen = Pen(PathBuilder::new());
        let outline = self.font.outline_glyphs().get(glyph)?;
        let settings = DrawSettings::unhinted(Size::unscaled(), LocationRef::default());
        outline.draw(settings, &mut pen).ok()?;
        pen.0.finish()
    }

    /// Leaves of what may be drawn on only what is in `path` too; nothing if
    /// that is empty.
    fn clip(&mut self, path: Option<Path>) {
        let transform = self.transform();
        let layer = self.layer();
        let (width, height) = (layer.pixels.width(), layer.pixels.height());
        let mask = match (path, layer.clips.last()) {
            (Some(path), Some(Some(mask))) => {
                let mut mask = mask.clone();
                mask.intersect_path(&path, FillRule::Winding, true, transform);
                Some(mask)
            }
            (path, _) => {
                let mut mask = Mask::new(width, height);
                if let (Some(mask), Some(path)) = (&mut mask, path) {
                    mask.fill_path(&path, FillRule::Winding, true, transform);
                }
                mask
            }
        };
        layer.clips.push(mask);
    }

    fn color(&self, palette_index: u16, alpha: f32) -> Color {
        // The index 0xFFFF is the color of the text, which is not known here.
        let color = self.colors.get(usize::from(palette_index));
        let mut color = color.copied().unwrap_or(Color::BLACK);
        color.apply_opacity(alpha.clamp(0.0, 1.0));
        color
    }

    fn stops(&self, stops: &[ColorStop]) -> Vec<GradientStop> {
        let stops = stops.iter();
        stops
            .map(|stop| GradientStop::new(stop.offset, self.color(stop.palette_index, stop.alpha)))
            .collect()
    }

    /// `None` if nothing is to be drawn.
    fn shader(&self, brush: Brush<'_>, transform: Transform) -> Option<Shader<'static>> {
        match brush {
            Brush::Solid {
                palette_index,
                alpha,
            } => Some(Shader::SolidColor(self.color(palette_index, alpha))),
            Brush::LinearGradient {
                p0,
                p1,
                color_stops,
                extend,
            } => LinearGradient::new(
                Point::from_xy(p0.x, p0.y),
                Point::from_xy(p1.x, p1.y),
                self.stops(color_stops),
                spread(extend),
                transform,
            ),
            Brush::RadialGradient {
                c0,
                r0,
                c1,
                r1,
                color_stops,
                extend,
            } => RadialGradient::new(
                Point::from_xy(c0.x, c0.y),
                r0,
                Point::from_xy(c1.x, c1.y),
                r1,
                self.stops(color_stops),
                spread(extend),
                transform,
            ),
            // The angles are clockwise, in a space where y points up.
            Brush::SweepGradient {
                c0,
                start_angle,
                end_angle,
                color_stops,
                extend,
            } => SweepGradient::new(
                Point::from_xy(c0.x, c0.y),
                start_angle,
                end_angle,
                self.stops(color_stops),
                spread(extend),
                transform.pre_concat(Transform::from_row(1.0, 0.0, 0.0, -1.0, 0.0, 2.0 * c0.y)),
            ),
        }
    }

    fn draw(&mut self, path: &Path, transform: Transform, shader: Shader<'static>) {
        let paint = Paint {
            shader,
            ..Paint::default()
        };
        let Layer { pixels, clips, .. } = self.layer();
        let clip = clips.last().and_then(Option::as_ref);
        pixels.fill_path(path, &paint, FillRule::Winding, transform, clip);
    }
}

impl ColorPainter for Painter<'_> {
    fn push_transform(&mut self, transform: skrifa::color::Transform) {
        self.transforms
            .push(self.transform().pre_concat(matrix(transform)));
    }

    fn pop_transform(&mut self) {
        self.transforms.pop();
    }

    fn push_clip_glyph(&mut self, glyph: GlyphId) {
        let path = self.outline(glyph);
        self.clip(path);
    }

    fn push_clip_box(&mut self, area: BoundingBox<f32>) {
        // The first is the size of the picture.
        if self.layers.len() == 1 && self.layer().clips.is_empty() {
            self.layer().clips.push(None);
            return;
        }
        let area = Rect::from_ltrb(area.x_min, area.y_min, area.x_max, area.y_max);
        self.clip(area.map(PathBuilder::from_rect));
    }

    fn pop_clip(&mut self) {
        self.layer().clips.pop();
    }

    fn fill(&mut self, brush: Brush<'_>) {
        let Some(shader) = self.shader(brush, self.transform()) else {
            return;
        };
        let pixels = &self.layer().pixels;
        let (width, height) = (pixels.width() as f32, pixels.height() as f32);
        if let Some(all) = Rect::from_xywh(0.0, 0.0, width, height) {
            self.draw(&PathBuilder::from_rect(all), Transform::identity(), shader);
        }
    }

    fn fill_glyph(
        &mut self,
        glyph: GlyphId,
        brush_transform: Option<skrifa::color::Transform>,
        brush: Brush<'_>,
    ) {
        // Drawing the path transforms the shader with it.
        let brush_transform = brush_transform.map(matrix).unwrap_or_default();
        if let Some(path) = self.outline(glyph)
            && let Some(shader) = self.shader(brush, brush_transform)
        {
            self.draw(&path, self.transform(), shader);
        }
    }

    fn push_layer(&mut self, mode: CompositeMode) {
        let below = &self.layer().pixels;
        let pixels = Pixmap::new(below.width(), below.height()).expect("as large as the first");
        self.layers.push(Layer {
            pixels,
            blend: blend(mode),
            clips: Vec::new(),
        });
    }

    fn pop_layer(&mut self) {
        if self.layers.len() < 2 {
            return;
        }
        let Some(layer) = self.layers.pop() else {
            return;
        };
        let paint = PixmapPaint {
            blend_mode: layer.blend,
            ..PixmapPaint::default()
        };
        let Layer { pixels, clips, .. } = self.layer();
        let clip = clips.last().and_then(Option::as_ref);
        let drawn = layer.pixels.as_ref();
        pixels.draw_pixmap(0, 0, drawn, &paint, Transform::identity(), clip);
    }
}

fn matrix(t: skrifa::color::Transform) -> Transform {
    Transform::from_row(t.xx, t.yx, t.xy, t.yy, t.dx, t.dy)
}

fn spread(extend: Extend) -> SpreadMode {
    match extend {
        Extend::Repeat => SpreadMode::Repeat,
        Extend::Reflect => SpreadMode::Reflect,
        _ => SpreadMode::Pad,
    }
}

fn blend(mode: CompositeMode) -> BlendMode {
    match mode {
        CompositeMode::Clear => BlendMode::Clear,
        CompositeMode::Src => BlendMode::Source,
        CompositeMode::Dest => BlendMode::Destination,
        CompositeMode::SrcOver | CompositeMode::Unknown => BlendMode::SourceOver,
        CompositeMode::DestOver => BlendMode::DestinationOver,
        CompositeMode::SrcIn => BlendMode::SourceIn,
        CompositeMode::DestIn => BlendMode::DestinationIn,
        CompositeMode::SrcOut => BlendMode::SourceOut,
        CompositeMode::DestOut => BlendMode::DestinationOut,
        CompositeMode::SrcAtop => BlendMode::SourceAtop,
        CompositeMode::DestAtop => BlendMode::DestinationAtop,
        CompositeMode::Xor => BlendMode::Xor,
        CompositeMode::Plus => BlendMode::Plus,
        CompositeMode::Screen => BlendMode::Screen,
        CompositeMode::Overlay => BlendMode::Overlay,
        CompositeMode::Darken => BlendMode::Darken,
        CompositeMode::Lighten => BlendMode::Lighten,
        CompositeMode::ColorDodge => BlendMode::ColorDodge,
        CompositeMode::ColorBurn => BlendMode::ColorBurn,
        CompositeMode::HardLight => BlendMode::HardLight,
        CompositeMode::SoftLight => BlendMode::SoftLight,
        CompositeMode::Difference => BlendMode::Difference,
        CompositeMode::Exclusion => BlendMode::Exclusion,
        CompositeMode::Multiply => BlendMode::Multiply,
        CompositeMode::HslHue => BlendMode::Hue,
        CompositeMode::HslSaturation => BlendMode::Saturation,
        CompositeMode::HslColor => BlendMode::Color,
        CompositeMode::HslLuminosity => BlendMode::Luminosity,
    }
}

struct Pen(PathBuilder);

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y);
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.0.quad_to(cx, cy, x, y);
    }

    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.0.cubic_to(ax, ay, bx, by, x, y);
    }

    fn close(&mut self) {
        self.0.close();
    }
}
