//! The scales: space, type, radius, shadow and motion. Like Tailwind's, each is a short ladder of named
//! steps so a screen picks a step instead of a number. The values are rune-ui's own.

use rune::{Color, Shadow, TextStyle};

/// Space on a 4 point grid with 2 point half steps at the small end. `t.space.at(3.0)` is 12, as
/// Tailwind's `p-3` is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Space {
    pub unit: f32,
}

impl Space {
    pub const DEFAULT: Space = Space { unit: 4.0 };

    /// `steps` units (half steps allowed: `at(1.5)` is 6).
    pub fn at(&self, steps: f32) -> f32 {
        self.unit * steps
    }
}

/// The type ramp: one sans, three weights (400 body, 500 controls and labels, 600 headings), line
/// heights on the 4 point grid where they can be, headings tracked a little tighter than body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeScale {
    /// 11/15: badges, counts.
    pub xs: TextStyle,
    /// 12/16: chips, captions, hints.
    pub sm: TextStyle,
    /// 13/18: controls, rows, menus.
    pub base: TextStyle,
    /// 14/21: reading text.
    pub md: TextStyle,
    /// 16/22: a card's title.
    pub lg: TextStyle,
    /// 20/26: a section or page title.
    pub xl: TextStyle,
    /// 26/32: a page headline.
    pub xxl: TextStyle,
    pub regular: f32,
    pub medium: f32,
    pub semibold: f32,
}

impl TypeScale {
    pub const DEFAULT: TypeScale = TypeScale {
        xs: TextStyle::new(11.0, 400.0).lh(15.0),
        sm: TextStyle::new(12.0, 400.0).lh(16.0),
        base: TextStyle::new(13.0, 400.0).lh(18.0),
        md: TextStyle::new(14.0, 400.0).lh(21.0),
        lg: TextStyle::new(16.0, 600.0).lh(22.0).tracking(-0.1),
        xl: TextStyle::new(20.0, 600.0).lh(26.0).tracking(-0.25),
        xxl: TextStyle::new(26.0, 600.0).lh(32.0).tracking(-0.5),
        regular: 400.0,
        medium: 500.0,
        semibold: 600.0,
    };
}

impl TypeScale {
    /// The ramp at a density: [`TypeScale::DEFAULT`] (13 point controls) at compact, and one step roomier at comfortable (14 point
    /// controls on a 20 point line, 13 point hints). Headings stay put; sizes land on half points, line heights on whole ones.
    pub fn for_density(density: f32) -> TypeScale {
        let k = comfort(density);
        let d = TypeScale::DEFAULT;
        let at = |s: TextStyle, size: f32, lh: f32| TextStyle { size: half(lerp(s.size, size, k)), line_height: lerp(s.line_height, lh, k).round(), ..s };
        TypeScale { xs: at(d.xs, 12.0, 16.0), sm: at(d.sm, 13.0, 18.0), base: at(d.base, 14.0, 20.0), md: at(d.md, 15.0, 22.0), ..d }
    }
}

impl TypeScale {
    /// Every size and line height multiplied by `k` (sizes to half points, lines to whole ones), in `family`.
    pub fn scaled(self, k: f32, family: rune::Family) -> TypeScale {
        let f = |s: TextStyle| TextStyle { size: half(s.size * k), line_height: (s.line_height * k).round(), family, ..s };
        TypeScale { xs: f(self.xs), sm: f(self.sm), base: f(self.base), md: f(self.md), lg: f(self.lg), xl: f(self.xl), xxl: f(self.xxl), ..self }
    }
}

impl TypeScale {
    /// The ramp fitted to a font: sizes times its `size_adjust` (to half points), line heights times its `line_height` (to whole points).
    /// Inter, the face the ramp was tuned in, is 1 and 1, so it comes back unchanged.
    /// The ramp with the steps a theme file sets exactly (`type`): each property given replaces the ramp's, after density, type scale
    /// and the font's size adjustment; what is not given stays.
    pub fn with_steps(mut self, steps: &std::collections::BTreeMap<String, crate::tokens::TypeStep>) -> TypeScale {
        let set = |s: &mut TextStyle, d: &crate::tokens::TypeStep| {
            s.size = d.size.unwrap_or(s.size);
            s.line_height = d.line_height.unwrap_or(s.line_height);
            s.weight = d.weight.unwrap_or(s.weight);
            s.tracking = d.tracking.unwrap_or(s.tracking);
        };
        for (name, d) in steps {
            match name.as_str() {
                "xs" => set(&mut self.xs, d),
                "sm" => set(&mut self.sm, d),
                "base" => set(&mut self.base, d),
                "md" => set(&mut self.md, d),
                "lg" => set(&mut self.lg, d),
                "xl" => set(&mut self.xl, d),
                "xxl" => set(&mut self.xxl, d),
                _ => {}
            }
        }
        self
    }

    pub fn fitted(self, font: &crate::fonts::Font) -> TypeScale {
        if font.size_adjust == 1.0 && font.line_height == 1.0 {
            return self;
        }
        let f = |s: TextStyle| TextStyle { size: half(s.size * font.size_adjust), line_height: (s.line_height * font.line_height).round(), ..s };
        TypeScale { xs: f(self.xs), sm: f(self.sm), base: f(self.base), md: f(self.md), lg: f(self.lg), xl: f(self.xl), xxl: f(self.xxl), ..self }
    }
}

/// Where a density sits between compact (0.8: 0) and comfortable (1.0: 1).
pub fn comfort(density: f32) -> f32 {
    ((density - COMPACT) / (COMFORTABLE - COMPACT)).clamp(0.0, 1.0)
}

/// The density knob's two named settings.
pub const COMFORTABLE: f32 = 1.0;
pub const COMPACT: f32 = 0.8;

fn lerp(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

fn half(v: f32) -> f32 {
    (v * 2.0).round() / 2.0
}

/// Spacing that follows the density knob: control padding, the gaps inside and between controls, row heights, card and panel insets,
/// the space between groups. Comfortable is roomy; compact is tight. Every value is on the 4 point grid (2 point half steps) at both
/// ends and rounded to whole points between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    /// A control's side padding for its words, by size; the icon's side gets 2 points less.
    pub pad_sm: f32,
    pub pad_md: f32,
    pub pad_lg: f32,
    /// Between an icon and words inside a control.
    pub gap: f32,
    /// Between a field's label and its control.
    pub label_gap: f32,
    /// Between stacked fields or controls in a form.
    pub stack: f32,
    /// A row in a list, a menu, a sidebar, a command palette.
    pub row: f32,
    /// A card's row (a title over a hint, a control at the right): its least height and its padding above and below.
    pub line: f32,
    pub line_py: f32,
    /// A slab's, card's or accordion's side padding.
    pub inset: f32,
    /// A table's rows and its header.
    pub table_row: f32,
    pub table_head: f32,
    /// A dialog's or sheet's padding.
    pub panel: f32,
    /// Between groups on a page.
    pub section: f32,
}

impl Metrics {
    /// Today's tight values: comfortable before the roomier retune.
    pub const COMPACT: Metrics = Metrics { pad_sm: 10.0, pad_md: 12.0, pad_lg: 16.0, gap: 6.0, label_gap: 6.0, stack: 12.0, row: 30.0, line: 56.0, line_py: 10.0, inset: 16.0, table_row: 40.0, table_head: 36.0, panel: 20.0, section: 40.0 };
    /// Roomy: controls breathe, rows are tall, groups stand apart.
    pub const COMFORTABLE: Metrics = Metrics { pad_sm: 12.0, pad_md: 16.0, pad_lg: 20.0, gap: 8.0, label_gap: 8.0, stack: 20.0, row: 36.0, line: 64.0, line_py: 14.0, inset: 20.0, table_row: 48.0, table_head: 40.0, panel: 24.0, section: 56.0 };

    /// For lists that stand close together in a dense part of a window (a menu over a sidebar's rows): compact, with rows of 26.
    pub const DENSE: Metrics = Metrics { row: 26.0, ..Metrics::COMPACT };

    pub fn from_density(density: f32) -> Metrics {
        let k = comfort(density);
        let (a, b) = (Metrics::COMPACT, Metrics::COMFORTABLE);
        let m = |x: f32, y: f32| lerp(x, y, k).round();
        Metrics {
            pad_sm: m(a.pad_sm, b.pad_sm),
            pad_md: m(a.pad_md, b.pad_md),
            pad_lg: m(a.pad_lg, b.pad_lg),
            gap: m(a.gap, b.gap),
            label_gap: m(a.label_gap, b.label_gap),
            stack: m(a.stack, b.stack),
            row: m(a.row, b.row),
            line: m(a.line, b.line),
            line_py: m(a.line_py, b.line_py),
            inset: m(a.inset, b.inset),
            table_row: m(a.table_row, b.table_row),
            table_head: m(a.table_head, b.table_head),
            panel: m(a.panel, b.panel),
            section: m(a.section, b.section),
        }
    }
}

/// Figures of one width, for counts, money and times that change in place.
pub fn tabular(style: TextStyle) -> TextStyle {
    TextStyle { features: "'tnum' 1", ..style }
}

/// `style` at another weight.
pub fn weight(style: TextStyle, w: f32) -> TextStyle {
    TextStyle { weight: w, ..style }
}

/// A graduated radius ladder. Steps, not one constant, because nesting needs them: an inner radius is
/// the outer one minus the inset ([`Radius::inner`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radius {
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    pub xxl: f32,
    /// Fully round (pills, dots, thumbs): larger than any half height.
    pub full: f32,
}

/// Past this share of a control's height a continuous corner stops reading as a rounded rectangle and
/// starts reading as a pill; [`Radius::fit`] keeps a radius under it.
pub const MAX_CORNER_SHARE: f32 = 0.38;

impl Radius {
    pub const DEFAULT: Radius = Radius { xs: 3.0, sm: 5.0, md: 8.0, lg: 11.0, xl: 14.0, xxl: 18.0, full: 999.0 };

    /// The ladder from the theme's one radius knob (`md`): the other steps keep their proportion to it.
    pub fn from_base(md: f32) -> Radius {
        let k = |f: f32| (md * f * 2.0).round() / 2.0;
        Radius { xs: k(0.375), sm: k(0.625), md, lg: k(1.375), xl: k(1.75), xxl: k(2.25), full: 999.0 }
    }

    /// Concentric nesting: the radius of something `inset` points inside a shape of radius `outer`.
    pub fn inner(outer: f32, inset: f32) -> f32 {
        (outer - inset).max(0.0)
    }

    /// `r`, or less, so it stays a rounded rectangle on a shape `height` points high.
    pub fn fit(r: f32, height: f32) -> f32 {
        r.min(height * MAX_CORNER_SHARE)
    }
}

/// Elevations as stacks of faint shadows rather than one hard one. Each stack is made by
/// [`smooth_stack`]: offsets and blurs grow geometrically and the alpha is split across the layers,
/// so the shadow fades out the way light does.
#[derive(Clone, Debug, PartialEq)]
pub struct Elevation {
    /// A contact shadow: what sits on the page (a raised control).
    pub xs: Vec<Shadow>,
    /// A card that lifts a little.
    pub sm: Vec<Shadow>,
    /// A menu, a select's list, a popover.
    pub md: Vec<Shadow>,
    /// A dialog or sheet.
    pub lg: Vec<Shadow>,
}

impl Elevation {
    /// The ladder in `shade` (black, usually), with `strength` scaling every alpha (dark themes need more).
    pub fn new(shade: Color, strength: f32) -> Elevation {
        let k = strength;
        Elevation {
            xs: smooth_stack(shade, 1.0, 2.0, 0.07 * k, 2),
            sm: smooth_stack(shade, 4.0, 10.0, 0.08 * k, 3),
            md: smooth_stack(shade, 10.0, 26.0, 0.12 * k, 4),
            lg: smooth_stack(shade, 22.0, 52.0, 0.18 * k, 5),
        }
    }
}

/// `layers` shadows whose largest is `y` down with a `blur` (CSS blur, `2σ`), each one half the size of
/// the next, sharing `alpha` (the small, close layers darker, so the edge stays defined while the far
/// ones only tint). Never more than Rune springs smoothly per element when it changes (`layers <= 6`).
pub fn smooth_stack(shade: Color, y: f32, blur: f32, alpha: f32, layers: usize) -> Vec<Shadow> {
    let n = layers.clamp(1, 6);
    // Weights 1, 1/2, 1/3 ... from the closest layer out, normalised to `alpha`.
    let weights: Vec<f32> = (0..n).map(|i| 1.0 / (i as f32 + 1.0)).collect();
    let total: f32 = weights.iter().sum();
    (0..n)
        .map(|i| {
            // Closest first: the last layer is the full size.
            let f = 0.5f32.powi((n - 1 - i) as i32);
            Shadow { x: 0.0, y: y * f, blur: blur * f, spread: 0.0, color: shade.alpha(alpha * weights[i] / total), inset: false }
        })
        .collect()
}

/// Motion tokens. Short, caused by the person, quiet; one ease-out curve; nothing loops but work in
/// progress. Rune drives hover with its own eased transition and press with a spring; these are the
/// values a component asks for when it animates something itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// A hover wash, a colour change.
    pub fast_ms: f32,
    /// Something opening (a menu, a popover).
    pub base_ms: f32,
    /// Something large moving (a sheet).
    pub slow_ms: f32,
    /// The one ease-out curve, as CSS cubic-bezier control points.
    pub ease_out: [f32; 4],
    /// What a pressed control shrinks to.
    pub press_scale: f32,
    /// What a popup grows from as it opens.
    pub pop_scale: f32,
    /// How far a popup drifts toward its trigger as it opens, in points.
    pub drift: f32,
}

impl Motion {
    pub const DEFAULT: Motion = Motion { fast_ms: 120.0, base_ms: 200.0, slow_ms: 300.0, ease_out: [0.2, 0.8, 0.2, 1.0], press_scale: 0.96, pop_scale: 0.98, drift: 4.0 };

    /// Streamed text: each new block fades in over this long, once (a name for apps; no component reads it).
    pub const REVEAL_MS: f32 = 600.0;
    /// The one loop (a working ring's turn, a live label's shimmer), in milliseconds.
    pub const TURN_MS: f32 = 2400.0;
    /// A popup, menu, popover or tooltip arrives over this long (150 ms); it leaves in `EXIT_RATIO` of it, 90.
    pub const POP_MS: f32 = 150.0;
    /// An exit runs this share of its enter: a dialog that takes 200 ms to arrive leaves in 120 (the `tick`).
    pub const EXIT_RATIO: f32 = 0.6;
    /// A toast stack's curve, an ease-out-quint, as CSS control points (`cubic-bezier(.22, 1, .36, 1)`).
    pub const QUINT: [f32; 4] = [0.22, 1.0, 0.36, 1.0];

    /// The design bar's names for the three durations a theme carries: `tick` (a colour or opacity change), `base` (something the
    /// person caused arriving or leaving) and `glide` (something large moving).
    pub fn tick_ms(&self) -> f32 {
        self.fast_ms
    }
    pub fn glide_ms(&self) -> f32 {
        self.slow_ms
    }

    /// The one ease-out curve.
    pub fn easing(&self) -> rune::Easing {
        let [a, b, c, d] = self.ease_out;
        rune::Easing::cubic(a, b, c, d)
    }

    /// A timed enter of `ms` on the one ease-out curve.
    pub fn enter(&self, ms: f32) -> rune::Curve {
        rune::Curve::tween(ms / 1000.0, self.easing())
    }

    /// The matching exit: `EXIT_RATIO` of `ms`, on the same curve, so what leaves is quicker than what arrived.
    pub fn exit(&self, ms: f32) -> rune::Curve {
        rune::Curve::tween(ms * Self::EXIT_RATIO / 1000.0, self.easing())
    }
}

/// The sizes controls are built on: three heights, the hit area each tops up to, icon sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Controls {
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    /// Everything pressable is at least this big to the pointer (an invisible margin makes up the rest).
    pub hit: f32,
    pub icon_sm: f32,
    pub icon: f32,
    pub icon_lg: f32,
    /// The opacity of a disabled control.
    pub disabled: f32,
    /// The focus ring's width and its gap outside the control.
    pub ring: f32,
    pub ring_offset: f32,
}

impl Controls {
    pub const DEFAULT: Controls = Controls { sm: 26.0, md: 30.0, lg: 36.0, hit: 40.0, icon_sm: 12.0, icon: 14.0, icon_lg: 16.0, disabled: 0.45, ring: 2.0, ring_offset: 2.0 };

    /// Heights from the theme's density knob: 32/36/44 comfortable (1.0), 26/30/36 compact (0.8), whole points between. The hit area
    /// never shrinks below 40.
    pub fn from_density(density: f32, disabled: f32) -> Controls {
        let k = comfort(density);
        let d = |compact: f32, roomy: f32| lerp(compact, roomy, k).round();
        Controls { sm: d(26.0, 32.0), md: d(30.0, 36.0), lg: d(36.0, 44.0), icon_sm: d(12.0, 14.0), icon: d(14.0, 16.0), icon_lg: 16.0, disabled, ..Controls::DEFAULT }
    }

    /// How far a control `size` points tall falls short of the hit area on each side.
    pub fn slop(&self, size: f32) -> f32 {
        ((self.hit - size) / 2.0).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn space_is_a_four_point_grid() {
        assert_eq!(Space::DEFAULT.at(3.0), 12.0);
        assert_eq!(Space::DEFAULT.at(1.5), 6.0);
    }

    #[test]
    fn radii_nest_and_never_turn_a_control_into_a_pill() {
        assert_eq!(Radius::inner(11.0, 3.0), 8.0);
        assert_eq!(Radius::inner(2.0, 3.0), 0.0);
        let r = Radius::DEFAULT;
        for h in [Controls::DEFAULT.sm, Controls::DEFAULT.md, Controls::DEFAULT.lg] {
            assert!(Radius::fit(r.md, h) <= h * MAX_CORNER_SHARE);
        }
        assert!(r.xs < r.sm && r.sm < r.md && r.md < r.lg && r.lg < r.xl && r.xl < r.xxl);
    }

    #[test]
    fn a_smooth_stack_grows_outward_and_keeps_its_total_alpha() {
        let s = smooth_stack(Color::BLACK, 16.0, 40.0, 0.2, 4);
        assert_eq!(s.len(), 4);
        assert!(s.windows(2).all(|w| w[0].y < w[1].y && w[0].blur < w[1].blur), "closest layer first");
        assert!(s.windows(2).all(|w| w[0].color.a > w[1].color.a), "closest layer darkest");
        let total: f32 = s.iter().map(|l| l.color.a).sum();
        assert!((total - 0.2).abs() < 1e-5);
        assert_eq!(s.last().unwrap().y, 16.0);
    }

    #[test]
    fn motion_has_the_design_bars_five_names_and_an_exit_quicker_than_its_enter() {
        let m = Motion::DEFAULT;
        assert_eq!((m.tick_ms(), m.base_ms, m.glide_ms(), Motion::REVEAL_MS, Motion::TURN_MS), (120.0, 200.0, 300.0, 600.0, 2400.0));
        assert!((m.exit(Motion::POP_MS).logical_duration() - 0.09).abs() < 1e-6, "a popup leaves in 90 ms, as it always did");
        let (enter, exit) = (m.enter(m.base_ms).logical_duration(), m.exit(m.base_ms).logical_duration());
        assert!((enter - 0.2).abs() < 1e-6, "{enter}");
        assert!((exit - m.tick_ms() / 1000.0).abs() < 1e-6, "a base exit takes one tick: {exit}");
        assert!(m.pop_scale == 0.98, "popups and dialogs grow from 0.98");
    }

    #[test]
    fn the_base_knobs_scale_the_ladders() {
        assert_eq!(Radius::from_base(8.0), Radius::DEFAULT);
        assert_eq!(Radius::from_base(12.0).xl, 21.0);
        let roomy = Controls::from_density(COMFORTABLE, 0.45);
        assert_eq!((roomy.sm, roomy.md, roomy.lg, roomy.hit), (32.0, 36.0, 44.0, 40.0));
        let compact = Controls::from_density(COMPACT, 0.45);
        assert_eq!((compact.sm, compact.md, compact.lg, compact.hit), (26.0, 30.0, 36.0, 40.0));
        assert_eq!(Metrics::from_density(COMFORTABLE), Metrics::COMFORTABLE);
        assert_eq!(Metrics::from_density(COMPACT), Metrics::COMPACT);
        assert_eq!(TypeScale::for_density(COMPACT), TypeScale::DEFAULT);
        assert_eq!(TypeScale::for_density(COMFORTABLE).base.size, 14.0);
        for m in [Metrics::COMPACT, Metrics::COMFORTABLE] {
            for v in [m.pad_sm, m.pad_md, m.pad_lg, m.gap, m.label_gap, m.stack, m.row, m.line, m.line_py, m.inset, m.table_row, m.table_head, m.panel, m.section] {
                assert_eq!(v % 2.0, 0.0, "on the grid: {v}");
            }
        }
    }

    #[test]
    fn controls_top_up_to_the_hit_area() {
        let c = Controls::DEFAULT;
        assert_eq!(c.slop(30.0), 5.0);
        assert_eq!(c.slop(44.0), 0.0);
    }
}
