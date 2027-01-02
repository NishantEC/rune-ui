# Changelog

The README's release sections (`0.9.0: what the first app needed`, `0.10.0: closing the gaps`, `0.11.0: the window around a
conversation`) carry the full tables of options and keys; this file is the short version for people upgrading. rune-ui is pinned to
one Rune rev per release (`RUNE_REV`); 0.10.0 to 0.17.0 keep `53f6d36a`; 0.18.0 and 0.19.0 use `ab03fbb1`; 0.20.0 uses `2dbc911b`.

## 0.25.0 (2027-01-02)

- **Command** 0.15.0: `CommandItem::spoken_state` says how a row stands ("working", "done") to assistive technology, after its title and
  drawn nowhere: for a lead that shows it by shape or colour. An app that builds `CommandItem` field by field names the new field.

## 0.24.0 (2026-12-31)

- **Command** 0.14.0: Up and Down scroll the list to the highlighted row, clear of the fade, so Return never takes a row that is out of sight.
  `room(points)` is the most height of the whole panel, for a low window or large words: the list is shorter then and scrolls.

## 0.23.0 (2026-12-28)

- **Popup** 0.15.0: a list beside a row stays open while the pointer is on its way into it. Other rows crossed on the way take over
  only when the pointer stops on them.

## 0.22.0 (2026-12-28)

- **Popup** 0.14.0: `in_place`, for a finger. A row's list slides into the menu's own place under a row that leads back, in place of
  opening at its side, which needs room there and a pointer that rests. Off unless set; with it off nothing changes.

## 0.21.1 (2026-12-27)

- `Motion::REVEAL_MS` and `Motion::TURN_MS` are gone: nothing read them.

## 0.21.0 (2026-12-27)

The movement values and the Slate theme were chosen anew, each from what it is for.

- A menu, popover or tooltip arrives in 120 ms and leaves in half of that; popups and dialogs grow from 0.96.
- A tooltip waits half a second, opens at once for 0.3 s after one closed, and stands 6 points from its element, 8 from the window's edge.
- A stacked toast moves as something large does (the theme's `slow_ms` and ease-out); older ones peek 8 points, each a twentieth smaller.
- A sheet slides 24 points. A send button that cannot be pressed is at 0.4. The filled chat bubble has a smaller corner and less height.
- A file diff's sticky header is 36 points.
- `Motion::QUINT` is gone: the one ease-out is used.
- **Slate** is a new set of colours and sizes (13 point words).

## 0.20.0 (2026-12-25)

Rune moves to `2dbc911b` (2026-12-23). Rust stays at 1.99.1, and nothing in an app's code has to change.

- It is the last Rune before its tree of elements was built anew, which later revisions are still mending.
- Pictures keep their place in memory while something scrolls or a tooltip fades; they were given back and loaded again.
- **Button** 0.11.0: `on_press_tx` hands a press Rune's `Tx`, for one that focuses, scrolls, animates or opens something. `on_press` is as before.
- Rune registers a bundled app with the Dock on the main thread by itself, so the gallery's `RUNE_LAUNCH_PLAIN` and the README's section
  about "Application Not Responding" are gone. An app that asked for a symbol image before Rune started can stop.

## 0.19.0 (2026-12-24)

One scroll bar, wherever something scrolls.

- **Base** 0.10.0: `bar(t, viewport)`, `bar_x` (sideways) and `bars` (both) put a thin scroll bar over what scrolls, in one look (`bar_style`).
  It follows the system's "Show scroll bars", widens under the pointer, can be dragged, and a press on its track pages. On a phone or a
  tablet it shows while something scrolls, a finger takes hold of the thumb, and it goes when it is let go; `fingers(true)` asks for that
  elsewhere (a phone's screen drawn at a desk).
- It is on **Conversation** 0.12.0, **ScrollArea** 0.6.0, **Dialog** 0.14.0, **Sheet** 0.13.0, **Popup** 0.13.0 (and so every menu and
  select), **Combobox** 0.7.0, **Command** 0.13.0, **ModelSelector** 0.7.0, **DataTable** 0.9.0, **Tree** 0.9.0, **CodeBlock** 0.9.0,
  **Terminal** 0.9.0, **Diff** 0.14.0, the agent set's `pre` (**Agent** 0.11.0), and the wide tables and code of **Response** 0.12.0.
- Upgrading: what scrolls now stands in a holder of its own, keyed `<its key>-scroll-area`. The viewport keeps its key and its place.

## 0.18.0 (2026-12-23)

Rune moves to `ab03fbb1` (2026-12-22) and asks for Rust 1.99.1 (`rust-toolchain.toml`). The README's "Moving an app to a new Rune" has the steps.

- No `[patch.crates-io]` table any more; `rune-ui init` writes none.
- Rune hosts views of the system under its own drawing (`El::native_view_under`), so menus can lie over a live web page.
- Every item that used `on_press_tx` now uses `on_press`, with no change for its caller: a patch bump each.

## 0.17.0 (2026-12-23)

Tabs that keep their places, scroll when there are many, and show where the chip would come.

- **Tabs** 0.13.0, the `Document` variant only:
  - Every tab keeps its place whichever is chosen, a foot's width (10) apart; feet and top corners are 10. The chip still glides to the chosen tab.
  - Under the pointer a tab shows the chip's own shape, faint, in place of a pill. A closable tab's words use the close button's room at
    rest; cut words fade out instead of ending in an ellipsis. `state(i, State::Hover)` draws that look.
  - Tabs that do not fit at `min_tab` now scroll sideways (a mouse wheel too) instead of folding away, and the chosen one is brought into
    view. The button at the end counts **all** tabs and lists all of them with the chosen one ticked; it shows only while they scroll.
  - The tabs beside a dragged one slide aside; they jumped.
  - After a close with the pointer the tabs keep their width until the pointer leaves the strip.
  - Upgrading: `more_name`'s `{}` is now the count of all tabs (default "All {} open tabs"), so words such as "{} more" want changing.
    "Close all hidden" (`on_close_hidden`) now means the tabs not seen whole, never the chosen or a kept one. `document_shown` is
    deprecated; `document_share` gives the widths and places. `TabsState` gains `over`, `hold`, `dropped` and `scrolled` (a new `Scrolled`
    type), so a struct literal of it needs `..Default::default()`.

## 0.16.0 (2026-12-23)

One size for the dense part of a window, a sidebar and the menus over it, beside a page that stays roomy.

- **Style**: `Metrics::DENSE` (compact, with rows of 26 points) and `Theme::dense()`, the same look with it and with words one step down the
  ramp, whatever the window's own density.
- **Popup** 0.12.0, **DropdownMenu** 0.12.0, **ContextMenu** 0.8.0: `dense(true)` (a field on `Popup`) draws the list with it, and the lists
  beside its rows. A `Popup` struct literal gains `dense: false`.
- **Sidebar** 0.12.0: `dense(true)`: every row 32 points high and 2 apart, groups 8 apart, words one step down.

## 0.15.2 (2026-12-23)

- **Popup** 0.11.2: a list is as wide as its longest row, from its least width up to 360 points; it kept its least width and cut the words.

## 0.15.1 (2026-12-23)

- **AlertDialog** 0.6.0: it opens with the keyboard on its action and Return is that action from anywhere in it; in the destructive form the
  safe answer has the keyboard. Return presses either button while it has the focus.
- **Button** 0.10.0: `autofocus()`, `default_button()` and `press_on_return()`, for a dialog's answers.
- **Popup** 0.11.1: a press on a separator, a disabled row or the list's edge does nothing; it closed the list.

## 0.15.0 (2026-12-23)

- **Popup** 0.11.0: a row can open a list beside it. `Row::rows(entries)` with `Popup::beside(open, set)`; you keep the key of the row whose
  list is open. Resting on the row for 160 ms, a press, Right, Return or Space opens it; Left or Escape goes back. One level deep.
  `Row::on_select_tx` chooses with the window's transaction (the clipboard, a file in the file manager). A `Row` struct literal gains
  `press_tx: None, rows: None`, a `Popup` one `beside: None`.
- **DropdownMenu** 0.11.0 and **ContextMenu** 0.7.0: `beside(open, set)` for the same.

## 0.14.6 (2026-12-22)

- Comments, descriptions and story labels no longer name other products; every sentence states its own reason. Words only: no behaviour
  changes. Items touched, each a patch bump: collapsible 0.6.1, command 0.12.1 (story ids), dialog 0.13.1, diff 0.13.2, icons 0.11.1,
  message 0.11.1, popover 0.5.2, popup 0.10.4, prompt_input 0.11.2, sheet 0.12.1, sidebar 0.11.1 (story ids), toast 0.12.1, tooltip 0.6.1.
  A `NOTICE` records the one licence that applies.

## 0.14.5 (2026-12-19)

- **Tabs** 0.12.1: `Tabs::bare(true)` draws a Document strip with no fill and no rule under it, for a strip that stands in the window's title
  bar above the page it opens onto. The chip keeps the page's fill. Nothing else changes.

## 0.14.4 (2026-12-19)

Threads as tabs, for Neko: the open threads of a workspace as a strip of documents.

- **Tabs** 0.12.0: `TabsVariant::Document`, a fused-chip strip. The chosen tab is a raised chip with the page's fill, rounded top corners and
  concave curls at its feet, sliding to the tab chosen in 340 ms (`cubic-bezier(0.22, 1, 0.36, 1)`, none under Reduce Motion), over a strip a
  notch deeper than the page. New builders, all optional: `leading`, `trailing`, `keep`, `named`, `hint`, `on_context` (right press and the
  Menu key, with a window point), `on_middle`, `on_reorder` (drag sideways, others slide aside in 150 ms; Alt+Left and Alt+Right), `on_close_hidden`,
  `min_tab`/`max_tab` (128..208), `actions` (a "+"), `surface`, `strip_fill`, `more_name`. Delete closes the focused tab. `TabsState` gains
  `origin`, `lefts` and `drag`; `document_shown` says which tabs fit. The other variants are unchanged. Tabs now needs `reorder`.
- **Reorder** 0.11.0: `Axis::X` for a row of items of different widths: `drop_index_widths`, `key_target_x` (Alt+Left, Alt+Right, Home, End),
  `Reorder::axis(..).widths(..)`.

## 0.14.3 (2026-12-19)

- **Split** 0.11.1: a handle paints over its own regions (`paint_order(1)`) and no longer over the whole window (`raise()`). Raised, the
  hairline between the centre and a docked pane drew across any dialog or palette opened over the window.

## 0.14.2 (2026-12-19)

A design audit of Neko found two defects that were rune-ui's: a Switch that was off could not be seen, and a modal taller than a small window lost its buttons.

- **Switch** 0.6.0: the off track has a one point rim (`off_rim(&Theme)`: the quietest mix of the ink into the well that reaches 3:1 on the page, the
  card, the floating surface and the muted wash). The off track was 1.39:1 on a light card and about 1.9:1 in dark, under the 3:1 a control's
  boundary needs (WCAG 1.4.11). A unit test in the item checks every bundled theme, light and dark, on each of those surfaces (and that it stays a
  rim, 7:1 at most).
- **Dialog** 0.13.0: the body scrolls by default. The panel is never taller than the window less a margin on each side; the header and the footer
  (`.footer(..)`) stay in view and the body between them scrolls. `scroll_body(false)` gives back the panel that grows to its content, and `scroll_body(true)` also draws the hairline over the footer (a
  panel that fits has no rule and the spacing it always had). An
  `AlertDialog` is a Dialog, so it caps too. A button that an app puts inside the body rather than in `.footer(..)` scrolls with it.
- **Sheet** 0.12.0: the same for a side or bottom sheet, and a new `.footer(vec![..])` that stays pinned under a scrolling body (with a hairline).
  The header has the key `{key}-header` and the body `{key}-body`.
- **Command** 0.12.0: a list taller than its 360 points fades out at its bottom edge, with room under the last row so that at the end of the
  scroll it is whole; a short list is as before.
- `tests/overflow.rs` in the gallery checks a Dialog and a Sheet (right, left, bottom) in a 760 by 560 window: the panel, header and footer are wholly
  inside it and the body scrolls; a short Dialog is as tall as its content; the palette's last row clears the fade.

## 0.14.1 (2026-12-19)

A design review of 0.14.0: diff colours that read, quieter header marks, wrapped lines that keep their indent, and Lucide at its own weight.

- **Diff** 0.13.1: syntax colours are pulled toward the page ink until they have 4.5:1 against the wash of their own line (added, removed or plain);
  in a light theme the green and blue tokens had about 3.7:1 on the green and red washes. `tests/` in the item checks every bundled theme, light and
  dark. A modified file's icon is the muted ink (it was the `info` colour, which an app may use for focus or work in progress); added keeps
  success and deleted keeps danger. The Copy path glyph is 14 points (it was the icon button's 16), muted, and a check in the success ink once
  copied. With `wrap`, the rows after the first are set in by the line's own indent plus two characters (`hang_for`, `wrap_hanging`; `wrap_line`
  is `wrap_hanging(.., 0)`), so a continuation does not read as a sibling at the first column.
- **Icons** 0.11.0: the set is drawn at stroke 2, Lucide's own default (it was 1.75, which at 16 points was about
  a fifth thinner than a 1.5 stroke on a 16 grid had been). An app's own glyphs on the 24 grid should use the same stroke.

## 0.14.0 (2026-12-19)

Slate and Lucide, and motion and diff features.

### Slate and Lucide

- **Theme `slate`** (rune-ui-themes `SLATE`): a nearly colourless, dense tool look. Pure black page in dark, near-white in light, flat
  surfaces split by hairlines, 14 and 12 point type, a base radius of 7 (so the ladder runs close to 4, 6, 8, 12 and 16), round corners,
  density 0.85, flat inks, no grain and no texture, and a teal identity colour for primary, ring and links (tuned to 4.5:1 on its
  fills and 3:1 as a ring). Its `subtle` surface is the user bubble's tint. The gradient-material principle tests (`tests/recipes.rs`) skip it; `tests/slate.rs` tests what it promises instead.
- **Icons** 0.9.0: the set is drawn from Lucide (ISC; licence text in `registry/icons/LICENSE-LUCIDE.txt`) on its 24 point grid at a
  1.75 stroke. The constants keep their names; `RING`, `ARC` and `STOP` stay rune-ui's own. An app that installs the file carries
  Lucide's licence text.
- **Message** 0.11.0: `Bubble::Filled`, the person's words in the theme's `subtle` tint with the largest corner.
- **PromptInput** 0.11.1: the composer's corner is the largest step; the send button, when there is nothing to send, is a flat disc
  of the ink at 12%.
- **Response** 0.11.0: a code block has a hairline in light (none in dark, as before).

### Motion

Every default that changed is named below; an option exists where a default change could surprise.

- **rune-ui-style**: `Motion` names the design bar's durations and gains `REVEAL_MS` (600), `TURN_MS` (2400), `POP_MS` (150), `EXIT_RATIO` (0.6),
  `QUINT` (the toast curve), `tick_ms()`, `glide_ms()`, `easing()`, `enter(ms)` and `exit(ms)` (timed curves on the one ease-out curve),
  `Theme::presence(el, form, ms)` and `presence_on(el, form, enter, exit)` give an element an enter and a quicker exit, and a plain fade of one `tick` under Reduce Motion.
  No field was added or changed, so nothing that builds a `Motion` breaks. Components below need this style.
- **Dialog** 0.12.0, **Sheet** 0.11.0, **AlertDialog** 0.5.1: the scrim fades over `base` (200 ms) and the panel fades and grows from 0.98
  (a sheet instead slides 32 points in from its edge, `sheet::SLIDE`); closing takes 0.6 of that (one `tick`); under Reduce Motion both are a
  plain fade of one `tick`. This is the new default, with no option: before, Rune's own 0.3 s fade was all there was. `sheet::mount` (Drawer's) is
  unchanged; `sheet::mount_sliding` is the sheet's.
- **Popup** 0.10.3 (so Select, DropdownMenu, ContextMenu and Combobox) and **Popover** 0.5.1: a floating surface fades in and grows from
  0.98 (`pop_scale`; it was 0.97) out of its trigger's side over 150 ms (`Motion::POP_MS`; before, springs of about 140 ms) and leaves in
  90; under Reduce Motion a fade of one `tick` (before, none beyond Rune's default). Popover grew from nothing: rune-kit's mount showed it
  at once and only faded it out. No option. HoverCard and PromptInput's `@` list keep their own 0.97 springs.
- **Tooltip** 0.6.0: `tooltip::look(t)` opens after 600 ms of rest (was 450) and, for 400 ms after one hides, the next opens at once (was
  300), sits 4 points from its element (Rune's default is 6 below, 4 above) and 5 from the window's edge (was 4), and fades in over 150 ms
  and out over 90 growing from 0.98 (it had no fade). `OPEN_DELAY`, `REOPEN_WINDOW`, `OFFSET` and `MARGIN` name them. New option
  `tooltip::look_on(t, Side::Top)` opens above; `look(t)` keeps Rune's default of below, so a place that never named a side does not move.
- **Toast** 0.12.0: **stacked mode**, off by default (`Toasts::stacked(true)`): the newest toast is in front and each older one
  is a plate behind it, 10% smaller a step and peeking 12 points; the pointer over the stack or focus inside it (when the timers stop too)
  spreads them into a list 12 apart; a toast comes in from its edge over 0.5 s on `Motion::QUINT` and leaves in 0.3; its close button is a
  small round button on the top right corner (`Toast::corner_close`, on its own too). Under Reduce Motion a fade of one `tick`. `Position`
  gains `BottomLeading`, `TopTrailing`, `TopCenter` and `TopLeading` (top stacks list newest first), and `Toasts::edge_gap(points)` /
  `Toaster::edge_gap` keep room under a top bar (52 points, say) or over a composer. `ToastHost::expanded()`. Without `stacked` nothing moves
  from where it was (the flat list's springs, the bottom trailing default). The gallery's host story has Stacked and Top toggles and a scene
  `open-toast-stack`.
- **Collapsible** 0.6.0: a 200 ms height tween (`Motion::base_ms`, the one ease-out): the content is wiped open from its top and the rows
  below it move on the same curve, and back, because the toggle sets that curve for its commit (`Tx::motion_curve`). Instant under Reduce
  Motion (`Tx::instant`, `Transition::none`). It was a cut. No option; Accordion is unchanged.
- **Icons** 0.10.0: `FILE_PLUS`, `FILE_MINUS`, `FILE_PEN` and `FILE_SYMLINK` (Lucide, ISC, as the rest), for a diff's change icon.
- **Diff** 0.13.0, all options, off by default: `line_numbers(true)` (old and new numbers from the hunk headers; `diff::line_numbers(&file)` gives
  them as data); `syntax(true)` / `language("rust")` (colour by the highlighter `CodeBlock` uses, each side of the diff read as one text;
  Diff now needs `rune-kit`); `sticky_header(true)` (32 points, `HEADER_HEIGHT`, the slab's fill, held at the top of the scrolling area with a
  hairline while stuck); `change(Change::Added | Deleted | Modified | Renamed)` (an icon in its meaning's ink, its word in the header's name);
  `copy_path(f)` with `copied(bool)` (a Copy path button after the figures); `on_open_path(f)` (the path is a button, a press elsewhere
  on the header still folds). With `copy_path` or `on_open_path` the header is a row of its own buttons instead of one button. Folding per
  file and `wrap(columns)` were already there (wrap leaves room for the gutter when numbers are on). `FileDiff` gained no field, so literals
  still build; Neko says which `Change` a file has. The gallery has a "Line numbers, colour, a header with a change icon and copy path" story.

## 0.13.3

### One-line menu rows

- **Popup** 0.10.2 (Select, DropdownMenu, ContextMenu, Combobox): `Row::hint(words)` says what a row does as a tooltip and to
  assistive technology without drawing a second line, and `Row::trailing(words)` puts quiet words at the row's right, before the
  check (a value or a cost; keys stay `shortcut`). Compact menus keep every row one line high.

## 0.13.2

### A thought on the answer's edge

- **Reasoning** 0.10.1: `Reasoning::flush(true)` passes `FoldLine::flush` through, so "Thought for 4s" puts its mark on the same left
  edge as the flush steps around it. Off by default.

## 0.13.1

- **Agent** 0.10.1: `FoldLine::flush(true)` puts the line's first thing on its own left edge (released from the 0.13.x branch).

## 0.13.0

### Menus fit the window

- **Popup** 0.10.1, **DropdownMenu** 0.10.1, **Select** 0.6.1, **ContextMenu** 0.6.1, **Combobox** 0.6.1: a floating list no longer stops at a fixed height
  (320 points; 280 in a Combobox) and hides its last rows when the window has room. It is as tall as its rows and limited only by the room
  the window leaves on the side it opens (it opens on the side with more room, 8 points inside the edge, and scrolls inside past that);
  the arrow keys, Home and End scroll the focused row into view. `.max_height(points)` on DropdownMenu, Select, ContextMenu and Combobox
  keeps a cap you choose (`Popup::max_h` is now an `Option`). Menubar, Toolbar's "more", Tabs' "more", DataTable's columns and DatePicker
  share the popup, so they follow without a change of their own. Command (a centred palette, 360) and ModelSelector (300, placed by
  rune-kit) keep their own fixed list heights.

### Command

- **Command** 0.11.1: `.under_search(el)` puts your own element (a strip of category tabs) between the search line and the list, inside the one panel and its surface.

### Long conversations

- **Conversation** 0.11.0: `.rows(count, estimate, key, build)` builds a long conversation as Rune's virtual rows, one row for each turn (the
  elements of one turn, or of a few that belong together), each built only while it is near the viewport. A frame of a thread of 2,000
  runs then costs what one of 100 does (about 1.5 ms against 46 ms for 500 runs, in a release build, in an app that measured it). The newest
  turns show at once, the area still follows its end while words stream in, rows keep their place when a row above one opens, and
  `Tx::scroll_into_view(key)` reaches any row by its key. Each row says where it stands in the set (`position_in_set`), so a screen reader
  knows how many turns there are though only the near ones exist; a row with no elements takes no room. `.overscan(viewports, edge)`
  forwards Rune's `virtual_overscan`. `.grouped(rows)` is the same rows all built and laid out the same way, for a short conversation, so
  one that grows across the point where it is windowed does not change its look. `.children(..)` is as before. Nothing else changed.

## 0.12.0

Small, general changes an agent app needed: keyboard and screen-reader fixes, a long-line diff, and a few finishing touches. Rune stays
at `53f6d36a`.

### Accessibility and keyboard

- **Button** 0.9.0: `.name(words)` gives the control a name that says what it acts on ("Stop Kitten 1" on a button that reads
  "Stop"), and `.toggle(on)` makes it a toggle button (`checked`) without the selected look. Both are set on the face: `build`
  returns the hit area round it (role `none`), so a `.label(..)` or `.checked(..)` added after `build` landed on the wrapper and
  assistive technology read an unnamed or stateless button inside a named box.
- **Conversation** 0.10.0: `.live(false)` takes the log's polite live region off (for a conversation an agent streams into, where
  every token would be read out); announce the turn once it ends instead.

### Diff

- **diff** 0.11.0: the right edge of the open file's lines fades out (24 points), so a line running past the box shows it goes on.
- **diff** 0.12.0: `Diff::wrap(columns)` cuts a line longer than `columns` characters (after a space or a mark when one is near) and
  carries it on in rows of its own, each led by a faint arrow in the gutter, with no sideways scroll or fade; `columns_for(width,
  size)` gives a safe count for a width. Without it nothing changes.

### Finishing touches

- **response** 0.10.0: the streaming caret sits at the end of the last text line (trailing whitespace is trimmed first); an unclosed
  code fence is left alone.
- **context** 0.11.0: `Face::Words`, the share in words ("62% context") with no ring or bar, in the warning and danger inks as the ring.
- **style**: optional theme number `control-shadow` (0 to 1, 1 when left out) scales the contact shadow of the raised, ink, danger and
  chip materials; at 0 raised and chip get a rim in the line colour instead. `MaterialColors` gained `control_shadow`.

## 0.11.0

The parts of a three-column agent window (a sidebar, a conversation, a tabbed pane), a command palette, toasts with Undo and denser
sidebar rows. General and app-neutral; tested in the live path and pictured light and dark.

### New

- **Split** (new item): the regions of a window with drag handles. Widths are points the app keeps (so it can save them), with a
  least and a most, an optional share of the window, a floor for the centre, double-click to reset, arrow keys on a focused handle
  and collapse. `Split::new(key, name).left(Region::new(el).width(w).min(208.0).max(360.0).default(256.0)).center(el).right(..)
  .on_resize(|s, edge, w| ..).on_collapse(|s, edge, hidden| ..).build(t)`
- **Tabs**: Left, Right, Home and End with automatic or manual activation (`.activation(Activation::Manual)`); the chosen tab is the
  one Tab stop and says it is selected; the panel is labelled by it. `.on_close(|s, i| ..)` gives each tab a close button and
  Cmd+W (`.permanent()` exempts the last tab added). `.overflow(&state, access)` with `build_in(t, &mut layer)` folds tabs that do not
  fit into a "More tabs" menu and keeps the chosen one in the strip (`TabsState`). `TabsVariant::Pane` is a compact header for a
  side pane.
- **Toast**: `ToastHost` (plain data the app owns: `show`, `push`, `dismiss`, `poll`) times toasts, stops the timers while the
  pointer is over the stack or focus is inside, and `Toasts::new(key, &host, access).position(Position::BottomCenter)
  .on_action(|s, tag| ..).mount(t, &mut layer)` draws them (one action named by a tag, Escape dismisses, `focus_target` for the
  app's shortcut). `Toaster::position`.
- **Command**: fuzzy matching with the matched letters semibold (`search`, `fuzzy`, `Match`), rows with a leading element, a
  second line, a hint and a shortcut (`CommandItem::lead`, `subtitle`, `hint`, `keywords`), `recents(&keys)`, `loading(true)`,
  Command+Return as an alternate choice (`on_alt`), a footer of key hints (`hint(keys, words)`), `limit`, `top`.
- **SidebarItem** (the two-line list row): `subtitle_el(El)` (a second line of your own parts), `unread(true)`, `trail_swap(width,
  rest, hover)` (an age that gives way to a menu button under the pointer or focus), `indent(levels)`.
- **Small**: icons `PLUG`, `CHEVRONS_RIGHT`, `PANEL_LEFT`, `PANEL_RIGHT` and the modifier keys; `Textarea::mono(true)`;
  `Dialog::scroll_body(true)` and `max_height(points)` (header and footer stay, the body scrolls); `Kbd` draws ⌘ ⌥ ⇧ ⌃ ↩ as icons
  (also run together, "⇧⌘P") and speaks them ("Shift Command P").

### Changed

- Command matches fuzzily and ranks results inside sections that keep their first-seen order. `.matching(Match::Words)` keeps
  the old rule (every word appears in the label).
- Tabs: only the chosen tab is a Tab stop (arrows move between tabs); a tab reports `selected`, not `checked`; Tabs needs `popup`.
- A toast with one line of words sits level with its buttons.
- Kbd's accessible name speaks the glyphs ("Command K", not "⌘ K").

### Breaking

| Break | Migration |
| --- | --- |
| `CommandItem` has new public fields (`subtitle`, `lead`, `hint`, `keywords`) | build items with `CommandItem::new(..)`; in a struct literal add `subtitle: None, lead: None, hint: None, keywords: None` |
| `CommandItem` is no longer `Send` or `Sync` (a lead is an element) | build the items in the view (or a `thread_local!`) instead of a `static OnceLock` |
| Command's default matching is fuzzy and ranked | `.matching(Match::Words)` for the old rule |
| A tab strip has one Tab stop; tabs are `selected`, not `checked` | none for users; update tests that looked for `checked` |
| Items need `rune-ui-style` 0.11 (all ranges are `<0.12.0`) | move `rune-ui-style` and `rune-ui-themes` to `v0.11.0`, then `rune-ui update` |

## 0.10.0

An agent app that was built on rune-ui found parts it had to write itself. They are now here, general and tested light and dark.

### New

- **Portrait** (new item): a rounded tile (picture, initials or your own drawn face) from 20 to 112 points, with an optional progress
  ring that takes the same room in every state, a status dot in a theme meaning on its corner, and its state in words.
  `Portrait::new(key, name, size).state(Activity::Working).ringed(true).under(surface).build(t)`
- **Receipt** (new item): a card for what a run leaves behind: header with totals, files with their own figures (a zero side hidden),
  branch and actions. `Receipt::new(key, sentence).totals(a, r).files(&files).branch(b).action(button).build(t)`
- **Reorder** (new item): rows put in order by dragging or with Alt and the arrows; you keep the list.
  `Reorder::new(key, name, pitch).rows(rows).on_move(|s, from, to| ..).build(t)`
- **Theme file**: an optional identity colour (`color.identity`, `role.identity`), a scrim strength (`number.scrim`), a keys font
  (`base.keys-font`) and exact type steps (`type.<step>`). Themes that leave them out behave as before.
- **Message**: `.header(El)` for a turn's leader; `.bubble(Bubble::Well)` for the person's words in a well.
- **PromptInput**: `.lead(El)` beside the text and `.chip(El)` under it, in Tab order.
- **SidebarItem**: two-line rows (`.image`, `.subtitle`), `.selected_style(Selected::Raised)`, `.trail(El)`, `.button(true)`,
  and a spoken count (`.count_label`).
- **Tool, Confirmation, Reasoning**: neutral step marks (`Marks::Neutral`) and a hollow thinking dot (`Reasoning::icon(None)`).
- **Diff**: `.stats`, `.hide_zero`, `.selectable`, `.foot`.
- **Menus**: `Row::image` leads a row with a picture; shortcuts use the theme's keycap style.
- **Also**: `Context::placement` and `limit_assumed`; `Status::Stopped`; `Task::secondary`; `Confirmation::in_list` and
  `escape_denies`; `Textarea::limit` and `hard_limit`.

### Changed

- Dialog, AlertDialog, Sheet, Drawer and Command dim with black at the theme's strength; a dark page dims instead of fogging.
- Select options and menu rows say their place ("2 of 5"), a listbox's current option is selected, and the open surface is named.
- A sidebar row's count is read to assistive technology ("Count 3").
- Rune is taken with `default-features = false` in this repository, so its lock file no longer holds the MPL-2.0 Ogg audio crates
  (`symphonia`, `opuscule`); an app drops them the same way (README, "Licences"). Apps that keep Rune's defaults are unchanged.

### Breaking

| Break | Migration |
| --- | --- |
| `agent::Status::Stopped` added; `Status::ALL` is `[Status; 8]` | add a `Status::Stopped` arm where you match without a wildcard |
| `popup::Row` has a public `image` field | use `Row::new(..)`; in a struct literal add `image: None` |
| `Palette`, `Theme`, `Base` and `ThemeFile` gained fields | only struct literals break; build from a theme file instead |
| `popup`, `kbd`, `dialog`, `sheet`, `command` and `portrait` need `rune-ui-style` 0.10 | move `rune-ui-style` and `rune-ui-themes` to `v0.10.0`, then `rune-ui update` |

## 0.9.0 and earlier

See the README: "0.9.0: what the first app needed" and its upgrade notes, and the wave sections above them.
