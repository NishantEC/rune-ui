# Recipes reference

Everything here is data in `crates/rune-ui-style`. The gallery's **Materials** tab (`apps/gallery/scripts/snap.sh materials`) builds each
recipe one layer at a time and then shows each of its states.

## Layers (`Layer`)

Bottom of the stack first. Outer shadows always sit under the shape; the rest draw in Rune's order: fill, gradient, inner shadows and
edges, border, children, outline.

| Layer | Rune call | Use |
| --- | --- | --- |
| `Fill(c)` | `fill` | a flat colour (several composite into one) |
| `Gradient { top, bottom }` | `gradient` | the raised and ink materials |
| `Linear { angle, stops }` | `linear_gradient` | scrims, eased fades |
| `InnerTopEdge { color, width }` | inset `box_shadow` pushed down by its width | the lit top edge |
| `InnerShadow(s)` | inset `box_shadow` | a well's top |
| `InnerRim { color, width }` | inset `box_shadow` with spread | the ink's rim, the outline variant |
| `Shadow(s)` | `box_shadow` | drop shadows; several make a smooth stack |
| `Ring { width, offset, color }` | `outline` | focus, invalid, open |
| `Border { width, color }` | `border` | structure only (never on a control) |
| `Wash(c)` | folded into the fill and gradient | hover, press, selected tints |
| `Scale(k)` | `scale` | a press |
| `Opacity(o)` | `opacity` | disabled |
| `BackdropBlur(sigma)` | `backdrop_blur` | glass |
| `Grain { amount }` | none: `Op::Skipped` | atmosphere; Rune has no primitive yet |

`plan(&recipe)` returns the `Op`s; `paint(el, &recipe)` applies them; tests read the plan.

## States and the resolver

The closed set (`State`): `Rest, Hover, Pressed, FocusVisible, Disabled, Selected, Invalid, Loading, Open`. A `Material` is a base
recipe plus a `Delta` per state (`replace`, then `remove` layer kinds, then `add` layers). `resolve(&material, states)`:

1. start from the base;
2. apply `selected` if selected;
3. apply the one interaction state that wins: **disabled > loading > pressed > hover > rest**;
4. unless disabled, apply `invalid`, then `open`, then `focus` on top.

`paint_state` paints the resolved recipe and, when nothing is pinned and the control is live, hands Rune the material's live hover and
press washes, press scale and focus ring (`Material::live`) so they animate at Rune's rate.

## Materials (`Theme::mat`)

| Material | Base | Hover | Pressed | Focus | Disabled | Selected | Invalid / Open |
| --- | --- | --- | --- | --- | --- | --- | --- |
| raised | gradient, lit edge, contact shadow | none | no shadow, scale 0.96 | ring outside | no shadow, opacity | becomes a well | |
| ink | dark (light mode) or light (dark mode) gradient, inner rim, lit edge, contact | none | sink | ring | body lets the surface through; rim, edge and shadow stay | | |
| danger | the ink recipe in `danger.solid` | none | sink | ring | as ink | | |
| well | `input.bg` tint, inner shadow | none | | ring hugging it | dim | | danger ring / focus ring |
| floating | `floating.bg`, smooth stack, baked hairline ring | | | | | | |
| slab | `surface.bg` | | | | | | |
| ghost | nothing | wash | wash + press wash + sink | ring | dim | `selected` fill | |
| row | nothing | wash | wash + press wash (no sink) | ring inside | dim | `selected` fill | |
| outline | inner rim | wash | wash + sink | ring | dim | becomes a well | |
| thumb | a light gradient disc, lit edge, small shadows | | | | dim | | |
| chip | raised plus a soft lift shadow | none | sink | ring | dim | becomes a well | |
| atmosphere (recipe) | `surface.bg`, grain | | | | | | |

## Component recipes (`recipes`)

| Function | Variants | Parts |
| --- | --- | --- |
| `button(t, ButtonVariant)` | Default (ink), Secondary (raised), Outline, Ghost, Destructive (danger), Link | root, label, icon |
| `toggle(t, outline)` | ghost or outline | label and icon: second ink, first when selected |
| `field(t)` | | root: well; label: input text; icon: third ink, danger when invalid |
| `row(t)` | | row material; second ink, first when selected |
| `check(t, on)` | | a well off, the ink on (no sink) |
| `series(t, i)` | | a chart series colour: accent, success, warning, danger, second ink, then fainter laps |
| `Tone::colors(t)` | Neutral, Info, Success, Warning, Danger | (wash, words, solid, words on solid) |

Every component takes `.recipe(|parts| …)` (Button now; the others as they need it) to change its parts before painting.

## Tokens

Three base knobs: `spacing` (the grid unit, 4), `radius` (the ladder's middle, 8: xs 3, sm 5, md 8, lg 11, xl 14, xxl 18) and `density`.
Density has two named settings, **Comfortable** (1.0, the default) and **Compact** (0.8), and everything between is interpolated and
rounded to whole points. The 40 point hit area never shrinks.

| Follows density (`Theme::control`, `Theme::metrics`, `Theme::ty`) | Compact (0.8) | Comfortable (1.0) |
| --- | --- | --- |
| Control heights sm / md / lg | 26 / 30 / 36 | 32 / 36 / 44 |
| Control side padding sm / md / lg | 10 / 12 / 16 | 12 / 16 / 20 |
| Icon sizes sm / md | 12 / 14 | 14 / 16 |
| Gap inside a control, label to control | 6, 6 | 8, 8 |
| Between stacked fields | 12 | 20 |
| List, menu, sidebar, command rows | 30 | 36 |
| Card row: least height, padding above and below | 56, 10 | 64, 14 |
| Slab, card and accordion side padding | 16 | 20 |
| Table rows, header | 40, 36 | 48, 40 |
| Dialog and sheet padding | 20 | 24 |
| Between groups | 40 | 56 |
| Type: control words, hints, small, reading | 13/18, 12/16, 11/15, 14/21 | 14/20, 13/18, 12/16, 15/22 |

A dense part of a window (a sidebar, the menus over it) can be tighter than the page beside it: `dense(true)` on DropdownMenu, ContextMenu
and Sidebar, or `Theme::dense()` for rows of your own. Menu rows are 26 points and a sidebar's 32, with words one step down the ramp.

rune-kit's select and combobox option rows are a fixed 28 points (rune-kit has no knob for them); its standard menu rows follow the
density's row height through the line height `to_kit()` gives them.

| Tier | Where in the file | Keys |
| --- | --- | --- |
| 1, ramps | `color` | `neutral` (0, 25, 50, 100, 150, 200, 300 … 900, 925, 950, 975, 1000); `blue`, `green`, `amber`, `red` (50 … 950); optional `identity` (50 … 950) |
| 2, roles | `modes.<mode>.role` | `page`, `surface`, `floating`, `muted`, `subtle`, `primary`, `secondary`, `accent`, `input` (each `bg` + `fg`); `info`, `success`, `warning`, `danger` (`bg`, `fg`, `solid`, `on-solid`); optional `identity` (the same four); `line`, `ring` |
| states | `modes.<mode>.state` | `hover`, `pressed`, `selected` (alphas of `page.fg`), `disabled` (an opacity) |
| 3, component | `modes.<mode>.component` | `raised-top`, `raised-bottom`, `raised-edge`, `ink-top`, `ink-bottom`, `ink-rim`, `ink-edge`, `well-shadow`, `thumb`, `float-ring`, `shade` |
| numbers | `modes.<mode>.number` | `elevation` (shadow strength), `well-blur`, `grain`, `texture`; optional `scrim`, `control-shadow` |
| type steps | `type` (optional) | `xs`, `sm`, `base`, `md`, `lg`, `xl`, `xxl`, each with any of `size`, `line-height`, `weight`, `tracking` |
| keys font | `base.keys-font` (optional) | a font name, as `base.font` |

### Optional tokens (0.10)

A theme that leaves these out parses and draws as it always did.

- **Identity colour** (`color.identity` and `modes.<mode>.role.identity`): a hue for one thing's own colour (a progress ring, a
  selected mark) that is neither the ink (`primary`) nor a meaning. Like `info`, it is a quiet tint (`bg`), its text (`fg`), a solid
  colour and the text on that (`on-solid`). `Theme::identity()` returns it, or `info` where the theme sets none, so a component
  can always ask; `Theme::has_identity()` says which. The tests require 4.5:1 for `fg` on its tint, the page and the surface, 4.5:1
  for `on-solid` on `solid`, and 3:1 for `solid` on the page. `Portrait`'s ring and `Receipt`-style marks use it. The default theme
  sets a teal as the example.
- **Scrim** (`modes.<mode>.number.scrim`, 0 to 1): how strongly *black* dims the page behind a modal. `Theme::scrim()` is black at
  that strength (`scrim_soft()` is 70% of it, for the command palette). Left out: 0.18 in light and 0.5 in dark. Black in both modes:
  the page ink at an alpha fogs a dark page with a pale veil. The default theme sets 0.18 and 0.55.
- **Control shadow** (`modes.<mode>.number.control-shadow`, 0 to 1): scales the alpha of the contact shadow (`Elevation::xs`) of the
  raised, ink, danger and chip materials. Left out: 1 (as before). At 0 the raised and chip materials get a 1 point inner rim in the
  line colour at double alpha (the outline material's rim) instead, so a raised control still reads on paper. The floating
  material's shadow (menus, popovers, sheets, toasts) is not affected.
- **Keys font** (`base.keys-font`): the face of keycaps and menu shortcuts (`Theme::keycap`, tabular figures, medium weight at the
  hint size). Left out, the theme's own font.
- **Type steps** (`type.<step>.<property>`): sets a step of the ramp exactly (`size` and `line-height` in points above zero,
  `weight`, `tracking`). A listed property replaces the ramp's value *after* density, `type-scale` and the font's size adjustment; an
  unlisted step or property keeps the ramp. `Theme::keycap` follows a changed `sm`.

Values in modes alias ramp steps: `"{neutral.900}"`, or at an alpha: `"{neutral.1000} / 0.05"`.

Scales that are not knobs: the type ramp (xs 11/15, sm 12/16, base 13/18, md 14/21, lg 16/22, xl 20/26, xxl 26/32; weights 400, 500,
600), elevation steps (xs contact, sm card, md floating, lg dialog; smooth stacks of 2 to 5 layers), motion (fast 120 ms, base 200, slow
300, one ease-out curve, press 0.96, popups from 0.98 with a 4 point drift).
