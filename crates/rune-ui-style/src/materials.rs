//! The materials: the few surfaces everything is made of, built from a theme's tokens.
//!
//! * **Raised**: anything you press. Lighter at the top, a lit top edge, a contact shadow. It answers a press by sinking (the scale),
//!   not by changing colour. Selected, it stays down: it becomes a well.
//! * **Ink**: the one primary action in a view. The raised recipe in the darkest (light) or lightest (dark) colour, glossier, with an
//!   inner rim so it reads as one solid object.
//! * **Danger**: the ink recipe in the danger colour, for what cannot be taken back.
//! * **Well**: anything you put something into or that holds a value. A flat tint pressed into the page, a soft shadow inside its top
//!   edge. Focus is a ring that hugs it; invalid rings it in the danger colour.
//! * **Floating**: the only things with a real drop shadow (menus, popovers, dialogs). A smooth stack with a hairline ring baked in last.
//! * **Slab**: a group's surface, one fill a step off the page. Rows inside are split by hairlines.
//! * **Ghost**: nothing until hovered (toolbar actions). **Row**: a ghost that does not sink (list rows, menu-like items).
//! * **Outline**: a quiet control on the page with its rim drawn inside (shadcn's outline variant).
//! * **Thumb**: the disc a track holds. **Chip**: raised, the one control that lifts off the page.
//!
//! Tracks are wells holding a raised thumb: up means press me, down means put something in me.

use rune::{Color, Shadow};

use crate::color::mix;
use crate::recipe::{Delta, Material, Recipe, State};
use crate::scale::{Controls, Elevation, Motion};

/// The colours the materials are made from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialColors {
    pub raised_top: Color,
    pub raised_bottom: Color,
    pub raised_edge: Color,
    pub ink_top: Color,
    pub ink_bottom: Color,
    pub ink_rim: Color,
    pub ink_edge: Color,
    pub danger: Color,
    pub danger_ring: Color,
    pub well: Color,
    pub well_shadow: Color,
    pub well_blur: f32,
    pub surface: Color,
    pub floating: Color,
    pub float_ring: Color,
    pub line: Color,
    pub hover: Color,
    pub pressed: Color,
    pub selected: Color,
    pub thumb: Color,
    pub shade: Color,
    pub focus: Color,
    pub grain: f32,
    /// Flat (0) to tactile (1): how far apart the gradients' ends are and how strong the lit edges and rims are.
    pub texture: f32,
    /// How much of the contact shadow (`Elevation::xs`) the raised, ink, danger and chip materials keep, 0 to 1 (the floating material's
    /// shadow is not affected). At 0 the raised and chip materials get a rim in the line colour instead.
    pub control_shadow: f32,
}

/// Every material of a theme.
#[derive(Clone, Debug, PartialEq)]
pub struct Materials {
    pub raised: Material,
    pub ink: Material,
    pub danger: Material,
    pub well: Material,
    pub floating: Material,
    pub slab: Material,
    pub ghost: Material,
    pub row: Material,
    pub outline: Material,
    pub thumb: Material,
    pub chip: Material,
    /// A large backdrop with atmosphere (the slab with grain). Never on controls.
    pub atmosphere: Recipe,
}

/// How much of a solid (ink or danger) control's body shows while it is off: the theme's disabled opacity lifted part of the way to
/// whole, because the rim, lit edge and shadow stay and the words dim on their own.
pub fn solid_off_alpha(disabled: f32) -> f32 {
    disabled + (1.0 - disabled) * 0.2
}

impl Materials {
    pub fn derive(c: &MaterialColors, e: &Elevation, m: &Motion, k: &Controls) -> Materials {
        // Texture: at 0 every gradient is flat (its top is its bottom) and edges and rims vanish; at 1 the theme's own values.
        let x = c.texture.clamp(0.0, 1.0);
        let fade = |col: Color| col.alpha(col.a * x);
        let c = &MaterialColors {
            raised_top: mix(c.raised_bottom, c.raised_top, x),
            raised_edge: fade(c.raised_edge),
            ink_top: mix(c.ink_bottom, c.ink_top, x),
            ink_rim: fade(c.ink_rim),
            ink_edge: fade(c.ink_edge),
            ..*c
        };
        // The contact shadow, scaled; at 0 there is none (`Recipe::shadows` of an empty stack adds nothing).
        let cs = c.control_shadow.clamp(0.0, 1.0);
        let contact: Vec<Shadow> = if cs <= 0.0 { Vec::new() } else { e.xs.iter().map(|s| Shadow { color: s.color.alpha(s.color.a * cs), ..*s }).collect() };
        // What reads for a raised control on paper once its shadow is gone: the outline material's rim.
        let paper_rim = |r: Recipe| if cs <= 0.0 { r.inner_rim(c.line.alpha((c.line.a * 2.0).min(1.0))) } else { r };
        let ring = || Delta::new().ring(k.ring, k.ring_offset, c.focus);
        let sink = || Delta::new().shadow_none().scale(m.press_scale);
        let off = || Delta::new().shadow_none().opacity(k.disabled);
        let busy = || Delta::new().shadow_none();
        let control = |base: Recipe| Material::new(base).on(State::Pressed, sink()).on(State::FocusVisible, ring()).on(State::Disabled, off()).on(State::Loading, busy());

        let well_base = Recipe::new().fill(c.well).inner_shadow(1.0, c.well_blur, c.well_shadow);
        let well = Material::new(well_base.clone())
            .on(State::FocusVisible, Delta::new().ring(k.ring, 0.0, c.focus))
            .on(State::Open, Delta::new().ring(k.ring, 0.0, c.focus))
            .on(State::Invalid, Delta::new().ring(k.ring, 0.0, c.danger_ring))
            .on(State::Disabled, off());

        let raised_base = Recipe::new().gradient(c.raised_top, c.raised_bottom).inner_top_edge(c.raised_edge).shadows(&contact);
        let raised_base = paper_rim(raised_base);
        let raised = control(raised_base.clone()).on(State::Selected, Delta::replace(well_base.clone()));

        // Ink and danger, off: the same raised object, dimmed. Its body lets the surface under it through (so it dims towards whatever
        // it sits on, a page or a slab) while its rim, lit edge and contact shadow stay, so it still reads as a solid button that is
        // off, not as a flat grey disc. The words dim with it (`recipes::button`'s disabled tint), not the whole control's opacity.
        let solid_off = |top: Color, bottom: Color, rim: Color, edge: Color| {
            let body = solid_off_alpha(k.disabled);
            Delta::replace(Recipe::new().gradient(top.alpha(top.a * body), bottom.alpha(bottom.a * body)).inner_rim(rim).inner_top_edge(edge).shadows(&contact))
        };
        let ink = control(Recipe::new().gradient(c.ink_top, c.ink_bottom).inner_rim(c.ink_rim).inner_top_edge(c.ink_edge).shadows(&contact))
            .on(State::Disabled, solid_off(c.ink_top, c.ink_bottom, c.ink_rim, c.ink_edge));

        let (danger_top, danger_rim, danger_edge) = (mix(c.danger, Color::WHITE, 0.14 * x), mix(c.danger, Color::BLACK, 0.35).alpha(0.55 * x), Color::WHITE.alpha(0.22 * x));
        let danger = control(Recipe::new().gradient(danger_top, c.danger).inner_rim(danger_rim).inner_top_edge(danger_edge).shadows(&contact))
            .on(State::Disabled, solid_off(danger_top, c.danger, danger_rim, danger_edge));

        let floating = Material::new(Recipe::new().fill(c.floating).shadows(&e.md).shadow(Shadow { spread: 1.0, color: c.float_ring, ..Shadow::default() }));

        let slab = Material::new(Recipe::new().fill(c.surface));

        let ghost = Material::new(Recipe::new())
            .on(State::Hover, Delta::new().wash(c.hover))
            .on(State::Pressed, Delta::new().wash(c.hover).wash(c.pressed).scale(m.press_scale))
            .on(State::FocusVisible, ring())
            .on(State::Disabled, off())
            .on(State::Selected, Delta::new().fill(c.selected));

        let row = Material::new(Recipe::new())
            .on(State::Hover, Delta::new().wash(c.hover))
            .on(State::Pressed, Delta::new().wash(c.hover).wash(c.pressed))
            .on(State::FocusVisible, Delta::new().ring(k.ring, -k.ring, c.focus))
            .on(State::Disabled, off())
            .on(State::Selected, Delta::new().fill(c.selected));

        let outline = control(Recipe::new().inner_rim(c.line.alpha((c.line.a * 2.0).min(1.0))))
            .on(State::Hover, Delta::new().wash(c.hover))
            .on(State::Pressed, Delta::new().wash(c.hover).wash(c.pressed).scale(m.press_scale))
            .on(State::Selected, Delta::replace(well_base.clone()));

        let thumb = Material::new(Recipe::new().gradient(c.thumb, mix(c.thumb, c.raised_bottom, 0.6)).inner_top_edge(c.raised_edge).shadow(Shadow { y: 1.0, blur: 3.0, color: c.shade.alpha(0.16), ..Shadow::default() }).shadow(Shadow { blur: 1.0, color: c.shade.alpha(0.08), ..Shadow::default() })).on(State::Disabled, off());

        let lift = Shadow { y: 6.0, blur: 14.0, spread: -5.0, color: c.shade.alpha(0.22), ..Shadow::default() };
        let chip = control(raised_base.shadow(lift)).on(State::Selected, Delta::replace(well_base));

        let atmosphere = Recipe::new().fill(c.surface).grain(c.grain);

        Materials { raised, ink, danger, well, floating, slab, ghost, row, outline, thumb, chip, atmosphere }
    }

    /// Every material by name, for galleries and tests.
    pub fn all(&self) -> [(&'static str, &Material); 11] {
        [("raised", &self.raised), ("ink", &self.ink), ("danger", &self.danger), ("well", &self.well), ("floating", &self.floating), ("slab", &self.slab), ("ghost", &self.ghost), ("row", &self.row), ("outline", &self.outline), ("thumb", &self.thumb), ("chip", &self.chip)]
    }
}
